//! What somebody means who says something out loud, or writes it, to one of the people in the world. It goes by known words
//! and by what the names of places sound like: whoever listens has never heard of Khazrun, and writes "cars run".

/// Something one can ask the way to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    /// One of the names that were given, by number.
    Named(usize),
    Guild,
    Merchants,
    Inn,
    Smith,
    Armour,
    Food,
    Potions,
    Tomes,
    Trainer,
    Stable,
    Arena,
    Clothes,
    Fish,
    Tools,
    Dungeon,
    Dragon,
    Coach,
    Work,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meant {
    Hello,
    Bye,
    Thanks,
    /// How they are.
    How,
    /// Who they are.
    Who,
    News,
    Joke,
    /// The way somewhere.
    Way(Goal),
    /// Asked for the way, but to where is anybody's guess.
    WayUnheard,
    /// Where one is.
    Here,
    Time,
    Weather,
    /// What they sell or do.
    Wares,
    Kind,
    Rude,
    /// What they think of something, by the names of the topics there are.
    Opinion(&'static str),
    Help,
    Yes,
    No,
    Unheard,
}

/// Words and what they stand for. The first that is there counts, so the long ones come first.
const GOALS: &[(&str, Goal)] = {
    use Goal::*;
    &[
        ("merchant guild", Merchants), ("merchants guild", Merchants), ("merchant", Merchants), ("adventure guild", Guild), ("adventurers guild", Guild), ("adventurer guild", Guild), ("guild master", Guild), ("guild", Guild),
        ("blacksmith", Smith), ("black smith", Smith), ("weapon smith", Smith), ("armour smith", Armour), ("smith", Smith), ("smithy", Smith), ("weapon", Smith), ("weapons", Smith), ("sword", Smith), ("swords", Smith), ("axe", Smith), ("bow", Smith), ("bows", Smith), ("arrows", Smith), ("staff", Smith), ("dagger", Smith), ("forge", Smith),
        ("armour", Armour), ("armor", Armour), ("shield", Armour), ("helmet", Armour),
        ("food", Food), ("bread", Food), ("eat", Food), ("hungry", Food), ("market", Food), ("meal", Food), ("bakery", Food), ("baker", Food), ("fruit", Food), ("cheese", Food),
        ("potion", Potions), ("potions", Potions), ("alchemist", Potions), ("medicine", Potions), ("healer", Potions), ("cauldron", Potions),
        ("tome", Tomes), ("tomes", Tomes), ("book", Tomes), ("books", Tomes), ("spell", Tomes), ("spells", Tomes), ("scrolls", Tomes),
        ("trainer", Trainer), ("training", Trainer), ("training yard", Trainer), ("teacher", Trainer),
        ("stable", Stable), ("stables", Stable), ("horse", Stable), ("horses", Stable),
        ("arena", Arena), ("duel", Arena),
        ("clothes", Clothes), ("tailor", Clothes), ("draper", Clothes), ("umbrella", Clothes), ("shoes", Clothes), ("cloak", Clothes),
        ("fishing", Fish), ("fisherman", Fish), ("angler", Fish), ("fish", Fish),
        ("pickaxe", Tools), ("tools", Tools), ("tool", Tools), ("general store", Tools), ("store", Tools),
        ("dungeon", Dungeon), ("dungeons", Dungeon), ("crypt", Dungeon),
        ("dragon", Dragon), ("dragons", Dragon),
        ("coach", Coach), ("wagon", Coach), ("carriage", Coach),
        ("tavern", Inn), ("sleep", Inn), ("inn", Inn), ("bed", Inn), ("room", Inn), ("hotel", Inn),
    ]
};
/// Whatever is in here asks for the way to something.
const WAYS: &[&str] = &["where", "way to", "way too", "get to", "get the", "get two", "go to", "how far", "find", "looking for", "looking four", "take me", "lead me", "nearest", "closest", "near here", "nearby", "road to", "direction", "directions", "locate", "reach", "travel to", "path to", "is there a", "is there an"];
const TOPICS: &[(&str, &str)] = &[
    ("dragons", "dragons"), ("dragon", "dragons"), ("elves", "elves"), ("elf", "elves"), ("humans", "humans"), ("human", "humans"), ("beastfolk", "beastfolk"), ("beast folk", "beastfolk"), ("orcs", "orcs"), ("orc", "orcs"),
    ("demons", "demons"), ("demon", "demons"), ("guild", "guild"), ("magic", "magic"), ("mages", "magic"), ("king", "ruler"), ("queen", "ruler"), ("throne", "ruler"), ("weather", "weather"), ("rain", "weather"),
    ("your work", "work"), ("your job", "work"), ("food", "food"), ("arena", "arena"), ("fights", "arena"),
];

/// Only letters and spaces, small, and short forms written out.
fn plain(t: &str) -> String {
    let t = t.to_lowercase().replace(['’', '`'], "'");
    let t = t.replace("where's", "where is").replace("what's", "what is").replace("who's", "who is").replace("how's", "how is").replace("i'm", "i am").replace("there's", "there is").replace("n't", " not");
    let l: String = t.chars().filter(|c| *c != '\'').map(|c| if c.is_alphabetic() { c } else { ' ' }).collect();
    l.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Whether these words stand there, one after another and whole.
fn has(t: &str, words: &str) -> bool {
    t.match_indices(words).any(|(i, _)| (i == 0 || t.as_bytes()[i - 1] == b' ') && t[i + words.len()..].bytes().next().is_none_or(|b| b == b' '))
}
fn any(t: &str, l: &[&str]) -> bool {
    l.iter().any(|w| has(t, w))
}
/// What letters sound like: which group they belong to, and what it costs to leave one out.
fn sounds(t: &str) -> Vec<(u8, f32)> {
    let l: Vec<char> = t.chars().filter(|c| c.is_alphabetic()).collect();
    let mut o: Vec<(u8, f32)> = Vec::new();
    let mut i = 0;
    while i < l.len() {
        let (c, next) = (l[i], l.get(i + 1).copied().unwrap_or(' '));
        let mut push = |s: u8, w: f32| {
            // two of the same are heard as one
            if o.last().is_none_or(|l| l.0 != s) {
                o.push((s, w));
            }
        };
        match (c, next) {
            ('g', 'h') => i += 1,
            ('p', 'h') => {
                push(b'f', 1.0);
                i += 1;
            }
            ('t', 'h') => {
                push(b't', 0.8);
                i += 1;
            }
            ('s' | 'c', 'h') => {
                push(b's', 1.0);
                i += 1;
            }
            ('c', 'e' | 'i') | ('z', _) => push(b's', 1.0),
            ('c' | 'q' | 'k', _) => push(b'k', 1.0),
            ('x', _) => {
                push(b'k', 0.8);
                push(b's', 1.0);
            }
            ('h', _) => push(b'h', 0.3),
            ('a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'å' | 'ä' | 'ö', _) => push(if matches!(c, 'o' | 'u') { b'o' } else { b'e' }, 0.35),
            ('w', _) => push(b'w', 0.6),
            _ => push(c as u8, 1.0),
        }
        i += 1;
    }
    o
}
/// How far two sounds are apart, 0 to 1.
fn apart(a: u8, b: u8) -> f32 {
    const NEAR: [&[u8]; 8] = [b"bp", b"dt", b"gk", b"vf", b"mn", b"sj", b"lr", b"vw"];
    if a == b {
        0.0
    } else if a == b'e' && b == b'o' || a == b'o' && b == b'e' {
        0.12
    } else if NEAR.iter().any(|n| n.contains(&a) && n.contains(&b)) {
        0.4
    } else {
        1.2
    }
}
/// How much something that was heard sounds like a name, 0 to 1.
fn alike(heard: &str, name: &str) -> f32 {
    let (a, b) = (sounds(heard), sounds(name));
    let whole: f32 = b.iter().map(|s| s.1).sum::<f32>().max(a.iter().map(|s| s.1).sum());
    let mut row: Vec<f32> = std::iter::once(0.0).chain(b.iter().scan(0.0, |s, x| { *s += x.1; Some(*s) })).collect();
    for x in &a {
        let mut last = row[0];
        row[0] += x.1;
        for (j, y) in b.iter().enumerate() {
            let v = (row[j + 1] + x.1).min(row[j] + y.1).min(last + apart(x.0, y.0));
            last = std::mem::replace(&mut row[j + 1], v);
        }
    }
    // the first sound is the one people get right
    let first = if a.first().zip(b.first()).is_some_and(|(a, b)| apart(a.0, b.0) > 0.5) { 0.12 } else { 0.0 };
    (1.0 - row[b.len()] / whole.max(0.1) - first).max(0.0)
}
const AROUND: [&str; 44] = ["the", "to", "me", "a", "an", "is", "it", "of", "way", "tell", "you", "do", "i", "how", "get", "where", "find", "can", "for", "and", "or", "in", "at", "near", "here", "there", "far", "which", "what", "are", "take", "know", "please", "from", "am", "looking", "want", "go", "my", "any", "this", "that", "on", "road"];
/// The name that sounds most like something in there, and how much.
fn name(t: &str, names: &[&str]) -> Option<(usize, f32)> {
    let words: Vec<&str> = t.split(' ').collect();
    let mut best: Option<(usize, f32)> = None;
    for (i, n) in names.iter().enumerate() {
        let n = plain(n);
        let short = n.strip_prefix("the ").unwrap_or(&n);
        let long = short.len();
        for from in 0..words.len() {
            for to in from + 1..=(from + 4).min(words.len()) {
                // no name begins or ends with what stands around it
                if AROUND.contains(&words[from]) || AROUND.contains(&words[to - 1]) {
                    continue;
                }
                let w = words[from..to].concat();
                if w.len() * 2 < long || w.len() > long * 2 {
                    continue;
                }
                let k = if w == short.replace(' ', "") { 1.0 } else { alike(&w, short).min(0.99) };
                if best.is_none_or(|b| k > b.1) {
                    best = Some((i, k));
                }
            }
        }
    }
    best
}
/// Says what was meant. `names` are those places one can ask for.
pub fn understand(text: &str, names: &[&str]) -> Meant {
    let t = plain(text);
    if t.is_empty() {
        return Meant::Unheard;
    }
    // an inn sounds like nothing much
    let t = [" nearest in", " closest in", " an in", " the in", " a in", " nearest end", " nearest inn is"].iter().find_map(|e| t.strip_suffix(e).map(|r| format!("{r} the inn"))).unwrap_or(t);
    let t = t.replace("dungeon ear", "dungeon near").replace("gild", "guild").replace("merchant gill", "merchant guild").replace("adventure gill", "adventure guild");
    let way = any(&t, WAYS);
    if any(&t, &["what do you think", "what you think", "do you think", "do you like", "tell me about", "your opinion", "think about", "think of"]) {
        if any(&t, &["about yourself", "about you"]) {
            return Meant::Who;
        }
        if let Some(k) = TOPICS.iter().find(|k| has(&t, k.0)) {
            return Meant::Opinion(k.1);
        }
    }
    let town = name(&t, names);
    if let Some((i, k)) = town {
        if k > if way { 0.66 } else { 0.80 } {
            return Meant::Way(Goal::Named(i));
        }
    }
    if any(&t, &["where am i", "where are we", "what place is this", "what is this place", "what town is this", "which town is this", "what city is this"]) {
        return Meant::Here;
    }
    if any(&t, &["work for me", "any work", "word for me", "a job", "need help", "any quests", "a quest", "quests", "quest board"]) {
        return Meant::Way(Goal::Work);
    }
    let shop = any(&t, &["buy", "sell", "selling", "for sale", "need", "want", "get some"]);
    if any(&t, &["what are you selling", "what do you sell", "what you sell", "you sell", "are you selling", "for sale", "show me your wares", "your wares", "want to buy something", "what are you selling here", "let me see your goods", "want to trade"]) {
        return Meant::Wares;
    }
    if way || shop {
        if let Some(g) = GOALS.iter().find(|g| has(&t, g.0)) {
            return Meant::Way(g.1);
        }
        // almost one of them
        let l: Vec<&str> = GOALS.iter().map(|g| g.0).filter(|g| g.len() > 5).collect();
        let near = name(&t, &l).filter(|n| n.1 > 0.74).and_then(|n| GOALS.iter().find(|g| g.0 == l[n.0]));
        match (town, near) {
            (Some((i, k)), None) if way && k > 0.50 => return Meant::Way(Goal::Named(i)),
            (_, Some(g)) => return Meant::Way(g.1),
            _ => {}
        }
    }
    let l: &[(&[&str], Meant)] = &[
        (&["idiot", "stupid", "ugly", "hate you", "shut up", "fool", "you smell", "you stink", "moron", "get lost", "damn you"], Meant::Rude),
        (&["joke", "make me laugh", "something funny", "tell me a joe", "a yoke"], Meant::Joke),
        (&["news", "any gossip", "gossip", "rumours", "rumors", "what is new", "what is happening", "what is going on", "heard anything"], Meant::News),
        (&["what time", "how late", "the time", "is it late", "time is it"], Meant::Time),
        (&["the weather", "going to rain", "will it rain"], Meant::Weather),
        (&["how are you", "how do you do", "how you doing", "how are you doing", "how is it going", "how is life", "are you today", "you all right", "are you okay", "are you ok"], Meant::How),
        (&["who are you", "your name", "what are you called", "what is your name", "what do you do", "who you are"], Meant::Who),
        (&["goodbye", "good bye", "bye", "farewell", "see you", "good night", "take care", "until next time"], Meant::Bye),
        (&["thank you", "thanks", "thank", "much obliged", "cheers"], Meant::Thanks),
        (&["you are nice", "you are kind", "you look good", "you look nice", "beautiful", "you are lovely", "well done", "i like you", "love you", "lovely day", "nice day", "nice to meet you", "pleased to meet you", "good job"], Meant::Kind),
        (&["help", "help me", "what can you do", "what can i do", "what can i ask", "what should i do", "what do i do"], Meant::Help),
        (&["hello", "hi", "hey", "good morning", "good evening", "good day", "good afternoon", "greetings", "howdy", "hallo", "hej", "hail", "hi there", "morning"], Meant::Hello),
        (&["yes", "yeah", "sure", "of course", "okay", "ok"], Meant::Yes),
        (&["no", "nope", "never"], Meant::No),
        (&["weather", "rain"], Meant::Weather),
        (&["time"], Meant::Time),
    ];
    if let Some(m) = l.iter().find(|m| any(&t, m.0)) {
        return m.1;
    }
    if way {
        return Meant::WayUnheard;
    }
    // a word for itself is a question as well: "Blacksmith?"
    match GOALS.iter().find(|g| has(&t, g.0)) {
        Some(g) if t.split(' ').count() <= 3 => Meant::Way(g.1),
        _ => match town {
            Some((i, k)) if k > 0.62 && t.split(' ').count() <= 3 => Meant::Way(Goal::Named(i)),
            _ => Meant::Unheard,
        },
    }
}
/// What stands in front of what is heard, so that whoever listens knows what people here talk about, and what the places
/// around here are called: the nearest first.
pub fn hint(names: &[&str]) -> String {
    let n = |i: usize| names.get(i).copied().unwrap_or("Lightholm").replace('’', "'");
    let mut t = format!(" Where do I find {}? How do I get to {}? Which way to {}, {} or {}? Where is {}, {} and {}?", n(0), n(1), n(2), n(3), n(4), n(5), n(6), n(7));
    if names.len() > 8 {
        t += &format!(" {}.", names[8..].iter().map(|n| n.replace('’', "'")).collect::<Vec<_>>().join(", "));
    }
    t + " Where is the nearest inn? Where do I find the blacksmith? Is there a dungeon near here? What are you selling? What time is it? Any news? Tell me a joke. Who are you?"
}

#[cfg(test)]
mod tests {
    use super::*;
    use Goal::*;
    use Meant::*;

    fn names() -> Vec<&'static str> {
        (0..).map(crate::routes::name).take_while(|n| !n.is_empty()).collect()
    }
    fn to(n: &str) -> Meant {
        Way(Named(names().iter().position(|p| *p == n).unwrap()))
    }
    #[test]
    fn everyday_words_are_understood() {
        for (t, m) in [
            ("Hi!", Hello), ("hi", Hello), ("Hello there.", Hello), ("Good morning.", Hello), ("Goodbye!", Bye), ("Thank you very much.", Thanks), ("Who are you?", Who), ("How are you today?", How),
            ("Where can I find the adventure guild?", Way(Guild)), ("Where do I find the Adventurers' Guild?", Way(Guild)), ("I am looking for the merchant guild.", Way(Merchants)), ("Where is the nearest inn?", Way(Inn)), ("Where can I sleep tonight?", Way(Inn)),
            ("Where do I find the blacksmith?", Way(Smith)), ("Where can I buy a sword?", Way(Smith)), ("Where can I buy food?", Way(Food)), ("Is there a dungeon near here?", Way(Dungeon)), ("Where is the stable?", Way(Stable)), ("Blacksmith?", Way(Smith)),
            ("What are you selling?", Wares), ("Do you have any work for me?", Way(Work)), ("Is there any news?", News), ("Tell me a joke.", Joke), ("What time is it?", Time), ("What do you think about dragons?", Opinion("dragons")), ("What do you think of the king?", Opinion("ruler")),
            ("Tell me about yourself", Who), ("You idiot!", Rude), ("Where am I?", Here), ("", Unheard), ("the quick brown fox", Unheard), ("Where is my left sock?", WayUnheard), ("I need potions", Way(Potions)),
        ] {
            assert_eq!(understand(t, &names()), m, "{t}");
        }
        for n in names() {
            for t in ["Where do I find {}?", "How do I get to {}?", "where's {}", "{}?"] {
                let t = t.replace("{}", n);
                assert_eq!(understand(&t, &names()), to(n), "{t}");
            }
        }
    }
    /// What the server's ears really wrote down when people with all kinds of voices said these things.
    #[test]
    fn what_was_misheard_is_understood_all_the_same() {
        let mut wrong = Vec::new();
        for (t, m) in [
            ("Where do I find Lighll?", to("Lightholm")), ("Where do I find Light Home?", to("Lightholm")), ("Where do I find late home?", to("Lightholm")),
            ("How I get the Khaz Run.", to("Khazrun")), ("How do I get to cars run?", to("Khazrun")), ("How I get the cars run.", to("Khazrun")), ("Which way to Sylv Anor, which", to("Sylvanor")), ("Which way to Sylv Anne,", to("Sylvanor")), ("Which way to Sylvan?", to("Sylvanor")),
            ("Any tell me the way to Goose Gate?", to("Goosegate")), ("Can you tell me the way to gooscape?", to("Goosegate")), ("Where is Bally Cross.", to("Barley Cross")), ("You know what Thornfang is?", to("Thornfang")), ("Where is Lun Earth?", to("Lunareth")),
            ("Take me to Winter Mirror.", to("Wintermere")), ("How far is it to whip you hollow?", to("Whitby Hollow")), ("How far is it to would be hallow.", to("Whitby Hollow")), ("How I get to lastly keep.", to("Lastlight Keep")), ("How do I get to last like, keep", to("Lastlight Keep")),
            ("Where is the nearest in?", Way(Inn)), ("I am looking for the merchant gill.", Way(Merchants)), ("Do you have any word for me?", Way(Work)), ("Goodbye Goodbye", Bye), ("Or you today.", Unheard), ("Is there a dungeon here here?", Way(Dungeon)),
            ("Tell me the joke.", Joke), ("Hello there. Where do I find Light Home?", to("Lightholm")),
        ] {
            let got = understand(t, &names());
            if got != m {
                wrong.push(format!("{t} {got:?} and not {m:?}, {:?}", name(&plain(t), &names()).map(|n| (names()[n.0], n.1))));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
