//! Conversations, and the shops that open out of them.

use super::folk::*;
use super::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Close,
    Say(&'static str),
    TakeCrowns,
    GiveCrowns,
    GiveRune,
    Soup,
    Potion,
    Blade,
    Armour,
    Sleep,
    Board,
}
pub struct Talk {
    pub who: usize,
    pub name: String,
    pub title: String,
    pub text: String,
    pub choices: Vec<(String, Act)>,
    pub shown: f32,
}
impl Play {
    pub fn start_talk(&mut self, i: usize, n: Noise) {
        let f = &self.folk[i];
        let (role, name) = (f.role, f.name.clone());
        let hero = self.save.name.clone();
        let (q, c) = (self.save.quest, self.save.count);
        let bye = ("Goodbye".to_string(), Act::Close);
        let (text, mut choices): (String, Vec<(String, Act)>) = match role {
            Role::Mira => {
                let soup = ("Eat soup".to_string(), Act::Soup);
                match (q, c) {
                    (0, _) => (
                        format!("“{hero}, the gauge reads 0. You get rank F and a spoon.”\n\nThe crystal cracks. On the back it says 999 999 999.\n\n“Hide that. Three slimes have stolen a crown each from the King’s self-portrait. Can you sort it out?”"),
                        vec![("Take the quest".into(), Act::TakeCrowns), ("Later".into(), Act::Close)],
                    ),
                    (1, 3) => (
                        "“The King only has one head, so we are selling the other two. Here is a letter for Leon at the castle, he sees nobody without one. He is looking for a warden rune. The Rune Wardens in Crystal Grove, east of the walls, wear them on their chests.”\n\n“If you see his dragon egg, say nothing to the mother.”".into(),
                        vec![("Collect 50 gold".into(), Act::GiveCrowns)],
                    ),
                    (1, _) => ("“Three slimes. And wash your hands afterwards.”".into(), vec![soup]),
                    (2, _) => ("“Leon guards the gate by the castle. His armour is brighter than his future.”".into(), vec![soup]),
                    _ => ("“An SSS dragon? Bring food. Bring friends. Bring a will.”".into(), vec![soup]),
                }
            }
            Role::Leon => match (q, c) {
                (0..=1, _) => ("“No letter from Mira? I only speak to people with letters. Or people who sell hair balm.”".into(), vec![]),
                (2, 1) => (
                    "“My hero’s shield will not open without a rune.”\n\nYou press the rune in. Out of the shield tumbles a dragon whelp with a note. “On loan as mascot. Due back yesterday.”\n\n“Vesper is furious. You may have my best helmet money if you never speak of this.”".into(),
                    vec![("Take the hush money · 70 gold".into(), Act::GiveRune)],
                ),
                (2, _) => ("“I need a rune from a Rune Warden. Try Crystal Grove, east of the city.”".into(), vec![]),
                _ => ("“She sleeps on Ash Mountain, out past the west gate. Rank SSS. She watches how you dodge and she remembers. Train first. Eat well. And never, ever stand behind her.”".into(), vec![]),
            },
            Role::Trainer => (
                "“Left button for a combination of three. Right button to guard, and if you raise it at the very last moment, nothing gets through. F to roll. Z, X and C for the moves people pay to see.”\n\n“Now hit a dummy. They have it coming.”".into(),
                vec![],
            ),
            Role::Keeper(id) => match id {
                "guild" => ("“Notes on the board, soup in the pot, spoons are counted.”".into(), vec![("Read the quest board".into(), Act::Board)]),
                "potions" => (
                    format!("“Red for wounds. Green for other wounds. Blue, do not ask.”\n\nYou carry {} healing potions.", self.save.potions),
                    vec![("Buy a healing potion · 18 gold".into(), Act::Potion)],
                ),
                "weapons" | "armour" => {
                    let blade = id == "weapons";
                    let (tier, names) = if blade { (self.save.blade, BLADES) } else { (self.save.armour, ARMOUR) };
                    let line = if blade { "“A blade is a promise. Mine keep theirs.”" } else { "“It should fit like a rumour: close, and hard to shake off.”" };
                    let mut l = Vec::new();
                    if (tier as usize) < 3 {
                        l.push((format!("{} · {} gold", names[tier as usize + 1], PRICES[tier as usize]), if blade { Act::Blade } else { Act::Armour }));
                    }
                    (format!("{line}\n\nYou have: {}.{}", names[tier as usize], if tier == 3 { " There is nothing better in the shop." } else { "" }), l)
                }
                "inn" => ("“A bed, a bath and no questions. The griffin only snores on Thursdays.”".into(), vec![("Sleep until morning · 10 gold".into(), Act::Sleep), ("Ask about the soup".into(), Act::Say("“It is mostly turnip. The rest is confidential.”"))]),
                _ => ("“The books are reading you back. Try not to think of anything embarrassing.”".into(), vec![("Ask about magic".into(), Act::Say("“Frost first, then fire. Never the other way round, unless you want steam.”"))]),
            },
            _ => {
                let l = self.folk[i].small_talk(&mut self.rng);
                (format!("“{l}”"), vec![])
            }
        };
        if choices.is_empty() || !matches!(choices.last(), Some((_, Act::Close))) {
            choices.push(bye);
        }
        let f = &mut self.folk[i];
        f.say = None;
        f.who.anim.talking = 1.0 + text.len() as f32 * 0.018;
        f.who.anim.play(&clips::TALK1, 1.0);
        self.talk = Some(Talk { who: i, name, title: f.title.into(), text, choices, shown: 0.0 });
        n.0.play(&n.1.click, 0.5 * n.2, 0.0, 1.0);
    }
    fn pay(&mut self, g: u32, n: Noise) -> bool {
        if self.save.gold < g {
            self.tell(format!("That costs {g} gold. You have {}.", self.save.gold));
            return false;
        }
        self.save.gold -= g;
        n.0.play(&n.1.coin, 0.7 * n.2, 0.0, 1.0);
        true
    }
    pub fn act(&mut self, a: Act, n: Noise) {
        let who = self.talk.as_ref().map_or(0, |t| t.who);
        let mut stay = false;
        match a {
            Act::Close => {}
            Act::Say(s) => {
                if let Some(t) = &mut self.talk {
                    t.text = s.into();
                    t.shown = 0.0;
                    t.choices.retain(|c| c.1 != a);
                }
                stay = true;
            }
            Act::TakeCrowns => {
                (self.save.quest, self.save.count) = (1, 0);
                self.tell("Crowned slimes roam outside the city gates.");
                n.0.play(&n.1.quest, 0.6 * n.2, 0.0, 1.0);
            }
            Act::GiveCrowns => {
                (self.save.quest, self.save.count) = (2, 0);
                self.save.gold += 50;
                self.learn(60, n);
                self.tell("A letter for Sir Leon. +50 gold");
                n.0.play(&n.1.quest, 0.6 * n.2, 0.0, 1.0);
            }
            Act::GiveRune => {
                (self.save.quest, self.save.count) = (3, 0);
                self.save.gold += 70;
                self.learn(200, n);
                self.tell("You never saw a helmet. +70 gold");
                n.0.play(&n.1.quest, 0.6 * n.2, 0.0, 1.0);
            }
            Act::Soup => {
                self.hero.life = self.hero.max;
                self.tell("Warm, brown, mostly turnip. Full health.");
                n.0.play(&n.1.drink, 0.6 * n.2, 0.0, 1.0);
            }
            Act::Potion => {
                if self.pay(18, n) {
                    self.save.potions += 1;
                }
                stay = true;
            }
            Act::Blade | Act::Armour => {
                let blade = a == Act::Blade;
                let tier = if blade { self.save.blade } else { self.save.armour };
                if tier < 3 && self.pay(PRICES[tier as usize], n) {
                    if blade {
                        self.save.blade += 1;
                    } else {
                        self.save.armour += 1;
                        self.hero.max = full(self.save.level, self.save.class, self.save.armour);
                        self.hero.life = self.hero.max;
                    }
                    self.tell(format!("New: {}", if blade { BLADES } else { ARMOUR }[tier as usize + 1]));
                    n.0.play(&n.1.parry, 0.5 * n.2, 0.0, 0.8);
                }
                stay = true;
            }
            Act::Sleep => {
                if self.pay(10, n) {
                    self.hour = 7.2;
                    self.hero.life = self.hero.max;
                    self.hero.mana = 100.0;
                    self.tell("You slept like a stone with a pillow.");
                }
            }
            Act::Board => self.open = hud::Page::Board,
        }
        if stay && !matches!(a, Act::Say(_)) {
            // the same counter again, with the new numbers
            self.start_talk(who, n);
            if let Some(t) = &mut self.talk {
                t.shown = 9999.0;
            }
        } else if !stay {
            self.talk = None;
            self.store();
        }
    }
}
