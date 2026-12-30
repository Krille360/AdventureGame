//! The server's own book-keeping. A game says what its hero has done and what came of it, and here it is worked out
//! again from what the server knows: what the hero had before, what is left in the shops, who has died and where
//! everybody stands. Nothing that is worth anything changes in any other way.

use crate::arms;
use crate::books::{Books, Hero};
use crate::estates;
use crate::sites::{self, Kind, Site, JOBS};
use crate::data::*;
use crate::growth::*;
use crate::kinds::*;
use crate::lands::{CHESTS, PEAKS, SEATS, SHRINES};
use crate::places::{in_city, room_key, Use, ARENA, AUDIENCE, DESK, HOUSES, RENT, SHOPS_OF, TENT, YARDS};
use crate::prey::{count, number, quest_xp, tally, Prey, Sort, BELOWS};
use crate::rooms::*;
use crate::tables::*;
use crate::trade::*;
use std::collections::{HashMap, HashSet};

/// What Aurelion wants before she forgives.
pub const TRIBUTE: u32 = 750_000;
/// What the Quiet Charm costs.
pub const CHARM: u32 = 400;
/// How close one has to stand to have a share in a chest somebody opens.
pub const SHARE: f32 = 25.0;
/// How far something that a player builds comes with each blow.
pub const BLOWS: u32 = 3;
/// Squares of land that grow by themselves.
const TILE: f32 = 96.0;

/// Names of what only changes by a deed. The rest of a hero is nobody's business but the player's.
const KEPT: [&str; 53] = [
    "wardrobe.", "closet.", "off.", "bench.", "horde.", "warband.",
    "bag.", "gear.", "learned.", "stats.", "trained.", "mastery.", "craft.", "handling.", "job.", "taken.", "chest.", "total.", "slain.", "killed.",
    "conquered.", "sole.", "reach.", "dew.", "tools.", "horses.", "parasol.", "roadmap.", "catch.", "met.", "camps.", "spars.", "found.", "debts.", "deed.boss:", "tent.",
    // whole names
    "gold", "exp", "archery.range", "rank", "standing", "done", "deed.high", "deed.s", "deed.ss", "deed.tribes", "arena", "cups", "relic.dew", "rod", "inn.camp", "inn.room", "inn.until",
];
const ALSO: [&str; 9] = ["adventurer", "merchant", "skins", "vigor", "boots", "spell.skywalk", "quiver.spent", "duels.w", "born"];
/// Whether a number is one of those the server keeps itself.
pub fn kept(k: &str) -> bool {
    // whom of the ordinary people one has talked to is remembered by whoever talked, and only audiences count for anything
    if k.starts_with("met.") && k.contains('|') {
        return false;
    }
    KEPT.iter().any(|p| if p.ends_with(['.', ':']) { k.starts_with(p) } else { k == *p }) || ALSO.contains(&k) || k.starts_with("wyrm.") && (k.ends_with(".riddle") || k.ends_with(".scale"))
}
pub fn kept_word(k: &str) -> bool {
    k.starts_with("gift.") || matches!(k, "cls" | "people" | "fate")
}
/// These are burdens: more of them can always be taken on, but less is worth something.
fn burden(k: &str) -> bool {
    k.starts_with("debts.") || k == "quiver.spent"
}
/// Puts away what a hero has from the time when there was a story to follow and contracts that were the same for everybody.
pub fn tidy(h: &mut Hero) {
    h.forget("contract.");
    h.forget("sketch.");
    for k in ["quest", "kills", "run", "win"] {
        h.set(k, 0.0);
    }
    for (id, _) in h.list("job.").into_iter().filter_map(|(k, v)| Some((k.parse::<u32>().ok()?, v))).filter(|j| j.0 < 100) {
        h.set(&format!("job.{id}"), 0.0);
        if h.u("track") == id + 1 {
            h.set("track", 0.0);
        }
    }
}
/// What belongs to somebody's shop and goes with a deed.
pub fn fitting(k: &str) -> bool {
    k.starts_with("lot.") && (k.ends_with(".items") || k.ends_with(".floor") || k.ends_with(".wall"))
}

/// Somebody who has died where a hero was near.
#[derive(Clone, Debug)]
pub struct Fallen {
    pub key: u32,
    pub prey: Prey,
    pub at: f64,
    /// Whether the hero had a part in it, and has not had the reward yet.
    pub due: bool,
    pub carved: bool,
}
/// What the server has seen of a hero lately. Forgotten when they leave.
#[derive(Default)]
pub struct Mind {
    /// Seconds, counted from any time.
    pub now: f64,
    pub pos: [f32; 2],
    /// 0 for the open world, otherwise a floor below ground, counted from 1.
    pub place: u16,
    pub kills: Vec<Fallen>,
    /// Chests that others have opened close by, and when.
    pub opened: Vec<(String, f64)>,
    /// Notes that others in the party have shown: number, hunt, how many, gold.
    pub notes: Vec<[u32; 4]>,
    /// When the hero stepped into the ring.
    pub ring: Option<f64>,
    bet: Option<(f64, f64)>,
    cup: Option<usize>,
    took: HashSet<String>,
    pails: HashMap<&'static str, (f64, f64)>,
}
/// Near one of the training yards.
fn in_yard(m: &Mind, r: f32) -> bool {
    YARDS.iter().any(|y| m.near(y[0], y[1], r))
}
impl Mind {
    fn near(&self, x: f32, z: f32, r: f32) -> bool {
        self.place == 0 && (self.pos[0] - x).hypot(self.pos[1] - z) < r
    }
    fn guild_desk(&self) -> bool {
        crate::places::BRANCHES.iter().any(|&(_,_,x,z)|self.near(x,z,4.5))
    }
    /// Somewhere in one of the large houses of that kind, near a place in it.
    fn in_house(&self, what: Use, [u, v]: [f32; 2], r: f32) -> bool {
        HOUSES.iter().filter(|h| h.what == what).any(|h| { let q = h.at(u, v); self.near(q[0], q[1], r) })
    }
    fn merchants_desk(&self) -> bool {
        self.in_house(Use::Merchants, DESK, 4.5)
    }
    /// So much of something at a time, and so much more of it every second.
    pub fn pail(&mut self, what: &'static str, n: f64, most: f64, rate: f64) -> bool {
        let now = self.now;
        let p = self.pails.entry(what).or_insert((most, now));
        *p = ((p.0 + (now - p.1).max(0.0) * rate).min(most), now);
        if p.0 + 1e-6 < n {
            return false;
        }
        p.0 -= n;
        true
    }
    fn recall(&mut self) {
        let now = self.now;
        self.kills.retain(|k| now - k.at < crate::prey::CARVING as f64);
        self.opened.retain(|k| now - k.1 < 20.0);
    }
    /// Somebody has died near by.
    pub fn witness(&mut self, f: Fallen) {
        self.kills.retain(|k| k.key != f.key);
        self.kills.push(f);
        self.recall();
    }
    /// The town one is in, or as good as.
    fn town(&self) -> Option<&'static str> {
        let [x, z] = self.pos;
        let here = self.place == 0 && (in_city(x, z, 30.0) || SEATS.iter().any(|c| (x - c.x as f32).hypot(z - c.z as f32) < c.r as f32 + 30.0));
        here.then(|| town_id(x, z, 30.0))
    }
}

/// Why something does not count.
#[derive(Clone, Debug, PartialEq)]
pub enum No {
    /// It could have been so, but somebody was quicker, or the news had not arrived yet.
    Late(&'static str),
    /// It cannot have been so.
    Lie(String),
}
type Done = Result<(), No>;
fn lie<T>(t: impl Into<String>) -> Result<T, No> {
    Err(No::Lie(t.into()))
}
fn late<T>(t: &'static str) -> Result<T, No> {
    Err(No::Late(t))
}
fn need(ok: bool, t: &str) -> Done {
    if ok { Ok(()) } else { lie(t) }
}

/// A deed as it was told: why, and which numbers and words it has changed, by how much.
pub struct Told<'a> {
    pub why: &'a str,
    pub list: &'a [(String, f64)],
    pub words: &'a [(String, String)],
}
impl Told<'_> {
    fn n(&self, k: &str) -> f64 {
        self.list.iter().filter(|l| l.0 == k).map(|l| l.1).sum()
    }
    /// So much of what was told, and no more than there can be.
    fn upto(&self, k: &str, most: f64) -> f64 {
        self.n(k).clamp(0.0, most.max(0.0)).floor()
    }
    fn word(&self, k: &str) -> Option<&str> {
        self.words.iter().rev().find(|w| w.0 == k).map(|w| &*w.1)
    }
}
fn give(h: &mut Hero, id: &str, n: f64) {
    let k = format!("bag.{id}");
    let v = (h.get(&k) + n).max(0.0);
    h.set(&k, v);
}
fn pay_for(h: &mut Hero, n: f64) -> Done {
    if h.get("gold") < n {
        return late("not enough gold");
    }
    h.add("gold", -n);
    Ok(())
}
fn hone(h: &mut Hero, id: &str, n: f32) {
    let l = craft(h, id);
    if l < 20 && n > 0.0 {
        h.add(&format!("craft.{id}"), n as f64);
    }
}
/// Meat or fish of any sort, the cheapest first.
fn larder(h: &Hero, k: &str) -> Vec<String> {
    let mut l: Vec<(String, u32)> = h.list("bag.").into_iter().filter_map(|(id, _)| item(&id).map(|i| (id, i))).filter(|(id, i)| i.raw && if k == "@fish" { i.fish && !i.cook.is_empty() } else { i.kind == "meat" && id != "dragon" }).map(|(id, i)| (id, i.sell)).collect();
    l.sort_by_key(|q| q.1);
    l.into_iter().map(|q| q.0).collect()
}
pub fn wall_time() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as f64
}

pub fn recipe(kit: &str, class: &str, leaves: u32) -> Option<Vec<(&'static str, u32)>> {
    match kit {
        "anvil" if class=="smith"=>Some(vec![("iron",6),("log",2)]),
        "furnace" if class=="smith"=>Some(vec![("stone",10),("coal",3)]),
        "tongs" if class=="smith"=>Some(vec![("iron",2),("stick",2)]),
        "workshop" if class=="smith"=>Some(vec![("anvil",1),("furnace",1),("tongs",1)]),
        "tent" => Some(vec![("hide", 3), ("stick", 5)]),
        "waterskin" => Some(vec![("hide", 2)]),
        "campfire" => {
            let mut list = vec![("stick", 3), ("stone", 4)];
            if class != "mage" {
                let used = leaves.min(2);
                list.extend([("leaf", used), ("bark", 2 - used)]);
            }
            Some(list)
        }
        _ => None,
    }
}
fn spend(h: &mut Hero, l: &[(&str, u32)]) -> Done {
    let have = |k: &str| if k.starts_with('@') { larder(h, k).iter().map(|id| h.u(&format!("bag.{id}"))).sum() } else { h.u(&format!("bag.{k}")) };
    if !l.iter().all(|(k, n)| have(k) >= *n) {
        return late("not enough to make it of");
    }
    for (k, n) in l {
        if !k.starts_with('@') {
            give(h, k, -(*n as f64));
            continue;
        }
        let mut left = *n;
        for id in larder(h, k) {
            let u = left.min(h.u(&format!("bag.{id}")));
            give(h, &id, -(u as f64));
            left -= u;
            if left == 0 {
                break;
            }
        }
    }
    Ok(())
}
/// What something costs that is only bought once.
fn once(h: &Hero, k: &str, to: f64) -> Result<(f64, f64), No> {
    let no = || No::Lie(format!("{k} is not for sale"));
    let (a, b) = k.split_once('.').unwrap_or((k, ""));
    let c = cls(h).id;
    Ok(match a {
        "tools" if b == "glamour" => (CHARM as f64, 1.0),
        "tools" => (TOOLS.iter().find(|t| t.0 == b && b != "waterskin").ok_or_else(no)?.2 as f64, 1.0),
        "skins" if h.get("skins") < 4.0 => (TOOLS.iter().find(|t| t.0 == "waterskin").ok_or_else(no)?.2 as f64, h.get("skins") + 1.0),
        "horses" => (HORSES.iter().find(|q| q.id == b).ok_or_else(no)?.price as f64, 1.0),
        "parasol" => (UMBRELLAS.iter().find(|q| q.0 == b).ok_or_else(no)?.2 as f64, 1.0),
        "rod" => (RODS.get((to as usize).wrapping_sub(1)).filter(|_| to > h.get("rod")).ok_or_else(no)?.1 as f64, to),
        "roadmap" => {
            let s = b.parse::<usize>().ok().and_then(|i| SEATS.get(i)).ok_or_else(no)?;
            (((s.x as f32).hypot(s.z as f32) * 0.16 / 10.0).round() as f64 * 10.0, 1.0)
        }
        "learned" => {
            let t = tome(b).filter(|t| t.cls == c && level(h) >= t.lv && mastery(h, basic(c)) >= t.prac).ok_or_else(no)?;
            (t.gold as f64, 1.0)
        }
        "gear" => {
            let (g, slot) = b.split_once('.').ok_or_else(no)?;
            let t = to as usize;
            let s = if slot == "w" { 'w' } else { 'a' };
            // nothing is bought that is plainer than what one has, but something made in another manner is
            let worse = t as f64 == h.get(k) || t < arms::TIERS && t <= arms::tier(gear(h, c, s));
            if g != c || !matches!(slot, "w" | "a") || !arms::known(s, t) || arms::manner(s, t).only || worse || arms::level(s, t) > level(h) || h.u("bag.scale") < arms::scales(t) {
                return Err(no());
            }
            (arms::cost(s, t) as f64, to)
        }
        _ => return Err(no()),
    })
}
/// Under what name a hero remembers that they have found something there is only one of: `sole.knight.w.0`.
pub fn sole_key(id: &str) -> String {
    let (slot, c, n) = gear_of(id).unwrap_or(('w', &CLASSES[0], 0));
    format!("sole.{}.{slot}.{}", c.id, (n / arms::TIERS + 2).saturating_sub(arms::manners(slot).len()))
}
/// A bounty as it stands on the board, or on the copy somebody has in their pocket.
fn note(b: &impl Books, k: &str) -> Option<[u32; 3]> {
    let l = ["h", "n", "g"].map(|w| b.u(&format!("{k}.{w}")));
    ((1..=HUNTS.len() as u32).contains(&l[0])).then_some(l)
}
struct Task {
    key: &'static str,
    n: u32,
    gold: u32,
    rank: &'static str,
    k: f32,
}
fn task(h: &Hero, id: u32) -> Option<Task> {
    let [t, n, gold] = note(h, &format!("taken.{id}"))?;
    let q = &HUNTS[t as usize - 1];
    Some(Task { key: q.0, n, gold, rank: q.3, k: 0.3 })
}
fn allowed(h: &Hero, rank: &str) -> bool {
    let r = h.u("rank") as usize;
    if step(rank) <= 5 { step(rank) <= r + 1 } else { r >= 5 }
}
/// What everything that stands in a shop and hangs on its walls is worth.
fn fittings(items: &[Piece], floor: &str, wall: &str) -> f64 {
    items.iter().map(|i| i.def().price as f64).sum::<f64>() + finish(&FLOORS, floor).0 + finish(&WALLS, wall).0
}
/// Something that has grown or lies about: its name is the square it stands on and its number there.
fn plot(m: &Mind, w: &impl Books, what: &str, k: &str) -> Done {
    let at = k.split_once('.').and_then(|(a, n)| Some((a.split_once(',')?, n.parse::<u32>().ok()?))).and_then(|((x, z), n)| Some((x.parse::<i32>().ok()?, z.parse::<i32>().ok()?, n)));
    let Some((x, z, n)) = at else { return lie("nothing grows there") };
    let (cx, cz) = ((x as f32 + 0.5) * TILE, (z as f32 + 0.5) * TILE);
    need(n < 4000 && m.near(cx, cz, TILE * 0.71 + 24.0), "nothing one can reach grows there")?;
    if w.get(&format!("{what}.{k}")) > 0.0 { late("somebody has been there already") } else { Ok(()) }
}
/// Somebody's level in the ranking of adventurers.
fn rival(w: &impl Books, r: usize) -> Result<u32, No> {
    Ok(RIVALS.get(r).ok_or(No::Lie("nobody by that number".into()))?.lv + w.u(&format!("rival.{r}.up")).min(45))
}

/// Goes through one deed and enters what came of it. What cannot have been so changes nothing.
pub fn judge(h: &mut Hero, w: &mut impl Books, m: &mut Mind, t: &Told) -> Done {
    let p: Vec<&str> = t.why.split(' ').collect();
    let num = |i: usize| p.get(i).and_then(|v| v.parse::<usize>().ok());
    let int = |i: usize| num(i).ok_or(No::Lie(format!("{:?} makes no sense", t.why)));
    let arg = |i: usize| p.get(i).copied().unwrap_or("");
    let day = w.get("day");
    let lucky = |h: &Hero, n: f32| (n * luck(h) + 1.0).floor() as f64;
    m.recall();
    if matches!(p[0], "accept" | "claim" | "promote" | "crown") && !h.on("adventurer") {
        return late("join the Adventure Guild first");
    }
    match p[0] {
        // ---------- fighting ----------
        "kill" => {
            let key = int(1)? as u32;
            let Some(f) = m.kills.iter_mut().find(|f| f.key == key && f.due) else { return late("nobody has died there") };
            f.due = false;
            let q = f.prey.clone();
            // a golden touch doubles it
            h.add("gold", t.upto("gold", q.gold as f64 * 2.0));
            h.add("exp", t.upto("exp", q.xp as f64));
            match q.sort {
                Sort::Monster(k) => {
                    let n=h.add(&format!("total.{k}"), 1.0);
                    if let Some((id,v))=crate::equipment::prize(k,n as u32,cls(h).id){
                        if id.starts_with("closet."){h.set(&id,h.get(&id).max(v as f64));}else{give(h,&id,1.);}
                    }
                }
                Sort::Animal => {
                    h.add("total.animal", 1.0);
                }
                Sort::Dragon(i) => {
                    h.add("total.dragon", 1.0);
                    h.add(&format!("slain.{i}"), 1.0);
                    if i == 3 {
                        give(h, "dragon", 2.0);
                        give(h, "scale", 3.0);
                    }
                    if i == 4 {
                        w.set("oathbroken", 0.0);
                        w.set("pact", 0.0);
                    }
                }
            }
            if !q.camp.is_empty() {
                h.add(&format!("camps.{}", q.camp), 1.0);
            }
            if crate::tribes::one_of(key) {
                crate::tribes::beat(h, crate::tribes::all(w, day).find(|t| t.index(key).is_some()).as_ref());
            }
            if crate::sieges::one_of(key) {
                crate::sieges::beat(h, crate::sieges::Siege::read(w, 0.0).as_ref(), key);
            }
            if let Some((d, f)) = q.floor {
                let def = &DUNGEONS[d];
                let k = format!("killed.{}.{f}", def.id);
                let gold = if h.on(&k) { def.floors[f].gold / 4 } else { def.floors[f].gold };
                h.set(&k, day + 1.0);
                h.add(&format!("deed.boss:{}.{f}", def.id), 1.0);
                let far = format!("reach.{}", def.id);
                h.set(&far, h.get(&far).max((f + 1).min(def.floors.len() - 1) as f64));
                if f + 1 == def.floors.len() {
                    h.set(&format!("conquered.{}", def.id), 1.0);
                    if let Some(id) = crate::equipment::trophy(h, def.id, h.u(&format!("deed.boss:{}.{f}", def.id)), cls(h).id) {
                        h.set(&sole_key(&id), 1.0);
                        give(h, &id, 1.0);
                    }
                }
                h.add("gold", gold as f64);
            }
        }
        "carve" => {
            let key = int(1)? as u32;
            let Some(f) = m.kills.iter_mut().find(|f| f.key == key && !f.carved) else { return late("nothing is left to carve") };
            f.carved = true;
            let hunter = cls(h).id == "hunter";
            for (k, _, hi) in f.prey.yields.clone() {
                let two = hunter && item(k).is_some_and(|i| matches!(i.kind, "meat" | "jelly"));
                give(h, k, t.upto(&format!("bag.{k}"), hi as f64 * if two { 2.0 } else { 1.0 }));
            }
        }
        // the hand learns with every blow, but only so fast
        "practice" => {
            let mine = cls(h).id;
            for (k, v) in t.list {
                let (a, b) = k.split_once('.').unwrap_or((k, ""));
                let ok = match a {
                    "mastery" => (tome(b).is_some_and(|q| q.cls == mine) || b == basic(mine) || b == dodge(mine) || b == secondary(mine)) && mastery(h, b) < 10 && m.pail("mastery", *v, 4.0, 0.5),
                    "craft" => (b == mine || b == "defence") && craft(h, b) < 20 && m.pail("craft", *v, 4.0, 0.5),
                    // for every step in a craft one grows a little stronger and quicker
                    "trained" => {
                        let steps: u32 = CLASSES.iter().map(|c| c.id).chain(["defence"]).map(|c| craft(h, c)).sum();
                        matches!(b, "str" | "agi") && (*v - 2.0).abs() < 0.01 && h.get(k) + v <= steps as f64 * 2.0 + 2.0
                    }
                    "handling" => b == mine && m.pail("handling", *v, 30.0, 6.0),
                    "archery" => h.get(k) + v <= 120.0 && in_yard(m, 40.0) && m.pail("archery", *v, 20.0, 3.0),
                    _ => false,
                };
                if !ok || *v < 0.0 {
                    return late("nobody learns that fast");
                }
                h.add(k, *v);
            }
        }
        "wake" => {
            let i = int(1)?;
            let Some(s) = SHRINES.get(i) else { return lie("there is no such waystone") };
            need(m.near(s.1, s.2, 30.0), "that waystone is somewhere else")?;
            h.set(&format!("found.{i}"), 1.0);
        }

        // ---------- what lies about ----------
        "chest" => {
            let i = int(1)?;
            let Some(c) = CHESTS.get(i) else { return lie("there is no such chest") };
            need(m.near(c[0], c[1], SHARE + 12.0), "that chest is somewhere else")?;
            let k = format!("chest.{i}");
            if h.on(&k) {
                return late("the chest is empty");
            }
            h.set(&k, 1.0);
            w.set(&format!("lid.{i}"), day + 1.0);
            h.add("gold", 45.0);
            h.add("exp", 40.0);
            if i % 4 == 1 {
                give(h, "potion", 1.0);
            }
        }
        "coffer" => {
            let (d, f, i) = (int(1)?, int(2)?, int(3)?);
            let Some(fl) = DUNGEONS.get(d).and_then(|q| q.floors.get(f)) else { return lie("there is no such floor") };
            need(m.place as usize == number(d, f) + 1 && i < BELOWS[number(d, f)].coffers as usize, "that coffer is somewhere else")?;
            let k = format!("loot.{}.{f}.{i}", DUNGEONS[d].id);
            // whoever stands by when somebody else opens it has a share
            if w.get(&k) > day && !m.opened.iter().any(|o| o.0 == k) || !m.took.insert(format!("{k} {day}")) {
                return late("the coffer is empty");
            }
            w.set(&k, day + 4.0);
            h.add("gold", t.upto("gold", (fl.gold as f64 * 0.24).round()));
            let dew = format!("dew.{}", DUNGEONS[d].id);
            if !h.on(&dew) {
                h.set(&dew, 1.0);
                h.add("relic.dew", 1.0);
            }
            if let Some(o) = fl.ore.iter().find(|o| t.n(&format!("bag.{o}")) > 0.0) {
                give(h, o, t.upto(&format!("bag.{o}"), 3.0));
            }
            let mut l = ["potion", "mana", "potion2", "mana2", "might"].into_iter().flat_map(|id| [id.to_string(), format!("{id}~2")]);
            if let Some(id) = l.find(|id| t.n(&format!("bag.{id}")) > 0.0) {
                give(h, &id, 1.0);
            }
        }
        "dig" => {
            let k = arg(1);
            let l: Vec<&str> = k.split('.').collect();
            let ["mined", id, f, o] = l[..] else { return lie("nothing to dig there") };
            let (Some(d), Ok(f)) = (DUNGEONS.iter().position(|q| q.id == id), f.parse::<usize>()) else { return lie("nothing to dig there") };
            need(f < DUNGEONS[d].floors.len() && m.place as usize == number(d, f) + 1, "that ore is somewhere else")?;
            let kind = o.trim_end_matches(|c: char| c.is_ascii_digit());
            let n: u32 = o[kind.len()..].parse().unwrap_or(u32::MAX);
            need(BELOWS[number(d, f)].nodes.iter().any(|q| q.0 == kind && n < q.1), "no such ore is there")?;
            need(h.on("tools.pickaxe"), "nobody digs with bare hands")?;
            if w.get(k) > day {
                return late("somebody has been there already");
            }
            w.set(k, day + 2.0);
            let most = lucky(h, if cls(h).id == "smith" { 3.0 } else { 2.0 });
            give(h, kind, t.upto(&format!("bag.{kind}"), most));
            if kind != "gem" {
                give(h, "gem", t.upto("bag.gem", 1.0));
            }
            h.add("exp", ore_xp(kind) as f64);
        }
        "pick" => {
            let k = arg(2);
            plot(m, w, "picked", k)?;
            if !m.pail("hands", 1.0, 5.0, 1.4) {
                return late("nobody is that quick");
            }
            let l: Vec<(&str, f64)> = match arg(1) {
                "bush" => vec![("herb", lucky(h, 2.0)), ("berries", 3.0), ("leaf", 2.0), ("button", 2.0), ("shroom", 1.0)],
                "glowcap" => vec![("shroom", lucky(h, 1.0)), ("button", lucky(h, 2.0))],
                "stone" => vec![("stone", lucky(h, 2.0))],
                "tree" => vec![("leaf", lucky(h, 3.0)), ("stick", 1.0), ("bark", lucky(h, 2.0))],
                _ => return lie("nothing to pick there"),
            };
            let until = if arg(1) == "glowcap" { wall_time() + 1200.0 } else { day + 1.0 };
            w.set(&format!("picked.{k}"), until);
            for (id, n) in l {
                give(h, id, t.upto(&format!("bag.{id}"), n));
            }
        }
        "fell" => {
            let k = arg(1);
            plot(m, w, "felled", k)?;
            need(h.on("tools.axe") || h.on("tools.saw"), "nobody fells a tree with bare hands")?;
            if !m.pail("fell", 1.0, 3.0, 0.5) {
                return late("nobody is that quick");
            }
            w.set(&format!("felled.{k}"), day + 3.0);
            for (id, n) in [("log", lucky(h, if h.on("tools.saw") { 3.0 } else { 2.0 })), ("stick", lucky(h, 4.0)), ("bark", lucky(h, 2.0)), ("leaf", 3.0)] {
                give(h, id, t.upto(&format!("bag.{id}"), n));
            }
        }
        "quarry" => {
            let k = arg(1);
            plot(m, w, "felled", k)?;
            need(h.on("tools.pickaxe"), "nobody breaks stone with bare hands")?;
            if !m.pail("fell", 1.0, 3.0, 0.5) {
                return late("nobody is that quick");
            }
            w.set(&format!("felled.{k}"), day + 3.0);
            // no boulder is larger than four metres
            give(h, "stone", t.upto("bag.stone", lucky(h, 8.8)));
            if let Some(o) = ["coal", "copper", "iron"].into_iter().find(|o| t.n(&format!("bag.{o}")) > 0.0) {
                give(h, o, 1.0);
            }
            h.add("exp", t.upto("exp", 16.0));
        }
        "fish" => {
            let id = arg(1);
            let rod = h.get("rod") - 1.0;
            let l: Vec<_> = FISH.iter().filter(|f| f.3 as f64 <= rod).collect();
            let Some(f) = l.iter().find(|f| f.0 == id) else { return lie("that does not bite here") };
            let of = |f: &(&str, f32, f32, u32)| f.1.powf(1.0 / (1.0 + rod as f32 * 0.12)) * if f.1 < 10.0 { luck(h) } else { 1.0 };
            let share = of(f) / l.iter().map(|f| of(f)).sum::<f32>();
            // luck evens out in the long run
            let all: f64 = h.list("catch.").iter().map(|c| c.1).sum();
            let k = format!("catch.{id}");
            if h.get(&k) > 2.0 + (all + 1.0) * share as f64 * 3.0 || !m.pail("fish", 1.0, 3.0, 0.2) {
                return late("nobody is that lucky");
            }
            give(h, id, 1.0);
            h.add(&k, 1.0);
            h.add("exp", (6 + ((item(id).map_or(0, |i| i.sell) as f32).sqrt() * 4.0) as u32) as f64);
        }
        "craft" => {
            let kit = arg(1);
            let Some(cost) = recipe(kit, cls(h).id, h.u("bag.leaf")) else { return lie("unknown recipe") };
            if kit == "waterskin" && h.u("skins") >= 4 { return late("four are enough"); }
            spend(h, &cost)?;
            if kit == "waterskin" { h.add("skins", 1.0); } else { give(h, kit, 1.0); }
        }
        "install" => {
            let (x,z) = ((h.get("bench.x")+t.n("bench.x")) as f32,(h.get("bench.z")+t.n("bench.z")) as f32);
            need(cls(h).id=="smith" && m.near(x,z,4.) && crate::equipment::bench(h,w,&h.name,wall_time()).is_none(),"invalid forge site")?;
            let lease=if let Some(i)=LOTS.iter().position(|l|l.has(x,z,0.)){
                let k=lot_key(i);
                need(w.on(&k) && w.word(&format!("{k}.owner"))==h.name && LOTS[i].has(x,z,-0.8),"rent that shop first")?;
                i+1
            }else{
                need(m.town().is_none(),"place it in the wild or a rented shop")?;
                0
            };
            spend(h,&[("workshop",1)])?;
            h.set("bench.x",x as f64);
            h.set("bench.z",z as f64);
            h.set("bench.r",h.get("bench.r")+t.n("bench.r"));
            h.set("bench.lease",lease as f64);
            h.set("bench.until",if lease==0 {wall_time()+7200.}else{0.});
        }
        "packforge"=>{
            need(crate::equipment::bench(h,w,&h.name,wall_time()).is_some() && m.near(h.get("bench.x") as f32,h.get("bench.z") as f32,5.),"no forge nearby")?;
            give(h,"workshop",1.);
            h.forget("bench.");
        }
        "tent" => {
            if h.on("tent.until") && h.get("tent.until") <= wall_time() {
                h.forget("tent.");
            }
            need(h.list("tent.").is_empty() && m.near(t.n("tent.x") as f32, t.n("tent.z") as f32, 6.0), "invalid tent site")?;
            spend(h, &[("tent", 1)])?;
            h.set("tent.until", wall_time() + 7200.0);
            for k in ["tent.x", "tent.z", "tent.r"] {
                h.set(k, h.get(k) + t.n(k));
            }
        }
        "decay" => {
            if h.get("tent.until") > wall_time() { return late("the tent still stands"); }
            h.forget("tent.");
        }
        "strike" => {
            if h.list("tent.").is_empty() {
                return late("there is no tent");
            }
            if !m.near(h.get("tent.x") as f32, h.get("tent.z") as f32, 6.0) { return late("too far from the tent"); }
            let expired = h.on("tent.until") && h.get("tent.until") <= wall_time();
            h.forget("tent.");
            if expired { return late("the tent has decayed"); }
            give(h, "tent", 1.0);
        }

        // ---------- making things ----------
        "cook" => {
            let Some(d) = DISHES.iter().find(|d| d.id == arg(1)) else { return lie("no such dish") };
            spend(h, d.need)?;
            give(h, d.id, d.n as f64);
            if cls(h).id == "hunter" {
                hone(h, "hunter", 0.8);
            }
            h.add("exp", (6 + (item(d.id).map_or(0, |i| i.sell) as f32 * 0.25) as u32) as f64);
        }
        "roast" => {
            let id = arg(1);
            let Some(i) = item(id).filter(|i| !i.cook.is_empty()) else { return lie("that cannot be roasted") };
            let n = h.u(&format!("bag.{id}")) as f64;
            give(h, id, -n);
            give(h, i.cook, n);
        }
        "brew" => {
            let Some(b) = BREWS.iter().find(|b| b.id == arg(1)) else { return lie("no such brew") };
            let g = int(2)?;
            need(g < GRADES.len() && cls(h).id == "alchemist" && craft(h, "alchemist") >= b.lv, "that takes more skill")?;
            spend(h, b.need)?;
            give(h, &if g == 1 { b.id.to_string() } else { format!("{}~{g}", b.id) }, b.n as f64);
            hone(h, "alchemist", 1.2 + b.lv as f32 * 0.35);
            h.add("exp", (8 + b.lv * 14) as f64);
        }
        "forge" => {
            let (c, g, slot) = (arg(1), int(2)?, arg(3));
            need(matches!(slot, "w" | "a") && arms::known(slot.chars().next().unwrap(), g) && !arms::manner(slot.chars().next().unwrap(), g).only && CLASSES.iter().any(|k| k.id == c), "no such thing can be forged")?;
            need(cls(h).id == "smith" && craft(h, "forging") >= forge_level(g), "that takes more skill")?;
            let placed=crate::equipment::bench(h,w,&h.name,wall_time()).is_some_and(|(x,z)|m.near(x,z,5.));
            let rented=LOTS.iter().enumerate().any(|(i,l)|{
                let k=lot_key(i);
                l.has(m.pos[0],m.pos[1],0.4) && w.on(&k) && w.word(&format!("{k}.owner"))==h.name &&
                read_items(w.word(&format!("{k}.items"))).iter().any(|p|{let (x,z)=l.at(p.x,p.z);p.def().id=="forge" && m.near(x,z,5.)})
            });
            need(placed||rented,"a forge is needed")?;
            spend(h, &forge_need(g, slot.chars().next().unwrap()))?;
            give(h, &format!("{slot}.{c}.{g}"), 1.0);
            let g = arms::tier(g);
            hone(h, "smith", 2.0 + g as f32 * 1.1);
            hone(h,"forging",crate::equipment::practice(g,slot.chars().next().unwrap()));
            h.add("exp", (20 + g * g * 26) as f64);
        }
        "wear" => {
            let id = arg(1);
            let Some((slot, c, g)) = gear_of(id) else { return lie("nobody can wear that") };
            need(c.id == cls(h).id && matches!(slot, 'w' | 'a') && (gear(h, c.id, slot) != g || !dons(h, slot)) && id == format!("{slot}.{}.{g}", c.id) && level(h) >= arms::level(slot, g), "that does not fit")?;
            if h.u(&format!("bag.{id}")) == 0 {
                return late("it is not in the bag");
            }
            let previous = gear(h,c.id,slot);
            give(h, id, -1.0);
            // what was on goes in the bag, unless it lies there already
            if dons(h, slot) {
                give(h, &format!("{slot}.{}.{previous}",c.id), 1.0);
            }
            h.set(&format!("off.{slot}"), 0.0);
            h.set(&format!("gear.{}.{slot}", c.id), g as f64);
        }
        "strip" => {
            let slot = match arg(1) { "w" => 'w', "a" => 'a', _ => return lie("nothing sits there") };
            if !dons(h, slot) {
                return late("it is off already");
            }
            let c = cls(h).id;
            let id = format!("{slot}.{c}.{}", gear(h, c, slot));
            give(h, &id, 1.0);
            h.set(&format!("off.{slot}"), 1.0);
        }
        "feast" => {
            if h.u("bag.dragon_c") == 0 {
                return late("it is not in the bag");
            }
            give(h, "dragon_c", -1.0);
            h.add("vigor", 15.0);
        }
        "sew" => {
            need(h.get("skins") < 4.0, "four are enough")?;
            spend(h, &[("hide", 2)])?;
            h.add("skins", 1.0);
        }
        "arrows" => {
            let n = h.u("quiver.spent").min(10);
            if arg(1) == "make" {
                need(n == 10, "the quiver is full")?;
                spend(h, &[("stick", 2), ("iron", 1)])?;
            } else {
                pay_for(h, n as f64)?;
            }
            h.add("quiver.spent", -(n as f64));
        }

        // ---------- trade ----------
        "join" => {
            let guild = arg(1);
            need(matches!(guild, "adventurer" | "merchant"), "unknown guild")?;
            need(if guild == "merchant" { m.merchants_desk() } else { m.guild_desk() }, "visit that guild’s desk")?;
            h.set(guild, 1.0);
        }
        "buy" | "sell" => {
            let (kind, city, id) = (arg(1), arg(2), arg(3));
            need(matches!(kind, "kitchen" | "apothecary" | "smithy" | "guild" | "store") || goods(kind).is_some(), "there is no such shop")?;
            if kind == "guild" {
                need(p[0] == "sell" && (h.on("merchant") || h.on("adventurer")), "members only")?;
                need(h.on("adventurer") && m.guild_desk() || h.on("merchant") && m.merchants_desk(), "visit the guild desk")?;
            } else if kind == "store" {
                // a village has one when it has built it
                need(village_of(city).is_some(), "there is no such village")?;
                let v = village_of(city).unwrap_or(0);
                let c = &crate::lands::STOPS[v];
                need(crate::sites::built(w, crate::sites::job(crate::sites::Kind::Store, v)), "nobody has built that yet")?;
                need(m.near(c.x as f32, c.z as f32, 60.0), "that shop is somewhere else")?;
            } else {
                need(m.town() == Some(city) || city == "empire" && m.near(-430., 110., 28.), "that shop is somewhere else")?;
            }
            need(gear_of(id).is_some() || item(id).is_some(), "there is no such thing")?;
            let k = open_books(w, kind, city);
            if p[0] == "buy" {
                need(sells(kind, id), "that is not sold there")?;
                if stock(w, &k, id) < 1.0 {
                    return late("it is sold out");
                }
                need(item(id).is_none_or(|i| i.lv <= level(h)), "that is not sold to beginners")?;
                let c = buy_price(w, &k, id) as f64;
                pay_for(h, c)?;
                w.add(&format!("store.{k}"), c);
                w.add(&format!("stock.{k}.{id}"), -1.0);
                give(h, id, 1.0);
            } else {
                need(takes(kind, id), "they do not buy that")?;
                let c = sell_price(w, &k, kind, id, cls(h).id, h.on("merchant")) as f64;
                if h.u(&format!("bag.{id}")) == 0 || w.get(&format!("store.{k}")) < c {
                    return late("they cannot pay for it");
                }
                w.add(&format!("store.{k}"), -c);
                w.add(&format!("stock.{k}.{id}"), 1.0);
                give(h, id, -1.0);
                h.add("gold", c);
            }
        }
        "own" => {
            let k = arg(1);
            let to = h.get(k) + t.n(k);
            // a weapon is worn, not collected: what is of another manner may have any number
            if to == h.get(k) || to < h.get(k) && !k.starts_with("gear.") {
                return late("that is one's own already");
            }
            if k.starts_with("closet.") || k.starts_with("wardrobe.") {
                let Some((quality,cost))=m.town().or_else(||m.near(-430.,110.,28.).then_some("empire")).and_then(|city|crate::equipment::offer(city,day as u32,k)) else{return late("not on the rack today")};
                need(to==quality as f64,"the maker sets the quality")?;
                pay_for(h,cost as f64)?;
                h.set(k,to);
                return Ok(());
            }
            let (c, v) = once(h, k, to)?;
            if k.starts_with("gear.") && (to.fract()!=0. || !m.town().or_else(||m.near(-430.,110.,28.).then_some("empire")).is_some_and(|city|{let s=k.chars().last().unwrap();crate::equipment::stocks(w,city,day as u32,s,to as usize)||crate::equipment::fine(w,city,day as u32,s,cls(h).id).contains(&(to as usize))})){return late("not in stock today")}
            pay_for(h, c)?;
            if k.starts_with("gear.") {
                let slot = k.chars().last().unwrap();
                let class = cls(h).id;
                let previous = gear(h,class,slot);
                let s = if slot == 'w' { 'w' } else { 'a' };
                if dons(h, s) {
                    give(h, &format!("{slot}.{class}.{previous}"), 1.0);
                }
                h.set(&format!("off.{s}"), 0.0);
                give(h, "scale", -(arms::scales(to as usize) as f64));
            }
            h.set(k, v);
        }
        "refine" => {
            let k = format!("gift.{}", arg(1));
            let Some(q) = tome(arg(1)).filter(|_| matches!(h.word(&k), "F" | "E")) else { return lie("nothing to refine") };
            pay_for(h, (q.gold as f32 * 0.6).round() as f64)?;
            h.say(&k, "D");
        }
        "stew" => {
            pay_for(h, 6.0)?;
            give(h, "stew", 1.0);
        }
        "mend" => {
            need(!w.on("pact") && w.on("oathbroken"), "there is nothing to forgive")?;
            pay_for(h, TRIBUTE as f64)?;
            w.set("pact", 1.0);
            w.set("oathbroken", 0.0);
        }

        // ---------- a shop of one's own ----------
        "rent" | "leave" | "shelve" | "unshelve" | "till" | "visit" | "furnish" => {
            let Some(l) = lot(arg(1)) else { return lie("there is no such shop") };
            let (k, lot) = (lot_key(l), &LOTS[l]);
            let mine = w.on(&k) && w.word(&format!("{k}.owner")) == h.name;
            let id = arg(2);
            let shelf = format!("goods.{}.{id}", lot.id);
            let here = m.near(lot.x, lot.z, 60.0);
            if p[0] == "rent" {
                need(here, "that shop is somewhere else")?;
                if w.on(&k) {
                    return late("somebody else has rented it");
                }
                pay_for(h, lot.deposit as f64)?;
                w.set(&k, 1.0);
                w.say(&format!("{k}.owner"), &h.name);
                w.set(&format!("{k}.markup"), 1.2);
                w.set(&format!("{k}.paid"), day);
                return Ok(());
            }
            if p[0] == "visit" {
                need(here, "that shop is somewhere else")?;
                if !w.on(&k) || mine || w.u(&shelf) == 0 {
                    return late("it is sold out");
                }
                let c = shelf_price(w, l, id);
                pay_for(h, c as f64)?;
                w.add(&shelf, -1.0);
                sold(w, l, id, c);
                give(h, id, 1.0);
                return Ok(());
            }
            if !mine {
                return late("the shop is somebody else's");
            }
            match p[0] {
                "leave" => {
                    let (goods, till) = vacate(w, l);
                    for (id, n) in goods {
                        give(h, &id, n as f64);
                    }
                    h.add("gold", till);
                }
                "shelve" => {
                    let full: u32 = shelves(w, l).iter().map(|s| s.1).sum();
                    let most = room(&read_items(w.word(&format!("{k}.items")))).saturating_sub(full);
                    let n = (int(3)? as u32).min(h.u(&format!("bag.{id}"))).min(most);
                    need(worth(id) > 0, "nobody would buy that")?;
                    if n == 0 {
                        return late("there is no room");
                    }
                    give(h, id, -(n as f64));
                    w.add(&shelf, n as f64);
                }
                "unshelve" => {
                    give(h, id, w.u(&shelf) as f64);
                    w.set(&shelf, 0.0);
                }
                "till" => {
                    let v = w.get(&format!("{k}.till")).max(0.0);
                    w.set(&format!("{k}.till"), 0.0);
                    h.add("gold", v);
                }
                _ => {
                    let was = |what: &str| w.word(&format!("{k}.{what}")).to_string();
                    let new = |what: &str| t.word(&format!("{k}.{what}")).map_or_else(|| was(what), String::from);
                    let (a, b) = (read_items(&was("items")), read_items(&new("items")));
                    let (floor, wall) = (new("floor"), new("wall"));
                    let known = |t: &[(&str, &str, u32, f32)], id: &str| id.is_empty() || t.iter().any(|f| f.0 == id);
                    need(b.len() <= 300 && known(&FLOORS, &floor) && known(&WALLS, &wall), "no such furniture")?;
                    need(b.iter().all(|i| i.x.abs() < lot.a + 1.0 && i.z.abs() < lot.b + 1.0 && (-0.5..6.0).contains(&i.y)), "it does not fit inside")?;
                    if room(&b) < shelves(w, l).iter().map(|s| s.1).sum() {
                        return late("the shelves are not empty");
                    }
                    let c = fittings(&b, &floor, &wall) - fittings(&a, &was("floor"), &was("wall"));
                    pay_for(h, c)?;
                    w.say(&format!("{k}.items"), &write_items(&b));
                    w.say(&format!("{k}.floor"), &floor);
                    w.say(&format!("{k}.wall"), &wall);
                }
            }
        }

        // a room at an inn, or the guest tent, for a day and a night. Whoever has one somewhere else gives that key back
        "lodge" => {
            let now = day + w.get("clock");
            let (place, room, cost) = if arg(1) == "tent" {
                need(m.near(TENT.0[0], TENT.0[1], 12.0), "that tent is somewhere else")?;
                (1, 0, TENT.1)
            } else {
                let (i, r) = (int(1)?, int(2)?);
                let Some(q) = HOUSES.get(i).filter(|q| q.inn() && r < RENT.len()) else { return lie("there is no such room") };
                need(m.near(q.x, q.z, 18.0), "that inn is somewhere else")?;
                if w.get(&format!("{}.t", room_key(i, r))) > now {
                    return late("somebody has that room already");
                }
                (2 + i, r, RENT[r])
            };
            pay_for(h, cost as f64)?;
            if h.get("inn.until") > now && h.u("inn.camp") >= 2 {
                w.set(&format!("{}.t", room_key(h.u("inn.camp") as usize - 2, h.u("inn.room") as usize)), 0.0);
            }
            if place > 1 {
                w.set(&format!("{}.t", room_key(place - 2, room)), now + 1.0);
            }
            h.set("inn.camp", place as f64);
            h.set("inn.room", room as f64);
            h.set("inn.until", now + 1.0);
        }

        // a seat on a coach that stands there
        "fare" => {
            let n = int(1)?;
            if crate::wagons::coach(n).is_none() { return lie("there is no such coach"); }
            let now = day + w.get("clock");
            let Some(q) = crate::wagons::haul(n, w, now).filter(|q| q.stage != crate::wagons::Stage::Done).or_else(|| crate::wagons::Haul::parked(n, w)) else { return late("it has left") };
            let [x, z] = q.at();
            // it may have begun to roll while somebody climbed up
            if !m.near(x, z, 26.0) { return late("it has left"); }
            pay_for(h, crate::wagons::fare(n) as f64)?;
        }

        // ---------- building ----------
        "found" => {
            let f = |i: usize| arg(i).parse::<f32>().ok().filter(|v| v.is_finite());
            let Some(k) = estates::ALL.iter().find(|k| k.id == arg(1)).map(|k| k.kind) else { return lie("nobody can build that") };
            let (Some(x), Some(z), Some(turn)) = (f(2), f(3), num(4)) else { return lie("that is no place") };
            need(m.near(x, z, 18.0), "that ground is somewhere else")?;
            let family = if k == Kind::House { crate::names::family(arg(5)).ok_or(No::Late("a house needs a family’s name on it"))? } else { String::new() };
            let by = h.name.clone();
            estates::found(w, &by, &family, k, Site { place: estates::NOWHERE, x, z, turn: (turn % 4) as u8 }, day + w.get("clock")).map_err(No::Late)?;
        }
        "bring" | "stroke" | "raze" => {
            let id = int(1)?;
            let Some((k, s)) = estates::read(w, id) else { return late("nothing is built there") };
            let n = JOBS + id;
            estates::put(n, Some((k, s)));
            need(m.pos != [0.0; 2] && m.place == 0 && s.beyond(estates::half(k), m.pos[0], m.pos[1]) < 9.0, "that is somewhere else")?;
            match p[0] {
                "bring" => {
                    need(w.on(&estates::key(id, "t")), "it is finished")?;
                    let mut some = false;
                    for (what, most) in ["log", "stone"].into_iter().zip(estates::lacks(w, id)) {
                        let part = most.min(h.u(&format!("bag.{what}")));
                        if part > 0 {
                            some = true;
                            give(h, what, -(part as f64));
                            w.add(&estates::key(id, what), part as f64);
                        }
                    }
                    if !some { return late("there is nothing to bring"); }
                }
                "stroke" => {
                    if !m.pail("stroke", 1.0, 4.0, 0.72) { return late("one at a time"); }
                    if sites::works(w, n).is_none_or(|w| w.lacks().is_some()) { return late("there is nothing to build with"); }
                    for _ in 0..BLOWS {
                        if sites::stroke(w, n, day + w.get("clock")) { break; }
                    }
                    h.add("exp", t.upto("exp", 2.0));
                }
                _ => {
                    need(estates::owner(w, id) == h.name, "that belongs to somebody else")?;
                    let l = estates::raze(w, id);
                    for (what, v) in ["log", "stone"].into_iter().zip(l) { give(h, what, v as f64); }
                }
            }
        }

        // ---------- quests ----------
        "accept" => {
            let id = int(1)? as u32;
            let k = format!("job.{id}");
            need(h.list("job.").len() < 5, "five are enough")?;
            let shown = || m.notes.iter().find(|n| n[0] == id).map(|n| [n[1], n[2], n[3]]);
            let Some(n) = note(w, &format!("bounty.{id}")).or_else(shown) else { return late("the note is gone") };
            need(allowed(h, HUNTS[n[0] as usize - 1].3), "that note is not for everybody")?;
            for (q, v) in ["h", "n", "g"].iter().zip(n) {
                h.set(&format!("taken.{id}.{q}"), v as f64);
            }
            for q in crate::prey::BEHIND {
                let v = w.get(&format!("bounty.{id}.{q}"));
                if v != 0.0 {
                    h.set(&format!("taken.{id}.{q}"), v);
                }
            }
            let key = task(h, id).unwrap().key;
            h.set(&k, tally(h, key) + 1.0);
        }
        "claim" => {
            let id = int(1)? as u32;
            let Some(q) = task(h, id).filter(|_| h.on(&format!("job.{id}"))) else { return late("that is paid already") };
            if count(h, id, q.key, q.n) < q.n {
                return late("that is not done yet");
            }
            h.set(&format!("job.{id}"), 0.0);
            let place = h.u(&format!("taken.{id}.p")) as usize;
            h.forget(&format!("taken.{id}."));
            w.forget(&format!("bounty.{id}."));
            if let Some(o) = q.key.strip_prefix("ore:") {
                give(h, o, -(q.n as f64));
                if place > 0 {
                    crate::prey::deliver(w, place - 1, o, q.n as f64);
                }
            }
            h.add("done", 1.0);
            h.add("standing", STANDING[step(q.rank)] as f64);
            if step(q.rank) >= 5 {
                h.add("deed.high", 1.0);
            }
            if step(q.rank) >= 6 {
                h.add("deed.s", 1.0);
            }
            if step(q.rank) >= 7 {
                h.add("deed.ss", 1.0);
            }
            h.add("gold", q.gold as f64);
            h.add("exp", quest_xp(q.rank, q.k) as f64);
        }
        // whoever drove a tribe out has what they left behind
        "rout" => {
            let Some(t) = crate::tribes::all(w, day).find(|t| Some(t.no as usize) == num(1)) else { return late("that was long ago") };
            need(crate::tribes::owed(h, &t), "they had no part in it, or somebody still lives there")?;
            crate::tribes::thank(h, &t);
        }
        // a town that has been held thanks everybody who stood there, once
        "defend" => {
            let Some(s) = crate::sieges::Siege::read(w, 0.0).filter(|s| s.no as usize == num(1).unwrap_or(0)) else { return late("that was another time") };
            need(crate::sieges::owed(h, &s), "they had no part in it, or have been thanked already")?;
            crate::sieges::thank(h, &s);
            h.add("exp", s.xp() as f64);
        }
        "promote" => {
            let r = h.u("rank") as usize;
            need(NEED.get(r).is_some_and(|n| h.u("standing") >= n.0 && level(h) >= n.1), "that rank has to be earned")?;
            h.add("rank", 1.0);
        }
        // whoever has finished a quest of rank S gets the card for it from the master of the Guild, face to face
        "crown" => {
            need(h.u("rank") == 5 && (h.on("deed.s") || h.on("deed.ss")), "that rank has to be earned")?;
            need(m.in_house(Use::Guild, AUDIENCE, 6.0), "the guildmaster is somewhere else")?;
            h.set("rank", 6.0);
        }
        "meet" => {
            let r = arg(1);
            need(r == "empire" || SHOPS_OF.contains(&r), "there is no such ruler")?;
            need(m.town().is_some(), "they are somewhere else")?;
            let k = format!("met.{r}");
            if h.on(&k) {
                return late("they have met before");
            }
            h.set(&k, 1.0);
            h.add("gold", 250.0);
            h.add("exp", 300.0);
        }
        "riddle" | "scale" | "spar" => {
            let i = int(1)?;
            let Some(q) = PEAKS.get(i) else { return lie("there is no such dragon") };
            need(m.near(q.x as f32, q.z as f32, 160.0), "that dragon is somewhere else")?;
            if p[0] == "spar" {
                if !m.pail("spar", 1.0, 1.0, 1.0 / 60.0) {
                    return late("again tomorrow");
                }
                h.add("exp", 1800.0);
                return Ok(());
            }
            let k = format!("wyrm.{i}.{}", p[0]);
            if h.get(&k) == day + 1.0 {
                return late("once a day");
            }
            h.set(&k, day + 1.0);
            if p[0] == "scale" {
                need(h.get(&format!("wyrm.{i}.r")) > 60.0, "that dragon is no friend")?;
                give(h, "scale", 1.0);
            } else {
                h.add("exp", t.upto("exp", 400.0));
            }
        }
        "skywalk" => {
            need(h.on("conquered.abyss"), "that is learned at the bottom of the Labyrinth")?;
            h.set("spell.skywalk", 1.0);
        }

        // ---------- the arena and the yard ----------
        "champion" | "duel" | "cup" => {
            let i = int(1)?;
            let won = p.contains(&"won");
            let fought = m.ring.is_some_and(|r| m.now - r > if won { 5.0 } else { 0.5 });
            if !m.near(ARENA[0], ARENA[1], 60.0) || !fought || !m.pail("bouts", 1.0, 2.0, 0.1) {
                return late("nobody has seen that bout");
            }
            if p[0] == "champion" {
                let Some(c) = CHAMPIONS.get(i).filter(|_| won && i <= h.u("arena") as usize) else { return lie("that champion is not next") };
                let first = h.u("arena") as usize <= i;
                if first {
                    h.set("arena", (i + 1) as f64);
                }
                h.add("gold", if first { c.prize } else { (c.prize as f32 * 0.3).round() as u32 } as f64);
                h.add("exp", (c.prize as f32 * if first { 0.8 } else { 0.3 }).round() as f64);
                return Ok(());
            }
            let lv = rival(w, i)?;
            if won {
                h.add("duels.w", 1.0);
                h.add("gold", (40 + lv * 14) as f64);
            }
            h.add("exp", if won { 60 + lv * 22 } else { 25 } as f64);
            if p[0] == "cup" {
                let s = int(2)?;
                if m.cup != Some(s) {
                    return late("nobody has seen that cup");
                }
                m.cup = if won && s < 2 { Some(s + 1) } else { None };
                if !won {
                    h.add("gold", [0.0, 60.0, 200.0][s.min(2)]);
                } else if s == 2 {
                    let lv = level(h);
                    h.add("gold", (500 + lv * 45) as f64);
                    h.add("cups", 1.0);
                    h.add("exp", (700 + lv * 60) as f64);
                }
            }
        }
        "enter" => {
            need(m.near(ARENA[0], ARENA[1], 60.0), "the arena is somewhere else")?;
            pay_for(h, 50.0)?;
            m.cup = Some(0);
        }
        "wager" => {
            need(m.near(ARENA[0], ARENA[1], 60.0), "the arena is somewhere else")?;
            pay_for(h, 50.0)?;
            m.bet = Some((50.0, m.now));
        }
        "bet" => {
            let Some((n, at)) = m.bet.take() else { return late("nobody has seen that bet") };
            let won = arg(1) == "won";
            if won && m.now - at < 5.0 {
                return late("that bout was too short");
            }
            h.add("gold", if won { n * 2.0 } else { n });
        }
        "partner" => {
            let i = int(1)?;
            let won = arg(2) == "won";
            let Some(c) = PARTNERS.get(i) else { return lie("nobody by that number") };
            if !in_yard(m, 60.0) || !m.pail("partner", 1.0, 2.0, 0.12) {
                return late("nobody has seen that bout");
            }
            let lv = (level(h) as i32 + c.gap).max(1) as u32;
            h.add("exp", if won { 40 + lv * 9 } else { 20 + lv * 4 } as f64);
            if won {
                h.add(&format!("spars.{i}"), 1.0);
            }
        }
        "drill" => {
            let n = int(1)?.min(600) as f64;
            if !in_yard(m, 60.0) || !m.pail("drill", 1.0, 1.0, 0.03) {
                return late("nobody has seen that drill");
            }
            h.add("gold", (n * 0.6).round());
            h.add("exp", n * 2.0);
        }

        // ---------- the law, and growing up ----------
        "fine" | "gaol" => {
            let k = format!("debts.{}", arg(1));
            let owed = h.get(&k).max(0.0);
            if p[0] == "fine" {
                pay_for(h, owed)?;
            } else {
                h.add("gold", -h.get("gold").min(owed));
            }
            h.set(&k, 0.0);
        }
        "raise" => {
            let l: Vec<&(String, f64)> = t.list.iter().filter(|l| l.0.starts_with("stats.")).collect();
            need(l.iter().all(|l| l.1 >= 0.0 && l.1.fract() == 0.0 && STATS.contains(&&l.0[6..])), "there is no such trait")?;
            if l.iter().map(|l| l.1).sum::<f64>() as i32 > free_points(h) {
                return late("no points are left");
            }
            for (k, v) in l {
                h.add(k, *v);
            }
        }
        // what the crystal says was decided when the hero was made
        "birth" => {
            need(!h.on("born"), "nobody is born twice")?;
            h.set("born", 1.0);
            let fate = h.word("fate").to_string();
            for (id, rank) in fate.split(',').filter_map(|f| f.split_once(':')) {
                h.say(&format!("gift.{id}"), rank);
                h.set(&format!("learned.{id}"), 1.0);
            }
            h.say("fate", "");
        }
        // everything else can only cost something
        _ => {
            let mut bad = None;
            for (k, v) in t.list {
                let gone = |a: &str| k.starts_with(a) && h.get(k) + v <= 0.0;
                let ok = if burden(k) { *v >= 0.0 } else if k.starts_with("job.") || k.starts_with("taken.") { gone("job.") || gone("taken.") } else { *v <= 0.0 && (k == "gold" || k.starts_with("bag.")) };
                if ok {
                    let n = (h.get(k) + v).max(0.0);
                    h.set(k, n);
                } else if bad.is_none() {
                    bad = Some(format!("{k} {v:+} for no reason"));
                }
            }
            if let Some(b) = bad {
                return lie(b);
            }
        }
    }
    Ok(())
}
pub fn ore_xp(kind: &str) -> u32 {
    match kind {
        "coal" => 6,
        "copper" => 10,
        "iron" => 22,
        "silver" => 60,
        "mythril" => 180,
        "adamant" => 460,
        "orichalcum" => 1100,
        "gem" => 90,
        _ => 20,
    }
}
/// The crystal reads somebody new. Most have one gift, some none, and very few two or three.
pub fn fate(cls: &str, roll: &mut dyn FnMut() -> f64) -> Vec<(&'static str, &'static str)> {
    let mut r = roll();
    let mut n = 0;
    for c in [0.04, 0.9489, 0.01] {
        r -= c;
        if r < 0.0 {
            break;
        }
        n += 1;
    }
    let mut pool: Vec<&'static str> = LIBRARY.iter().filter(|t| t.cls == cls && t.id != secondary(cls)).map(|t| t.id).collect();
    let mut out = Vec::new();
    for _ in 0..n {
        if pool.is_empty() {
            break;
        }
        let id = pool.swap_remove(((roll() * pool.len() as f64) as usize).min(pool.len() - 1));
        let r = roll() * 0.999;
        let mut sum = 0.0;
        let rank = RANKS[..6].iter().find(|k| { sum += k.1; r < sum }).map_or("F", |k| k.0);
        out.push((id, rank));
    }
    out
}

#[cfg(test)]
mod frontier_tests {
    use super::*;

    fn act(h: &mut Hero, w: &mut Hero, m: &mut Mind, why: &str) -> Done {
        judge(h, w, m, &Told { why, list: &[], words: &[] })
    }

    #[test]
    fn wardrobe_and_gear_are_conserved() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let purchase = |id: &str, h: &mut Hero| {
            let k = format!("wardrobe.{id}");
            let mut world=Hero::default();
            let day=(0..100).find(|d|crate::equipment::offer("empire",*d,&k).is_some()).unwrap_or_default();
            world.set("day",day as f64);
            let v=crate::equipment::offer("empire",day,&k).unwrap_or_default().0;
            judge(h,&mut world,&mut Mind::default(),&Told {why:&format!("own {k}"),list:&[(k,v as f64)],words:&[]})
        };
        assert!(purchase("invented",&mut h).is_err());
        assert!(purchase("iris",&mut h).is_err());
        h.set("gold",1e6);
        assert!(purchase("wine",&mut h).is_ok());
        let price=(0..100).find_map(|d|crate::equipment::offer("empire",d,"wardrobe.wine")).unwrap().1;
        assert_eq!(h.u("gold"),1000000-price);
        assert!(purchase("wine",&mut h).is_err());
        h.set("exp",1e6);
        h.set("gold",500.);
        let key = "gear.knight.a";
        assert!(judge(&mut h,&mut w,&mut m,&Told{why:"own gear.knight.a",list:&[(key.into(),1.)],words:&[]}).is_ok());
        assert_eq!(h.u("bag.a.knight.0"),1);
        assert!(act(&mut h,&mut w,&mut m,"wear a.knight.2").is_err());
        assert!(act(&mut h,&mut w,&mut m,"wear a.knight.0").is_ok());
        assert!(act(&mut h,&mut w,&mut m,"wear a.knight.1").is_ok());
        assert_eq!((h.u(key),h.u("bag.a.knight.1"),h.u("bag.a.knight.0")),(1,0,1));
        // what is made in a manner of its own is bought on the day it lies there, and never what there is only one of
        h.set("gold", 1e9);
        h.set("bag.scale", 99.0);
        let buy = |h: &mut Hero, w: &mut Hero, m: &mut Mind, n: usize| judge(h, w, m, &Told { why: "own gear.knight.a", list: &[(key.into(), n as f64 - 1.0)], words: &[] });
        let city = m.town().unwrap_or("empire");
        let day = (0..99).find(|d| !crate::equipment::fine(&w, city, *d, 'a', "knight").is_empty()).unwrap();
        w.set("day", day as f64);
        let l = crate::equipment::fine(&w, city, day, 'a', "knight");
        let other = crate::arms::made('a', 5).find(|n| !l.contains(n)).unwrap();
        for n in [other, crate::arms::sole('a', 0), 9999] { assert!(buy(&mut h, &mut w, &mut m, n).is_err(), "{n}"); }
        buy(&mut h, &mut w, &mut m, l[0]).unwrap();
        assert_eq!((h.u(key), h.u("bag.a.knight.1"), h.get("gold")), (l[0] as u32, 1, 1e9 - crate::arms::cost('a', l[0]) as f64));
        assert!(act(&mut h, &mut w, &mut m, &format!("wear a.knight.{}", crate::arms::sole('a', 0))).is_err(), "one has to have found it");
        assert!(act(&mut h, &mut w, &mut m, &format!("forge knight {} a", crate::arms::sole('a', 0))).is_err());
    }

    #[test]
    fn a_chat_is_nobodys_business_but_an_audience_is_kept() {
        assert!(!kept("met.empire|Smith|-1183|272") && kept("met.elf") && kept("met.human") && kept("bag.apple"));
    }
    #[test]
    fn mouse_actions_are_independent_of_gifts() {
        for c in CLASSES.iter() {
            for t in LIBRARY.iter().filter(|t| t.cls == c.id) {
                assert!(t.bindings().all(|k| !matches!(k, "lmb" | "rmb")));
            }
            for i in 0..50 {
                assert!(fate(c.id, &mut || i as f64 / 50.).iter().all(|g| g.0 != secondary(c.id)));
            }
        }
        assert!(tome("hunter.rmb").unwrap().bindings().next().is_some());
        assert_eq!(secondary("hunter"), "hunter.knife");
    }
    #[test]
    fn the_knight_keeps_both_a_gift_and_the_shield() {
        let gifts = fate("knight", &mut || 0.5);
        assert_eq!(gifts.len(), 1);
        assert_ne!(gifts[0].0, "knight.rmb");
        assert!(LIBRARY.iter().filter(|t| t.cls == "knight").all(|t| t.bindings().all(|k| k != "rmb")));
    }

    #[test]
    fn only_a_paid_for_tent_can_be_recovered_once_and_locally() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        for why in ["craft tent", "craft campfire", "craft waterskin", "craft gold", "tent", "strike"] {
            assert!(act(&mut h, &mut w, &mut m, why).is_err());
        }
        assert_eq!(h.u("bag.tent") + h.u("bag.campfire") + h.u("skins"), 0);
        h.set("bag.hide", 3.);
        h.set("bag.stick", 5.);
        act(&mut h, &mut w, &mut m, "craft tent").unwrap();
        assert_eq!((h.u("bag.hide"), h.u("bag.stick"), h.u("bag.tent")), (0, 0, 1));
        let site = [("tent.x".into(), -2.), ("tent.z".into(), 1.)];
        let pitch = Told { why: "tent", list: &site, words: &[] };
        m.pos = [45., 45.];
        assert!(judge(&mut h, &mut w, &mut m, &pitch).is_err());
        m.pos = [0., 0.];
        judge(&mut h, &mut w, &mut m, &pitch).unwrap();
        assert!((7198.0..=7200.0).contains(&(h.get("tent.until") - wall_time())));
        assert!(act(&mut h, &mut w, &mut m, "decay").is_err());
        m.pos = [20., 0.];
        assert!(act(&mut h, &mut w, &mut m, "strike").is_err());
        m.pos = [0., 0.];
        act(&mut h, &mut w, &mut m, "strike").unwrap();
        assert!(act(&mut h, &mut w, &mut m, "strike").is_err());
        assert_eq!(h.u("bag.tent"), 1);
        judge(&mut h, &mut w, &mut m, &pitch).unwrap();
        h.set("tent.until", 1.);
        assert!(Hero::read(&h.text()).unwrap().list("tent.").is_empty());
        assert!(act(&mut h, &mut w, &mut m, "strike").is_err());
        assert_eq!(h.u("bag.tent"), 0);
    }

    #[test]
    fn local_desks_allow_registration_only_on_the_surface() {
        for race in ["elf","beast","orc","demon","dwarf"] {
            let (_,x,z)=crate::places::home_branch(race).unwrap();
            let mut h=Hero::fresh("Ash","hunter",race);
            let (mut w,mut m)=(Hero::default(),Mind::default());
            m.pos=[x,z];
            m.place=1;
            assert!(act(&mut h,&mut w,&mut m,"join adventurer").is_err());
            m.place=0;
            m.pos=[x+7.,z];
            assert!(act(&mut h,&mut w,&mut m,"join adventurer").is_err());
            m.pos=[x,z];
            act(&mut h,&mut w,&mut m,"join adventurer").unwrap();
            assert!(h.on("adventurer"));
        }
    }

    #[test]
    fn guilds_are_optional_and_earned_at_the_desk() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        h.set("bag.hide", 2.);
        for guild in ["adventurer", "merchant"] {
            assert!(kept(guild) && !h.on(guild));
            assert!(act(&mut h, &mut w, &mut m, &format!("join {guild}")).is_err());
        }
        m.pos = HOUSES[29].at(DESK[0], DESK[1]);
        assert!(act(&mut h, &mut w, &mut m, "sell guild empire hide").is_err());
        // the merchants have houses of their own, and so do their members' prices
        assert!(act(&mut h, &mut w, &mut m, "join merchant").is_err());
        let hall = HOUSES.iter().find(|q| q.what == Use::Merchants).unwrap();
        m.pos = hall.at(DESK[0], DESK[1]);
        assert!(act(&mut h, &mut w, &mut m, "join adventurer").is_err());
        act(&mut h, &mut w, &mut m, "join merchant").unwrap();
        assert!(act(&mut h, &mut w, &mut m, "accept 1").is_err());
        act(&mut h, &mut w, &mut m, "sell guild empire hide").unwrap();
        assert_eq!(h.u("bag.hide"), 1);
        m.pos = HOUSES[29].at(DESK[0], DESK[1]);
        assert!(act(&mut h, &mut w, &mut m, "sell guild empire hide").is_err());
        act(&mut h, &mut w, &mut m, "join adventurer").unwrap();
        act(&mut h, &mut w, &mut m, "sell guild empire hide").unwrap();
        assert!(h.on("merchant") && h.on("adventurer"));
    }
    #[test]
    fn a_room_is_paid_for_and_nobody_else_gets_it() {
        let (mut ada, mut bo) = (Hero::fresh("Ada", "knight", "human"), Hero::fresh("Bo", "hunter", "elf"));
        let (mut w, mut m) = (Hero::default(), Mind::default());
        (ada.set("gold", 200.0), bo.set("gold", 100.0));
        w.set("day", 3.0);
        w.set("clock", 0.5);
        let i = HOUSES.iter().position(|h| h.inn()).unwrap();
        let g = HOUSES.iter().position(|h| !h.inn()).unwrap();
        assert!(["inn.camp", "inn.room", "inn.until"].iter().all(|k| kept(k)));
        assert!(act(&mut ada, &mut w, &mut m, &format!("lodge {i} 0")).is_err(), "from afar");
        m.pos = [HOUSES[i].x, HOUSES[i].z];
        for odd in [format!("lodge {i} 4"), format!("lodge {g} 0"), "lodge 99 0".into(), "lodge".into(), "lodge tent".into()] {
            assert!(act(&mut ada, &mut w, &mut m, &odd).is_err(), "{odd}");
        }
        act(&mut ada, &mut w, &mut m, &format!("lodge {i} 0")).unwrap();
        assert_eq!((ada.get("gold"), ada.get("inn.until"), ada.u("inn.camp"), ada.u("inn.room")), (200.0 - RENT[0] as f64, 4.5, 2 + i as u32, 0));
        assert!(act(&mut bo, &mut w, &mut m, &format!("lodge {i} 0")).is_err());
        assert_eq!(bo.get("gold"), 100.0);
        act(&mut bo, &mut w, &mut m, &format!("lodge {i} 2")).unwrap();
        // whoever takes another room gives the first one back
        act(&mut ada, &mut w, &mut m, &format!("lodge {i} 1")).unwrap();
        assert_eq!((w.get(&format!("room.{i}-0.t")), w.get(&format!("room.{i}-1.t"))), (0.0, 4.5));
        // and the day after it is free again
        w.set("day", 4.0);
        w.set("clock", 0.6);
        act(&mut bo, &mut w, &mut m, &format!("lodge {i} 1")).unwrap();
    }
    #[test]
    fn the_last_letter_is_given_by_a_guildmaster_for_a_quest_of_that_rank() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        h.set("adventurer", 1.0);
        h.set("rank", 5.0);
        let q = HOUSES.iter().find(|q| q.what == Use::Guild).unwrap();
        m.pos = q.at(AUDIENCE[0], AUDIENCE[1]);
        assert!(act(&mut h, &mut w, &mut m, "crown").is_err(), "for nothing");
        h.set("deed.s", 1.0);
        let there = std::mem::replace(&mut m.pos, [0.0, 0.0]);
        assert!(act(&mut h, &mut w, &mut m, "crown").is_err(), "from afar");
        m.pos = there;
        act(&mut h, &mut w, &mut m, "crown").unwrap();
        assert_eq!(h.u("rank"), 6);
        assert!(act(&mut h, &mut w, &mut m, "crown").is_err());
        assert!(kept("deed.s"));
    }

    #[test]
    fn gear_is_taken_off_once_and_clothes_are_paid_for() {
        let mut h = Hero::fresh("Ada", "hunter", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let mut told = |h: &mut Hero, why: &str, l: &[(&str, f64)]| judge(h, &mut w, &mut m, &Told { why, list: &l.iter().map(|l| (l.0.to_string(), l.1)).collect::<Vec<_>>(), words: &[] });
        let full = crate::growth::life(&h);
        told(&mut h, "strip a", &[]).unwrap();
        assert!(told(&mut h, "strip a", &[]).is_err() && told(&mut h, "strip x", &[]).is_err());
        assert_eq!((h.u("bag.a.hunter.0"), h.on("off.a")), (1, true));
        assert!(crate::growth::life(&h) <= full && crate::growth::defence(&h)[1] == 0.0);
        // on again, and nothing comes of it
        told(&mut h, "wear a.hunter.0", &[]).unwrap();
        assert_eq!((h.u("bag.a.hunter.0"), h.on("off.a"), h.get("gear.hunter.a")), (0, false, 0.0));
        assert!(told(&mut h, "wear a.hunter.0", &[]).is_err());
        // whoever buys something better with empty hands does not get the old one twice
        h.set("gold", 1e6);
        h.set("exp", 1e6);
        told(&mut h, "strip w", &[]).unwrap();
        told(&mut h, "own gear.hunter.w", &[("gear.hunter.w", 1.0)]).unwrap();
        assert_eq!((h.u("bag.w.hunter.0"), h.on("off.w"), h.get("gear.hunter.w")), (1, false, 1.0));
        // clothes
        let gold = h.get("gold");
        let coat = "closet.top.24.983957";
        let (quality,price)=crate::equipment::offer("empire",0,coat).unwrap();
        assert!(told(&mut h,&format!("own {coat}"),&[(coat,7.)]).is_err());
        told(&mut h, &format!("own {coat}"), &[(coat, quality as f64)]).unwrap();
        assert_eq!(gold - h.get("gold"), price as f64);
        assert!(told(&mut h, &format!("own {coat}"), &[(coat, 1.0)]).is_err(), "that is one's own already");
        for odd in ["closet.top.99.983957", "closet.top.024.983957", "closet.crown.1.983957", "closet.top.24.98395", "closet.top.24.98395G", "closet.top.24.983957.1", "closet.top"] {
            assert!(told(&mut h, &format!("own {odd}"), &[(odd, 1.0)]).is_err(), "{odd}");
        }
        assert!(kept(coat) && kept("off.w"));
    }

    #[test]
    fn a_hunter_practises_the_knife_and_nobody_elses_skill() {
        let mut h = Hero::fresh("Ada", "hunter", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let mut told = |k: &str| judge(&mut h, &mut w, &mut m, &Told { why: "practice", list: &[(format!("mastery.{k}"), 0.1)], words: &[] });
        told("hunter.knife").unwrap();
        told("hunter.lmb").unwrap();
        assert!(told("knight.rmb").is_err() && told("alchemist.swap").is_err() && told("hunter.nonsense").is_err());
    }

    #[test]
    fn a_glowcap_cannot_be_harvested_twice_or_from_afar() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let pick = Told { why: "pick glowcap 0,0.1", list: &[("bag.shroom".into(), 1.)], words: &[] };
        m.pos = [500., 0.];
        assert!(judge(&mut h, &mut w, &mut m, &pick).is_err());
        m.pos = [48., 48.];
        judge(&mut h, &mut w, &mut m, &pick).unwrap();
        assert!(judge(&mut h, &mut w, &mut m, &pick).is_err());
        assert_eq!(h.u("bag.shroom"), 1);
        assert!((1198.0..=1200.0).contains(&(w.get("picked.0,0.1") - wall_time())));
    }

    #[test]
    fn a_village_store_is_traded_with_once_it_is_built_and_only_there() {
        use crate::sites::{built, finish, job, key, works, Kind};
        let v = 1;
        let (n, c) = (job(Kind::Store, v), &crate::lands::STOPS[v]);
        let mut h = Hero::fresh("Ada", "knight", "human");
        h.set("gold", 1000.0);
        h.set("bag.log", 3.0);
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let told = |h: &mut Hero, w: &mut Hero, m: &mut Mind, why: &str| judge(h, w, m, &Told { why, list: &[], words: &[] });
        let (city, food) = (crate::trade::village_id(v), crate::goods::CROFTS[v][0]);
        m.pos = [c.x as f32 + 12.0, c.z as f32];
        let sell = format!("sell store {city} log");
        assert!(told(&mut h, &mut w, &mut m, &sell).is_err(), "there is no store yet");
        w.set(&key(n, "t"), 1.0);
        assert!(works(&w, n).is_some() && told(&mut h, &mut w, &mut m, &sell).is_err(), "nor is there while they build");
        finish(&mut w, n, 3.0);
        assert!(built(&w, n));
        told(&mut h, &mut w, &mut m, &sell).unwrap();
        assert!(h.get("gold") > 1000.0 && h.u("bag.log") == 2);
        let k = format!("stock.{}.{food}", crate::trade::open_books(&mut w, "store", city));
        w.set(&k, 2.0);
        told(&mut h, &mut w, &mut m, &format!("buy store {city} {food}")).unwrap();
        assert_eq!((h.u(&format!("bag.{food}")), w.get(&k)), (1, 1.0));
        // what they do not trade in, somewhere else, in another village's name, and from far away
        for odd in ["buy store v1 iron", "sell store v1 iron", "buy store v99 bread", "buy store empire bread", "buy store v0 bread", "buy store  bread"] {
            assert!(told(&mut h, &mut w, &mut m, &odd.replace("v1 ", &format!("{city} "))).is_err(), "{odd}");
        }
        m.pos = [c.x as f32 + 90.0, c.z as f32];
        assert!(told(&mut h, &mut w, &mut m, &sell).is_err(), "too far off");
    }

    #[test]
    fn what_a_town_needs_is_brought_and_paid_for() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        h.set("adventurer", 1.0);
        let (mut w, mut m) = (Hero::default(), Mind::default());
        m.pos = HOUSES[29].at(DESK[0], DESK[1]);
        let i = HUNTS.iter().position(|q| q.0 == "ore:coal").unwrap() as f64 + 1.0;
        for (k, v) in [("h", i), ("n", 8.0), ("g", 90.0), ("p", 1.0)] {
            w.set(&format!("bounty.105.{k}"), v);
        }
        act(&mut h, &mut w, &mut m, "accept 105").unwrap();
        h.set("bag.coal", 7.0);
        assert!(act(&mut h, &mut w, &mut m, "claim 105").is_err(), "one is missing");
        h.set("bag.coal", 9.0);
        let gold = h.get("gold");
        act(&mut h, &mut w, &mut m, "claim 105").unwrap();
        assert_eq!((h.get("gold") - gold, h.u("bag.coal")), (90.0, 1));
        assert_eq!(crate::goods::shops("empire").iter().map(|k| w.get(&format!("stock.empire.{k}.coal"))).sum::<f64>(), 8.0);
        assert!(act(&mut h, &mut w, &mut m, "claim 105").is_err(), "and only once");
    }
    #[test]
    fn whoever_held_a_town_is_thanked_once_and_nobody_else_is() {
        use crate::sieges::{begin, fate, Siege, FALLEN};
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let mut h = Hero::fresh("Ada", "knight", "human");
        h.set("adventurer", 1.0);
        assert!(act(&mut h, &mut w, &mut m, "defend 1").is_err(), "nobody has come");
        let s = begin(&mut w, 0, 9, 3, 4.0, &mut || 0.5).unwrap();
        let key = s.key(3);
        let prey = crate::sieges::prey_of(key, &w).unwrap();
        assert!(act(&mut h, &mut w, &mut m, &format!("kill {key}")).is_err(), "nobody has fallen");
        m.witness(Fallen { key, prey, at: 0.0, due: true, carved: false });
        act(&mut h, &mut w, &mut m, &format!("kill {key}")).unwrap();
        assert_eq!((h.u("horde.no"), h.u("horde.n")), (1, 1));
        assert!(act(&mut h, &mut w, &mut m, "defend 1").is_err(), "it is not over");
        (0..s.n).for_each(|i| w.set(&fate(i), FALLEN));
        w.set("siege.w", 1.0);
        assert!(act(&mut Hero::fresh("Bo", "mage", "elf"), &mut w, &mut m, "defend 1").is_err(), "somebody who was elsewhere");
        assert!(act(&mut h, &mut w, &mut m, "defend 2").is_err() && act(&mut h, &mut w, &mut m, "defend").is_err());
        let (gold, exp) = (h.get("gold"), h.get("exp"));
        act(&mut h, &mut w, &mut m, "defend 1").unwrap();
        let s = Siege::read(&w, 0.0).unwrap();
        assert_eq!((h.get("gold") - gold, h.get("exp") - exp, h.u("standing"), h.u("horde.won")), (s.gold() as f64, s.xp() as f64, s.standing(), 1));
        assert!(act(&mut h, &mut w, &mut m, "defend 1").is_err(), "and only once");
        // a town that fell has nothing to thank anybody with
        h.set("horde.paid", 0.0);
        w.set("siege.w", 2.0);
        assert!(act(&mut h, &mut w, &mut m, "defend 1").is_err());
        assert!(kept("horde.n") && !crate::deeds::kept("hordes"));
    }
    #[test]
    fn whoever_drove_a_tribe_out_has_what_they_left() {
        let (mut w, mut m) = (Hero::default(), Mind::default());
        let mut h = Hero::fresh("Ada", "knight", "human");
        let t = crate::tribes::found(&mut w, 2, 1200.0, 900.0, 0.0, 3.0).unwrap();
        w.set("day", 4.0);
        assert!(act(&mut h, &mut w, &mut m, "rout 1").is_err());
        for i in 1..=3 {
            let key = t.key(i);
            m.witness(Fallen { key, prey: crate::tribes::prey_of(key, &w).unwrap(), at: 0.0, due: true, carved: false });
            act(&mut h, &mut w, &mut m, &format!("kill {key}")).unwrap();
        }
        assert_eq!((h.u("warband.by"), h.u("warband.n")), (1, 3));
        assert!(act(&mut h, &mut w, &mut m, "rout 1").is_err(), "some of them still live there");
        w.set("tribe.2.f", 4.0);
        let gold = h.get("gold");
        assert!(act(&mut Hero::fresh("Bo", "mage", "elf"), &mut w, &mut m, "rout 1").is_err() && act(&mut h, &mut w, &mut m, "rout 2").is_err());
        act(&mut h, &mut w, &mut m, "rout 1").unwrap();
        assert!(h.get("gold") > gold + 300.0 && h.u("deed.tribes") == 1 && kept("deed.tribes") && kept("warband.n"));
        assert!(act(&mut h, &mut w, &mut m, "rout 1").is_err(), "and only once");
    }

    #[test]
    fn what_was_left_of_the_story_is_put_away() {
        let mut h = Hero::fresh("Ada", "knight", "human");
        for (k, v) in [("quest", 3.0), ("contract.4", 1.0), ("job.8", 2.0), ("job.140", 1.0), ("track", 9.0), ("sketch.fox", 1.0)] {
            h.set(k, v);
        }
        tidy(&mut h);
        assert_eq!((h.u("quest"), h.u("job.8"), h.u("job.140"), h.u("track")), (0, 0, 1, 0));
        assert!(h.list("contract.").is_empty() && h.list("sketch.").is_empty());
    }
}
