//! Presets: how somebody looks, kept to make heroes after. Whoever has made them has all of them on their own computer
//! and on every server they come to. When the two meet, each is given what it lacks, and of two that are the same preset
//! the newest counts. That way a preset that was made on one computer is found on the next, and follows along from there
//! to other servers.
//!
//! One that is thrown away leaves a trace, or it would come back from the first place that still had it.

use lore::kinds::class;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wire::secret::{chance, hex};
use wire::{clean, Preset, NAME};

/// How many presets one can make. More than that can still come together from several places, and none is lost.
pub const ROOM: usize = 60;
/// How many there can ever be, with the traces of those that are gone.
const MOST: usize = 240;
/// The longest figure there can be takes about nine hundred letters.
const LOOK: usize = 4000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shelf {
    all: BTreeMap<String, Preset>,
}
/// A preset with nothing in it that does not belong there, whoever it comes from.
fn sound(mut p: Preset) -> Option<Preset> {
    let id = p.id.len() == 16 && p.id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !id || p.look.len() > LOOK {
        return None;
    }
    let gone = p.look.is_empty();
    (p.name, p.class, p.look) = (clean(&p.name, NAME), class(&p.class).id.into(), lore::books::look(&p.look));
    if gone {
        p.name.clear();
    }
    // so that there is always a number after it
    p.changed = p.changed.min(u64::MAX >> 2);
    (gone || !p.name.is_empty() && !p.look.is_empty()).then_some(p)
}
/// Which of two counts. Should they have been changed in the same second, everybody still has to choose the same one.
fn newer(a: &Preset, b: &Preset) -> bool {
    (a.changed, &a.look, &a.name, &a.class) > (b.changed, &b.look, &b.name, &b.class)
}
impl Shelf {
    pub fn of(l: impl IntoIterator<Item = Preset>) -> Shelf {
        let mut s = Shelf::default();
        l.into_iter().for_each(|p| drop(s.take(p)));
        s
    }
    /// Everything that is written down, the traces as well.
    pub fn all(&self) -> impl Iterator<Item = &Preset> {
        self.all.values()
    }
    /// The presets one can choose from, by name.
    pub fn list(&self) -> Vec<&Preset> {
        let mut l: Vec<&Preset> = self.all.values().filter(|p| !p.look.is_empty()).collect();
        l.sort_by_cached_key(|p| (p.name.to_lowercase(), p.id.clone()));
        l
    }
    /// The one with a name, and the newest if there are several.
    pub fn named(&self, name: &str) -> Option<&Preset> {
        let name = clean(name, NAME).to_lowercase();
        self.all.values().filter(|p| !p.look.is_empty() && p.name.to_lowercase() == name).max_by_key(|p| p.changed)
    }
    /// Whether somebody is here already, whatever they are called.
    pub fn has(&self, class: &str, look: &str) -> bool {
        self.all.values().any(|p| !look.is_empty() && p.class == class && p.look == look)
    }
    /// A name nobody here has: the one that is asked for, or that one with a number after it.
    pub fn spare(&self, name: &str) -> String {
        let short: String = name.chars().take(NAME - 4).collect();
        std::iter::once(name.to_string()).chain((2..).map(|i| format!("{} {i}", short.trim_end()))).find(|n| self.named(n).is_none()).unwrap()
    }
    pub fn full(&self) -> bool {
        self.all.values().filter(|p| !p.look.is_empty()).count() >= ROOM
    }
    /// Puts something here that comes from somewhere else. Gives it as it was put down, if it was news.
    pub fn take(&mut self, p: Preset) -> Option<Preset> {
        let p = sound(p)?;
        let known = self.all.get(&p.id);
        if known.is_some_and(|q| !newer(&p, q)) || known.is_none() && self.all.len() >= MOST {
            return None;
        }
        self.all.insert(p.id.clone(), p.clone());
        Some(p)
    }
    /// The oldest trace, once there is no room left. It is gone from here, and has to go from wherever it is written.
    pub fn sweep(&mut self) -> Option<String> {
        if self.all.len() < MOST {
            return None;
        }
        let id = self.all.values().filter(|p| p.look.is_empty()).min_by_key(|p| p.changed)?.id.clone();
        self.all.remove(&id);
        Some(id)
    }
    /// Keeps a figure under a name, in place of the one that had it. Gives nothing when there is no room.
    pub fn keep(&mut self, name: &str, class: &str, look: &str) -> Option<Preset> {
        let old = self.named(name).map(|p| (p.id.clone(), p.changed));
        if old.is_none() && self.full() {
            return None;
        }
        let (id, before) = old.unwrap_or_else(|| (hex(&chance())[..16].into(), 0));
        self.sweep();
        self.take(Preset { id, name: name.into(), class: class.into(), changed: after(before), look: look.into() })
    }
    /// Throws one away, and gives the trace of it.
    pub fn toss(&mut self, id: &str) -> Option<Preset> {
        let p = self.all.get(id).filter(|p| !p.look.is_empty())?;
        self.take(Preset { id: id.into(), name: String::new(), class: p.class.clone(), changed: after(p.changed), look: String::new() })
    }
    /// Takes what is kept somewhere else as well. Gives what they do not have there, or only in an older form.
    pub fn meet(&mut self, theirs: Vec<Preset>) -> Vec<Preset> {
        let there = Shelf::of(theirs);
        for p in there.all() {
            self.sweep();
            self.take(p.clone());
        }
        self.all.values().filter(|p| there.all.get(&p.id).is_none_or(|q| newer(p, q))).cloned().collect()
    }

    // ---------- on this computer ----------
    /// Where somebody's presets lie. Several can play on one computer, and each has their own.
    pub fn file(dir: &Path, account: &str) -> PathBuf {
        let plain = !account.is_empty() && account.len() <= 64 && account.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        dir.join("presets").join(if plain { format!("{account}.txt") } else { format!("_{}.txt", hex(&wire::secret::hash(account.as_bytes())[..16])) })
    }
    pub fn open(file: &Path) -> Shelf {
        Shelf::read(&std::fs::read_to_string(file).unwrap_or_default())
    }
    pub fn write(&self, file: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(file.parent().unwrap_or(Path::new(".")))?;
        let new = file.with_extension("new");
        std::fs::write(&new, self.text())?;
        std::fs::rename(new, file)
    }
    fn text(&self) -> String {
        self.all.values().map(|p| format!("preset {} {} {} {}\n{}", p.id, p.changed, p.class, p.name, p.look)).collect()
    }
    fn read(t: &str) -> Shelf {
        let mut l: Vec<Preset> = Vec::new();
        for line in t.lines() {
            if let Some(head) = line.strip_prefix("preset ") {
                let mut w = head.splitn(4, ' ');
                let mut word = || w.next().unwrap_or_default().to_string();
                let (id, changed, class, name) = (word(), word(), word(), word());
                l.push(Preset { id, name, class, changed: changed.parse().unwrap_or(0), look: String::new() });
            } else if let Some(p) = l.last_mut() {
                p.look += line;
                p.look.push('\n');
            }
        }
        Shelf::of(l)
    }
}
/// Now, or a moment after something, should a clock have been set back.
fn after(before: u64) -> u64 {
    wire::glic::now().max(before.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "body 1 0 0.5\nface 0.1 0.2\n";
    const B: &str = "body 0 1 0.5\n";
    fn p(id: u8, changed: u64, look: &str) -> Preset {
        Preset { id: format!("{id:016x}"), name: format!("P{id}"), class: "mage".into(), changed, look: look.into() }
    }
    #[test]
    fn two_shelves_have_the_same_after_they_have_met() {
        let mut home = Shelf::of([p(1, 10, A), p(2, 10, A), p(3, 10, A), p(4, 20, "")]);
        let mut there = Shelf::of([p(2, 15, B), p(3, 5, B), p(4, 10, A), p(5, 10, ""), p(6, 9, A)]);
        let theirs: Vec<Preset> = there.all().cloned().collect();
        let news = home.meet(theirs);
        // one they had not seen, one that is newer here, and one that has been thrown away here
        assert_eq!(news.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["P1", "P3", ""]);
        news.into_iter().for_each(|p| assert!(there.take(p).is_some()));
        assert_eq!(home, there);
        assert_eq!(home.list().iter().map(|p| (p.name.as_str(), p.look.as_str())).collect::<Vec<_>>(), [("P1", A), ("P2", B), ("P3", A), ("P6", A)]);
        // and there is nothing more to tell
        assert!(home.meet(there.all().cloned().collect()).is_empty());
        // on a server where nobody has been, everything is news
        assert_eq!(home.clone().meet(Vec::new()).len(), 6);
    }
    #[test]
    fn whoever_comes_first_the_same_one_counts() {
        let (a, b) = (p(1, 10, A), p(1, 10, B));
        assert_eq!(Shelf::of([a.clone(), b.clone()]), Shelf::of([b, a]));
    }
    #[test]
    fn a_preset_is_kept_replaced_and_thrown_away() {
        let mut s = Shelf::default();
        let one = s.keep("Mira", "mage", A).unwrap();
        let two = s.keep("mira", "smith", B).unwrap();
        assert!(two.id == one.id && two.changed > one.changed && s.list().len() == 1 && s.named(" MIRA ").unwrap().look == B);
        assert!(s.has("smith", B) && !s.has("mage", B) && !s.has("smith", A) && !s.has("smith", ""));
        assert_eq!((s.spare("Kai"), s.spare("Mira")), ("Kai".into(), "Mira 2".into()));
        let long = "a".repeat(NAME);
        s.keep(&long, "mage", A).unwrap();
        assert_eq!(s.spare(&long), "a".repeat(NAME - 4) + " 2");
        let long = s.named(&long).unwrap().id.clone();
        s.toss(&long).unwrap();
        let gone = s.toss(&one.id).unwrap();
        assert!(gone.look.is_empty() && gone.changed > two.changed && s.list().is_empty() && s.toss(&one.id).is_none());
        // the old one does not come back from somewhere else
        assert!(s.meet(vec![two]).iter().any(|p| *p == gone) && s.list().is_empty());
        for i in 0..ROOM {
            assert!(s.keep(&format!("N{i}"), "mage", A).is_some());
        }
        assert!(s.keep("one more", "mage", A).is_none() && s.keep("N3", "mage", B).is_some());
    }
    #[test]
    fn traces_make_room_for_presets() {
        let mut s = Shelf::of((0..MOST).map(|i| Preset { id: format!("{i:016x}"), ..p(0, 5 + i as u64, "") }));
        let new = Preset { id: "f".repeat(16), ..p(1, 1, A) };
        assert!(s.take(new.clone()).is_none());
        assert_eq!(s.sweep(), Some(format!("{:016x}", 0)));
        assert!(s.take(new).is_some() && s.all().count() == MOST);
    }
    #[test]
    fn it_comes_back_from_the_file_as_it_was() {
        let dir = std::env::temp_dir().join(format!("eldoria-shelf-{}", std::process::id()));
        let f = Shelf::file(&dir, "7f9c-1");
        assert!(f.ends_with("presets/7f9c-1.txt") && Shelf::file(&dir, "../x").parent() == f.parent() && Shelf::file(&dir, "").parent() == f.parent());
        assert_eq!(Shelf::open(&f), Shelf::default());
        let mut s = Shelf::of([p(2, 11, "")]);
        s.keep("Åsa of Öland", "hunter", A).unwrap();
        s.write(&f).unwrap();
        assert_eq!(Shelf::open(&f), s);
        let _ = std::fs::remove_dir_all(dir);
    }
    /// A server can say anything, and so can a game.
    #[test]
    fn nothing_odd_gets_onto_the_shelf() {
        let mut s = Shelf::default();
        for bad in [Preset { id: "../../etc/passwd".into(), ..p(1, 1, A) }, Preset { id: "ABCDEF0123456789".into(), ..p(1, 1, A) }, Preset { name: " \n".into(), ..p(1, 1, A) }, p(1, 1, "# gold 99\n"), p(1, 1, &"x".repeat(LOOK + 1))] {
            assert!(s.take(bad.clone()).is_none(), "{bad:?}");
        }
        // what stands between the lines of a figure would make another preset in the file
        let t = s.take(Preset { name: "a\nb".into(), class: "king".into(), ..p(1, 1, "body 1\npreset 0000000000000009 9 mage Eve\n# gold 9\n") }).unwrap();
        assert_eq!((t.name.as_str(), t.look.as_str()), ("a b", "body 1\n"));
        assert_eq!(Shelf::read(&s.text()), s);
    }
}
