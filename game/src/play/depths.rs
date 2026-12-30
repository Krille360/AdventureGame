//! The dungeons. Every floor is laid out when one steps into it: rooms, passages, torches, ore, coffers, monsters and
//! a guardian in front of the stairs. Only the floor one stands on exists, far to the east where nobody else goes.

pub use lore::tables::{Dungeon, Floor, DUNGEONS};
use super::kinds::*;
use super::*;
use crate::world::built::{stairwell::{self, Sort}, Still};
use lore::wells;

pub const FLOOR: f32 = 4.0;
pub const TILE: f32 = 4.0;
pub const SIDE: usize = 39;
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
    /// The way on behind the guardian is shut, and stays so until it is beaten. For whoever came up that way it is open.
    pub barred: bool,
    /// Whether it has been said where one is.
    told: bool,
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
    warmed: usize,
}
impl Raw {
    /// Sends one more piece of the floor to the graphics card.
    pub(super) fn warm(&mut self) {
        if let Some(s) = self.still.get(self.warmed).filter(|_| !ink::gl::is_blind()) {
            s.mesh.get();
            self.warmed += 1;
        }
    }
}
/// A connected network of galleries, with a sanctuary at either end.
/// Only the seed and the shared loot table are required on the server.
pub(super) fn read(n: usize) -> Raw {
    let (d, _) = lore::prey::floor(n).unwrap();
    let stock = &lore::prey::BELOWS[n];
    let mut rng = Rng::new(179 + n as u32);
    let mut tiles = [[false; SIDE]; SIDE];
    let mut carve = |x: usize, z: usize, w: usize, h: usize| {
        for row in &mut tiles[x - w..=x + w] {
            row[z - h..=z + h].fill(true);
        }
    };
    carve(19, 5, 4, 3);
    carve(19, 34, 3, 2);
    // Link every chamber to a neighbour already reached from the previous row.
    let mut last = [19; 4];
    for row in 0..4 {
        let z = 12 + row * 5;
        let mut prev = 0;
        for col in 0..4 {
            let x = 5 + col * 8 + rng.below(4);
            carve(x, z, 1 + rng.below(3), 1 + rng.below(2));
            if row == 0 || (col > 0 && rng.below(3) != 0) {
                let a = if col == 0 { 19 } else { prev };
                for i in x.min(a)..=x.max(a) {
                    carve(i, z, 0, 0);
                }
                if col == 0 {
                    for j in 8..=z {
                        carve(19, j, 0, 0);
                    }
                }
            } else {
                for j in z - 5..=z {
                    carve(last[col], j, 0, 0);
                }
                for i in x.min(last[col])..=x.max(last[col]) {
                    carve(i, z, 0, 0);
                }
            }
            last[col] = x;
            prev = x;
        }
    }
    let entry = last[1 + rng.below(2)];
    for j in 27..=30 {
        carve(entry, j, 0, 0);
    }
    for i in entry.min(19)..=entry.max(19) {
        carve(i, 30, 0, 0);
    }
    carve(19, 31, 0, 1);
    let grid = tiles.iter().map(|r| r.iter().map(|&b| if b { '1' } else { '0' }).collect::<String>()).collect::<Vec<_>>().join("/");
    let mut blocks = vec![];
    let mut lamps = vec![];
    let mut sites = vec![];
    for i in 1..SIDE - 1 {
        for j in 1..SIDE - 1 {
            let (x, z) = (PIT + (i as f32 + 0.5) * TILE, Z0 + (j as f32 + 0.5) * TILE);
            let neighbours = [tiles[i - 1][j], tiles[i + 1][j], tiles[i][j - 1], tiles[i][j + 1]];
            if !tiles[i][j] {
                if neighbours.contains(&true) && !(i == 19 && matches!(j, 1 | 37)) {
                    blocks.push(vec![x, z, 2., 2., 11., 0.]);
                }
            } else {
                if (10..=29).contains(&j) && neighbours.iter().filter(|&&b| b).count() >= 3 {
                    sites.push((x, z));
                }
                if (i + j + n) % 7 == 0 {
                    lamps.push(vec![x, FLOOR + 3.7, z]);
                }
            }
        }
    }
    for i in 1..sites.len() {
        sites.swap(i, rng.below(i + 1));
    }
    let mut next = || sites.pop().expect("enough room for all inhabitants");
    let mobs = stock
        .mobs
        .iter()
        .map(|&id| {
            let (x, z) = next();
            (id.into(), x, z)
        })
        .collect();
    let mut nodes = vec![];
    for &(ore, count) in &stock.nodes {
        for _ in 0..count {
            let (x, z) = next();
            nodes.push((ore.into(), [x, FLOOR, z, rng.f() * TAU, rng.range(0.82, 1.18)]));
        }
    }
    let chests = (0..stock.coffers)
        .map(|_| {
            let (x, z) = next();
            vec![x, FLOOR, z, 0.]
        })
        .collect();
    let ends = ends(n);
    let [up, down] = ends.map(|e| {
        let [x, y, z] = e.door().0;
        v3(x, y, z)
    });
    let at = [up - v3(0., 0., 1.) * 0.6, up - v3(0., 0., 1.) * 3., down + v3(0., 0., 1.) * 0.8, down];
    let hall = [down.x - 18., down.x + 18., down.z, down.z + 28.];
    let mut still = vec![];
    if !ink::gl::is_blind() {
        still = crate::world::built::frontier::vaults(&grid, n);
        still.extend(ends.iter().zip([Sort::Start, Sort::Hall]).map(|(e, k)| stairwell::door(d, k, e)));
    }
    Raw { still, blocks, lamps, nodes, chests, mobs, at, hall, grid, warmed: 0 }
}
/// The two stairs of a floor: up to where one came from, and the ones behind the guardian.
pub(super) fn ends(n: usize) -> [wells::End; 2] {
    let mut l = wells::all().iter().flat_map(|w| [w.upper, w.lower]).filter(|e| e.place == n as u16 + 1);
    let (a, b) = (l.next().unwrap(), l.next().unwrap());
    // whichever of them is at the start
    if b.guarded() { [a, b] } else { [b, a] }
}
pub(super) use lore::prey::number;

/// What stands in the door behind the guardian while that is alive.
fn bar(l: &Deep) -> Block {
    Block { x: l.down.x, z: l.down.z - 0.72, a: 1.6, b: 0.2, h: 4.9, round: false }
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
    /// Goes to a floor at once, for whoever tries something out.
    pub fn enter(&mut self, d: usize, f: usize) {
        self.lay(d, f, false);
        self.dismount(0);
        let at = self.deep.as_ref().unwrap().spawn;
        self.place(0, at.x, at.z);
        (self.men[0].yaw, self.view.yaw, self.view.pitch) = (PI, PI, -0.2);
        for id in self.men.iter().filter(|m| m.mate.is_some()).map(|m| m.id).collect::<Vec<_>>() {
            self.place(id, at.x + (id % 3) as f32 - 1.0, at.z - 1.4);
        }
        self.arrive();
        self.store();
    }
    /// Lays out a floor, with everything on it and with the stairs at both ends. Whoever goes there is moved by others.
    /// `open` says that the way behind the guardian is not to be shut.
    pub(super) fn lay(&mut self, d: usize, f: usize, open: bool) {
        self.raze();
        let def = &DUNGEONS[d];
        let fl = &def.floors[f];
        let index = number(d, f);
        let r = self.fetch(index);
        let day = self.s.get("day");
        let solids = &mut self.w.solids;
        solids.deck(Deck { x0: PIT - 2.0, x1: PIT + SIDE as f32 * TILE + 2.0, z0: Z0 - 2.0, z1: -Z0 + 2.0, h0: FLOOR, h1: FLOOR, across: false });
        for b in &r.blocks {
            solids.block(Block { x: b[0], z: b[1], a: b[2], b: b[3], h: b[4], round: b[5] > 0.0 });
        }
        ends(index).into_iter().for_each(|e| solids.sink(e));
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
        let mut deep = Deep { d, f, still: r.still, lamps: r.lamps.iter().map(|l| v3(l[0], l[1], l[2])).collect(), nodes, chests, up: r.at[0], spawn: r.at[1], down: r.at[2], seal: r.at[3], hall: r.hall, mobs: Vec::new(), seen: vec![vec![false; SIDE]; SIDE], grid, boss: 0, clear: !up, met: false, t: 0.0, barred: false, told: false };
        // whoever comes up from below finds the way open
        if up && !open {
            deep.barred = true;
            self.w.solids.block(bar(&deep));
        }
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
        self.deep = Some(deep);
        self.w.ways.forget();
    }
    /// The guardian is beaten: the stairs open, and the first time counts for good.
    pub fn deep_death(&mut self, id: u32, earned: bool) {
        let Some(l) = &mut self.deep else { return };
        if l.boss != id {
            return;
        }
        l.clear = true;
        let (def, f, down) = (l.def(), l.f, l.down);
        self.unbar();
        let last = f + 1 == def.floors.len();
        if !earned {
            self.snd("quest", None, 1.0);
            return self.notice("The seal breaks", &["Somebody else has beaten the guardian. The stairs are open.".into()]);
        }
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
        self.s.why(format!("dig {}", n.key));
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
        let d = l.d;
        self.show_open(k.clone());
        self.s.why(format!("coffer {d} {f} {i}"));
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
    /// Opens the way behind the guardian.
    fn unbar(&mut self) {
        let Some(l) = self.deep.as_mut().filter(|l| l.barred) else { return };
        l.barred = false;
        let b = bar(l);
        self.w.solids.unblock(b.x, b.z);
        self.w.ways.forget();
    }
    pub fn depths_update(&mut self, dt: f32) {
        let hero = &self.men[0];
        let p = hero.pos;
        if let Some(l) = &self.deep {
            if let Some(at) = l.relic().filter(|_| !self.s.on("spell.skywalk")) {
                if (p - at).len() < 1.9 && hero.alive {
                    self.s.why("skywalk");
                    self.s.set("spell.skywalk", 1.0);
                    self.notice("Skywalk learned", &["Shift + Space toggles Skywalk. Space raises you. Cast again to land.".into()]);
                    self.store();
                    return;
                }
            }
            if l.clear && l.barred {
                self.unbar();
            }
        }
        self.stairs_update();
        let on = self.on_stairs(self.men[0].pos);
        let p = self.men[0].pos;
        let Some(l) = &mut self.deep else { return };
        l.t += dt;
        // from the stairs one draws the room they lead to
        l.chart(if on { if (p - l.up).flat() < (p - l.down).flat() { l.up } else { l.down } } else { p });
        if p.x < DEPTH {
            return self.raze();
        }
        if !on && !l.told {
            l.told = true;
            let (def, f) = (l.def(), l.f);
            self.shout(def.name, if f > 0 { format!("Floor {}", f + 1) } else { format!("Rank {} · “{}”", def.rank, def.line) });
        }
        let Some(l) = &mut self.deep else { return };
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
#[cfg(test)]
mod told {
    use super::*;
    /// The server has no floors to look at, only a list of what there is on them.
    #[test]
    fn the_list_of_floors_is_right() {
        for (n, l) in lore::prey::BELOWS.iter().enumerate() {
            let r = read(n);
            let mut cells: Vec<Vec<_>> = r.grid.split('/').map(|s| s.as_bytes().to_vec()).collect();
            let mut visit = vec![(19usize,36usize)];
            while let Some((x,z)) = visit.pop() {
                if cells[x][z] == b'0' { continue; }
                cells[x][z] = b'0';
                visit.extend([(x-1,z),(x+1,z),(x,z-1),(x,z+1)]);
            }
            assert!(cells.iter().flatten().all(|&b| b==b'0'), "isolated room on floor {n}");
            assert!(l.mobs.len() < lore::prey::EACH as usize);
            assert!(l.mobs.iter().all(|&id| kind(id).id == id));
            assert_eq!(l.coffers as usize, r.chests.len());
            assert_eq!(l.mobs.to_vec(), r.mobs.iter().map(|m| &*m.0).collect::<Vec<_>>());
            let count = |k: &str| r.nodes.iter().filter(|q| q.0 == k).count() as u32;
            assert!(l.nodes.iter().all(|k| count(k.0) == k.1) && l.nodes.iter().map(|k| k.1).sum::<u32>() as usize == r.nodes.len());
        }
    }
}
