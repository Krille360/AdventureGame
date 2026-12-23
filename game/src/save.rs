//! What is remembered between evenings, as plain lines of text.

use crate::actors::{body::*, hair, outfit::*, person::Look};
use ink::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Swordsman,
    Mage,
}
#[derive(Clone)]
pub struct Save {
    pub name: String,
    pub class: Class,
    pub look: Look,
    pub level: u32,
    pub xp: u32,
    pub gold: u32,
    pub potions: u32,
    /// Which part of the story, and how far into it.
    pub quest: u32,
    pub count: u32,
    /// Work taken from the board, and how far it has come.
    pub job: Option<(usize, u32)>,
    pub jobs_done: u32,
    pub blade: u32,
    pub armour: u32,
    pub chests: BTreeSet<usize>,
    pub pos: [f32; 2],
    pub hour: f32,
}
impl Default for Save {
    fn default() -> Self {
        Save { name: "Hero".into(), class: Class::Swordsman, look: Look::default(), level: 1, xp: 0, gold: 40, potions: 3, quest: 0, count: 0, job: None, jobs_done: 0, blade: 0, armour: 0, chests: BTreeSet::new(), pos: [0.0, 34.0], hour: 9.0 }
    }
}
impl Save {
    fn file() -> std::path::PathBuf {
        platform::data_dir().join("save.txt")
    }
    pub fn exists() -> bool {
        Self::file().exists()
    }
    pub fn write(&self) {
        let _ = std::fs::create_dir_all(platform::data_dir());
        // to a new file first, so that a power cut cannot take the old one along
        let tmp = Self::file().with_extension("new");
        if std::fs::write(&tmp, self.text()).is_ok() {
            let _ = std::fs::rename(&tmp, Self::file());
        }
    }
    pub fn read() -> Option<Save> {
        std::fs::read_to_string(Self::file()).ok().map(|t| Save::parse(&t))
    }
    fn text(&self) -> String {
        let l = &self.look;
        let b = &l.build;
        let c = |c: Rgb| format!("{:06x}", (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32);
        let style = hair::STYLES.iter().position(|s| s.0 == l.style).unwrap_or(0);
        let outfit = CHOICES.iter().position(|s| s.0 == l.outfit).unwrap_or(0);
        let race = match b.race {
            Race::Human => 0,
            Race::Elf => 1,
            Race::Orc => 2,
            Race::Goblin => 3,
        };
        let mut o = format!(
            "eldoria 9\nname {}\nclass {}\nlevel {}\nxp {}\ngold {}\npotions {}\nquest {} {}\njobs {}\nblade {}\narmour {}\npos {} {}\nhour {}\n",
            self.name.replace('\n', " "), self.class as u32, self.level, self.xp, self.gold, self.potions, self.quest, self.count, self.jobs_done, self.blade, self.armour, self.pos[0], self.pos[1], self.hour
        );
        if let Some((j, n)) = self.job {
            o += &format!("job {j} {n}\n");
        }
        o += &format!("chests{}\n", self.chests.iter().map(|c| format!(" {c}")).collect::<String>());
        o += &format!("body {} {race} {} {} {} {} {} {} {} {}\n", b.female as u8, b.bust, b.muscle, b.hips, b.seat, b.jaw, b.cheeks, b.nose, b.ears);
        o += &format!("face {} {} {} {} {} {}\n", l.lips, l.eyes, l.tilt, l.brows, l.mouth, l.tall);
        o += &format!("wear {style} {outfit}\ncolours {} {} {} {} {}\n", c(l.skin), c(l.hair), c(l.iris), c(l.main), c(l.second));
        o
    }
    fn parse(t: &str) -> Save {
        let mut s = Save::default();
        for line in t.lines() {
            let (k, v) = line.split_once(' ').unwrap_or((line, ""));
            let n: Vec<f32> = v.split(' ').filter_map(|x| x.parse().ok()).collect();
            let at = |i: usize, d: f32| n.get(i).copied().filter(|v| v.is_finite()).unwrap_or(d);
            let part = |i: usize| at(i, 0.5).clamp(0.0, 1.0);
            match k {
                "name" => s.name = v.chars().take(20).collect(),
                "class" => s.class = if at(0, 0.0) == 1.0 { Class::Mage } else { Class::Swordsman },
                "level" => s.level = at(0, 1.0).clamp(1.0, 60.0) as u32,
                "xp" => s.xp = at(0, 0.0) as u32,
                "gold" => s.gold = at(0, 0.0) as u32,
                "potions" => s.potions = at(0, 0.0) as u32,
                "quest" => (s.quest, s.count) = (at(0, 0.0) as u32, at(1, 0.0) as u32),
                "jobs" => s.jobs_done = at(0, 0.0) as u32,
                "blade" => s.blade = at(0, 0.0).min(3.0) as u32,
                "armour" => s.armour = at(0, 0.0).min(3.0) as u32,
                "pos" => s.pos = [at(0, 0.0).clamp(-1900.0, 1900.0), at(1, 34.0).clamp(-1900.0, 1900.0)],
                "hour" => s.hour = at(0, 9.0).rem_euclid(24.0),
                "job" => s.job = Some((at(0, 0.0) as usize, at(1, 0.0) as u32)).filter(|j| j.0 < crate::play::JOBS.len()),
                "chests" => s.chests = n.iter().map(|v| *v as usize).collect(),
                "body" => {
                    let race = [Race::Human, Race::Elf, Race::Orc, Race::Goblin][(at(1, 0.0) as usize).min(3)];
                    s.look.build = Build { female: at(0, 1.0) == 1.0, race, bust: part(2), muscle: part(3), hips: part(4), seat: part(5), jaw: part(6), cheeks: part(7), nose: part(8), ears: part(9) };
                }
                "face" => {
                    let l = &mut s.look;
                    (l.lips, l.eyes, l.tilt, l.brows, l.mouth, l.tall) = (part(0), part(1), part(2), part(3), part(4), part(5));
                }
                "wear" => {
                    s.look.style = hair::STYLES[(at(0, 0.0) as usize).min(hair::STYLES.len() - 1)].0;
                    s.look.outfit = CHOICES[(at(1, 0.0) as usize).min(CHOICES.len() - 1)].0;
                }
                "colours" => {
                    let c: Vec<Rgb> = v.split(' ').filter_map(|x| u32::from_str_radix(x, 16).ok()).map(hex).collect();
                    if let [a, b, c, d, e] = c[..] {
                        let l = &mut s.look;
                        (l.skin, l.hair, l.iris, l.main, l.second) = (a, b, c, d, e);
                    }
                }
                _ => {}
            }
        }
        s
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_save_comes_back_as_it_was() {
        let mut s = Save { name: "Åsa of Öland".into(), class: Class::Mage, gold: 512, quest: 2, count: 1, job: Some((1, 3)), pos: [12.5, -80.25], ..Default::default() };
        s.chests.extend([3, 17]);
        s.look.build.bust = 0.7;
        s.look.style = hair::Style::Braid;
        let t = Save::parse(&s.text());
        assert_eq!(t.text(), s.text());
        // and rubbish does no harm
        assert_eq!(Save::parse("name\nlevel x\nbody NaN 99 7\nwear 900 -4\njob 999 1").look.build.bust, 1.0);
    }
}
