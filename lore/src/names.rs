//! Names for what people found themselves. Two families who build beside each other have begun a town, and it gets a name
//! made of theirs and of the ground it lies on, as towns have always got theirs. A land with several of them is named after
//! its towns.

/// What the ground is like where a town lies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lie {
    Valley,
    Hill,
    Water,
    Coast,
    Wood,
    Plain,
    Snow,
    Savanna,
    Elven,
}
fn endings(l: Lie) -> &'static [&'static str] {
    match l {
        Lie::Valley => &["dale", "den", "combe", "vale", "garth"],
        Lie::Hill => &["ridge", "fell", "hill", "tor", "crest"],
        Lie::Water => &["ford", "mere", "brook", "wick", "water"],
        Lie::Coast => &["haven", "ness", "bay", "strand", "wick"],
        Lie::Wood => &["wood", "holt", "hurst", "shaw", "grove"],
        Lie::Plain => &["field", "stead", "ley", "ton", "by"],
        Lie::Snow => &["stead", "fell", "mark", "heim", "gard"],
        Lie::Savanna => &["march", "well", "reach", "stead", "gate"],
        Lie::Elven => &["mere", "lin", "wen", "dell", "bourne"],
    }
}
/// Family names that end like this are half a place already, and two of them make a whole one: Lind and Holm, Lindholm.
const PLACES: [&str; 34] = [
    "berg", "holm", "dahl", "dal", "lund", "vik", "wik", "borg", "burg", "stad", "ford", "wood", "field", "hill", "dale", "brook", "well", "stone", "ström", "strom", "gren", "gård", "gard", "mark", "man", "ley", "by", "land", "ness", "fors", "sjö", "skog",
    "kvist", "bridge",
];
/// Whose names nobody builds under here.
const NEVER: [&str; 14] = ["hitler", "himmler", "goebbels", "göring", "goering", "mengele", "eichmann", "heydrich", "nazi", "quisling", "breivik", "führer", "fuhrer", "swastika"];

fn vowel(c: char) -> bool {
    "aeiouyåäöéèáíóúæø".contains(c.to_ascii_lowercase()) || "ÅÄÖÆØ".contains(c)
}
/// How a family is called: letters only, one word, and the first of them large. Nothing if that is no name.
pub fn family(t: &str) -> Option<String> {
    let l: String = t.trim().chars().filter(|c| c.is_alphabetic() || matches!(c, '-' | '\'' | '’')).take(16).collect();
    let low = l.to_lowercase();
    if l.chars().filter(|c| c.is_alphabetic()).count() < 2 || !low.chars().any(vowel) || NEVER.iter().any(|n| low.contains(n)) || t.trim().chars().any(char::is_whitespace) {
        return None;
    }
    Some(proper(&low))
}
fn proper(t: &str) -> String {
    let mut up = true;
    t.chars().map(|c| {
        let q = if up { c.to_uppercase().next().unwrap_or(c) } else { c };
        up = c == '-';
        q
    }).collect()
}
/// What is left of a name when whose child somebody is, and what they work with, is taken off.
fn root(t: &str) -> String {
    let low: String = t.to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
    let mut r = low.clone();
    for e in ["sdotter", "dotter", "sson", "sen", "son", "mann", "smith", "ström", "qvist", "ez", "ov", "s"] {
        if let Some(q) = low.strip_suffix(e).filter(|q| q.chars().count() >= 3 && q.chars().any(vowel)) {
            r = q.to_string();
            break;
        }
    }
    // one of two letters that are the same, and no vowel at the end, or nothing can be put after it
    let mut l: Vec<char> = r.chars().collect();
    while l.len() > 3 && (vowel(l[l.len() - 1]) || l[l.len() - 1] == l[l.len() - 2]) {
        l.pop();
    }
    l.into_iter().collect()
}
fn syllables(t: &str) -> usize {
    let l: Vec<bool> = t.chars().map(vowel).collect();
    let n = (0..l.len()).filter(|i| l[*i] && (*i == 0 || !l[*i - 1])).count();
    // an e at the end is silent
    if n > 1 && t.ends_with('e') && l.len() > 2 && !l[l.len() - 2] { n - 1 } else { n }
}
/// How hard it is to say, and how little it looks like a name. The least is the best.
fn clumsy(a: &str, b: &str) -> f32 {
    let t = format!("{a}{b}").to_lowercase();
    let l: Vec<char> = t.chars().collect();
    let n = l.len();
    let mut v = 0.0;
    v += (n as f32 - 8.0).max(0.0) * 0.8 + (5.0 - n as f32).max(0.0) * 1.2;
    v += match syllables(&t) { 2 => 0.0, 3 => 0.8, 1 => 1.5, k => k as f32 };
    // the longest run of the same kind of letters
    let mut run = 1;
    for i in 1..n {
        run = if vowel(l[i]) == vowel(l[i - 1]) { run + 1 } else { 1 };
        let most = if vowel(l[i]) { 2 } else { 3 };
        if run > most { v += 1.6; }
        if i > 1 && l[i] == l[i - 1] && l[i] == l[i - 2] { v += 6.0; }
    }
    // the same sound on both sides of where it is put together
    let (x, y) = (a.chars().last().unwrap_or(' '), b.chars().next().unwrap_or(' '));
    if x == y { v += 1.4; }
    if !vowel(x) && "hwr".contains(y) && "hwrtsc".contains(x) { v += 1.0; }
    if b.len() > 2 && a.ends_with(&b[..b.char_indices().nth(2).map_or(b.len(), |c| c.0)]) { v += 3.0; }
    if a == b { v += 9.0; }
    v
}
/// The same for the same, and something else for everything else.
fn dice(t: &str, seed: u32) -> f32 {
    let h = t.bytes().fold(2166136261u32 ^ seed.wrapping_mul(2654435761), |h, b| (h ^ b as u32).wrapping_mul(16777619));
    (h >> 8) as f32 / (1u32 << 24) as f32
}
/// A name for a town of those families, who came in that order, on such ground. `taken` are the names there are already.
pub fn town(families: &[&str], lie: Lie, seed: u32, taken: &[&str]) -> String {
    let roots: Vec<String> = families.iter().map(|f| root(f)).filter(|r| r.chars().count() >= 2).collect();
    let mut l: Vec<(f32, String)> = Vec::new();
    for (i, a) in roots.iter().enumerate().take(6) {
        // whoever came first has the best right to it
        let late = i as f32 * 0.35;
        for (k, e) in endings(lie).iter().enumerate() {
            l.push((clumsy(a, e) + late + k as f32 * 0.1 + 0.9, format!("{a}{e}")));
        }
        for (j, b) in roots.iter().enumerate().take(6) {
            if i != j {
                let half = PLACES.iter().any(|p| b.ends_with(p)) as u32 as f32;
                l.push((clumsy(a, b) + late * 0.5 + if half > 0.0 { -0.6 } else { 1.9 }, format!("{a}{b}")));
            }
        }
    }
    let free = |t: &str| !taken.iter().any(|q| q.eq_ignore_ascii_case(t));
    l.retain(|q| free(&q.1));
    l.sort_by(|a, b| (a.0 + dice(&a.1, seed) * 0.8).total_cmp(&(b.0 + dice(&b.1, seed) * 0.8)));
    l.into_iter().next().map_or_else(|| proper(&format!("new{}", endings(lie)[seed as usize % 5])), |q| proper(&q.1))
}
/// The first sound of a name, up to where the next one begins.
fn onset(t: &str) -> String {
    let l: Vec<char> = t.to_lowercase().chars().collect();
    let v = l.iter().position(|c| vowel(*c)).unwrap_or(0);
    let mut e = v + 1;
    while e < l.len() && vowel(l[e]) { e += 1; }
    // one consonant closes it, and a second goes along if it belongs there
    if e < l.len() { e += 1; }
    if e < l.len() && matches!((l[e - 1], l[e]), ('n', 'd') | ('r', 'g') | ('l', 'd') | ('r', 'n') | ('s', 't') | ('c', 'k') | ('l', 'm') | ('r', 'd') | ('s', 'k') | ('n', 'g')) { e += 1; }
    l[..e].iter().collect()
}
/// A name for a land with those towns in it, the oldest first.
pub fn land(towns: &[&str], seed: u32, taken: &[&str]) -> String {
    let l: Vec<String> = towns.iter().take(5).map(|t| onset(t)).collect();
    let mut all: Vec<(f32, String)> = Vec::new();
    for (i, a) in l.iter().enumerate() {
        for (k, e) in ["mark", "land", "ria", "heim", "shire", "wold", "ia"].iter().enumerate() {
            all.push((clumsy(a, e) + i as f32 * 0.5 + k as f32 * 0.12 + 0.6, format!("{a}{e}")));
            for (j, b) in l.iter().enumerate().filter(|b| b.0 != i) {
                // a sound out of each of two towns
                let two = format!("{a}{b}");
                if syllables(&two) <= 2 && e.len() < 5 {
                    all.push((clumsy(&two, e) + (i + j) as f32 * 0.25 + k as f32 * 0.12, format!("{two}{e}")));
                }
            }
        }
    }
    all.retain(|q| !taken.iter().any(|t| t.eq_ignore_ascii_case(&q.1)));
    all.sort_by(|a, b| (a.0 + dice(&a.1, seed) * 0.9).total_cmp(&(b.0 + dice(&b.1, seed) * 0.9)));
    all.into_iter().next().map_or_else(|| "Newmark".into(), |q| proper(&q.1))
}

#[cfg(test)]
mod told {
    use super::*;
    #[test]
    fn a_family_has_a_name_and_not_just_anything() {
        assert_eq!(family(" lindström ").as_deref(), Some("Lindström"));
        assert_eq!(family("von-berg").as_deref(), Some("Von-Berg"));
        for t in ["", "x", "bcd", "12", "two words", "Hitler", "a"] { assert!(family(t).is_none(), "{t}"); }
        assert_eq!(family("Berg<script>").as_deref(), Some("Bergscript"));
    }
    #[test]
    fn towns_sound_like_towns() {
        let who = [["Lind", "Holm"], ["Andersson", "Berg"], ["Krille", "Smith"], ["Oakes", "Marlow"], ["Svensson", "Karlsson"], ["Ek", "Ask"], ["Blackwood", "Tanner"], ["Å", "Öberg"]];
        for (i, w) in who.iter().enumerate() {
            let l: Vec<String> = [Lie::Valley, Lie::Hill, Lie::Water, Lie::Coast, Lie::Wood, Lie::Plain, Lie::Snow, Lie::Savanna, Lie::Elven].into_iter().map(|q| town(w, q, i as u32, &[])).collect();
            println!("{w:?}: {l:?}");
            for t in &l {
                assert!((4..=14).contains(&t.chars().count()) && t.chars().next().unwrap().is_uppercase() && syllables(t) <= 4, "{t}");
            }
        }
        assert_eq!(town(&["Lind", "Holm"], Lie::Valley, 1, &[]), town(&["Lind", "Holm"], Lie::Valley, 1, &[]));
        let one = town(&["Lind", "Holm"], Lie::Valley, 1, &[]);
        assert_ne!(town(&["Lind", "Holm"], Lie::Valley, 1, &[&one]), one, "there is one of that name already");
    }
    #[test]
    fn a_land_is_named_after_its_towns() {
        for (i, w) in [["Lindholm", "Bergdale", "Askford"], ["Krillstead", "Oakhaven", "Marridge"], ["Andfell", "Tannerwood", "Ekby"]].iter().enumerate() {
            let t = land(w, i as u32, &[]);
            println!("{w:?}: {t}");
            assert!((5..=12).contains(&t.chars().count()) && syllables(&t) <= 4, "{t}");
        }
    }
}
