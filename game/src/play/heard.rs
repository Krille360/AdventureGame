//! Talking to people out loud, or by writing to them: whom one means, and what they answer. What was said arrives as
//! text, from the server's ears or from the line on a page, and `lore::talk` says what was meant by it. Everything here
//! can be had by pressing buttons as well: nobody has to speak.

use super::minds::towards;
use super::panels::JOKES;
use super::people::PEOPLE;
use super::*;
use crate::actors::face;
use lore::lands::PEAKS;
use lore::places::{Use, HOUSES};
use lore::tables::DUNGEONS;
use lore::talk::{understand, Goal, Meant};

/// How far off one can speak to somebody, and how far they have to be before it is no use answering.
const NEAR: f32 = 7.0;
const GONE: f32 = 14.0;

fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// The hour as somebody says it who has no clock. `t` is how much of the day has gone since seven in the morning.
fn hour(t: f32) -> String {
    const N: [&str; 12] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven"];
    let h = (t * 24.0 + 7.0).rem_euclid(24.0);
    let (whole, part) = (h as usize, h.fract());
    let (say, h) = if part < 0.17 { ("just past ", whole) } else if part < 0.42 { ("a good quarter past ", whole) } else if part < 0.62 { ("about half past ", whole) } else { ("nearly ", (whole + 1) % 24) };
    let when = match h { 1..=4 => "in the night", 5..=11 => "in the morning", 12..=17 => "in the afternoon", _ => "in the evening" };
    match h {
        0 => format!("{say}midnight"),
        12 => format!("{say}noon"),
        _ => format!("{say}{} {when}", N[h % 12]),
    }
}
/// How far something is, in words somebody uses who has only ever walked there.
fn far(m: f32) -> String {
    if m < 380.0 { format!("about {} steps", (m / 5.0).round() * 5.0) } else { format!("a good {} kilometres", (m / 100.0).round() / 10.0) }
}
impl Play {
    /// Whom one looks straight at, near enough to speak to. Otherwise whoever one could press a key to talk to.
    pub fn looked_at(&self) -> Option<u32> {
        let (me, cam) = (self.men[0].pos, &self.view.cam);
        let dir = (cam.to - cam.eye).norm();
        let l = self.folk.iter().filter(|f| f.c.active && !f.c.dead && !f.hidden() && (f.c.pos - me).len() < NEAR && matches!(f.form, fighter::Form::Person(_)));
        let near = l.filter_map(|f| {
            // somewhere between the belt and the top of the head is as good as in the eyes
            let q = f.c.pos + v3(0., 1.35, 0.) - cam.eye;
            let along = q.dot(dir);
            let off = q - dir * along;
            let off = off.flat().hypot((off.y.abs() - 0.45).max(0.0));
            (along > 0.3 && off < 0.62 && (f.c.pos - me).dot(dir) > -0.2).then_some((off + along * 0.05, f.c.id))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        near.map(|n| n.1).or_else(|| match self.offers[0].as_ref()?.what {
            wilds::Deed::Talk(id) => Some(id),
            _ => None,
        })
    }
    /// Whom one is speaking to: whoever one is talking with on a page, and otherwise whoever one looks at.
    pub fn spoken_to(&self) -> Option<u32> {
        self.host_folk().filter(|f| self.kept_open(f.c.id)).map(|f| f.c.id).or_else(|| self.looked_at())
    }
    /// Whether that is something one says to somebody one has only looked at, or was meant for others who stand around.
    pub fn concerns(&self, id: u32, text: &str) -> bool {
        let places = self.known_places();
        let names: Vec<&str> = places.iter().map(|p| p.0.as_str()).collect();
        let m = understand(text, &names);
        let me = self.men[0].pos;
        let company = self.men.iter().skip(1).any(|f| f.peer.is_some() && (f.pos - me).flat() < 15.0);
        match m {
            Meant::Unheard => false,
            Meant::Yes | Meant::No | Meant::WayUnheard | Meant::Kind | Meant::Rude | Meant::Help => self.kept_open(id) || !company && !matches!(m, Meant::Yes | Meant::No),
            _ => true,
        }
    }
    /// Whether anybody is near who could hear it at all.
    pub fn anybody_hears(&self) -> bool {
        let me = self.men[0].pos;
        self.folk.iter().any(|f| f.c.active && !f.c.dead && !f.hidden() && (f.c.pos - me).len() < NEAR)
    }
    /// They heard that something was said, but not what.
    pub fn misheard(&mut self, id: u32) {
        let t = self.pick(&["Sorry, what was that?", "Say that again? A cart went by.", "Hm? Speak up, dear.", "I heard my name. Or not. Again?"]);
        if let Some(i) = self.folk.iter().position(|f| f.c.id == id) {
            self.folk[i].say(t, 3.2);
        }
    }
    /// Somebody has been spoken to, and answers.
    pub fn spoken(&mut self, id: u32, text: &str) {
        let Some(i) = self.folk.iter().position(|f| f.c.id == id && f.c.active && !f.c.dead) else { return };
        if (self.folk[i].c.pos - self.men[0].pos).len() > GONE || text.trim().is_empty() {
            return;
        }
        let places = self.known_places();
        let names: Vec<&str> = places.iter().map(|p| p.0.as_str()).collect();
        let m = understand(text, &names);
        // what was meant, and not what was said: that is nobody else's business
        put("talk", &format!("{} was asked: {m:?}", self.folk[i].d.name));
        self.turn_to_them(i);
        self.aloud = text.trim().to_string();
        let Some(line) = self.reply(i, m, &places) else { return };
        let d = self.folk[i].d;
        // those with a page of their own answer and go on with what they do
        let more = d.ruler.is_empty() && !(d.keeper && !d.shop.is_empty());
        self.answer_with(if more { Page::Chat(id, line) } else { Page::Said(id, line) });
    }
    /// The names of all places one can ask for, and where they are: those that have always been there, and what players have built.
    fn known_places(&self) -> Vec<(String, f32, f32)> {
        let old = (0..).map(|p| (p, lore::routes::name(p))).take_while(|p| !p.1.is_empty()).map(|(p, n)| { let (x, z) = lore::routes::middle(p); (n.to_string(), x, z) });
        old.chain(lore::estates::towns(&self.s).map(|t| (t.name, t.x, t.z))).collect()
    }
    /// What they say to that, or nothing when another page has opened instead.
    fn reply(&mut self, i: usize, m: Meant, places: &[(String, f32, f32)]) -> Option<String> {
        let id = self.folk[i].c.id;
        let at = self.folk[i].c.pos;
        Some(match m {
            Meant::Hello | Meant::Yes | Meant::No if self.open == Page::None => {
                self.folk[i].play(&clips::NOD, 1.0);
                self.open = self.page_for(i);
                return None;
            }
            Meant::Hello => self.pick(&["Hello again.", "Still here. So are you.", "Yes, hello. What is it?"]).into(),
            Meant::Yes => self.pick(&["Good.", "I thought so."]).into(),
            Meant::No => self.pick(&["Then not.", "Fair enough."]).into(),
            Meant::Bye => {
                let t = self.pick(&["Goodbye, then.", "Safe roads.", "Mind the geese on your way.", "See you around."]);
                self.close();
                self.folk[i].play(&clips::WAVE, 1.0);
                self.folk[i].say(t, 3.0);
                return None;
            }
            Meant::Thanks => {
                self.feel(i, 1.0);
                self.pick(&["You are welcome.", "Nobody thanks me. Say it again.", "It was nothing. Really, it was nothing."]).into()
            }
            Meant::How => {
                self.feel(i, 1.0);
                let q = self.folk[i].mind.quirk;
                format!("{} {q}", self.pick(&["Can’t complain. I do anyway.", "Standing. That is more than my uncle can say.", "Better, now that somebody asks."]))
            }
            Meant::Who => {
                let key = self.folk[i].mind.key.clone();
                self.s.set(&format!("asked.{key}"), 1.0);
                self.who_line(i)
            }
            Meant::News => self.news(i),
            Meant::Joke => {
                self.folk[i].express(face::GLAD, 2.0);
                self.pick(&JOKES).into()
            }
            Meant::Kind => {
                self.feel(i, 3.0);
                self.pick(&["Oh! Well. You too, I suppose.", "Say that again, slowly. I want to remember it.", "Stop it. No, go on."]).into()
            }
            Meant::Rude => {
                let bold = self.folk[i].mind.bold;
                self.feel(i, -14.0 - bold * 8.0);
                let t = if bold > 0.6 { self.pick(&["Say that closer to my face.", "I have been insulted by professionals. That was not it."]) } else { self.pick(&["Well! I never!", "There was no need for that."]) };
                self.answer_with(Page::Said(id, t.into()));
                return None;
            }
            Meant::Opinion(t) => self.opinion(&self.folk[i].mind, minds::topic(t)).into(),
            Meant::Time => format!("It is {}.", hour(self.s.f("clock"))),
            Meant::Weather => {
                let s = &self.sky;
                if s.rain > 0.3 { "It is raining. You may have noticed.".into() } else if s.cold > 0.5 { "Cold. It gets into the soup.".into() } else if s.gust > 6.0 { "Wind. Hold on to your hat, and to small children.".into() } else { "Dry, for now. My knee says it will stay that way, and my knee is a liar.".into() }
            }
            Meant::Here => {
                let (n, x, z) = places.iter().min_by(|a, b| (a.1 - at.x).hypot(a.2 - at.z).total_cmp(&(b.1 - at.x).hypot(b.2 - at.z)))?;
                let (to, d) = (v3(*x, 0., *z), (x - at.x).hypot(z - at.z));
                if d < 130.0 { format!("This is {n}. It was here yesterday as well.") } else { format!("Nowhere much. {n} is the nearest place with a roof: {}, {}.", towards(at, to), far(d)) }
            }
            Meant::Wares => {
                let d = self.folk[i].d;
                if d.keeper && !d.shop.is_empty() {
                    self.open = self.shop_page(d.shop);
                    return None;
                }
                "I am not selling anything. My coat, perhaps. Make me an offer.".into()
            }
            Meant::Help => "Ask me the way somewhere: to a town, the guild, an inn, a smith. Ask for news, or for a joke. Ask who I am, if you have the time.".into(),
            Meant::Way(g) => {
                self.feel(i, 1.0);
                self.way_to(i, g, places)
            }
            Meant::WayUnheard => {
                if self.kept_open(id) {
                    "Where to? I did not catch the name.".into()
                } else {
                    self.open = Page::Ways(id);
                    return None;
                }
            }
            Meant::Unheard => self.pick(&["I heard every word, and understood none.", "Is that a question? Ask me the way somewhere, or for news. I am good at those.", "Hm. Say it with other words."]).into(),
        })
    }
    /// Whether one is in the middle of a talk with them already.
    fn kept_open(&self, id: u32) -> bool {
        matches!(&self.open, Page::Chat(i, _) | Page::Said(i, _) | Page::Ask(i) | Page::View(i, _) | Page::Ways(i) | Page::Gifts(i) if *i == id)
    }
    /// Tells the way, and marks it for whoever asked.
    fn way_to(&mut self, i: usize, g: Goal, places: &[(String, f32, f32)]) -> String {
        let (at, wit, own) = (self.folk[i].c.pos, self.folk[i].mind.wit, self.folk[i].d.shop);
        let near = |l: &mut dyn Iterator<Item = (String, f32, f32, String)>| l.min_by(|a, b| (a.1 - at.x).hypot(a.2 - at.z).total_cmp(&(b.1 - at.x).hypot(b.2 - at.z)));
        // whoever has a shop of that kind: the first kind there is anywhere near counts
        let shop = |kinds: &[&str]| near(&mut PEOPLE.iter().filter(|d| d.keeper && kinds.contains(&d.shop)).map(|d| (crate::world::map::hall_at(d.x, d.z).map_or(if d.sign.is_empty() { d.title } else { d.sign }, |h| h.name).to_string(), d.x, d.z, if d.name.contains(' ') { "You cannot miss it.".to_string() } else { format!("Ask for {}.", d.name) })));
        let house = |what: Use| near(&mut HOUSES.iter().filter(|h| h.what == what).map(|h| (h.name.to_string(), h.x, h.z, if what == Use::Inn { "Pay at the desk, and somebody shows you up.".into() } else { String::new() })));
        let found = match g {
            Goal::Named(n) => places.get(n).map(|p| (p.0.clone(), p.1, p.2, String::new())),
            Goal::Guild => house(Use::Guild),
            Goal::Work => house(Use::Guild).map(|h| (h.0, h.1, h.2, "There is always something on the board. Some of it is even true.".into())),
            Goal::Merchants => house(Use::Merchants),
            Goal::Inn => house(Use::Inn),
            Goal::Smith => shop(&["weapons"]),
            Goal::Armour => shop(&["armour"]),
            Goal::Food => shop(&["bakery", "fruit", "greens", "dairy", "stewpot", "cook", "store"]),
            Goal::Potions => shop(&["potions"]),
            Goal::Tomes => shop(&["tomes"]),
            Goal::Trainer => shop(&["trainer", "master", "lessons"]),
            Goal::Stable => shop(&["stable"]),
            Goal::Arena => shop(&["arena"]),
            Goal::Clothes => shop(&["draper"]),
            Goal::Fish => shop(&["angler"]),
            Goal::Tools => shop(&["store", "pots"]),
            Goal::Dungeon => near(&mut (0..DUNGEONS.len()).map(|d| { let q = self.gate(d).0; (DUNGEONS[d].name.to_string(), q.x, q.z, format!("Rank {}, the Guild says. {}", DUNGEONS[d].rank, DUNGEONS[d].line)) })),
            Goal::Dragon => near(&mut (0..dragon::WYRMS.len()).filter(|w| !self.s.on(&format!("slain.{w}"))).map(|w| { let h = &PEAKS[w]; (dragon::WYRMS[w].name.to_string(), h.x as f32, h.z as f32, "Go up unarmed, if you go up at all.".into()) })),
            Goal::Coach => near(&mut self.w.built.stops.iter().map(|s| ("The coach".to_string(), s.at.x, s.at.z, "Look for the post with a horseshoe. It says when.".into()))),
        };
        let Some((name, x, z, more)) = found else { return "I do not know where that is. Nobody tells me anything.".into() };
        let to = v3(x, 0., z);
        let d = (to - at).flat();
        // a town is large, and everything else is not
        let inside = if matches!(g, Goal::Named(_)) { 90.0 } else { 9.0 };
        if d < inside {
            return if !own.is_empty() && !matches!(g, Goal::Named(_)) { format!("{name}? That is here. That is me.") } else { format!("{name}? You are standing in it.") };
        }
        self.way = Some((x, z, name.clone()));
        let tail = if !more.is_empty() { more } else if d > 700.0 { self.pick(&["Take a coach if you can pay for one. Your feet will thank you.", "It is a long walk. Bring something to eat.", "Keep to the road, and off it if you hear drums."]).into() } else if wit > 0.5 { "Say I sent you. It will not help.".into() } else { "You cannot miss it.".into() };
        format!("{}? {} from here, {}. {tail}", capital(&name), capital(towards(at, to)), far(d))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hour_is_told_the_way_people_say_it() {
        assert_eq!(hour(0.0), "just past seven in the morning");
        assert_eq!(hour(5.5 / 24.0), "about half past noon");
        assert_eq!(hour(11.8 / 24.0), "nearly seven in the evening");
        assert_eq!(hour(17.0 / 24.0 + 0.001), "just past midnight");
        assert_eq!(far(23.0), "about 25 steps");
        assert_eq!(far(1840.0), "a good 1.8 kilometres");
    }
    /// Everything one can ask for is somewhere, everybody answers, and the way is marked.
    #[test]
    fn whoever_is_asked_answers() {
        ink::gl::blind();
        let f = crate::ui::fonts();
        let w = World::new(&f[2], &f[0], &mut |_| {});
        let mut p = Box::new(Play::new(crate::save::Save::fresh("Nobody", "swordsman", "human"), w, std::rc::Rc::new(assets::Assets::new())));
        p.s.set("clock", 0.2);
        p.place(0, 0.0, 20.0);
        for _ in 0..30 {
            p.update(1.0 / 30.0);
        }
        let i = p.folk.iter().position(|f| f.c.active && f.d.shop.is_empty() && f.d.ruler.is_empty() && f.d.elder.is_empty() && f.mind.plain && !f.hidden()).unwrap();
        let id = p.folk[i].c.id;
        let q = p.folk[i].c.pos;
        p.place(0, q.x + 1.4, q.z);
        for (t, mark, says) in [
            ("Where do I find cars run?", "Khazrun", "Khazrun? "), ("Where is the nearest in?", "The Sleeping Griffin", "Pay at the desk"), ("Where do I find the blacksmith?", "Ironheart Arms", "Ask for"), ("Where can I buy food?", "", "steps"),
            ("Where do I find the adventure guild?", "Adventure Guild", "steps"), ("Is there a dungeon near here?", "The Hollow Cellars", "Rank E"), ("Where is the merchant guild?", "Merchant Guild", "steps"), ("Where is the coach?", "The coach", "horseshoe"), ("Are there any dragons near here?", "", "unarmed"),
        ] {
            p.way = None;
            p.spoken(id, t);
            let Page::Chat(who, line) = p.open.clone() else { panic!("{t} opens {:?}", p.open) };
            println!("{t}\n    {line}");
            assert!(who == id && line.contains(says), "{t}: {line}");
            let way = p.way.clone().unwrap_or_else(|| panic!("{t}: no way: {line}"));
            assert!(mark.is_empty() || way.2 == mark, "{t} leads to {}", way.2);
            assert!(p.sheet().is_some());
        }
        for t in ["What time is it?", "Any news?", "Tell me a joke.", "Who are you?", "How are you?", "What do you think about dragons?", "Where am I?", "Thank you", "Help", "gibberish and more of it", "Is it going to rain?"] {
            p.spoken(id, t);
            let Page::Chat(_, l) = &p.open else { panic!("{t}: {:?}", p.open) };
            println!("{t}\n    {l}");
            assert!(l.len() > 3);
        }
        p.spoken(id, "You idiot");
        assert!(matches!(p.open, Page::Said(..)));
        p.spoken(id, "Goodbye");
        assert_eq!(p.open, Page::None);
        p.spoken(id, "Hi!");
        assert!(matches!(p.open, Page::Chat(..)));
        p.close();
        p.spoken(id, "Where is my left sock?");
        assert!(matches!(p.open, Page::Ways(_)));
        // with an open microphone, what makes no sense or was meant for others opens nothing
        p.close();
        assert!(p.concerns(id, "Hello!") && p.concerns(id, "Where is Khazrun?") && !p.concerns(id, "yeah") && !p.concerns(id, "left a bit, no, the other left"));
        p.spoken(id, "Hi!");
        assert!(p.concerns(id, "yeah") && p.spoken_to() == Some(id));
        // somebody who has gone does not answer
        p.close();
        p.place(0, q.x + 60.0, q.z);
        p.spoken(id, "Hi!");
        assert_eq!(p.open, Page::None);
    }
}
