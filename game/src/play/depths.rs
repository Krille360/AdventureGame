//! The dungeons. Every floor is laid out when one steps into it: rooms, passages, torches, ore, coffers, monsters and
//! a guardian in front of the stairs. Only the floor one stands on exists, far to the east where nobody else goes.

use super::kinds::*;
use super::*;
use crate::world::built::{read_parts, Still};
use ink::bin::Bin;

pub struct Floor {
    pub boss: &'static str,
    pub k: i32,
    pub gold: u32,
    pub ore: &'static [&'static str],
    pub mobs: &'static [&'static str],
}
pub struct Dungeon {
    pub id: &'static str,
    pub name: &'static str,
    pub lv: u32,
    pub line: &'static str,
    pub light: u32,
    pub fog: u32,
    pub floors: &'static [Floor],
}
macro_rules! f {
    ($b:expr, $k:expr, $g:expr, $o:expr, $m:expr) => {
        Floor { boss: $b, k: $k, gold: $g, ore: &$o, mobs: &$m }
    };
}
pub static DUNGEONS: [Dungeon; 3] = [
    Dungeon { id: "hollow", name: "The Hollow Cellars", lv: 2, line: "Somebody dug these. Nobody remembers who, or what for.", light: 0xffb25e, fog: 0x2a1f1a, floors: &[f!("slimeking", 0, 120, ["coal", "copper"], ["slime"]), f!("broodqueen", 0, 420, ["copper", "iron", "coal"], ["spider", "goblin"]), f!("crystaltitan", 0, 1600, ["iron", "silver", "gem"], ["crystal", "spider"])] },
    Dungeon { id: "crypt", name: "The Sleepless Crypt", lv: 12, line: "The dead here were buried properly. They have complaints anyway.", light: 0x9fc8ff, fog: 0x161b2a, floors: &[f!("bonelord", 0, 2200, ["iron", "silver"], ["skeleton"]), f!("cantor", 1, 5200, ["silver", "gem"], ["skeleton", "wraith"]), f!("weeper", 1, 11000, ["silver", "mythril", "gem"], ["wraith", "skeleton"]), f!("lich", 2, 32000, ["mythril", "gem"], ["wraith", "skeleton", "demon"])] },
    Dungeon { id: "abyss", name: "The Sunken Labyrinth", lv: 24, line: "It was built to keep something in. Then somebody lost the key, and the map, and the architect.", light: 0xff8a4a, fog: 0x1a0f18, floors: &[f!("gorehorn", 2, 14000, ["mythril", "silver", "gem"], ["crystal", "spider"]), f!("asterion", 2, 30000, ["mythril", "gem"], ["minotaur"]), f!("obsidian", 3, 60000, ["mythril", "adamant", "gem"], ["crystal", "demon"]), f!("malgrath", 3, 110000, ["adamant", "orichalcum"], ["demon", "wraith"]), f!("heart", 4, 260000, ["orichalcum", "adamant", "gem"], ["demon", "minotaur"])] },
];
pub const FLOOR: f32 = 4.0;
pub const TILE: f32 = 4.0;
pub const SIDE: usize = 27;
pub const Z0: f32 = -(SIDE as f32) * TILE / 2.0;
fn hard(kind: &str) -> u32 {
    match kind {
        "coal" | "copper" => 2,
        "mythril" => 4,
        "adamant" => 5,
        "orichalcum" => 6,
        _ => 3,
    }
}
pub fn ore_colour(kind: &str) -> u32 {
    match kind {
        "coal" => 0x2a2630,
        "copper" => 0xc9764a,
        "iron" => 0x9aa1a8,
        "silver" => 0xcfd8f0,
        "mythril" => 0x7fe8dc,
        "adamant" => 0x5f9a78,
        "orichalcum" => 0xffb347,
        _ => 0xd94a5a,
    }
}
fn taunt(b: &str) -> &'static str {
    match b {
        "slimeking" => "“Blorp.” It sounds official.",
        "broodqueen" => "Eight eyes open. Then eight more, behind them.",
        "crystaltitan" => "The whole wall stands up.",
        "bonelord" => "“AT LAST! A witness! Tell them I was buried WITHOUT MY GOOD BOOTS!”",
        "cantor" => "“You are late for choir practice.”",
        "weeper" => "“Have you seen my husband? You have his eyes. Give them back.”",
        "lich" => "“Sign here. And here. And with your soul, here.”",
        "gorehorn" => "“MOO,” it says, and nobody laughs.",
        "asterion" => "“Six hundred years, and still they send me beginners with swords.”",
        "obsidian" => "The floor is getting warmer. The floor has a face.",
        "malgrath" => "“I have not slept since your gods were young. Do not bore me.”",
        "heart" => "“You came all the way down here. For me. How sweet. How very, very brief.”",
        _ => "“…”",
    }
}
pub struct Node {
    pub kind: &'static str,
    pub key: String,
    pub pos: Vec3,
    pub yaw: f32,
    pub size: f32,
    pub hp: u32,
}
/// The floor one stands on.
pub struct Deep {
    pub d: usize,
    pub f: usize,
    pub still: Vec<Still>,
    pub lamps: Vec<Vec3>,
    pub nodes: Vec<Node>,
    /// Place, which way it faces, and whether it is empty.
    pub chests: Vec<(Vec3, f32, bool)>,
    pub up: Vec3,
    pub spawn: Vec3,
    pub down: Vec3,
    pub seal: Vec3,
    pub hall: [f32; 4],
    pub grid: Vec<Vec<u8>>,
    pub seen: Vec<Vec<bool>>,
    pub boss: u32,
    pub clear: bool,
    /// Who lives here and where, the guardian last.
    pub mobs: Vec<(String, f32, f32)>,
    met: bool,
    t: f32,
}
impl Deep {
    pub fn def(&self) -> &'static Dungeon {
        &DUNGEONS[self.d]
    }
    pub fn floor(&self) -> &'static Floor {
        &DUNGEONS[self.d].floors[self.f]
    }
    pub fn in_hall(&self, p: Vec3) -> bool {
        p.x > self.hall[0] && p.x < self.hall[1] && p.z > self.hall[2] && p.z < self.hall[3]
    }
    pub fn relic(&self) -> Option<Vec3> {
        (self.clear && self.floor().boss == "heart").then(|| v3((self.hall[0]+self.hall[1])*0.5, FLOOR, self.hall[2]+11.0))
    }
    pub fn stairs(&self) -> (Vec3, Vec3, f32) {
        let v = self.up - self.spawn;
        let dir = v3(v.x, 0., v.z).norm();
        (v3(self.up.x, FLOOR, self.up.z), dir, v.flat().clamp(2.0, 5.0))
    }
    pub fn step_height(&self, p: Vec3) -> f32 {
        let (top, dir, len) = self.stairs();
        let delta = top - p;
        let t = delta.dot(dir);
        if t < -0.5 || t > len || delta.dot(dir.cross(Vec3::Y)).abs() > 1.45 { return FLOOR; }
        FLOOR + (12.0 * (1.0 - t.max(0.0) / len)).ceil() * 0.14
    }
    pub fn roof(&self, p: Vec3) -> f32 {
        FLOOR + if self.in_hall(p) { 10.5 } else { 5.4 }
    }
    /// The map draws itself as one walks: squares one has been near.
    fn chart(&mut self, p: Vec3) {
        let (i, j) = (((p.x - PIT) / TILE) as i32, ((p.z - Z0) / TILE) as i32);
        let mut q = vec![(i, j, 0)];
        let mut n = 0;
        while n < q.len() {
            let (i, j, d) = q[n];
            n += 1;
            if i < 0 || j < 0 || i >= SIDE as i32 || j >= SIDE as i32 || self.grid[i as usize][j as usize] == 0 {
                continue;
            }
            self.seen[i as usize][j as usize] = true;
            if d < 4 {
                for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if !q.iter().any(|o| o.0 == i + a && o.1 == j + b) {
                        q.push((i + a, j + b, d + 1));
                    }
                }
            }
        }
    }
}
pub(super) struct Raw {
    pub(super) still: Vec<Still>,
    blocks: Vec<Vec<f32>>,
    lamps: Vec<Vec<f32>>,
    nodes: Vec<(String, [f32; 5])>,
    chests: Vec<Vec<f32>>,
    mobs: Vec<(String, f32, f32)>,
    pub(super) at: [Vec3; 4],
    pub hall: [f32; 4],
    grid: String,
}
/// Reads one floor. The others are passed over.
fn read(n: usize) -> Raw {
    let mut b = Bin::new(include_bytes!("../../assets/depths.bin"));

    let floats = |b: &mut Bin, w: usize| -> Vec<Vec<f32>> { (0..b.i32()).map(|_| (0..w).map(|_| b.f32()).collect()).collect() };
    let mut i = 0;
    loop {
        let still = read_parts(&mut b, i == n);
        let blocks = floats(&mut b, 6);
        let lamps = floats(&mut b, 3);
        let nodes = (0..b.i32()).map(|_| (b.text(), std::array::from_fn(|_| b.f32()))).collect();
        let chests = floats(&mut b, 4);
        let mobs = (0..b.i32()).map(|_| (b.text(), b.f32(), b.f32())).collect();
        let at = std::array::from_fn(|_| v3(b.f32(), b.f32(), b.f32()));
        let hall = std::array::from_fn(|_| b.f32());
        let grid = b.text();
        if i == n {
            return Raw { still, blocks, lamps, nodes, chests, mobs, at, hall, grid };
        }
        i += 1;
    }
}
pub(super) fn number(d: usize, f: usize) -> usize {
    DUNGEONS[..d].iter().map(|d| d.floors.len()).sum::<usize>() + f
}

impl Play {
    /// Where a dungeon opens: the door, and where one comes out again, and which way it faces.
    pub fn gate(&self, d: usize) -> (Vec3, Vec3, f32) {
        let id = DUNGEONS[d].id;
        let (a, b) = (self.w.built.spot(&format!("gates2.{id}.door")).pos, self.w.built.spot(&format!("gates2.{id}.out")).pos);
        (a, b, (b - a).yaw() + PI)
    }
    pub fn raze(&mut self) {
        if self.deep.take().is_none() {
            return;
        }
        self.foes.retain(|f| !f.deep);
        self.w.solids.raze(PIT - 4.0);
        self.w.ways.forget();
        self.shots.clear();
        self.zones.clear();
        self.fx.clear();
        if self.camp.fire.is_some_and(|f| f.0.x > DEPTH) {
            self.camp.fire = None;
        }
    }
    pub fn enter(&mut self, d: usize, f: usize) {
        self.raze();
        let def = &DUNGEONS[d];
        let fl = &def.floors[f];
        let index = number(d, f);
        let r = self.next_floor.take().filter(|(i, _)| *i == index)
            .map_or_else(|| read(index), |(_, floor)| floor);
        let day = self.s.get("day");
        let solids = &mut self.w.solids;
        solids.deck(Deck { x0: PIT - 2.0, x1: PIT + SIDE as f32 * TILE + 2.0, z0: Z0 - 2.0, z1: -Z0 + 2.0, h0: FLOOR, h1: FLOOR });
        for b in &r.blocks {
            solids.block(Block { x: b[0], z: b[1], a: b[2], b: b[3], h: b[4], round: b[5] > 0.0 });
        }
        let mut count: HashMap<String, u32> = HashMap::new();
        let mut nodes = Vec::new();
        for (kind, v) in r.nodes {
            let n = count.entry(kind.clone()).or_insert(0);
            let key = format!("mined.{}.{f}.{kind}{n}", def.id);
            *n += 1;
            if self.s.get(&key) > day {
                continue;
            }
            self.w.solids.block(Block { x: v[0], z: v[2], a: 0.55, b: 0.55, h: 1.4, round: false });
            let kind = ORE.iter().chain(["coal", "gem"].iter()).find(|o| **o == kind).copied().unwrap_or("coal");
            nodes.push(Node { kind, key, pos: v3(v[0], v[1], v[2]), yaw: v[3], size: v[4], hp: hard(kind) });
        }
        let chests = r.chests.iter().enumerate().map(|(i, c)| {
            self.w.solids.block(Block { x: c[0], z: c[2], a: 0.6, b: 0.45, h: 1.2, round: false });
            (v3(c[0], c[1], c[2]), c[3], self.s.get(&format!("loot.{}.{f}.{i}", def.id)) > day)
        }).collect();
        let grid: Vec<Vec<u8>> = r.grid.split('/').map(|l| l.bytes().map(|b| b - b'0').collect()).collect();
        self.w.ways.forget();
        let boss_kill = format!("killed.{}.{f}", def.id);
        let up = !self.s.on(&boss_kill) || day >= self.s.get(&boss_kill) - 1.0 + 3.0;
        let mut deep = Deep { d, f, still: r.still, lamps: r.lamps.iter().map(|l| v3(l[0], l[1], l[2])).collect(), nodes, chests, up: r.at[0], spawn: r.at[1], down: r.at[2], seal: r.at[3], hall: r.hall, mobs: Vec::new(), seen: vec![vec![false; SIDE]; SIDE], grid, boss: 0, clear: !up, met: false, t: 0.0 };
        self.dismount(0);
        self.place(0, deep.spawn.x, deep.spawn.z);
        self.men[0].yaw = PI;
        self.view.yaw = PI;
        self.view.pitch = -0.2;
        deep.mobs = r.mobs.clone();
        deep.mobs.push((fl.boss.into(), (r.hall[0] + r.hall[1]) / 2.0, r.hall[2] + 11.0));
        // online the server says who lives here, once it knows that one has come
        let alone = self.net.is_none();
        for (kind, x, z) in r.mobs.iter().filter(|_| alone) {
            let i = self.spawn(kind, *x, *z, fl.k);
            let e = &mut self.foes[i];
            e.deep = true;
            if fl.k > 1 {
                e.c.name = e.kind().unwrap().name.into();
            }
        }
        if up && alone {
            let i = self.spawn(fl.boss, (r.hall[0] + r.hall[1]) / 2.0, r.hall[2] + 11.0, 0);
            let e = &mut self.foes[i];
            (e.deep, e.guardian, e.c.yaw) = (true, true, 0.0);
            deep.boss = e.c.id;
        }
        let at = deep.spawn;
        for id in self.men.iter().filter(|m| m.mate.is_some()).map(|m| m.id).collect::<Vec<_>>() {
            self.place(id, at.x + (id % 3) as f32 - 1.0, at.z + 1.4);
        }
        self.deep = Some(deep);
        self.arrive();

        self.shout(def.name, if f > 0 { format!("Floor {}", f + 1) } else { format!("“{}”", def.line) });
        self.store();
    }
    pub fn surface(&mut self) {
        let Some(d) = self.deep.as_ref().map(|d| d.d) else { return };
        let (_, out, yaw) = self.gate(d);
        self.raze();
        self.place(0, out.x, out.z);
        self.men[0].yaw = yaw + PI;
        self.view.yaw = yaw + PI;
        for id in self.men.iter().filter(|m| m.mate.is_some()).map(|m| m.id).collect::<Vec<_>>() {
            self.place(id, out.x + (id % 3) as f32 - 1.0, out.z + 1.0);
        }
        self.arrive();
        self.store();
    }
    /// The guardian is beaten: the stairs open, and the first time counts for good.
    pub fn deep_death(&mut self, id: u32) {
        let Some(l) = &mut self.deep else { return };
        if l.boss != id {
            return;
        }
        l.clear = true;
        let (def, f, down) = (l.def(), l.f, l.down);
        let last = f + 1 == def.floors.len();
        let k = format!("killed.{}.{f}", def.id);
        let first = !self.s.on(&k);
        let day = self.s.get("day");
        self.s.set(&k, day + 1.0);
        self.s.add(&format!("deed.boss:{}.{f}", def.id), 1.0);
        let m = format!("reach.{}", def.id);
        let far = self.s.get(&m).max(((f + 1).min(def.floors.len() - 1)) as f64);
        self.s.set(&m, far);
        if last {
            self.s.set(&format!("conquered.{}", def.id), 1.0);
        }
        self.snd("quest", None, 1.0);
        self.fx.pillar(down, 2.0, 9.0, def.light, 1.6);
        let g = if first { def.floors[f].gold } else { def.floors[f].gold / 4 };
        self.s.add("gold", g as f64);
        let name = self.foe(id).map_or(String::new(), |e| e.c.name.clone());
        let title = if last { format!("{} is conquered", def.name) } else { "The seal breaks".into() };
        self.notice(&title, &[format!("{name} falls. {g} gold lies among the bones."), if def.id == "abyss" && last { "Find the floating star where the Heart fell to learn Skywalk.".into() } else if last { "There is nothing below this. Probably.".into() } else { "The stairs down are open.".into() }]);
        self.store();
    }
    /// One stroke of the pickaxe. Gives what came loose.
    pub fn mine_at(&mut self, i: usize) -> Option<&'static str> {
        let day = self.s.get("day");
        let n = self.deep.as_mut()?.nodes.get_mut(i)?;
        n.hp = n.hp.saturating_sub(1);
        n.size *= 0.94;
        let (p, kind, hp) = (n.pos, n.kind, n.hp);
        self.snd("stone", Some(p), 0.8);
        self.fx.chunk(p + v3(0., 0.7, 0.), hex(ore_colour(kind)), 7, 4.0, 0.1, 1.0);
        self.fx.spark(p + v3(0., 0.8, 0.), 0xffe6a8, 6, 5.0, 0.05, 0.35, None);
        self.shake(0.05);
        if hp > 0 {
            return None;
        }
        let n = self.deep.as_mut()?.nodes.remove(i);
        self.w.solids.unblock(n.pos.x, n.pos.z);
        self.w.ways.forget();
        self.s.set(&n.key, day + 2.0);
        Some(kind)
    }
    /// Coffers below ground: gold, and something useful from the floor.
    pub fn loot_coffer(&mut self, i: usize) {
        let day = self.s.get("day");
        let Some(l) = &mut self.deep else { return };
        let (def, f) = (l.def(), l.f);
        let Some(c) = l.chests.get_mut(i).filter(|c| !c.2) else { return };
        c.2 = true;
        let p = c.0;
        let k = format!("loot.{}.{f}.{i}", def.id);
        self.show_open(k.clone());
        self.s.set(&k, day + 4.0);
        let g = (def.floors[f].gold as f32 * self.rng.range(0.12, 0.24)).round();
        self.s.add("gold", g as f64);
        self.snd("coin", Some(p), 1.0);
        self.fx.spark(p + v3(0., 0.8, 0.), 0xf0d27a, 26, 6.0, 0.06, 0.5, None);
        self.loot("gold".into(), g as u32, "");
        // The first coffer found in each dungeon holds one permanent charm.
        let key = format!("dew.{}", def.id);
        if !self.s.on(&key) {
            self.s.set(&key, 1.0);
            self.s.add("relic.dew", 1.0);
            self.loot("Dewstone (+0.5 mana/s)".into(), 1, "");
            self.tell("Dewstone attuned. Permanent +0.5 mana per second as a Mage.");
        }
        let o = def.floors[f].ore;
        let k = o[self.rng.below(o.len())];
        let n = 1 + self.rng.below(3) as i32;
        self.give(k, n);
        if self.rng.f() < 0.5 {
            let id = ["potion", "mana", "potion2", "mana2", "might"][self.rng.below(5)];
            let fine = self.rng.f() < 0.3;
            self.give(&if fine { format!("{id}~2") } else { id.into() }, 1);
        }
        self.store();
    }
    fn descend(&mut self, d: usize, f: usize) {
        self.enter(d, f);
        let floor = self.deep.as_ref().unwrap();
        let (top, dir, len) = floor.stairs();
        let start = top - dir * (len * 0.24);
        let y = floor.step_height(start);
        self.place(0, start.x, start.z);
        self.men[0].pos.y = y;
        self.view.yaw = (dir * -1.0).yaw();
        self.men[0].yaw = self.view.yaw;
        self.view.pitch = -0.28;
        self.arrive();
        self.stair_delay = 1.1;
    }
    pub fn depths_update(&mut self, dt: f32) {
        self.stair_delay = (self.stair_delay - dt).max(0.0);
        let hero = &self.men[0];
        let p = hero.pos;
        let walking = hero.alive && hero.air < 0.25 && self.stair_delay == 0.0 && self.open == Page::None;
        let wish = hero.wish.unwrap_or(Vec3::ZERO);
        let approaching = |at: Vec3| walking && wish.dot(v3(at.x-p.x,0.,at.z-p.z)) > 0.02;
        let mut next = None;
        if let Some(l) = &self.deep {
            if let Some(at) = l.relic().filter(|_| !self.s.on("spell.skywalk")) {
                if (p - at).len() < 1.9 && hero.alive {
                    self.s.set("spell.skywalk", 1.0);
                    self.notice("Skywalk learned", &["Shift + Space toggles Skywalk. Space raises you. Cast again to land.".into()]);
                    self.store();
                    return;
                }
            }
            let (d, f) = (l.d, l.f);
            if (p-l.up).flat() < 1.2 && approaching(l.up) {
                if f == 0 { self.surface(); } else {
                    self.enter(d, f-1);
                    let prev = self.deep.as_ref().unwrap();
                    let at = prev.down + (prev.seal-prev.down).norm() * 2.4;
                    self.place(0, at.x, at.z);
                    self.view.yaw = 0.0;
                    self.men[0].yaw = 0.0;
                    self.arrive();
                }
                self.stair_delay = 1.2;
                return;
            }
            if l.clear && (p-l.down).flat() < 14.0 {
                let last = f+1 == l.def().floors.len();
                if (p-l.down).flat() < 1.65 && approaching(l.down) {
                    if last { self.surface(); self.stair_delay = 1.2; } else { self.descend(d, f+1); }
                    return;
                }
                if !last { next = Some(number(d, f+1)); }
            }
        } else {
            for i in 0..DUNGEONS.len() {
                let (door, _, _) = self.gate(i);
                let dist = (p-door).flat();
                if dist < 14.0 {
                    next = Some(number(i, 0));
                    if dist < 2.35 && approaching(door) {
                        self.descend(i, 0);
                        return;
                    }
                }
            }
        }
        if let Some(index) = next {
            if self.next_floor.as_ref().is_none_or(|(i,_)| *i != index) {
                self.next_floor = Some((index, read(index)));
            }
        } else { self.next_floor = None; }
        let p = self.men[0].pos;
        let Some(l) = &mut self.deep else { return };
        l.t += dt;
        l.chart(p);
        if p.x < DEPTH {
            return self.raze();
        }
        if l.boss == 0 || l.met || !l.in_hall(p) {
            return;
        }
        l.met = true;
        let (id, b) = (l.boss, l.floor().boss);
        if let Some(e) = self.foe(id).filter(|e| !e.c.dead) {
            let (n, q) = (e.c.name.clone(), e.c.pos);
            self.alert(Who::Foe(id), Who::Man(0));
            self.shout(n, taunt(b));
            self.snd("horn", Some(q), 1.2);
            self.shake(0.4);
        }
    }
    /// Where the arrow points for a task below ground.
    pub fn deep_goal(&self, key: &str) -> Option<Vec3> {
        let (kind, what) = key.split_once(':')?;
        if kind == "boss" {
            let (id, f) = what.split_once('.')?;
            let f: usize = f.parse().ok()?;
            let d = DUNGEONS.iter().position(|d| d.id == id)?;
            if let Some(l) = self.deep.as_ref().filter(|l| l.d == d) {
                return Some(if l.f == f { self.foe(l.boss).filter(|b| !b.c.dead).map_or(l.down, |b| b.c.pos) } else if l.f < f { l.down } else { l.up });
            }
            return Some(self.gate(d).0);
        }
        let has = |f: &Floor| f.ore.contains(&what) || what == "silk" && f.mobs.contains(&"spider");
        let p = self.men[0].pos;
        if let Some(l) = self.deep.as_ref().filter(|l| has(l.floor())) {
            return Some(l.nodes.iter().filter(|n| n.kind == what).min_by(|a, b| (a.pos - p).flat().total_cmp(&(b.pos - p).flat())).map_or(l.down, |n| n.pos));
        }
        DUNGEONS.iter().position(|d| d.floors.iter().any(has)).map(|d| self.gate(d).0)
    }
}
