//! Conversations and the hero's own pages: status, skills, bag, journal, party, map, the Guild and everyone one
//! can talk to. Each page is worked out anew for every picture, so that it always tells how things stand.

use super::depths::DUNGEONS;
use super::kinds::*;
use super::minds::*;
use super::party::*;
use super::people::PEOPLE;
use super::quests::{step, Quest, LADDER};
use super::sheet::*;
use super::shop::thousands as money;
use super::sheet::Block;
use super::*;
use crate::lobby::wardrobe::{self, Cloth};

pub const PARDON: f32 = 30.0;
use lore::deeds::TRIBUTE;
const KEYS: [(&str, &str); 18] = [("lmb", "LMB"), ("rmb", "RMB"), ("z", "Z"), ("x", "X"), ("c", "H"), ("r", "R"), ("g", "G"), ("v", "V"), ("t", "T"), ("q", "Q"), ("dodge", "F"), ("f1", "F1"), ("f2", "F2"), ("f3", "F3"), ("f4", "F4"), ("f5", "F5"), ("f6", "F6"), ("f7", "F7")];
fn key_name(k: &str) -> &'static str {
    KEYS.iter().find(|q| q.0 == k).map_or("", |q| q.1)
}
const SMALL: [(&str, &str); 8] = [
    ("Nell", "The orcs here are very punctual. It is almost flattering."),
    ("Tova", "If you crouch and hum, the deer come closer. The boars do too. Do not hum at boars."),
    ("Gorm", "Venison wants salt. Goblin wants forgiveness."),
    ("Aya", "The waystones hum at night. In harmony, if you wait."),
    ("Rin", "Four in the morning. Every morning. That dragon has lungs."),
    ("Skipper Jo", "I had a boat. The lake ate it. We are still on speaking terms."),
    ("Fern", "Do not step on the mushrooms. They are listening."),
    ("Amberlyn", "Best cider on the coast. Only cider on the coast."),
];
fn elder_line(realm: &str, n: usize) -> &'static str {
    let l: &[&str] = match realm {
        "elf" => &["Sit. The tea will be ready in the autumn.", "The forest noticed you before you noticed the forest.", "My granddaughter is only ninety. Do not let her drive the swan."],
        "beast" => &["You may sleep by the fire. Do not sleep in the fire. We have had to explain this.", "Bring meat, get stories.", "The plain is wide and the orcs are few. We are working on fewer."],
        "human" => &["Mind the edge.", "On a clear night you can see nothing at all. It is lovely."],
        _ => &["We pay our taxes. We would like something for them one day.", "The road is safe until the big stone. After the big stone it is a road.", "You are the first new face since the goat.", "Capital folk! Is it true they have doors that open by themselves?"],
    };
    l[n % l.len()]
}
fn court(id: &str) -> [&'static str; 2] {
    match id {
        "wintermere" => ["“You came north on purpose? In those boots?”", "“In Wintermere we judge people by how they handle the cold and how they handle a second helping. Sit. Eat. Shiver less.”"],
        "goosegate" => ["“Welcome, welcome! Mind the geese. They are not decorative. They are the militia.”", "“My great-grandfather won this town in a bet with a miller. We have been terrified of millers ever since.”"],
        "barley-cross" => ["“We feed half the Empire, and the other half writes to complain about the bread. Do you have complaints about the bread?”", "“No? Then you may stay for supper.”"],
        "whitby-hollow" => ["“Good evening. Or morning. The curtains make it hard to say.”", "“There are rumours about me. I collect them. My favourite is the one with the bats.”"],
        "lunareth" => ["“The tide told us of your feet before we heard your voice. It said they were wet.”", "“Lunareth keeps the shore for Queen Aelith. Walk gently, and take nothing from the water that has not asked to leave.”"],
        "elf" => ["“A human. On foot. And you walked all this way to say hello? How disarming. Sit. No, not on that. It is a poem.”", "“You may tell your King that Elowyn has received his greeting, and will reply within the century.”"],
        "beast" => ["“HA! The Empire sends a cub! Good. A cub bites when it is scared. An envoy only talks.”", "“Eat with us, small one. Then we are friends. Then you may ask for things.”"],
        "human" => ["“A visitor! An actual visitor! Fetch the good chair! We have a chair!”", "“Welcome to Lastlight. That is the lighthouse, this is the well, and I am the King. That concludes the tour.”"],
        _ => ["“So you are the zero. Mira says the crystal cracked. I say the crystal was cheap. Come closer. Not that close.”", "“Eldoria is large and my chair is comfortable. That is why I need people who walk. Walk well, and we shall both be pleased.”"],
    }
}
const JOKES: [&str; 6] = ["What do you call an orc with a map? Lost, but organised.", "A slime walks into an inn. And through it. And out the other side.", "Why do dragons sleep on gold? Because the bank is closed.", "I asked the alchemist for something against headaches. He asked how much against.", "How many elves does it take to light a lamp? Give them a century.", "My horse is so slow that the statue overtook us."];
/// What guards are called in each land.
pub fn guards_of(realm: &str) -> &'static str {
    match realm {
        "elf" => "Moon Warden",
        "beast" => "Clan Warrior",
        "human" => "Lantern Guard",
        "dwarf" => "Stone Warden",
        _ => "City Guard",
    }
}
pub fn short(realm: &str) -> &'static str {
    folk::realm_name(realm)
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
fn quote(t: impl std::fmt::Display) -> String {
    format!("“{t}”")
}

/// What something is called, and what is said of it, for whoever only points at it.
pub fn called(id: &str) -> String {
    let (name, about) = (item_name(id), item_desc(id));
    if about.is_empty() { name } else { format!("{name} · {about}") }
}

impl Play {
    // ---------- turning pages ----------
    pub fn go(&mut self, p: Page) {
        let old = std::mem::replace(&mut self.open, p);
        if old != Page::None && old != self.open {
            self.trail.push(old);
        }
    }
    /// The same place in the trail, with something else on the page.
    pub fn turn_to(&mut self, p: Page) {
        self.open = p;
    }
    pub fn back(&mut self) {
        self.snd("page", None, 0.8);
        self.open = self.trail.pop().unwrap_or_default();
    }
    pub fn close(&mut self) {
        self.open = Page::None;
        self.trail.clear();
        if let Some(i) = self.host.take().and_then(|h| self.folk.iter().position(|f| f.c.id == h)) {
            self.folk[i].heed = false;
        }
        self.store();
    }
    /// One of the pages behind the tabs.
    pub fn tab_page(i: usize) -> Page {
        [Page::Stats, Page::Skills, Page::Spells, Page::Bag, Page::Journal, Page::Party, Page::Map, Page::Camp][i].clone()
    }
    /// Takes the price, or says how much is missing.
    pub fn pay(&mut self, n: u32) -> bool {
        let have = self.s.get("gold");
        if have < n as f64 {
            self.snd("deny", None, 1.0);
            self.tell(format!("You are {} gold short.", money(n as f64 - have)));
            return false;
        }
        self.s.add("gold", -(n as f64));
        self.snd("coin", None, 1.0);
        true
    }
    pub fn wallet(&self) -> Block {
        Block::Soft(format!("You have {} gold.", money(self.s.get("gold"))))
    }
    pub fn hunted(&self) -> bool {
        self.wanted.contains_key(&Who::Man(0))
    }
    fn refused(&self, who: impl Into<String>) -> Sheet {
        Sheet::new(who, vec![Block::P("“I do not serve people who are being chased by the guards. Come back when you are boring again.”".into())], vec![button("Leave", |p| p.close())])
    }
    fn folk_at(&self, id: u32) -> Option<usize> {
        self.folk.iter().position(|f| f.c.id == id)
    }
    pub fn host_folk(&self) -> Option<&Folk> {
        self.host.and_then(|h| self.folk.iter().find(|f| f.c.id == h))
    }
    pub fn host_name(&self, home: &str) -> String {
        self.host_folk().filter(|f| f.realm != "empire" || !f.d.sign.is_empty()).map_or(home.into(), |f| f.c.name.clone())
    }
    fn say(&mut self, l: &[&'static str]) -> String {
        l[self.rng.below(l.len())].to_string()
    }
    /// What opens when one speaks with somebody.
    pub fn page_for(&mut self, i: usize) -> Page {
        let (d, id) = (self.folk[i].d, self.folk[i].c.id);
        match d.name {
            "Mira" if d.named => return Page::Story,
            "Sir Leon" => return Page::Knight,
            "Isolde Ravenhart" => return Page::Master,
            "Queen Maribel" => return Page::Queen,
            "Yuna" | "Iris" | "Bryn" if d.named => return Page::Party,
            _ => {}
        }
        if !d.ruler.is_empty() {
            let k = format!("met.{}", d.ruler);
            let first = !self.s.on(&k);
            if first && !self.hunted() {
                self.s.why(format!("meet {}", d.ruler));
                self.s.set(&k, 1.0);
                self.s.add("gold", 250.0);
                self.earn(300u32);
                self.s.why("");
                self.snd("quest", None, 1.0);
            }
            return Page::Audience(id, first);
        }
        if !d.elder.is_empty() {
            return Page::Elder(id);
        }
        if d.keeper && !d.shop.is_empty() {
            return self.shop_page(d.shop);
        }
        if SMALL.iter().any(|s| s.0 == d.name) || JOBS.iter().any(|j| j.npc == d.name) {
            return Page::Named(id);
        }
        self.start_chat(i)
    }
    fn start_chat(&mut self, i: usize) -> Page {
        let f = &self.folk[i];
        let (id, m) = (f.c.id, &f.mind);
        if self.talker.0 != id {
            self.talker = (id, (4.0 + m.warm * 4.0 + m.open * 2.0).round() as i32);
        }
        let t = self.about_the_wagon(&self.folk[i]).or_else(|| self.about_the_house(&self.folk[i])).unwrap_or_else(|| self.greeting(i).to_string());
        self.meet(i);
        Page::Chat(id, t)
    }

    /// The page that lies open, written out.
    pub fn sheet(&mut self) -> Option<Sheet> {
        Some(match self.open.clone() {
            Page::None | Page::Decor(_) => return None,
            Page::Stats => self.stats(),
            Page::Skills => self.skills_page(),
            Page::Spells => self.spells_page(),
            Page::Bag => self.bag_page(),
            Page::Camp => self.craft_page(),
            Page::Journal => self.quests_page(),
            Page::Party => self.party_page(),
            Page::Player(id) => self.player_page(id)?,
            Page::Map => self.map_page(),
            Page::Menu | Page::Settings | Page::Leave | Page::Exit => return None,
            Page::Retire => Sheet::new("Retire this hero?", vec![Block::P("The hero hangs up the sword for good and leaves your list. A class and a life are chosen once. You will start over with somebody new.".into())], vec![button("Keep playing", |p| p.back()), button("Retire for good", |p| {
                p.s.bury("a quiet retirement");
                p.retired = true;
                p.quit = true;
            })]),
            Page::Board => self.board_page(),
            Page::Quest(id) => self.quest_page(id),
            Page::Reception => self.reception(),
            Page::Maps => {
                let here = self.men[0].pos;
                let l = chart::road_maps().map(|(i, name, x, z, price)| {
                    let own = self.s.on(&format!("roadmap.{i}")) || self.chart.knows(x, z);
                    let way = ["south", "south-east", "east", "north-east", "north", "north-west", "west", "south-west"][(((x - here.x).atan2(z - here.z) / TAU * 8.0).round().rem_euclid(8.0)) as usize % 8];
                    let km = (x - here.x).hypot(z - here.z) / 1000.0;
                    row(format!("The road to {name}"), format!("{km:.1} km to the {way}"), if own { "On your map".into() } else { format!("{} gold", super::shop::thousands(price as f64)) }, move |p| p.buy_map(i)).off(own)
                }).collect();
                Sheet::new("Road maps", vec![Block::P("“Bertil copies them from the big one on the wall. He is slow, but nobody has fallen into the sea yet.”".into()), self.wallet(), Block::Soft("Your own map is blank where you have never been. It fills in as you walk, further from high ground, and around every waystone you wake.".into()), Block::List(l)], vec![button("Back", |p| p.back())]).wide()
            }
            Page::Backroom => Sheet::new("The backroom", vec![Block::P("“Through the door behind the desk. Lockers, maps, a stove, and Bertil, who has been sorting the same crate since spring. Members may rest there. Do not touch the skull.”".into())], vec![button("Go in", |p| {
                p.close();
                let b = p.w.built.spot("guild.back").pos;
                p.place(0, b.x, b.z);
                p.arrive();
            }), button("Back", |p| p.back())]),
            Page::Upstairs => match self.s.u("upstairs") {
                2 => Sheet::new("The stairs", vec![Block::P("“She is in. Knock first. She throws things at people who do not knock.”".into())], vec![button("Go up", |p| {
                    p.close();
                    p.climb(true, false);
                }), button("Not now", |p| p.close())]),
                1 => Sheet::new("The stairs", vec![Block::P("“The guildmaster asked for you by name. That has happened four times in eleven years.”".into())], vec![button("Follow her", |p| p.go(Page::Escort))]),
                _ => Sheet::new("The stairs", vec![Block::P("“That is the guildmaster’s floor. Nobody goes up without leave, and leave is not something you ask for. It is something that happens to you.”".into()), Block::Soft("Finish a quest of rank SS or higher and the staff may have something to say.".into())], vec![button("Fine", |p| p.close())]),
            },
            Page::Escort => Sheet::new("Elsie puts down her pen", vec![Block::P("“That was an SS. You are standing here, on your own legs, and that was an SS.” She stamps the form without looking at it.".into()), Block::P("“The guildmaster wants to see you. Now. Upstairs. Come, I will take you. Do not touch the banister, it is new.”".into())], vec![button("Follow her up the stairs", |p| {
                p.s.set("upstairs", 2.0);
                p.close();
                p.climb(true, true);
            }), button("In a moment", |p| p.close())]),
            Page::Master => self.guildmaster(),
            Page::Help => Sheet::new("How the Guild works", [
                "“The short version? Take a note from the board. Do the thing. Come back alive.”".to_string(),
                format!("“You will want {} from Ironheart Arms and Plate & Thread, {} from The Bubbling Cauldron, and {}: mages and alchemists buy tomes at The Inkwell Arcanum, everyone who swings or shoots learns from Captain Hild at the Training Yard.”", b("better gear"), b("potions"), b("skills")),
                format!("“Finished quests give you {}, and standing gives you rank, from F to A. Better rank, better pay: a few hundred for F, a quarter of a million for the very worst ideas. Rank S is not on the board. The guildmaster decides that, and she does not take questions.”", b("standing")),
                "“We buy what you drag home, but we are not a bank. When the box is empty, wait until we have sold some of it on.”".into(),
                "“Practice counts. Use a skill and it improves. The dummies are free, but they only teach you the basics.”".into(),
                "“And please do not hit people inside the walls. The guards have no sense of humour. If you must, there is an arena.”".into(),
            ].into_iter().map(Block::P).collect(), vec![]),
            Page::Story => self.story(),
            Page::Knight => self.knight(),
            Page::Named(id) => self.named(id)?,
            Page::Audience(id, first) => self.audience(id, first)?,
            Page::Queen => Sheet::new("Queen Maribel", vec![Block::P(format!("“My husband rules. I keep the list of what he rules, what it costs, and who has not paid. You are {}.”", if self.s.get("gold") > 1000.0 { "doing well" } else { "on the short list, dear" })), Block::P("“Vesper used to be his mother’s dragon, did you know? Be kind to her if you can. Be quick if you cannot.”".into())], vec![]),
            Page::Elder(id) => self.elder(id)?,
            Page::Chat(id, t) => self.chat(id, t)?,
            Page::Said(id, t) => self.chat_with(id, t, vec![], "")?,
            Page::Ask(id) => {
                let name = self.name_of(&self.folk[self.folk_at(id)?]);
                let l = (0..TOPICS.len()).map(|t| row(capital(TOPICS[t].name), "", "", move |p| p.go(Page::View(id, t)))).collect();
                Sheet::new(name, vec![Block::Soft("What do you ask about?".into()), Block::Two(l)], vec![])
            }
            Page::View(id, t) => self.view_page(id, t)?,
            Page::Gifts(id) => self.gifts_page(id)?,
            Page::Ways(id) => self.ways_page(id)?,
            Page::Rival(r, t) => self.adventurer(r, t),
            Page::Wyrm(i, t) => self.wyrm_page(i, t),
            Page::Riddle(i, q) => {
                let r = &RIDDLES[q];
                let opts = (0..3).map(|j| button(r.1[j], move |p| p.answer(i, q, j))).collect();
                Sheet::new(dragon::WYRMS[i].name, vec![Block::Says(r.0.into())], opts)
            }
            Page::Oath => Sheet::new(dragon::WYRMS[3].name, vec![Block::Says(quote("Say that again. Slowly. … You mean it. Then hear me: bring the little one to the castle gate, and no roof in this land burns by my breath."))], vec![button("I swear it", |p| {
                p.s.why("oath");
                p.s.set("win", 1.0);
                p.s.why("");
                p.please(3, 30.0);
                p.close();
                p.snd("quest", None, 1.0);
                p.shout("Vesper", "“Go, then. Before I remember what I came here to do.”");
                p.tell("Vesper believes you. Return to Sir Leon.");
            })]).pic("vesper"),
            Page::Crystal(l) => self.crystal(l),
            Page::Legend(by) => self.legend(&by),
            other => return self.market_sheet(other),
        })
    }

    // ---------- status ----------
    fn titles(&self) -> Vec<(&'static str, &'static str)> {
        let s = &self.s;
        let total = |k: &str| s.get(&format!("total.{k}"));
        let deep = DUNGEONS.iter().all(|d| s.on(&format!("conquered.{}", d.id)));
        let l = [
            ("zero", "The Zero", true),
            ("crowns", "Crown Thief-Catcher", s.u("quest") >= 2),
            ("hunter", "Pest Controller", total("goblin") >= 25.0),
            ("wolf", "Wolf’s Regret", total("wolf") >= 25.0),
            ("orc", "Orcbreaker", total("orc") >= 50.0),
            ("general", "General’s Bane", s.all("camps.").count() >= 3),
            ("envoy", "Friend of Three Crowns", ["elf", "beast", "human"].iter().all(|r| s.on(&format!("met.{r}")))),
            ("walker", "Far Walker", s.all("found.").count() >= 30),
            ("ring", "Champion of the Ring", s.get("arena") >= 6.0),
            ("wanted", "Public Nuisance", s.all("debts.").any(|d| d.1 >= 250.0)),
            ("dragon", "Dragonslayer", s.all("slain.").count() > 0),
            ("hero", "Hero of Eldoria", s.u("quest") >= 4),
            ("deep", "Master of the Deep", deep),
            ("srank", "The Fifth S", s.u("rank") >= 6),
        ];
        l.into_iter().filter(|t| t.2).map(|t| (t.0, t.1)).collect()
    }
    fn raise(&mut self, k: &'static str, n: i32) {
        let n = n.min(self.s.free_points());
        if n < 1 {
            return;
        }
        self.s.why("raise");
        self.s.add(&format!("stats.{k}"), n as f64);
        self.men[0].measure(Some(&self.s));
        if k == "vit" && self.can_heal(0) {
            self.men[0].life = (self.men[0].life + 9.0 * n as f32).min(self.men[0].max);
        }
        if k == "agi" {
            self.men[0].energy = (self.men[0].energy + 2.0 * n as f32).min(self.men[0].stamina);
        }
        self.snd("learn", None, 0.5);
        self.store();
    }
    /// Everything a hero's traits, gear and practice come to, worked out by the same rules that the fights go by.
    pub fn figures(&self) -> Vec<(&'static str, Vec<(String, String)>)> {
        let (s, p) = (&self.s, &self.men[0]);
        let c = p.cls;
        let l = |a: &str, b: String| (a.to_string(), b);
        let part = |k: f32| format!("{:.1} %", k * 100.0);
        let more = |k: f32| format!("+{:.1} %", k * 100.0);
        let far = |v: f32| format!("{v:.1} m/s");
        let [trade, worn, vital, drill] = lore::growth::defence(s);
        let [walk, jog, run] = fighter::speeds(c, s.run_speed() * if s.on("boots") { 1.12 } else { 1.0 });
        let mut body = vec![
            l("Defence", part(1.0 - lore::growth::withstand(s))),
            l(".Clothing", part(worn)),
            l("Fire resistance",part(lore::equipment::protection(s)[1])),
            l("Ice resistance",part(lore::equipment::protection(s)[2])),
            l(".Class", part(trade)),
            l(".Vitality", part(vital)),
            l(".Practice", part(drill)),
        ];
        if c.id == "knight" {
            body.push(l("Behind the shield", part(0.94)));
        }
        body.push(l("HP", format!("{:.0}", p.max)));
        body.push(l("HP back at rest", format!("{:.1} a second", p.max * 0.048 * s.mend())));
        vec![
            ("Attack", vec![
                l("Attack power", if p.bare[0] { "Nothing in hand".into() } else { format!("{:.0}", s.power(c.id) * 100.0) }),
                l("Attack speed", format!("{:.0} %", s.haste() / 0.74 * 100.0)),
                l("Critical chance", part(0.08 + s.crit())),
                l("Critical damage", format!("{:.0} %", 180.0 + s.crit_power() * 100.0)),
                l("Cooldowns", format!("−{}", part(1.0 - s.cooldown()))),
                l(c.res, format!("{:.0}", p.pool)),
                l(&format!("{} recovery", c.res), more(s.regen() - 1.0)),
            ]),
            ("Defence", body),
            ("Body and luck", vec![
                l("Walk", far(walk)),
                l("Jog", far(jog)),
                l("Sprint", far(run)),
                l(".Thanks to agility", more(s.run_speed() - 1.0)),
                l("Energy", format!("{:.0}", p.stamina)),
                l(".Thanks to agility", format!("+{:.0}", p.stamina - 100.0)),
                l("Luck", more(s.luck() - 1.0)),
            ]),
        ]
    }
    fn stats(&mut self) -> Sheet {
        let s = &self.s;
        let p = &self.men[0];
        let (c, l, free) = (p.cls, s.level(), s.free_points());
        let own = self.titles();
        let at = own.iter().position(|t| t.0 == s.word("title")).unwrap_or(own.len() - 1);
        let next = own[(at + 1) % own.len()].0;
        let (w, a) = (s.gear(c.id, 'w'), s.gear(c.id, 'a'));
        let (from, to) = (Save::xp_for(l), Save::xp_for(l + 1));
        let have = s.get("exp") - from;
        let people = match s.word("people") {
            "dwarf" => "Dwarf",
            "elf" => "Elf",
            "beast" => "Beastfolk",
            "orc" => "Orc",
            "demon" => "Demon",
            _ => "Human",
        };
        let best = LIBRARY.iter().filter(|t| t.cls == c.id && s.knows(t.id)).map(|t| (t.skill.name, s.mastery(t.id).0)).chain([(c.basic.name, s.mastery(fighter::basic(c.id)).0)]).max_by_key(|b| b.1).unwrap();
        let traits = [("str", "Strength"), ("agi", "Agility"), ("vit", "Vitality"), ("int", "Intellect"), ("sen", "Sense")].into_iter().map(|(k, name)| {
            let v = s.stat(k) as u32;
            Trait { name, value: 10 + v, add: v, text: s.effects(k).join(" · "), act: if free > 0 { act(move |p| p.raise(k, 1)) } else { None } }
        }).collect();
        let (k1, k2) = (s.craft(c.id), s.craft("defence"));
        let st = Status {
            level: l,
            ident: vec![("Name", s.name.clone()), ("Class", c.name.into()), ("People", people.into()), ("Height", format!("{} cm", p.look.height_cm())), ("Guild", match (s.on("adventurer"), s.on("merchant")) {
                (true, both) => format!("Adventurer {}{}", self.rank(), if both { " + Merchant" } else { "" }),
                (false, true) => "Merchant".into(),
                _ => "None. Join at a guild desk".into(),
            }), ("Title", own[at].1.into()), ("Gold", money(s.get("gold")))],
            title: act(move |p| {
                p.s.say("title", next);
                p.tell("Titles commemorate achievements. Click to cycle them. They give no stat bonuses.");
                p.store();
            }),
            gauges: vec![
                ("HP".into(), p.life / p.max, format!("{}", p.life.ceil()), format!("{}", p.max.round()), [0xe0344f, 0xff8a7a]),
                (c.res.into(), p.res / p.pool, format!("{}", p.res.floor()), format!("{}", p.pool.round()), [0x1f7fff, 0x8fe0ff]),
                ("Energy".into(), p.energy / p.stamina, format!("{}", p.energy.floor()), format!("{}", p.stamina.round()), [0xe07a1f, 0xffc860]),
                ("XP".into(), (have / (to - from)) as f32, money(have), money(to - from), [0x8a5cd8, 0xd0b0ff]),
            ],
            points: free,
            traits,
            derived: self.figures(),
            crafts: vec![(c.craft.into(), k1.0, k1.1), ("Defence".into(), k2.0, k2.1)],
            worn: vec![if p.bare[0] { ("Weapon", "None".into(), "In your bag (B)".into()) } else { ("Weapon", c.weapons[w].into(), format!("Rank {}", lore::equipment::tier(w))) }, if p.bare[1] { ("Clothing", "Layers".into(), "See bag (B)".into()) } else { ("Clothing", c.armours[a].into(), format!("Rank {}", lore::equipment::tier(a))) }, ("Best skill", format!("{}, {}", best.0, best.1), "Practice".into())],
        };
        let order: [&'static str; 5] = if Save::scholar(c.id) { ["int", "vit", "int", "agi", "sen"] } else if matches!(c.id, "knight" | "smith") { ["vit", "str", "vit", "str", "agi"] } else { ["str", "agi", "vit", "str", "sen"] };
        let opts = if free > 0 { vec![button("Assign for me", move |p| {
            p.s.why("raise");
            for i in 0..p.s.free_points() {
                p.s.add(&format!("stats.{}", order[i as usize % 5]), 1.0);
            }
            p.men[0].measure(Some(&p.s));
            p.snd("learn", None, 0.5);
            p.store();
        })] } else { vec![] };
        Sheet::new("Status", vec![Block::Status(Box::new(st))], opts).tab(0)
    }

    // ---------- skills ----------
    pub fn where_from(&self, t: &Tome) -> String {
        let who = match t.master {
            "elf" => "Taught by Master Erendil in Sylvanor. ",
            "" => "",
            _ => "Taught by Stormpaw in Thornfang. ",
        };
        let prac = if t.prac > 0 { format!(", {} practice {}", class(t.cls).basic.name, t.prac) } else { String::new() };
        format!("{who}Level {}{prac}, {} gold.", t.lv, money(t.gold as f64))
    }
    pub fn cost_text(&self, k: &Skill) -> String {
        let cost = self.men[0].spell_cost(k.cost);
        if cost > 0.0 { format!(" {}", b(format!("{} {}.", cost, self.men[0].cls.res))) } else { String::new() }
    }
    pub fn letter(&self, id: &str) -> Option<(&'static str, u32)> {
        let w = self.s.word(&format!("gift.{id}"));
        needs::RANKS.iter().find(|r| r.0 == w).map(|r| (r.0, r.2))
    }
    /// Puts an ability on a key. What lay there goes where the other came from.
    fn lay_on(&mut self, id: &str, key: &'static str) {
        let Some(t) = tome(id).filter(|t| t.cls == self.men[0].cls.id && self.s.knows(t.id)) else { return };
        if !t.bindings().any(|k| k == key) {
            return self.tell(format!("{} always works by itself, or on its own key.", t.skill.name));
        }
        let slot = |k: &str| format!("slot.{}.{k}", t.cls);
        let was = BINDINGS.iter().copied().find(|k| self.s.word(&slot(k)) == t.id);
        if was == Some(key) {
            return;
        }
        let other = self.s.word(&slot(key)).to_string();
        self.s.say(&slot(key), t.id);
        if let Some(w) = was {
            self.s.say(&slot(w), &other);
        }
        self.snd("click", None, 0.6);
        self.refit();
        self.store();
    }
    /// Takes whatever lies on a key off it. It is still known, and can be laid on again.
    fn lay_off(&mut self, key: &str) {
        let k = format!("slot.{}.{key}", self.men[0].cls.id);
        self.s.say(&k, "");
        self.snd("click", None, 0.5);
        self.refit();
        self.store();
    }
    /// What a hero keeps their skills in: a mage has a tome, and everybody else has abilities.
    pub fn book(&self) -> &'static str {
        if self.men[0].is("mage") { "Tome" } else { "Abilities" }
    }
    /// Everything one has learned, and the keys to lay it on.
    fn spells_page(&mut self) -> Sheet {
        let c = self.men[0].cls;
        let s = &self.s;
        let mage = c.id == "mage";
        let on = |id: &str| BINDINGS.iter().copied().find(|k| s.word(&format!("slot.{}.{k}", c.id)) == id);
        let chosen = self.bag_selection.as_str();
        let one = |id: &'static str, k: &Skill, key: Option<&str>, fixed: bool| Spell {
            id, icon: k.icon, name: k.name.into(), grade: self.letter(id), level: s.mastery(id), text: k.desc.into(), fixed, on: chosen == id,
            key: key.map_or(String::new(), |k| self.bindings.label(key_name(k))),
            cost: if k.passive { "Works by itself".into() } else { [(k.cost > 0.0).then(|| format!("{} {}", self.men[0].spell_cost(k.cost), c.res)), (k.cd > 0.0).then(|| format!("{} s", k.cd)), k.ult.then(|| "Ultimate".into())].into_iter().flatten().collect::<Vec<_>>().join(" · ") },
        };
        let mut known: Vec<Spell> = LIBRARY.iter().filter(|t| t.cls == c.id && t.id != secondary(c.id) && s.knows(t.id)).map(|t| one(t.id, &t.skill, on(t.id), t.bindings().next().is_none())).collect();
        let learned = known.len();
        // what every one of them can from the beginning has keys of its own
        known.push(one(fighter::basic(c.id), &c.basic, Some("lmb"), true));
        if let Some((id, k)) = fighter::secondary_skill(c.id) {
            known.push(one(id, &k, Some("rmb"), true));
        }
        known.push(one(fighter::dodge(c.id), &c.dodge, Some("dodge"), true));
        // the same places as in the corner of the screen
        let keys = [["f1", "f2", "f3", "f4", "f5", "f6", "f7", "v", "t"], ["r", "g", "dodge", "z", "x", "c", "q", "rmb", "lmb"]].into_iter().flatten().map(|k| {
            let own = match k { "lmb" => Some(fighter::basic(c.id)), "rmb" => fighter::secondary_skill(c.id).map(|q| q.0), "dodge" => Some(fighter::dodge(c.id)), _ => None };
            let id = own.or_else(|| tome(s.word(&format!("slot.{}.{k}", c.id))).filter(|t| s.knows(t.id)).map(|t| t.id));
            let face = id.and_then(|i| known.iter().find(|q| q.id == i));
            SpellKey { at: k, label: self.bindings.label(key_name(k)), id: id.unwrap_or(""), icon: face.map_or("", |q| q.icon), fixed: own.is_some() }
        }).collect();
        let word = if mage { "a spell" } else { "an ability" };
        let hint = if learned == 0 {
            format!("You have not learned any {} yet. {} All of them end up here.", if mage { "spells" } else { "abilities" }, if mage { "Magic tomes are sold in the towns." } else { "A master-at-arms teaches them, and so do books." })
        } else {
            format!("Drag {word} to a key, or press it and then the key. Shift and a press puts it on the first free one. Drag it off a key to clear that.")
        };
        let title = if mage { format!("{}’s tome", s.name) } else { format!("{} abilities", c.name) };
        Sheet::new(title, vec![Block::Spells(Box::new(Spells { keys, known, learned, hint }))], vec![]).tab(2)
    }
    fn skills_page(&mut self) -> Sheet {
        let c = self.men[0].cls;
        let s = &self.s;
        let basic = fighter::basic(c.id);
        let one = |id: &str, k: &Skill, key: &str| Art { icon: k.icon, title: k.name.into(), grade: self.letter(id), pips: Some(s.mastery(id)), text: format!("{}{}", k.desc, self.cost_text(k)), key: self.bindings.label(key), small: true, ..Default::default() };
        let mut known = vec![one(basic, &c.basic, "LMB")];
        if let Some((id, skill)) = fighter::secondary_skill(c.id) {
            known.push(one(id, &skill, "RMB"));
        }
        for t in LIBRARY.iter().filter(|t| t.cls == c.id && t.id != secondary(c.id) && s.knows(t.id)) {
            let key = BINDINGS.iter().find(|k| s.word(&format!("slot.{}.{k}", c.id)) == t.id);
            let a = one(t.id, &t.skill, key.map_or("", |k| key_name(k)));
            known.push(a);
        }
        known.push(one(fighter::dodge(c.id), &c.dodge, "F"));
        let later: Vec<Art> = LIBRARY.iter().filter(|t| t.cls == c.id && !s.knows(t.id)).map(|t| Art { icon: t.skill.icon, title: t.skill.name.into(), text: format!("{} {}", t.skill.desc, faint(self.where_from(t))), faded: true, ..Default::default() }).collect();
        let mut body = vec![Block::Head("Skills you know".into()), Block::Soft("Every hit is practice. Each level makes the skill 7 % stronger. A letter marks a skill you were born with: F is weakest, S is one in ten million. What teachers give you counts as rank D.".into()), Block::Tabs(vec![button(format!("Choose which key each of them lies on · {} ({})", self.book(), self.bindings.label("N")), |p| p.go(Page::Spells))]), Block::Arts(known, false), Block::Head("Still to learn".into())];
        body.push(if later.is_empty() { Block::P("You know everything your class can teach. Now practise.".into()) } else { Block::Arts(later, true) });
        Sheet::new(format!("{} skills", c.name), body, vec![]).tab(1)
    }

    // ---------- the bag ----------
    /// Something was moved between the body, the keys and the bag, or only picked.
    pub(super) fn shift(&mut self, m: Moved) {
        match m {
            Moved::Pick(id) => self.bag_selection = if self.bag_selection == id { String::new() } else { id },
            Moved::Belt(i, id) if id == "waterskin" || self.s.have(&id) > 0 => self.s.put_on_belt(i, &id),
            Moved::Belt(..) => return self.tell("Clothes do not go on a key."),
            Moved::Bag(i) => self.s.take_off_belt(i),
            Moved::Lowest(id) if gear_of(&id).is_some() || id.starts_with("wardrobe.") || id.starts_with("closet.") => return self.don(&id),
            Moved::Lowest(id) => match self.s.free_key() {
                Some(i) => self.s.put_on_belt(i, &id),
                None => return self.tell("All nine keys are taken. Drag something off them first."),
            },
            Moved::Wear(id) => return self.don(&id),
            Moved::Strip(place) => return self.take_off(place),
            Moved::Key(key, id) => {
                self.bag_selection.clear();
                return self.lay_on(&id, key);
            }
            Moved::Unkey(key) => return self.lay_off(key),
            Moved::FreeKey(id) => {
                let c = self.men[0].cls.id;
                let Some(t) = tome(&id) else { return };
                let free = t.bindings().find(|k| self.s.word(&format!("slot.{c}.{k}")).is_empty());
                return match free {
                    Some(k) => self.lay_on(&id, k),
                    None => self.tell("Every key is taken. Drag something off one of them first."),
                };
            }
        }
        self.store();
    }
    /// Puts on a weapon, an armour or some clothes out of the bag, or says why not.
    fn don(&mut self, id: &str) {
        if let Some(c) = Cloth::read(id) {
            return self.put_on(c);
        }
        let name = item_name(id);
        if let Some(g) = id.strip_prefix("wardrobe.") {
            self.change_dress(g);
            self.snd("equip", None, 1.0);
            return self.store();
        }
        let Some((_, c, t)) = gear_of(id) else { return self.tell(format!("{name} is nothing one wears.")) };
        if c.id != self.men[0].cls.id {
            self.tell(format!("{name} is made for a {}.", c.name));
        } else if LEVEL[t] > self.s.level() {
            self.tell(format!("{name} asks for level {}.", LEVEL[t]));
        } else if self.wear(id) {
            self.tell(format!("{name} equipped."));
        }
    }
    /// What the hero holds and wears, down to what they had on when they set out.
    fn on_body(&self) -> Vec<Worn> {
        let (s, p) = (&self.s, &self.men[0]);
        let c = p.cls;
        let [w, a] = ['w', 'a'].map(|k| s.gear(c.id, k));
        let one = |place: &'static str, name: String, face: Face| Worn { place, key: String::new(), on: self.bag_selection == place, pick: if matches!(face, Face::Nothing) { "" } else { place }, name, face, under: false };
        let dress = s.word("dress.active");
        let on = wardrobe::worn(&s.look);
        let (armed, clad) = (!p.bare[0], !p.bare[1]);
        let mut l = vec![
            // the two hands, and what the two buttons of the mouse do with them
            Worn { key: self.bindings.label("LMB"), ..if armed { one("Weapon", format!("{} · {}. {}: {}", c.weapons[w], lore::equipment::tier(w), c.basic.name, c.basic.desc), Face::Goods(format!("w.{}.{w}", c.id))) } else { one("Weapon", String::new(), Face::Nothing) } },
            // what belongs to the weapon goes where that goes
            Worn { pick: "", key: self.bindings.label("RMB"), ..match (c.id, fighter::secondary_skill(c.id)) {
                ("knight", Some((_, k))) if armed => one("Off hand", format!("{}. {}", k.name, k.desc), Face::Art("guard", GEMS[w].0)),
                ("hunter", Some((_, k))) if armed => one("Off hand", format!("{}. {} {} of 50 arrows in the quiver.", k.name, k.desc, s.arrows()), Face::Art("knife", 0xcfd8dd)),
                (_, Some((_, k))) if armed => one("Off hand", format!("{}. {}", k.name, k.desc), Face::Line(super::icons::line(k.icon), hex(GEMS[w].0))),
                _ => one("Off hand", String::new(), Face::Nothing),
            } },
            match GARMENTS.iter().find(|g| g.0 == dress) {
                Some(g) => one("Outfit", format!("{} · {}",g.1,super::closet::stats(&format!("wardrobe.{dress}"),s.u(&format!("wardrobe.{dress}")))), Face::Goods(format!("wardrobe.{dress}"))),
                None if clad => one("Outfit", format!("{} · {}", c.armours[a],super::closet::stats(&format!("a.{}.{a}",c.id),0)), Face::Goods(format!("a.{}.{a}", c.id))),
                None => match on.iter().find(|c| c.place() == "Outfit") {
                    Some(c) => one("Outfit", format!("{} · {}",c.name(s.look.build.female),super::closet::stats(&c.key(),s.u(&c.key()))), Face::Goods(c.key())),
                    None => one("Outfit", String::new(), Face::Nothing),
                },
            },
        ];
        for place in ["Head", "Top", "Jacket", "Bottom", "Legwear", "Shoes", "Cape", "Scarf"] {
            l.push(match on.iter().find(|c| c.place() == place) {
                Some(c) => {
                    let name = c.name(s.look.build.female);
                    one(place,format!("{name} · {}",super::closet::stats(&c.key(),s.u(&c.key()))), Face::Goods(c.key()))
                }
                None => one(place, String::new(), Face::Nothing),
            });
        }
        l
    }
    fn bag_page(&mut self) -> Sheet {
        let s = &self.s;
        let mut l: Vec<(String, u32)> = s.all("bag.").filter(|i| i.1 > 0.0).map(|i| (i.0.to_string(), i.1 as u32)).collect();
        if s.u("skins") > 0 { l.push(("waterskin".into(), s.u("skins"))); }
        let uses = |id: &str| item(id).is_some_and(|i| i.uses);
        l.sort_by_key(|i| !uses(&i.0));
        // clothes one has and does not wear
        let dress = s.word("dress.active");
        let female = s.look.build.female;
        l.extend(GARMENTS.iter().filter(|g| s.on(&format!("wardrobe.{}", g.0)) && g.0 != dress).map(|g| (format!("wardrobe.{}", g.0), 0)));
        l.extend(self.spare_clothes().into_iter().map(|c| (c.key(), 0)));
        let card = |id: String, title: String, text: String, acts| Card { id, title, note: String::new(), text, acts };

        let mut cards = Vec::new();
        let picked = self.bag_selection.as_str();
        if let Some((id, n)) = l.iter().find(|i| i.0 == picked) {
            let it = item(id);
            let mut c = card(id.clone(), format!("{} × {n}", item_name(id)), item_desc(id), vec![]);
            let q = id.clone();
            if id=="workshop"{
                c.text="Place outdoors for two hours, or inside your rented shop while the lease lasts.".into();
                c.acts.push(button("Place",|p|{p.close();p.install_forge();}));
            }else if id == "tent" || id == "campfire" {
                let tent = id == "tent";
                c.acts.push(button("Place", move |p| {
                    p.close();
                    if tent { p.build_tent(); } else { p.build_fire(); }
                }));
            } else if id == "waterskin" {
                c.text = format!("{} / {} sips. Refill at a lake or well.", s.u("skin"), self.skin_max());
                c.acts.push(button("Drink", |p| { p.close(); p.sip(); }).off(s.u("skin") == 0));
            } else if let Some(i) = it {
                if i.raw {
                    c.text = "Raw. Cook it over a fire first.".into();
                } else if i.uses || self.portions(id) > 0 {
                    let t = if i.kind == "posy" { "Give away" } else if i.uses || matches!(i.kind, "drink" | "jar") && i.drink > i.food { "Drink" } else { "Eat" };
                    c.acts.push(button(t, move |p| { p.close(); p.use_item(&q); }));
                }
            }
            cards.push(c);
        }
        let slot = |id: &str, n: u32, key: String| {
            let name = Cloth::read(id).map_or_else(|| if id.is_empty() { String::new() } else { called(id) }, |c| format!("{} · {}", c.name(female), c.place()));
            let name=if id.starts_with("closet.")||id.starts_with("wardrobe.")||id.starts_with("a."){
                format!("{name} · {}",super::closet::stats(id,s.u(id)))
            }else if let Some(('w',_,t))=gear_of(id){format!("{name} · {} · Level {}",lore::equipment::tier(t),LEVEL[t])}else{name};
            Slot { name, n: if id == "waterskin" { s.u("skin") } else { n }, on: !id.is_empty() && picked == id, id: id.into(), key }
        };
        let mut body = vec![Block::Soft(format!("{} gold · Drag things between your body, the keys 1 to 9 and the bag. Click a piece to equip it or take it off. Hover for stats.", money(s.get("gold"))))];
        body.push(Block::Goods {
            worn: self.on_body(),
            belt: (0..9).map(|i| slot(s.belt(i), s.amount(s.belt(i)), self.bindings.label(&(i + 1).to_string()))).collect(),
            bag: l.iter().filter(|i| s.belted(&i.0).is_none()).map(|i| slot(&i.0, i.1, String::new())).collect(),
        });
        if !cards.is_empty() { body.push(Block::Cards(cards)); }
        if self.inn_key() {
            body.push(Block::Soft(format!("Guest lodging · brass key · {:.1} game hours left", self.inn_hours())));
        }
        Sheet::new("Bag", body, vec![]).tab(3)
    }

    // ---------- crafting ----------
    /// Everything that can be made without a workbench: kits, what is cooked over an open fire, and potions brewed on the
    /// knee. A stove, an alembic and a forge have pages of their own.
    fn craft_page(&mut self) -> Sheet {
        let brews = self.men[0].is("alchemist");
        let part = self.making.min(1 + brews as u8);
        let turn = |t: &str, i: u8| button(t, move |p: &mut Play| p.making = i).on(part == i);
        let mut tabs = vec![turn("Kits", 0), turn("Over a fire", 1)];
        if brews { tabs.push(turn("Potions", 2)); }
        let mut body = vec![Block::Tabs(tabs)];
        let mut opts = vec![];
        let me = self.men[0].pos;
        let mine = self.camp.fire.filter(|f| (f.0 - me).flat() < 5.0);
        match part {
            0 => body.extend(self.kits()),
            1 => {
                let lit = self.near_fire(5.0).is_some();
                body.push(Block::Soft(if lit { "The fire spits. Roasts, skewers and anything that fits in a pot will do here. Finer dishes need a real stove." } else { "There is no fire here. Light a campfire, or find one, and stand close to it. Finer dishes need a real stove." }.into()));
                body.extend(self.cooking(false, lit));
                if lit {
                    opts = self.by_the_fire();
                }
            }
            _ => body.extend(self.brewing(false)),
        }
        if let Some((_, fuel)) = mine {
            opts.push(button(format!("Feed the fire · {} min left", (fuel / 60.0).ceil()), |p| { p.close(); p.feed_fire(); }).off(self.s.have("log") + self.s.have("stick") == 0));
        }
        if self.camp.tent.is_some_and(|t| (t.0 - me).flat() < 4.0) {
            opts.push(button("Pack up your tent", |p| { p.close(); p.strike_tent(true); }));
        }
        if self.near_forge() && self.men[0].is("smith"){
            opts.push(button("Work the forge",|p|p.go(Page::Forge(0,true))));
            if self.field_forge().is_some_and(|q|(q-me).flat()<4.){
                opts.push(button("Pack forge",|p|{p.close();p.pack_forge();}));
            }
        }
        Sheet::new("Crafting", body, opts).tab(7)
    }

    // ---------- the Guild ----------
    pub fn join_guild(&mut self, key: &'static str) {
        if self.s.on(key) { return; }
        self.s.why(format!("join {key}"));
        self.s.set(key, 1.0);
        self.store();
        self.snd("quest", None, 1.0);
        self.tell(if key == "merchant" { "Welcome to the Merchant Guild." } else { "Welcome to the Adventure Guild." });
    }
    fn board_page(&mut self) -> Sheet {
        if !self.s.on("adventurer") {
            return Sheet::new("Adventure Guild", vec![Block::P("Members take contracts and earn ranks. Join at any local Guild desk. You can explore, trade and follow the story independently.".into())], vec![]);
        }
        let l = self.board();
        let r = self.s.u("rank") as usize;
        let up = if self.allowed("S") { "SSS" } else { LADDER[(r + 1).min(5)] };
        let head = Block::Soft(format!("Take down a note to accept it. You carry {} of 5. You are rank {}, so you may take quests up to rank {up}. Hand them in to {}.", self.accepted().len(), self.rank(), if self.outcast() { "Rook" } else { "Elsie at the desk" }));
        let notes: Vec<Note> = l.into_iter().map(|q| {
            let id = q.id;
            Note { text: format!("{}, {}", q.action, q.n), rank: q.rank, gold: format!("{} gold", money(q.gold as f64)), hunt: q.bounty, shut: !self.allowed(q.rank), title: q.title, act: act(move |p| {
                p.snd("page", None, 0.8);
                p.go(Page::Quest(id));
            }) }
        }).collect();
        let body = if notes.is_empty() { Block::P("The board is empty. Eldoria is, briefly, at peace.".into()) } else { Block::Notes(notes) };
        Sheet::new("Quest Board", vec![head, body], vec![]).wide().skin(Skin::Board)
    }
    fn quest_page(&mut self, id: u32) -> Sheet {
        let Some(q) = self.find_quest(id) else { return Sheet::new("Quest", vec![], vec![]) };
        let on = self.s.on(&format!("job.{id}"));
        let done = on && self.ready(&q);
        let have = if on { format!("{} of ", self.count(&q)) } else { String::new() };
        let desk = if self.outcast() { "Rook" } else { "Elsie at the Guild" };
        let body = vec![Block::Rank(q.rank, format!("{}, {have}{}", q.action, q.n)), Block::P(format!("{} {}", b(format!("{}:", q.npc)), q.text)), Block::Soft(format!("Reward: {} gold and {} XP{}", money(q.gold as f64), money(q.xp() as f64), if done { format!(". Finished! Hand it in to {desk}.") } else { String::new() }))];
        let opts = if on {
            vec![button("Focus on this one", move |p| {
                p.s.set("track", id as f64 + 1.0);
                p.way = None;
                p.close();
            }), button("Give it up", move |p| {
                p.abandon(id);
                p.back();
            })]
        } else if !self.s.on("adventurer") {
            vec![button("Join at Elsie’s or Rook’s desk", |_| {}).off(true)]
        } else if !self.allowed(q.rank) {
            vec![button(format!("Requires rank {}", if step(q.rank) > 5 { "A" } else { LADDER[step(q.rank) - 1] }), |_| {}).off(true)]
        } else {
            vec![button("Take the note", move |p| {
                if p.take_note(id) {
                    p.back();
                }
            })]
        };
        let mut opts = opts;
        if self.in_company() {
            let c = q.clone();
            opts.push(button("Show it to your party", move |p| p.share_quest(&c)));
        }
        Sheet::new(q.title.clone(), body, opts)
    }
    fn take_note(&mut self, id: u32) -> bool {
        let Some(q) = self.find_quest(id) else { return false };
        if !self.accept(&q) {
            self.tell("You can carry five quests. Finish or abandon one first.");
            return false;
        }
        self.snd("quest", None, 1.0);
        let n = self.accepted().len();
        self.tell(format!("Accepted: {}. {} under Quests (J).", q.title, if n == 1 { "Your note is".into() } else { format!("All your {n} notes are") }));
        true
    }
    /// What one has taken on: how far one has come with it, where it is, and which of it the marker on the map follows.
    fn quests_page(&mut self) -> Sheet {
        let track = self.s.u("track");
        let me = self.men[0].pos;
        let way = |p: Option<Vec3>| p.map_or(String::new(), |g| {
            let m = (g - me).flat();
            if m < 995.0 { format!(" · {} m away", m.round()) } else { format!(" · {:.1} km away", m / 1000.0) }
        });
        let focus = |on: bool, id: u32| button(if on { "In focus" } else { "Focus" }, move |p| {
            p.s.set("track", id as f64);
            p.way = None;
            p.snd("click", None, 0.6);
            p.store();
        }).on(on);
        let (title, line) = self.chapter();
        let main = Art { icon: "flag", title: format!("Main story · {title}"), text: line, soft: format!("From {}{}", if self.outcast() { "Rook, and his letters" } else { "Mira and Sir Leon" }, way(self.target_of(None))), acts: vec![focus(track == 0, 0)], small: true, boxed: true, have: track == 0, ..Default::default() };
        let l = self.accepted();
        let n = l.len();
        let taken: Vec<Art> = l.into_iter().map(|q| {
            let id = q.id;
            let (have, done) = (self.count(&q), self.ready(&q));
            let part = (have as f32 / q.n.max(1) as f32).min(1.0) * 10.0;
            let c = needs::RANKS.iter().find(|r| r.0 == q.rank).map_or(0x8fb8f0, |r| r.2);
            let state = if done { good("Finished. Hand it in at any desk of the Adventure Guild") } else if have > 0 { format!("Under way: {have} of {}", q.n) } else { format!("Not begun: 0 of {}", q.n) };
            Art {
                icon: if q.bounty { "sword" } else { "quest" }, title: q.title.clone(), grade: Some((q.rank, c)), pips: Some((part as u32, part.fract())),
                text: format!("{}. {state}{}", self.action(&q), way(self.target_of(Some(&q)))),
                soft: format!("For {} · {} gold and {} XP", q.npc, money(q.gold as f64), money(q.xp() as f64)),
                acts: vec![focus(track == id + 1, id + 1), button("Read", move |p| p.go(Page::Quest(id))), button("Give up", move |p| p.abandon(id))],
                small: true, boxed: true, have: track == id + 1, ..Default::default()
            }
        }).collect();
        let member = self.s.on("adventurer");
        let mut body = vec![Block::Soft("The one in focus is written in the corner of the screen, and the marker and the map show the way to it.".into()), Block::Arts(vec![main], false), Block::Head(if member { format!("Notes you have taken · {n} of 5") } else { "Notes from the Guild".into() })];
        body.push(if n > 0 { Block::Arts(taken, false) } else if member { Block::P("None yet. They hang on the board in any house of the Adventure Guild.".into()) } else { Block::P("The Adventure Guild has a board full of them. Join at any of its desks to take one down.".into()) });
        if member {
            body.push(Block::Soft(self.standing_line()));
        }
        Sheet::new("Quests", body, vec![]).tab(4)
    }
    /// Money, quests and what is left to the next rank.
    pub fn standing_line(&self) -> String {
        if !self.s.on("adventurer") { return "Join the Adventure Guild at Elsie’s desk or with Rook to take contracts.".into(); }
        let mut t = format!("{} gold · {} quests completed · rank {}", money(self.s.get("gold")), self.s.u("done"), self.rank());
        if let Some((r, a, l, _)) = self.progress() {
            t += &format!(". For rank {r}: standing {} of {a}, level {l}", self.s.u("standing"));
        }
        t
    }
    /// Finished tasks to be paid for.
    pub fn paid(&self, who: impl Fn(&Quest) -> String) -> Vec<Row> {
        self.accepted().into_iter().filter(|q| self.ready(q)).map(|q| {
            let id = q.id;
            let small = who(&q);
            row(q.title.clone(), small, format!("Collect {} gold", money(q.gold as f64)), move |p| p.hand_in(id))
        }).collect()
    }
    fn hand_in(&mut self, id: u32) {
        let Some(q) = self.find_quest(id) else { return };
        let xp = self.claim(&q);
        self.tell(format!("+{} gold, +{} XP", money(q.gold as f64), money(xp as f64)));
        if self.s.u("upstairs") == 1 && step(q.rank) >= 7 && matches!(self.open, Page::Reception) {
            self.go(Page::Escort);
        }
    }
    fn reception(&mut self) -> Sheet {
        if self.hunted() {
            return self.refused("Elsie");
        }
        if !self.s.on("adventurer") {
            let mut opts = vec![button("Join Adventure Guild", |p| p.join_guild("adventurer"))];
            if self.s.on("merchant") {
                opts.push(button("Sell goods", |p| p.go(Page::Trade("guild", "Merchant Guild".into(), "Member prices apply.".into(), true))));
            } else {
                opts.push(button("Join Merchant Guild", |p| p.join_guild("merchant")));
            }
            return Sheet::new("Elsie · Guild registration", vec![Block::P("Both guilds are optional and you can join both. Adventurers unlock contracts, ranks and the guild counter. Merchants get better prices and can also sell at the market counter.".into())], opts);
        }
        let l = self.paid(|q| format!("{} is pleased", q.npc));
        let hi = if !l.is_empty() { "“You are back! And finished! Let me find the good stamp.”".into() } else if self.s.on("done") { format!("“Welcome back, {}. Quests are on the board, on your left. The soup is hot. I would not call it good.”", self.s.name) } else { "“Welcome to the Adventure Guild! You must be the zero. Quests hang on the board to your left. Bring them to me when they are done.”".to_string() };
        let mut opts = Vec::new();
        if let Some(p) = self.progress().filter(|p| p.3) {
            opts.push(button(format!("Claim rank {}", p.0), |p| p.promote()));
        }
        opts.extend([
            button("Sell to the Guild", |p| p.go(Page::Trade("guild", "The Guild counter".into(), "“Anything an adventurer can carry, we can buy. As long as there is money in the box.”".into(), true))),
            button("Party", |p| p.go(Page::Party)),
            button("The backroom", |p| p.go(Page::Backroom)),
            button("Upstairs", |p| p.go(Page::Upstairs)),
            button("Road maps", |p| p.go(Page::Maps)),
            button("How does this work?", |p| p.go(Page::Help)),
        ]);
        if !self.s.on("merchant") {
            opts.push(button("Join Merchant Guild · better prices", |p| p.join_guild("merchant")));
        }
        let mut body = vec![Block::P(hi), Block::Soft(self.standing_line())];
        if !l.is_empty() {
            body.push(Block::List(l));
        }
        Sheet::new("Elsie, Receptionist", body, opts)
    }
    fn guildmaster(&mut self) -> Sheet {
        let n = "Isolde Ravenhart";
        let down = || button("Go down", |p| {
            p.close();
            p.climb(false, false);
        });
        if self.s.u("rank") >= 6 {
            return Sheet::new(n, vec![Block::P(format!("“{}. Sit. You are the only one who comes up here without wanting something. Well? What do you want?”", self.s.name))], vec![button("Just the view", |p| p.close()), down()]);
        }
        let t = self.trials();
        let left = t.iter().filter(|t| !t.1).count();
        if left == 0 {
            return Sheet::new(n, vec![Block::P("She closes the window, and then the ledger, and then looks at you for a long time.".into()), Block::P("“I have a list. It hangs behind that painting. In eleven years, nobody has crossed out the last line. You did, this morning, and you did not even know that there was a list.”".into()), Block::P("She takes a card from the drawer. It has no picture. It has one letter.".into())], vec![button("Accept the card", |p| {
                p.close();
                p.crown_s();
            })]);
        }
        let hi = if left > 6 { "So you are the one Elsie will not stop talking about. Good work. One good day does not make a legend, though." } else if left > 3 { "You keep coming back. I like that. The stairs do not." } else { "Closer. Close enough that I have started sleeping badly." };
        let l = t.into_iter().map(|t| (t.1, if t.2.is_empty() { t.0.to_string() } else { format!("{} {}", t.0, faint(t.2)) })).collect();
        Sheet::new(n, vec![Block::P(quote(hi)), Block::P("“People ask me about the S. I tell them to ask somebody else. But you have earned a look at the list.”".into()), Block::Trials(l)], vec![button("I will be back", |p| p.close()), down()])
    }
    fn story(&mut self) -> Sheet {
        if self.hunted() {
            return self.refused("Mira");
        }
        let hollow = self.branch().is_some();
        let who = if hollow { "A letter from Mira" } else { "Mira" };
        let title = if hollow { who.to_string() } else { "Mira, Deputy Guildmaster".into() };
        let (q, kills) = (self.s.u("quest"), self.s.u("kills"));
        let page = |t: String, l: &[&str], o: Vec<Button>| Sheet::new(t, l.iter().map(|t| Block::P(t.to_string())).collect(), o).pic("mira");
        if q == 0 {
            let first = format!("“{}, the gauge reads 0. You get rank F and a spoon.”", self.s.name);
            return page(title, &[&first, "The crystal cracks. On the back it says 999 999 999.", "“Hide that. Three slimes have stolen a crown each from the King’s self-portrait. Can you sort it out?”"], vec![button("Take the quest", |p| {
                p.s.why("story 1");
                p.s.set("quest", 1.0);
                p.s.set("kills", 0.0);
                p.s.why("");
                p.s.set("track", 0.0);
                p.close();
                p.tell("Crowned slimes roam outside the city gates.");
            }), button("Later", |p| p.close())]);
        }
        if q == 1 && kills >= 3 {
            return page(format!("{who}: Three crowns"), &["“The King only has one head, so we are selling the other two. Here is a letter for Leon at the castle, he sees nobody without one. He is looking for a warden rune. The Rune Wardens in Crystal Grove, east of the walls, wear them on their chests.”", "“If you see his dragon egg, say nothing to the mother.”"], vec![button("Collect 50 gold", |p| {
                p.close();
                p.advance(2, 50);
            })]);
        }
        let t = match q {
            1 => "“Three slimes. And wash your hands afterwards.”",
            4 => "“A letter came from a dragon. She wants to enrol her child in the beginners’ course.”",
            3 => "“An SSS dragon? Bring food. Bring friends. Bring a will.”",
            _ => "“Leon guards the gate by the castle. His armour is brighter than his future.”",
        };
        page(title, &[t], if hollow { vec![] } else { vec![button("Buy stew · 6 gold", |p| {
            p.s.why("stew");
            if p.pay(6) { p.give("stew", 1); p.store(); p.close(); }
        })] })
    }
    fn knight(&mut self) -> Sheet {
        let page = |l: &[&str], o: Vec<Button>| Sheet::new("Sir Leon", l.iter().map(|t| Block::P(t.to_string())).collect(), o).pic("leon");
        if self.hunted() {
            return page(&["“You? A wanted criminal? I am not even angry. I am loud. GUARDS!”"], vec![]);
        }
        let q = self.s.u("quest");
        if q < 2 {
            return page(&["“No letter from Mira? I only speak to people with letters. Or people who sell hair balm.”"], vec![]);
        }
        if q == 2 && self.s.on("run") {
            return page(&["“My hero’s shield will not open without a rune.”", "You press the rune in. Out of the shield tumbles a dragon whelp with a note. On loan as mascot. Due back yesterday.", "“Vesper is furious. Calm her down on Ash Mountain. You may have my best helmet money if you never speak of this.”"], vec![button("Take the hush money · 70 gold", |p| {
                p.close();
                p.advance(3, 70);
            })]);
        }
        if q == 3 && self.s.on("win") {
            let mut s = page(&["Vesper lands in front of the castle. The whelp squeaks “Mama!” and chews on Leon’s helmet.", "To save his reputation the King names you Hero of Eldoria. Your first royal duty is babysitting on Thursday.", "More dragons sleep on mountains all over the continent, at least one in every country. They do not have children to calm them down."], vec![button("Accept 2,500 gold", |p| {
                p.close();
                p.advance(4, 2500);
            })]).pic("vesper");
            s.title = "Vesper: the reunion".into();
            return s;
        }
        page(&[match q {
            2 => "“I need a rune from a Rune Warden. Try Crystal Grove, east of the city.”",
            3 => "“She sleeps on Ash Mountain, out past the west gate. Rank SSS. She watches how you dodge and she remembers. Train first. Eat well. And never, ever stand behind her.”",
            _ => "“Nobody is to know what happened to the helmet.”",
        }], vec![])
    }

    // ---------- people with a name ----------
    fn task_of(&self, name: &str) -> Option<Quest> {
        JOBS.iter().find(|j| j.npc == name && !self.s.on(&format!("contract.{}", j.id))).and_then(|j| self.find_quest(j.id))
    }
    fn errand_buttons(&self, q: &Quest) -> Vec<Button> {
        let id = q.id;
        if self.s.on(&format!("job.{id}")) {
            if self.ready(q) {
                return vec![button(format!("Collect {} gold", money(q.gold as f64)), move |p| {
                    p.close();
                    p.hand_in(id);
                })];
            }
            return vec![button("Look at the quest", move |p| p.go(Page::Quest(id)))];
        }
        if self.s.level() + 4 >= q.lv && self.allowed(q.rank) {
            return vec![button(format!("Take the quest: {}", q.title), move |p| {
                if p.take_note(id) {
                    p.close();
                }
            })];
        }
        vec![]
    }
    fn named(&mut self, id: u32) -> Option<Sheet> {
        let f = &self.folk[self.folk_at(id)?];
        let name = f.d.name;
        let hi = SMALL.iter().find(|s| s.0 == name).map_or("Hello, traveller.", |s| s.1);
        let mut body = vec![Block::P(quote(hi))];
        let mut opts = vec![];
        if let Some(q) = self.task_of(name) {
            let on = self.s.on(&format!("job.{}", q.id));
            body.push(Block::Soft(if on { format!("You carry a note from {name}: {}, {} of {}.", q.title, self.count(&q), q.n) } else { format!("{name} has a note up on the Guild’s quest board: {}.", q.title) }));
            if on {
                let id = q.id;
                opts.push(button("Look at the quest", move |p| p.go(Page::Quest(id))));
            }
        }
        opts.push(button("Chat for a while", move |p| {
            if let Some(i) = p.folk_at(id) {
                let page = p.start_chat(i);
                p.go(page);
            }
        }));
        Some(Sheet::new(name, body, opts))
    }
    fn audience(&mut self, id: u32, first: bool) -> Option<Sheet> {
        let d = self.folk[self.folk_at(id)?].d;
        if self.hunted() {
            return Some(self.refused(d.name));
        }
        let mut body: Vec<Block> = court(d.ruler).iter().map(|t| Block::P(t.to_string())).collect();
        if first {
            body.push(Block::Soft("You are now known at court. A purse of 250 gold is pressed into your hand.".into()));
        }
        let king = d.ruler == "empire";
        let pact = self.s.on("pact");
        if king && !pact && self.s.on("oathbroken") {
            body.push(Block::P("“My grandfather’s grandfather signed that pact. In his own blood, which was a nuisance to clean up. And YOU broke it. She will take tribute, if it is large enough. The treasury will not pay for your manners. You will.”".into()));
        } else if king {
            body.push(Block::P("“You have seen the golden one, up behind the castle? She keeps us safe. An old promise. Climb up and greet her if you like. But if you so much as scratch her, I will deny I ever met you.”".into()));
        }
        let mut opts = vec![];
        match self.task_of(d.name) {
            Some(q) => {
                body.push(Block::P(q.text.clone()));
                opts.extend(self.errand_buttons(&q));
            }
            None => body.push(Block::P("“You have done enough for one legend. Rest.”".into())),
        }
        if king && !pact && self.s.on("oathbroken") {
            opts.push(button(format!("Pay Aurelion’s tribute · {} gold", money(TRIBUTE as f64)), |p| {
                p.s.why("mend");
                if p.pay(TRIBUTE) {
                    p.s.why("");
                    p.close();
                    p.mend_pact();
                }
            }));
        }
        Some(Sheet::new(format!("{}, {}", d.name, d.title), body, opts))
    }
    fn elder(&mut self, id: u32) -> Option<Sheet> {
        let d = self.folk[self.folk_at(id)?].d;
        let mut body = vec![Block::P(quote(elder_line(d.elder, d.name.len())))];
        let mut opts = vec![];
        if let Some(q) = self.task_of(d.name) {
            body.push(Block::P(q.text.clone()));
            opts.extend(self.errand_buttons(&q));
        }
        opts.push(button("Rest by the fire", |p| {
            p.heal(0, 1e9, true);
            p.close();
            p.tell("You sit down for a while. Full health.");
        }));
        Some(Sheet::new(format!("{}, {}", d.name, d.title), body, opts))
    }

    // ---------- anyone at all ----------
    fn chat_with(&mut self, id: u32, text: String, mut opts: Vec<Button>, note: &str) -> Option<Sheet> {
        let f = &self.folk[self.folk_at(id)?];
        let r = self.regard(f);
        let kin = ["", "Elf", "Beastfolk", "Orc", "Demon"][f.mind.kin.min(4)];
        let mut soft = mood_name(r).to_string();
        for t in [note, kin] {
            if !t.is_empty() {
                soft += &format!(" · {t}");
            }
        }
        opts.push(button(if r > 20.0 { "See you around" } else { "Leave" }, |p| p.close()));
        Some(Sheet::new(self.name_of(f), vec![Block::Chat { says: quote(text), soft, mood: r }], opts))
    }
    /// One thing said more. When they have had enough they say so.
    fn tire(&mut self, id: u32) -> bool {
        self.talker.1 -= 1;
        if self.talker.1 > 0 {
            return false;
        }
        let warm = self.folk_at(id).is_some_and(|i| self.regard(&self.folk[i]) > 0.0);
        let t = if warm { self.say(&["I should get back to it. But come by again!", "Look at the time. This was nice. Strange, but nice."]) } else { self.say(&["That is enough talking for one day.", "I have things to do that are not you."]) };
        self.answer_with(Page::Said(id, t));
        true
    }
    /// They answer: the trail shortens to where the talk began.
    fn answer_with(&mut self, p: Page) {
        self.trail.retain(|t| !matches!(t, Page::Chat(..) | Page::Ask(_) | Page::View(..) | Page::Gifts(_) | Page::Ways(_) | Page::Said(..)));
        if let Page::Chat(id, t) | Page::Said(id, t) = &p {
            let n = t.len() as f32 * 0.045;
            if let Some(q) = self.folk_at(*id).and_then(|i| self.folk[i].person()) {
                q.anim.talking = n.clamp(0.8, 4.0);
            }
        }
        self.open = p;
    }
    fn chat(&mut self, id: u32, line: String) -> Option<Sheet> {
        let i = self.folk_at(id)?;
        if self.hunted() {
            let n = self.name_of(&self.folk[i]);
            return Some(self.refused(n));
        }
        let r = self.regard(&self.folk[i]);
        let k = mood(r);
        if r < -62.0 {
            return self.chat_with(id, line, vec![button("Apologise", move |p| {
                let Some(i) = p.folk_at(id) else { return };
                if p.rng.f() < 0.25 + p.folk[i].mind.open * 0.5 {
                    p.feel(i, 9.0);
                    let t = p.say(&["Fine. FINE. One minute.", "You are the first one to say that. Go on, then."]);
                    p.answer_with(Page::Chat(id, t));
                } else {
                    p.feel(i, -2.0);
                    let t = p.say(&["Words. Your kind has so many.", "No."]);
                    p.answer_with(Page::Said(id, t));
                }
            })], "");
        }
        let m = &self.folk[i].mind;
        let asked = self.s.on(&format!("asked.{}", m.key));
        let note = if k < 2 { if self.people() == 0 && m.kin != 0 { "does not trust humans" } else { "has not warmed to you yet" } } else { "" };
        let opts = vec![
            button(if asked { "Tell me about yourself" } else { "Who are you?" }, move |p| {
                let Some(i) = p.folk_at(id) else { return };
                let key = p.folk[i].mind.key.clone();
                p.s.set(&format!("asked.{key}"), 1.0);
                p.feel(i, 2.0);
                let t = p.who_line(i);
                p.answer_with(Page::Chat(id, t));
            }),
            button("What do you think about…", move |p| p.go(Page::Ask(id))),
            button("Any news?", move |p| {
                if !p.tire(id) {
                    if let Some(i) = p.folk_at(id) {
                        let t = p.news(i);
                        p.answer_with(Page::Chat(id, t));
                    }
                }
            }),
            button("Which way to…", move |p| p.go(Page::Ways(id))),
            button("Say something kind", move |p| {
                if p.tire(id) {
                    return;
                }
                let Some(i) = p.folk_at(id) else { return };
                let warm = p.folk[i].mind.warm;
                let ok = p.rng.f() < 0.55 + warm * 0.35;
                p.feel(i, if ok { 4.0 + warm * 3.0 } else { -2.0 });
                let t = if ok { p.say(&["Oh! Well. You too, I suppose.", "Say that again, slowly. I want to remember it.", "Stop it. No, go on."]) } else { p.say(&["What do you want?", "Flattery. How cheap."]) };
                p.answer_with(Page::Chat(id, t));
            }),
            button("Tell a joke", move |p| {
                if p.tire(id) {
                    return;
                }
                let Some(i) = p.folk_at(id) else { return };
                let j = p.say(&JOKES);
                let ok = p.rng.f() < 0.25 + p.folk[i].mind.wit * 0.6;
                p.feel(i, if ok { 5.0 } else { -1.0 });
                if ok {
                    p.folk[i].play(&clips::LAUGH, 1.0);
                }
                let a = if ok { p.say(&["HA! Oh, that is terrible. I am stealing it.", "Hah! My turn next time.", "I should not laugh at that. I am laughing at that."]) } else { p.say(&["… I see.", "Was that the end?", "My uncle tells it better, and he is dead."]) };
                p.answer_with(Page::Chat(id, format!("{j}” … “{a}")));
            }),
            button("Give something", move |p| p.go(Page::Gifts(id))),
            button("Insult them", move |p| {
                let Some(i) = p.folk_at(id) else { return };
                let (bold, realm, guard) = (p.folk[i].mind.bold, p.folk[i].realm, p.folk[i].role == folk::Role::Guard);
                p.feel(i, -14.0 - bold * 8.0);
                if !guard {
                    p.fame(realm, -0.4);
                }
                let t = if bold > 0.6 { p.say(&["Say that closer to my face.", "I have been insulted by professionals. That was not it."]) } else { p.say(&["Well! I never!", "There was no need for that.", "Guards? … No? Fine."]) };
                p.answer_with(Page::Said(id, t));
            }),
        ];
        self.chat_with(id, line, opts, note)
    }
    fn who_line(&self, i: usize) -> String {
        let m = &self.folk[i].mind;
        let by = |up: bool| (0..TOPICS.len()).max_by(|a, b| { let (x, y) = (m.views[*a], m.views[*b]); if up { x.total_cmp(&y) } else { y.total_cmp(&x) } }).unwrap_or(0);
        let hi = if m.plain {
            let job = if m.job.is_empty() { "nobody".into() } else { m.job.to_lowercase() };
            let art = if job.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
            format!("{}. I am {art} {job}, and I am {}.", m.first, m.age)
        } else {
            "You know who I am.".into()
        };
        format!("{hi} {} Ask me about {} if you want me in a good mood. Do not get me started on {}.", m.quirk, TOPICS[by(true)].name, TOPICS[by(false)].name)
    }
    fn view_page(&mut self, id: u32, t: usize) -> Option<Sheet> {
        let i = self.folk_at(id)?;
        let v = self.folk[i].mind.views[t];
        let (st, bold) = (stand(v), self.folk[i].mind.bold);
        let line = self.opinion(&self.folk[i].mind, t).to_string();
        let after = move |d: f32, l: &'static [&'static str]| move |p: &mut Play| {
            if p.tire(id) {
                return;
            }
            let Some(i) = p.folk_at(id) else { return };
            p.feel(i, d);
            let t = p.say(l);
            p.answer_with(Page::Chat(id, t));
        };
        let opts = vec![
            button(if st == 2 { "You are right" } else { "I think so too" }, after(if st == 1 { 2.0 } else { 6.0 }, &["Finally, somebody with sense!", "See? It is not just me.", "We should tell the others."])),
            button("I see it differently", move |p| {
                if p.tire(id) {
                    return;
                }
                let Some(i) = p.folk_at(id) else { return };
                let open = p.folk[i].mind.open;
                let won = p.sway(i, t, if v > 0.0 { -0.35 } else { 0.35 });
                p.feel(i, if won { 3.0 } else if open > 0.5 { 0.0 } else { -7.0 });
                let t = if won { p.say(&["Hm. HM. I had not thought of it like that.", "You may have a point. Do not tell anyone I said so."]) } else if open > 0.5 { p.say(&["We can disagree. I will not throw anything.", "Interesting. Wrong, but interesting."]) } else { p.say(&["Then you are a fool, and a loud one.", "Nobody asked you."]) };
                p.answer_with(Page::Chat(id, t));
            }),
            button("Why?", move |p| {
                if p.tire(id) {
                    return;
                }
                let Some(i) = p.folk_at(id) else { return };
                p.feel(i, 1.0);
                let t = if p.rng.f() < 0.5 { if bold > 0.5 { "Because I have eyes, that is why.".into() } else { "I do not know. It is a feeling. In the elbows, mostly.".into() } } else {
                    let (a, b) = (p.say(&["mother", "neighbour", "grandfather", "cousin"]), p.say(&["never wrong", "wrong about everything else", "there when it happened"]));
                    format!("My {a} said the same, and they were {b}.")
                };
                p.answer_with(Page::Chat(id, t));
            }),
        ];
        self.chat_with(id, line, opts, "")
    }
    fn gifts_page(&mut self, id: u32) -> Option<Sheet> {
        let i = self.folk_at(id)?;
        let name = self.name_of(&self.folk[i]);
        let key = format!("gave.{}", self.folk[i].mind.key);
        let day = self.s.get("day") + 1.0;
        if self.s.get(&key) == day {
            return Some(Sheet::new(name, vec![Block::P("“You already gave me something today. My mother would say: enough.”".into())], vec![]));
        }
        let give = move |p: &mut Play, v: f32| {
            let Some(i) = p.folk_at(id) else { return };
            let (greed, warm, realm) = (p.folk[i].mind.greed, p.folk[i].mind.warm, p.folk[i].realm);
            let k = format!("gave.{}", p.folk[i].mind.key);
            let d = p.s.get("day") + 1.0;
            p.s.set(&k, d);
            let d = 5.0 + (v / 6.0).min(18.0) * (0.6 + greed * 0.8) + if warm > 0.6 { 4.0 } else { 0.0 };
            p.feel(i, d);
            p.fame(realm, 0.3);
            p.snd("coin", None, 1.0);
            let t = if d > 14.0 { p.say(&["For ME? You are serious? I do not know what to say. Thank you!", "Nobody has given me anything since the goat."]) } else { p.say(&["Oh. That is kind. Thank you.", "I will take good care of it."]) };
            p.answer_with(Page::Chat(id, t));
        };
        let mut l = vec![row("10 gold", format!("You have {}", money(self.s.get("gold"))), "Give", move |p| {
            if p.pay(10) {
                give(p, 10.0);
            }
        })];
        for (k, n) in self.s.all("bag.").filter(|i| i.1 > 0.0 && worth(i.0) > 0).take(8) {
            let k = k.to_string();
            l.push(row(item_name(&k), format!("You carry {n}"), "Give", move |p| {
                p.give(&k, -1);
                give(p, worth(&k) as f32);
            }));
        }
        Some(Sheet::new(name, vec![Block::P("What do you hand over?".into()), Block::List(l)], vec![]))
    }
    fn ways_page(&mut self, id: u32) -> Option<Sheet> {
        let i = self.folk_at(id)?;
        let (name, p) = (self.name_of(&self.folk[i]), self.folk[i].c.pos);
        let mut seen: Vec<&str> = Vec::new();
        let mut l = Vec::new();
        for d in PEOPLE.iter().filter(|d| d.keeper && !d.shop.is_empty() && d.shop != "steward" && (d.x - p.x).hypot(d.z - p.z) < 240.0) {
            if seen.contains(&d.title) || l.len() >= 8 {
                continue;
            }
            seen.push(d.title);
            l.push(row(d.title, "", "", move |q| {
                let Some(i) = q.folk_at(id) else { return };
                let (at, wit) = (q.folk[i].c.pos, q.folk[i].mind.wit);
                let to = v3(d.x, 0., d.z);
                let far = ((to - at).flat() / 5.0).round() * 5.0;
                q.feel(i, 1.0);
                q.way = Some((d.x, d.z, d.title.into()));
                let there = if far < 12.0 { "You are standing in it".into() } else { format!("{} from here, about {far} steps", capital(towards(at, to))) };
                q.answer_with(Page::Chat(id, format!("{}? {there}. Ask for {}. {}", d.title, d.name, if wit > 0.5 { "Say I sent you. It will not help." } else { "You cannot miss it." })));
            }));
        }
        let hi = if l.is_empty() { "“There is nothing around here but around here.”" } else { "“Where do you want to go?”" };
        Some(Sheet::new(name, vec![Block::P(hi.into()), Block::Two(l)], vec![]))
    }
    /// Gossip built on what really happens in the world.
    fn news(&mut self, i: usize) -> String {
        let (p, realm, quirk) = (self.folk[i].c.pos, self.folk[i].realm, self.folk[i].mind.quirk);
        let mut l: Vec<String> = Vec::new();
        if let Some(o) = self.folk.iter().enumerate().find(|(j, q)| *j != i && q.c.active && !q.c.dead && q.mind.plain && q.role != folk::Role::Guard && (q.c.pos - p).flat() < 60.0).map(|q| q.1) {
            let m = &o.mind;
            let t = (0..TOPICS.len()).max_by(|a, b| m.views[*a].abs().total_cmp(&m.views[*b].abs())).unwrap_or(0);
            l.push(format!("You see {}, the {}? {} {}. Between us.", m.first, m.job.to_lowercase(), if m.views[t] > 0.0 { "Will talk about nothing but" } else { "Cannot stand" }, TOPICS[t].name));
        }
        let r = self.rng.below(RIVALS.len());
        let wins = self.s.u(&format!("rival.{r}.w"));
        l.push(format!("{}, the {}, is {}. {}", RIVALS[r].name, class(RIVALS[r].cls).name.to_lowercase(), self.activity(r).to_lowercase(), if wins > 3 { format!("{wins} wins in the arena, they say.") } else { format!("Level {} already.", self.rival_level(r)) }));
        if let Some(c) = CAMPS.iter().map(|c| ((c.x as f32 - p.x).hypot(c.z as f32 - p.z), c)).filter(|c| c.0 < 420.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|c| c.1) {
            let fallen = self.s.get(&format!("fallen.{}", c.id)) > self.s.get("age");
            l.push(format!("{} is {} of here. {}", c.name, towards(p, v3(c.x as f32, 0., c.z as f32)), if fallen { "Quiet now. Somebody hit their leader." } else { "Count the fires before you go in." }));
        }
        for w in 0..8 {
            let name = dragon::WYRMS[w].name.split(',').next().unwrap_or("");
            if self.s.on(&format!("slain.{w}")) {
                l.push(format!("{name} is dead. I did not know they could do that."));
            } else if self.s.on(&format!("wyrm.{w}.met")) && self.attitude(w) == 2 {
                l.push(format!("They say {name} let someone climb the mountain and come down again. Smiling."));
            }
        }
        let f = self.repute(realm);
        if f > 15.0 {
            l.push("People here speak well of you, you know. Do not let it go to your boots.".into());
        } else if f < -10.0 {
            l.push("Your name comes up. Not in a nice way.".into());
        }
        let day = self.s.f("clock");
        if day > 0.5 && day < 0.7 {
            l.push("Sun is going down. Doors close soon.".into());
        }
        l.push(quirk.into());
        let i = self.rng.below(l.len());
        l.swap_remove(i)
    }

    // ---------- dragons ----------
    fn wyrm_page(&mut self, i: usize, line: String) -> Sheet {
        let k = &SOULS[i];
        let w = &dragon::WYRMS[i];
        let r = self.standing(i);
        let day = self.s.get("day") + 1.0;
        let mem = |k: &str| format!("wyrm.{i}.{k}");
        let again = move |p: &mut Play, t: &str| {
            if p.attitude(i) == 0 { p.close() } else { p.turn_to(Page::Wyrm(i, t.into())) }
        };
        let mut o = vec![
            button("Who are you?", move |p| {
                if !p.s.on(&format!("wyrm.{i}.who")) {
                    p.s.set(&format!("wyrm.{i}.who"), 1.0);
                    p.please(i, 3.0);
                }
                again(p, k.who);
            }),
            button("Why do you live up here?", move |p| again(p, k.why)),
            button("What do you think of us?", move |p| again(p, k.humans)),
        ];
        if i == 3 && self.s.u("quest") == 3 && !self.s.on("win") {
            o.insert(0, button("I know where your child is", move |p| {
                if p.standing(3) > -12.0 {
                    p.please(3, 20.0);
                    p.go(Page::Oath);
                } else {
                    p.please(3, 8.0);
                    again(p, "Words. Your king had words too. Give me one reason to believe a human.");
                }
            }));
        }
        if self.s.get(&mem("riddle")) != day {
            o.push(button("Ask for a riddle", move |p| {
                let q = p.rng.below(RIDDLES.len());
                p.go(Page::Riddle(i, q));
            }));
        }
        o.push(button("Offer 200 gold", move |p| {
            if p.pay(200) {
                let m = format!("wyrm.{i}.gold");
                let more = p.s.get(&m) == day;
                p.s.set(&m, day);
                p.please(i, if more { 2.0 } else { 12.0 });
                again(p, if more { "More? I will start to think you want something." } else { "Shiny. I will put it with the other shiny. You may stay a little longer." });
            }
        }));
        if let Some(meat) = ["game", "small", "wolf"].into_iter().find(|m| self.s.have(m) > 0) {
            o.push(button(format!("Offer {}", item_name(meat).to_lowercase()), move |p| {
                p.give(meat, -1);
                p.snd("munch", None, 1.0);
                let m = format!("wyrm.{i}.meat");
                let more = p.s.get(&m) == day;
                p.s.set(&m, day);
                p.please(i, if more { 1.0 } else if i == 1 { 14.0 } else { 8.0 });
                again(p, if i == 1 { "MEAT! Why did you not start with the meat?" } else { "Raw. Fresh. You learn." });
            }));
        }
        o.push(button(format!("Praise its {}", k.proud.to_lowercase()), move |p| {
            let m = format!("wyrm.{i}.praise");
            let more = p.s.get(&m) == day;
            p.s.set(&m, day);
            p.please(i, if more { -3.0 } else { 5.0 });
            let t = if more { "You said that already. Dragons remember.".into() } else { p.say(&["Hm. You have eyes, at least.", "True. Go on. No, stop, that was enough."]) };
            again(p, &t);
        }));
        if r > 28.0 {
            o.push(button("Ask for a blessing", move |p| {
                let m = format!("wyrm.{i}.bless");
                if p.s.get(&m) == day {
                    return again(p, "Once a day. I am a dragon, not a fountain.");
                }
                p.s.set(&m, day);
                p.heal(0, 1e9, true);
                p.men[0].buffs.insert("dragon", 420.0);
                p.men[0].buffs.insert("fed", 420.0);
                p.snd("learn", None, 1.0);
                let q = p.men[0].pos;
                p.fx.pillar(q, 1.6, 9.0, w.fx[1], 1.2);
                p.close();
                let n = w.name.split(',').next().unwrap_or("");
                p.notice("Dragon’s blessing", &[format!("{n} breathes on you. Gently."), "25 % more damage and slow healing for seven minutes.".into()]);
            }));
            o.push(button("Spar with me", move |p| {
                p.close();
                p.spar(i);
            }));
        }
        if r > 60.0 {
            o.push(button("Ask for a scale", move |p| {
                let m = format!("wyrm.{i}.scale");
                if p.s.get(&m) == day {
                    return again(p, "They do not grow like grass, you know.");
                }
                p.s.why(format!("scale {i}"));
                p.s.set(&m, day);
                p.give("scale", 1);
                p.s.why("");
                p.please(i, -6.0);
                again(p, "Here. That one was loose anyway. Wear it where you can see it.");
            }));
        }
        o.push(button("I came to fight you", move |p| {
            p.please(i, -20.0);
            p.close();
            p.provoke(i);
            let t = p.say(&["“At least you say it to my face.”", "“Then take a breath. It is the last quiet one.”"]);
            p.shout(w.name, t);
        }));
        o.push(button("Leave", |p| p.close()));
        let soft = match self.attitude(i) {
            0 => "Its throat is glowing",
            2 => "Calls you a friend",
            _ if r < 0.0 => "Suspicious, but listening",
            _ => "Curious about you",
        };
        let s = Sheet::new(w.name, vec![Block::Says(quote(line)), Block::Soft(soft.into())], o);
        if i == 3 { s.pic("vesper") } else { s }
    }
    fn answer(&mut self, i: usize, q: usize, j: usize) {
        let day = self.s.get("day") + 1.0;
        let ok = RIDDLES[q].2 == j;
        self.s.why(format!("riddle {i}"));
        self.s.set(&format!("wyrm.{i}.riddle"), day);
        if ok {
            self.earn(400u32);
        }
        self.s.why("");
        self.please(i, if ok { 14.0 } else { -5.0 });
        self.snd(if ok { "quest" } else { "deny" }, None, 1.0);
        if self.attitude(i) == 0 {
            return self.close();
        }
        self.trail.pop();
        self.open = Page::Wyrm(i, if ok { format!("Yes. YES. Nobody answers. They all just scream. +{} XP for you, whatever that is.", 400 / self.sharers()) } else { "No. Think about it on the way down.".into() });
    }

    // ---------- other adventurers ----------
    fn adventurer(&mut self, r: usize, line: String) -> Sheet {
        let v = &RIVALS[r];
        let (w, l, lv, elo) = (self.s.u(&format!("rival.{r}.w")), self.s.u(&format!("rival.{r}.l")), self.rival_level(r), self.elo(Some(r)).round());
        let mine = self.s.level();
        let mut o = vec![
            button("How is it going?", move |p| {
                let t = match p.rng.below(3) {
                    0 if w > l => format!("{w} wins. I stopped counting. That was a lie, I count every day."),
                    0 => format!("{l} losses. Each one taught me something. Mostly the same thing."),
                    1 => if p.lives.get(r).is_some_and(|l| l.task == "hunt") { "Wolves in the morning, goblins after lunch. Honest work." } else { "Resting. Even heroes have knees." }.into(),
                    _ => format!("Level {lv}. {}", if lv > mine { "You will catch up. Maybe." } else { "And you are ahead of me. For now." }),
                };
                p.turn_to(Page::Rival(r, t));
            }),
            button("Any advice?", move |p| {
                let t = p.say(&["Spar with somebody better than you. The dummies are kind, and kindness is slow.", "If a bandit holds the swing, he is waiting for your roll. Wait longer.", "Some dragons talk first. Put the sword away and listen.", "The one behind you is the one that counts.", "Elves come around. Bring something, and do not talk about axes."]);
                p.turn_to(Page::Rival(r, t));
            }),
        ];
        if self.bout.is_none() && self.lives.get(r).is_some_and(|l| l.f.is_some()) {
            o.push(button("Hunt together for a while", move |p| {
                let Some(id) = p.lives[r].f else { return };
                p.hunt_with(id, 420.0);
                p.close();
                p.shout(RIVALS[r].name, if r == 0 || r == 6 { "“Keep up.”" } else { "“Lead the way!”" });
                p.tell(format!("{} joins you for seven minutes.", RIVALS[r].name));
            }));
            o.push(button("Challenge to a ranked duel", move |p| {
                p.close();
                p.challenge(r, None);
            }));
        }
        o.push(button("Goodbye", |p| p.close()));
        Sheet::new(format!("{}, {}", v.name, class(v.cls).name), vec![Block::Says(quote(line)), Block::Soft(format!("Level {lv} · rating {elo} · {w} wins, {l} losses · {}", self.activity(r)))], o)
    }

    // ---------- party, map, menu ----------
    fn party_page(&mut self) -> Sheet {
        let p = self.men[0].pos;
        let near = (self.w.built.spot("guild.mira").pos-p).flat()<18. || lore::places::BRANCHES.iter().any(|&(_,_,x,z)|(p-v3(x,0.,z)).flat()<5.);
        let team = self.team();
        let full = team.len() >= 2;
        let l = ROSTER.iter().enumerate().map(|(i, r)| {
            let (inn, angry) = (team.contains(&i), self.s.on(&format!("sulk.{i}")));
            row(format!("{}, {}", r.name, r.role), if angry { "“I am not talking to you.”" } else { r.desc }, if inn { "Dismiss" } else if angry { "Apologise · 120 gold" } else if near { "Recruit" } else { "At the Guild" }, move |p| {
                if inn {
                    p.send_home(i, false);
                } else if angry {
                    if !p.pay(120) {
                        return;
                    }
                    p.s.set(&format!("sulk.{i}"), 0.0);
                    p.tell(format!("{} accepts the apology. And the cake.", ROSTER[i].name));
                } else if full {
                    return p.tell("Your party is full.");
                } else {
                    p.s.set(&format!("team.{i}"), 1.0);
                }
                p.sync_team();
                p.store();
            }).now(inn).off(!near && !inn)
        }).collect();
        let pvp = self.s.on("pvp");
        let follow: Vec<Row> = self.men.iter().filter(|m| m.rival.is_some() && m.follow > self.time).map(|m| {
            let id = m.id;
            row(m.name.clone(), "Hunting with you", format!("{} min left", ((m.follow - self.time) / 60.0).ceil()), move |p| {
                p.hunt_with(id, -1.0);
            }).now(true)
        }).collect();
        let mut body = vec![Block::Soft("Bring up to two companions. They run, or ride, on their own legs, so do not leave them behind. Hit them often enough and they will hit back.".into()), Block::List(l)];
        if !follow.is_empty() {
            body.push(Block::Head("Along for now".into()));
            body.push(Block::List(follow));
        }
        body.push(Block::Soft(format!("Other adventurers can be asked to hunt with you when you meet them. Friendly fire is {}.", if pvp { "on" } else { "off" })));
        if self.net.is_some() {
            // the others come first: they do not wait for ever
            let mut l = self.players();
            l.push(Block::Head("Companions".into()));
            l.append(&mut body);
            body = l;
        } else {
            body.push(Block::Head("Two players, one keyboard".into()));
            body.push(Block::Soft("Sora uses the arrow keys, K to strike, L and O for skills, U for the great one and I to dodge. Your second choice moves from O to 8. The screen divides when you part ways.".into()));
            body.push(Block::List(if self.buddy.is_some() {
                vec![row("Send Sora home", "", "", |p| p.toggle_buddy(""))]
            } else {
                super::data::CLASSES.iter().map(|c| {
                    let id = c.id;
                    row(format!("Sora as {}", c.name), c.role, "", move |p| {
                        p.toggle_buddy(id);
                        p.close();
                    })
                }).collect()
            }));
        }
        Sheet::new("Party", body, vec![button(format!("Friendly fire: {}", if pvp { "on" } else { "off" }), |p| {
            let v = !p.s.on("pvp");
            p.s.set("pvp", v as u32 as f64);
            p.store();
        })]).tab(5)
    }
    fn map_page(&mut self) -> Sheet {
        let title = self.deep.as_ref().map_or("The Known World".to_string(), |d| format!("{}, floor {}", d.def().name, d.f + 1));
        Sheet::new(title, vec![Block::World, Block::Soft("It fills in where you walk, and the Guild sells road maps. Scroll to zoom, drag to move, click a blue waystone to travel. Stars are capitals, red triangles dragon peaks, arches dungeons and dashed circles enemy camps.".into())], vec![]).tab(6)
    }
    /// A waystone was chosen on the map.
    pub fn travel_by_map(&mut self, i: usize) {
        if self.men[0].pos.x > DEPTH {
            return self.tell("The waystones cannot hear you down here.");
        }
        if self.men[0].calm < 4.0 || self.hunted() {
            return self.tell("You cannot travel in the middle of a fight.");
        }
        let (n, x, z) = SHRINES[i];
        self.close();
        self.travel_to(x + 1.0, z + 1.5);
        self.tell(n);
    }
    // ---------- the crystal, and the end ----------
    fn crystal(&mut self, l: Vec<(&'static str, &'static str)>) -> Sheet {
        let hi = ["“Nothing. Not a flicker. I have seen bricks with more. It happens, and it is no shame: everything can be learned.”", "“One gift, sleeping in you since you were born. That is what most heroes get.”", "“Two. TWO. Hold still, I need to write this down.”", "“Three. I have read this crystal for sixty years. I have never seen three. Please do not tell the priests.”"][l.len().min(3)];
        let small = |r: &str| match r {
            "F" => ("barely a spark", 70),
            "E" => ("a modest gift", 85),
            "C" => ("a true talent", 130),
            "B" => ("one in a thousand", 170),
            "A" => ("one in a hundred thousand", 240),
            "S" => ("one in ten million", 400),
            _ => ("as good as a trained hand", 100),
        };
        let gifts: Vec<Gift> = l.iter().filter_map(|(id, r)| {
            let t = tome(id)?;
            let (word, pct) = small(r);
            Some(Gift { rank: r, hue: needs::hue(r), icon: t.skill.icon, name: t.skill.name, text: t.skill.desc, small: format!("{word}. {pct} % power.") })
        }).collect();
        let many = gifts.len() > 1;
        let hollow = self.outcast();
        let s = Sheet::new("The crystal reads you", vec![Block::P(hi.into()), Block::Gifts(gifts), Block::Soft("An inborn skill is yours from the first day and sits on your keys already. Its rank says how strong it is, from F to S, compared with rank D, which is what teachers and tomes give you.".into())], vec![button("Begin", move |p| {
            p.close();
            p.tell(if hollow { "Cinderhollow, camp of the outcasts. Follow the yellow marker to Rook." } else { "Follow the yellow marker to the Adventure Guild. The door is open." });
        })]).must();
        if many { s.wide() } else { s }
    }
    fn legend(&mut self, by: &str) -> Sheet {
        let s = &self.s;
        let top = s.all("total.").max_by(|a, b| a.1.total_cmp(&b.1)).map(|t| (t.0.to_string(), t.1 as u32));
        let lines = vec![
            format!("Fell on day {} to {}, at level {}, rank {}.", s.u("day") + 1, b(by), s.level(), self.rank()),
            format!("{} experience, {} quests, {} waystones, {} gold nobody will spend.", money(s.get("exp")), s.u("done"), s.all("found.").count(), money(s.get("gold"))),
            top.map_or("Hurt nobody. Rare, in this line of work.".into(), |t| format!("{} {}{} did not live to see it.", t.1, t.0, if t.1 > 1 { "s" } else { "" })),
            if s.u("rank") >= 6 { "One of the very few who ever wore the S." } else if s.all("slain.").count() > 0 { "Slayer of a dragon." } else { "Remembered at the Guild, over soup." }.into(),
        ];
        let small = format!("The dead stay dead in Eldoria. {} is laid to rest behind the Guild, and somebody new will have to pick up where {} left off.", s.name, if s.look.build.female { "she" } else { "he" });
        Sheet::new(format!("Here lies {}", s.name), vec![Block::Legend(lines, small)], vec![button("Create a new hero", |p| {
            p.retired = true;
            p.quit = true;
        })]).must().wide().skin(Skin::Grave)
    }
}

#[cfg(test)]
mod pages {
    use super::*;
    fn play(class: &str, people: &str) -> Box<Play> {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let w = World::new(&f[2], &f[0], &mut |_| {});
        let mut p = Box::new(Play::new(Save::fresh("Nobody", class, people), w, Rc::new(assets::Assets::new())));
        p.update(1.0 / 60.0);
        p
    }
    #[test]
    fn what_one_has_learned_goes_on_any_key_and_trades_places() {
        let mut p = play("mage", "elf");
        let on = |p: &Play, k: &str| p.s.word(&format!("slot.mage.{k}")).to_string();
        assert_eq!((p.book(), play("knight", "dwarf").book()), ("Tome", "Abilities"));
        // whatever they were born with
        for t in LIBRARY.iter() {
            p.s.set(&format!("learned.{}", t.id), 0.0);
            p.s.say(&format!("gift.{}", t.id), "");
        }
        BINDINGS.iter().for_each(|k| p.lay_off(k));
        p.lay_on("mage.z", "f3");
        assert!(on(&p, "f3").is_empty(), "nobody casts what they have not learned");
        for id in ["mage.z", "mage.x"] {
            p.s.set(&format!("learned.{id}"), 1.0);
            p.shift(Moved::FreeKey(id.into()));
        }
        assert_eq!((on(&p, "z"), on(&p, "x")), ("mage.z".into(), "mage.x".into()), "each has a key it would rather have");
        // on every key there is, and in the hands at once
        for k in ["f3", "t", "q", "r", "x"] {
            p.shift(Moved::Key(k, "mage.z".into()));
            assert_eq!(on(&p, k), "mage.z");
            assert_eq!(p.skill_at(0, k).map(|s| s.0), Some("mage.z"));
            assert_eq!(BINDINGS.iter().filter(|b| on(&p, b) == "mage.z").count(), 1, "it lies on one key at a time");
        }
        assert_eq!(on(&p, "r"), "mage.x", "what lay there goes where the other came from");
        p.shift(Moved::Unkey("x"));
        assert!(on(&p, "x").is_empty() && p.s.knows("mage.z") && p.skill_at(0, "x").is_none());
        // the mouse keeps its own
        p.shift(Moved::Key("rmb", "mage.z".into()));
        assert!(on(&p, "rmb").is_empty());
        p.spells_page();
    }
    #[test]
    fn one_chooses_which_quest_to_follow() {
        let mut p = play("hunter", "human");
        p.s.set("adventurer", 1.0);
        p.s.set("rank", 4.0);
        for id in [8, 9] {
            let q = p.find_quest(id).unwrap();
            assert!(p.accept(&q));
        }
        assert_eq!((p.accepted().len(), p.active().map(|q| q.id)), (2, Some(9)));
        for (focus, want) in [(9.0, Some(8)), (0.0, None), (10.0, Some(9))] {
            p.s.set("track", focus);
            assert_eq!(p.active().map(|q| q.id), want);
            // the marker goes where the one in focus says
            let q = p.active();
            assert_eq!(p.goal().map(|g| (g.x, g.z)), p.target_of(q.as_ref()).map(|g| (g.x, g.z)));
        }
        let Block::Arts(l, false) = &p.quests_page().body[3] else { panic!("no notes on the page") };
        assert_eq!((l.len(), l.iter().filter(|a| a.have).count()), (2, 1));
    }
    #[test]
    fn a_bed_is_rented_at_an_inn_and_slept_in_there_and_nowhere_else() {
        let mut p = play("hunter", "elf");
        p.s.set("gold", 100.0);
        let inns: Vec<_> = lore::places::HOUSES.iter().filter(|h| h.inn).collect();
        let stand = |p: &mut Play, h: &lore::places::House, u: f32, v: f32| {
            let q = h.at(u, v);
            p.men[0].pos = v3(q[0], p.height(q[0], q[1]), q[1]);
        };
        stand(&mut p, inns[0], -1.0, -0.8);
        assert_eq!(p.lodging().map(|l| l.1), Some("The Silver Bough"));
        let sheet = p.market_sheet(Page::Lodge).unwrap();
        let rent = sheet.opts.into_iter().next().unwrap().act.unwrap();
        rent(&mut p);
        assert_eq!(p.s.get("gold"), 60.0);
        assert!(p.inn_key() && !p.at_rented_bed(), "not at the counter");
        let bed = lore::places::BEDS[0];
        stand(&mut p, inns[0], bed[0] - 1.6, bed[1]);
        assert!(p.at_rented_bed());
        stand(&mut p, inns[2], bed[0] - 1.6, bed[1]);
        assert!(!p.at_rented_bed(), "that one belongs to somebody else");
        // the desk of the Guild is close enough for the server as well
        for h in lore::places::HOUSES.iter().filter(|h| !h.inn) {
            stand(&mut p, h, 0.0, -0.9);
            let me = p.men[0].pos;
            assert!(lore::places::BRANCHES.iter().any(|b| (b.2 - me.x).hypot(b.3 - me.z) < 1.0));
        }
    }
}
