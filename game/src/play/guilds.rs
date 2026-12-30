//! The two guilds and those who lead them. Each has a large house in every town (`lore::places::HOUSES`): one joins and does
//! one's business at the desk in the hall, and upstairs, in the large room, sits the master of that town.

use super::sheet::{b, button, faint, row, Block, Sheet};
use super::*;
use super::shop::thousands as money;
use lore::places::{Use, HOUSES};

impl Play {
    /// The town of the guild house one stands in.
    fn guild_town(&self) -> &'static str {
        let p = self.men[0].pos;
        lore::places::house_at(p.x, p.z).map_or("Lightholm", |h| h.town)
    }
    /// Whoever stands at the desk shows the way up to the master.
    pub(super) fn to_the_master(&mut self) {
        let host = self.host_folk().map(|f| f.i).or_else(|| {
            let p = self.men[0].pos;
            self.folk.iter().filter(|f| f.d.keeper && !f.hidden() && (f.c.pos - p).len() < 7.0).min_by(|a, b| (a.c.pos - p).len().total_cmp(&(b.c.pos - p).len())).map(|f| f.i)
        });
        self.close();
        if let Some(n) = host {
            self.ask_the_way(n, 0);
        }
    }
    pub(super) fn merchants_page(&mut self) -> Sheet {
        let town = self.guild_town();
        let title = format!("{town} · Merchant Guild");
        if !self.s.on("merchant") {
            return Sheet::new(title, vec![
                Block::P("“Everybody sells something. Those who sell it here get a tenth more for it, and nobody asks where the boar came from.”".into()),
                Block::Soft("Membership costs nothing. Members sell goods of every trade in one place, in any town that has a house of the Guild, and for more than anywhere else. You can be in both guilds.".into()),
            ], vec![button("Join the Merchant Guild", |p| p.join_guild("merchant")), button("See the master upstairs", Play::to_the_master)]);
        }
        Sheet::new(title, vec![Block::P("“On the scales, please. Not you.”".into()), self.wallet()], vec![
            button("Sell what you carry", |p| p.go(Page::Trade("guild", "Merchant Guild".into(), "We buy across all trades, at member prices.".into(), true))),
            button("What is wanted where?", |p| p.go(Page::Wanted)),
            button("See the master upstairs", Play::to_the_master),
        ])
    }
    /// What each town has too little of just now, as the merchants see it.
    pub(super) fn wanted_page(&mut self) -> Sheet {
        let here = lore::routes::PLACES;
        let town = self.guild_town();
        let from = (0..lore::routes::VILLAGES).find(|p| lore::routes::name(*p) == town).unwrap_or(here);
        let l: Vec<_> = lore::wagons::wants(&self.s, from).into_iter().take(7).map(|(to, id, n)| {
            let (x, z) = lore::routes::middle(to);
            let p = self.men[0].pos;
            let km = (p.x - x).hypot(p.z - z) / 1000.0;
            row(format!("{} in {}", lore::kinds::item_name(&id), lore::routes::name(to)), format!("They would take {n} · {km:.1} km from here"), "", |_| {}).off(true)
        }).collect();
        let body = if l.is_empty() { Block::P("“Nothing. Every shelf in the land is full. I do not like it either.”".into()) } else { Block::List(l) };
        Sheet::new("What is wanted", vec![Block::P("“The wagoners tell us what they see on the shelves. It is never older than a day.”".into()), body, Block::Soft("The shops there pay for it, and so does this Guild. Whoever drives there takes it along if they have room.".into())], vec![])
    }
    pub(super) fn trademaster(&mut self) -> Sheet {
        let name = self.host_name("The master");
        let (town, member) = (self.guild_town(), self.s.on("merchant"));
        let n = (0..lore::routes::PLACES).filter(|n| lore::wagons::haul(*n, &self.s, self.s.get("day") + self.s.get("clock")).is_some()).count();
        let hello = if member { format!("“{}. Sit. The chair is worth more than your boots, so sit carefully.”", self.s.name) } else { "“You are not on my list. Join downstairs. It costs nothing, which is the only thing here that does.”".into() };
        let roads = match n {
            0 => "No wagon is on the road just now.".to_string(),
            1 => "One wagon is on the road just now.".into(),
            n => format!("{n} wagons are on the roads just now."),
        };
        Sheet::new(name, vec![Block::P(hello), Block::Soft(format!("{roads} The merchants of {town} buy where there is plenty and sell where there is none. That is all of the secret."))], vec![button("What is wanted where?", |p| p.go(Page::Wanted)), button("Good day", |p| p.close())])
    }
    /// The master of the Adventure Guild in a town. Whoever has finished a quest of rank S gets the last letter here.
    pub(super) fn guildmaster(&mut self) -> Sheet {
        let name = self.host_name("Isolde Ravenhart");
        let below = self.men[0].pos.x > lore::places::OFFICE[0] - 60.0 && self.men[0].pos.x < lore::places::OFFICE[0] + 60.0;
        let mut opts = Vec::new();
        let body = if self.s.u("rank") >= 6 {
            opts.push(button("Just the view", |p| p.close()));
            vec![Block::P(format!("“{}. Sit. You are the only one who comes up here without wanting something. Well? What do you want?”", self.s.name))]
        } else if self.summoned() {
            opts.push(button("Take the card", |p| {
                p.close();
                p.crown_s();
            }));
            vec![Block::P("The master closes the window, and then the ledger, and then looks at you for a long time.".into()),
                Block::P("“I have read the report. Twice. The second time I read it aloud, to hear if it sounded like a lie.” A card slides over the desk, black, with one letter on it in gold. “It does not. There are four others who carry this. Do not make me regret the fifth.”".into())]
        } else if !self.s.on("adventurer") {
            vec![Block::P("“I do not know you, and I know everybody. So you are not a member. The desk is downstairs. It is the first thing one sees.”".into())]
        } else {
            let a = self.s.u("rank") >= 5;
            opts.push(button("I will be back", |p| p.close()));
            vec![Block::P(if a { "“Rank A. Good. There are notes on the board that only you and a few others may take down. Bring me one of rank S, finished, and we talk again.”" } else { "“You keep coming up here. I like that. The stairs do not. Come back when there is an A on that card.”" }.into()),
                Block::Trials(vec![(a, "Hold rank A".into()), (false, format!("Finish a quest of rank S {}", faint("or higher")))]), Block::Soft(self.standing_line())]
        };
        if below {
            opts.push(button("Go down", |p| {
                p.close();
                p.climb(false, false);
            }));
        }
        Sheet::new(name, body, opts)
    }
    /// The desk of the Guild in a town, and Rook's table: a board, wages, and letters from those in the city who do not mind horns.
    pub(super) fn broker(&mut self) -> Sheet {
        let out = self.outcast();
        let p = self.men[0].pos;
        let town = lore::places::BRANCHES.iter().find(|b| (p.x - b.2).hypot(p.z - b.3) < 7.0).map_or("Cinderhollow", |b| b.1);
        let local = town != "Cinderhollow";
        let mut body = vec![Block::P(if self.summoned() && local {
            "“That was an S. You are standing here, on your own legs, and that was an S.” The form is stamped without a look at it. “The guildmaster wants to see you. Now. Upstairs. Come, I will take you.”"
        } else if local { "“Contracts are on the board, rewards are here, and the guildmaster is upstairs. The soup is best left alone.”" } else if out { "“Another one the city threw back. Good. The Guild posts work it is too polite to do, and Mira sends it out here with a crow. She counts results. Not horns.”" } else { "“You are a long way from the good chairs. I pay for the same work. I ask fewer questions.”" }.into()), Block::Soft(self.standing_line())];
        if out {
            let l = ["empire", "elf", "beast", "human"].iter().map(|r| format!("{} {}", super::panels::short(r), self.repute(r).round())).collect::<Vec<_>>().join(", ");
            body.push(Block::Soft(format!("Folk in the cities run from your kind, and the guards attack on sight. Slay what threatens them and finish quests: at a reputation of {} a country lets you walk in the open. {l}.", super::panels::PARDON)));
        }
        let l = self.paid(|q| format!("{} will hear of it", q.npc));
        if !l.is_empty() {
            body.push(Block::List(l));
        }
        let mut opts = vec![];
        if self.summoned() {
            if local { opts.push(button("Follow to the guildmaster", Play::to_the_master)); }
            else { body.push(Block::Soft("Rook whistles. “That one is above my table. Any guildmaster in the towns has a card for you.”".into())); }
        }
        if let Some(p) = self.progress().filter(|p| p.3) {
            opts.push(button(format!("Claim rank {}", p.0), |p| p.promote()));
        }
        if !self.s.on("adventurer") {
            opts.push(button("Join the Adventure Guild · contracts", |p| p.join_guild("adventurer")));
        } else {
            opts.push(button("Look at the notes", |p| p.go(Page::Board)));
            opts.push(button("Sell what you carry", |p| p.go(Page::Trade("guild", "Guild counter".into(), "“Anything an adventurer can carry, we can buy.”".into(), true))));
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
        Sheet::new(format!("{town} · Adventure Guild"), body, opts)
    }
    pub(super) fn reception(&mut self) -> Sheet {
        if self.hunted() {
            return self.refused("Elsie");
        }
        if !self.s.on("adventurer") {
            let to = HOUSES.iter().find(|h| h.town == "Lightholm" && h.what == Use::Merchants).map_or("", |_| "The Merchant Guild has a house of its own, north of the great square.");
            return Sheet::new("Elsie · Guild registration", vec![Block::P("“Contracts, ranks, a counter that buys anything, and soup. Sign here. Nobody reads it. Please read it.”".into()), Block::Soft(format!("Adventurers unlock contracts, ranks and the guild counter. It is free, and you can be in both guilds. {to}"))], vec![button("Join the Adventure Guild", |p| p.join_guild("adventurer"))]);
        }
        let l = self.paid(|q| format!("{} is pleased", q.npc));
        let hi = if self.summoned() { "“That was an S. The guildmaster wants to see you. Now.”".into() } else if !l.is_empty() { "“You are back! And finished! Let me find the good stamp.”".into() } else if self.s.on("done") { format!("“Welcome back, {}. Quests are on the board, on your left. The soup is hot. I would not call it good.”", b(&self.s.name)) } else { "“Quests are on the board, on your left. The pins are sharp. The soup is hot. I would not call it good.”".into() };
        let mut opts = Vec::new();
        if self.summoned() {
            opts.push(button("Follow her upstairs", |p| p.go(Page::Escort)));
        }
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
        let mut body = vec![Block::P(hi), Block::Soft(self.standing_line())];
        if !l.is_empty() {
            body.push(Block::List(l));
        }
        Sheet::new("Elsie, Receptionist", body, opts)
    }
    /// Money, quests and what is left to the next rank.
    pub fn standing_line(&self) -> String {
        if !self.s.on("adventurer") { return "Join the Adventure Guild at the desk in any of its houses, or with Rook, to take contracts.".into(); }
        let mut t = format!("{} gold · {} quests completed · rank {}", money(self.s.get("gold")), self.s.u("done"), self.rank());
        if let Some((r, a, l, _)) = self.progress() {
            t += &format!(". For rank {r}: standing {} of {a}, level {l}", self.s.u("standing"));
        }
        t
    }
}
