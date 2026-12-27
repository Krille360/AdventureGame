//! The training yard: dummies, targets, moving targets, spell crystals and a quintain that hits back.

use super::combat::*;
use super::fighter::*;
use super::foes::*;
use super::kinds::*;
use super::*;

pub struct Dummy {
    pub id: &'static str,
    pub target: bool,
    slide: f32,
    across: bool,
    at: Vec3,
    sway: f32,
    v: f32,
    spin: f32,
    turn: f32,
    whacked: f32,
}
/// A race against the clock.
pub struct Drill {
    pub t: f32,
    pub score: u32,
    pub bulls: u32,
}
use crate::world::built::yards::Yard;
use lore::places::{yard_at, YARD, YARDS};
impl Play {
    pub fn furnish_yard(&mut self) {
        let mut l: Vec<(&'static str, f32, f32, f32, f32, bool, &'static str)> = self.w.built.row("dummies").iter().take(4).map(|s| ("dummy", s.pos.x, s.pos.z, PI, 0.0, false, "Training Dummy")).collect();
        let q = |x: f32, z: f32| (YARD[0] + x, YARD[1] + z);
        for z in [-11.0, -7.5, -4.0] {
            let p = q(14.5, z);
            l.push(("disc", p.0, p.1, -PI / 2.0, 0.0, false, "Target"));
        }
        let (a, b, c) = (q(14.5, 2.0), q(-1.0, 12.8), q(9.0, 6.5));
        l.push(("disc", a.0, a.1, -PI / 2.0, 3.0, false, "Moving Target"));
        l.push(("disc", b.0, b.1, PI, 8.0, true, "Moving Target"));
        for z in [-2.0, 2.5, 7.0] {
            let p = q(-14.0, z);
            l.push(("crystal", p.0, p.1, PI, 0.0, false, "Spell Crystal"));
        }
        l.push(("spinner", c.0, c.1, PI, 0.0, false, "Quintain"));
        for y in Yard::all() {
            // the targets stand at the back, the dummies to the left, and what hits back has room around it
            let (front, side) = (y.front.yaw(), y.right());
            let aside = side.x.abs() > 0.5;
            let mut put = |id, u: f32, v: f32, yaw: f32, slide: f32, name| {
                let p = y.at(u, v);
                l.push((id, p.x, p.z, yaw, slide, aside, name));
            };
            put("disc", -y.w + 2.6, -y.d + 1.3, front, 0.0, "Target");
            put("disc", -y.w + 5.4, -y.d + 1.3, front, 0.0, "Target");
            put("disc", y.w * 0.42, -y.d + 1.3, front, (y.w * 0.42).min(3.4), "Moving Target");
            for k in 0..3 {
                put("dummy", -y.w + 1.9, -y.d + 5.2 + k as f32 * 2.7, side.yaw(), 0.0, "Training Dummy");
            }
            put("crystal", y.w - 1.5, -y.d + 4.2, front, 0.0, "Spell Crystal");
            put("crystal", y.w - 1.5, -y.d + 7.4, front, 0.0, "Spell Crystal");
            put("spinner", y.w * 0.30, 0.6, front, 0.0, "Quintain");
        }
        for (id, x, z, yaw, slide, across, name) in l {
            let n = self.fresh();
            let at = v3(x, self.height(x, z), z);
            let mut c = Creature::new(n, name, at, 1e9);
            c.r = match id { "disc" => 0.75, "dummy" => 0.45, _ => 0.5 };
            c.height = if id == "disc" || id == "crystal" { 2.4 } else { 2.0 };
            (c.voice, c.weight, c.yaw, c.blood) = ("none", 60.0, yaw, hex(0xd3b878));
            let d = Dummy { id, target: matches!(id, "disc" | "crystal"), slide, across, at, sway: 0.0, v: 0.0, spin: 0.0, turn: 0.0, whacked: -9.0 };
            let mut f = Foe::bare(c, Sort::Dummy(Box::new(d)));
            f.form = Form::Puppet(Box::new(Puppet::new(self.a.models.get(&format!("yard.{id}")), 0, 1.0, 0.0)));
            self.foes.push(f);
        }
    }
    /// The yard one is in, or the nearest.
    pub(super) fn my_yard(&self) -> usize {
        self.yard_by(self.men[0].pos)
    }
    pub(super) fn yard_by(&self, p: Vec3) -> usize {
        (0..YARDS.len()).min_by(|a, b| (YARDS[*a][0] - p.x).hypot(YARDS[*a][1] - p.z).total_cmp(&(YARDS[*b][0] - p.x).hypot(YARDS[*b][1] - p.z))).unwrap_or(0)
    }
    /// Whoever teaches in the nearest yard.
    pub(super) fn master_at_arms(&self) -> String {
        let y = YARDS[self.my_yard()];
        super::people::PEOPLE.iter().filter(|f| f.shop == "trainer").min_by(|a, b| (a.x - y[0]).hypot(a.z - y[1]).total_cmp(&(b.x - y[0]).hypot(b.z - y[1]))).map_or("Captain Hild", |f| f.name).into()
    }
    pub fn dummy_hurt(&mut self, i: usize, o: &Hit) {
        let me = o.src == Who::Man(0);
        let f = &mut self.foes[i];
        f.c.hp = f.c.max;
        f.c.st = States::default();
        f.c.push = Vec3::ZERO;
        f.c.vy = 0.0;
        let p = f.c.pos;
        let Sort::Dummy(d) = &mut f.sort else { return };
        d.v += if o.heavy { 9.0 } else { 4.5 };
        let id = d.id;
        if id == "spinner" && me {
            d.spin = (d.spin + if o.heavy { 1.6 } else { 1.0 }).min(3.0);
        }
        self.snd(if id == "crystal" { "glass" } else { "thunk" }, Some(p), 0.7);
        if o.dot || !me {
            return;
        }
        let (mut pts, mut bull) = (0, false);
        if id == "disc" {
            // nearer the middle is better
            let off = o.at.map_or(0.5, |a| {
                let y = self.foes[i].c.yaw;
                ((a.x - p.x) * y.cos() - (a.z - p.z) * y.sin()).hypot(a.y - p.y - 1.5)
            });
            pts = if off < 0.17 { 10 } else if off < 0.36 { 7 } else if off < 0.56 { 4 } else if off < 0.9 { 2 } else { 1 };
            bull = pts == 10;
            if o.arrow && self.men[0].is("hunter") && (self.men[0].pos-p).flat() >= 5. {
                let progress = (self.s.f("archery.range") + if bull { 2. } else { 1. }).min(120.);
                self.s.why("practice");
                self.s.set("archery.range", progress as f64);
                self.s.why("");
            }
        } else if id == "crystal" {
            pts = if o.elem != Elem::None { 5 } else { 2 };
        }
        if pts == 0 {
            return;
        }
        self.fx.pop(p + v3(0., 2.6, 0.), if bull { "BULLSEYE!".into() } else { format!("+{pts}") }, if bull { "gold" } else { "heal" });
        if bull {
            self.snd("level", Some(p), 0.5);
            self.lesson("target", 1.5);
        }
        if let Some(d) = &mut self.drill {
            d.score += pts;
            d.bulls += bull as u32;
        }
    }
    pub fn dummy(&mut self, i: usize, dt: f32) {
        let time = self.time;
        let drill = self.drill.is_some();
        let near = (self.foes[i].c.pos - self.men[0].pos).flat() < 75.0;
        let f = &mut self.foes[i];
        f.c.active = near;
        if !near {
            return;
        }
        f.c.flash = (f.c.flash - dt * 8.0).max(0.0);
        f.c.st = States::default();
        f.c.push = Vec3::ZERO;
        let Sort::Dummy(d) = &mut f.sort else { return };
        d.v += (-d.sway * 130.0 - d.v * 5.0) * dt;
        d.sway += d.v * dt;
        let mut p = d.at;
        if d.slide > 0.0 {
            let k = (time * if drill { 1.15 } else { 0.7 } + d.at.x).sin() * d.slide;
            let s = (time * 0.7 + d.at.x).cos() * d.slide * 0.7;
            if d.across {
                p.x += k;
                f.vel = v3(s, 0., 0.);
            } else {
                p.z += k;
                f.vel = v3(0., 0., s);
            }
        }
        f.c.pos = p;
        f.c.air = 0.0;
        let yaw = f.c.yaw;
        let (lean, id) = (d.sway, d.id);
        let mut hit = Vec::new();
        if id == "crystal" {
            d.turn += dt * (0.7 + d.v.abs() * 0.4);
        }
        if id == "spinner" && d.spin > 0.0 {
            // strike it and the arm comes around. Duck, block or jump
            d.spin -= dt * 0.55;
            d.turn += dt * 6.5 * (d.spin + 0.3).min(1.0);
            if d.spin > 0.05 && time - d.whacked > 0.5 {
                for m in self.men.iter().filter(|m| m.alive) {
                    let q = m.pos - p;
                    let l = q.flat();
                    if l < 2.3 && l > 0.5 && m.air < 1.2 && turn(d.turn + PI / 2.0 + yaw, q.yaw()).abs() < 0.32 {
                        d.whacked = time;
                        hit.push(m.id);
                    }
                }
            }
        }
        let root = Mat4::trs(p, Quat::axis(Vec3::Y, yaw), Vec3::ONE);
        let y0 = if id == "disc" || id == "crystal" { 1.5 } else { 0.3 };
        let body = match id {
            "crystal" => Mat4::trs(v3(0., y0 + (time * 1.4 + d.at.z).sin() * 0.12, 0.), Quat::axis(Vec3::Y, d.turn), Vec3::ONE),
            "spinner" => Mat4::trs(v3(0., y0, 0.), Quat::axis(Vec3::Y, d.turn) * Quat::axis(v3(1., 0., 0.), lean * 0.05), Vec3::ONE),
            _ => Mat4::trs(v3(0., y0, 0.), Quat::axis(v3(1., 0., 0.), lean * if id == "disc" { 0.1 } else { 0.16 }) * Quat::axis(v3(0., 0., 1.), lean * 0.05), Vec3::ONE),
        };
        if let Form::Puppet(q) = &mut f.form {
            q.m = vec![root, root * body];
        }
        let src = f.who();
        for id in hit {
            let n = (self.m(id).max * 0.035).max(3.0);
            self.hurt(id, n, Hit { src, kb: 6.0, ..Default::default() });
            self.snd("thunk", Some(p), 1.0);
        }
    }
    /// Points for everything one can hit in the yard.
    pub fn start_drill(&mut self) {
        self.drill = Some(Drill { t: 45.0, score: 0, bulls: 0 });
        let n = self.my_yard();
        if let Some(y) = n.checked_sub(1).and_then(|n| Yard::all().nth(n)) {
            let p = y.at(-1.0, -y.d + 8.5);
            self.place(0, p.x, p.z);
            self.view.yaw = (y.front * -1.0).yaw();
        } else {
            self.place(0, YARD[0] + 4.0, YARD[1] - 6.0);
            self.view.yaw = PI / 2.0;
        }
        self.snd("horn", None, 0.7);
        let who = self.master_at_arms();
        self.shout(&who, "“Forty-five seconds. The yellow bit in the middle is ten. GO!”");
    }
    pub fn drill_update(&mut self, dt: f32) {
        let p = self.men[0].pos;
        let Some(d) = &mut self.drill else { return };
        d.t -= dt;
        if d.t > 0.0 && yard_at(p.x, p.z, 9.0).is_some() {
            return;
        }
        let (now, bulls) = (d.score, d.bulls);
        self.drill = None;
        let best = self.s.u("drill");
        if now > best {
            self.s.set("drill", now as f64);
        }
        let gold = (now as f64 * 0.6).round();
        self.s.why(format!("drill {now}"));
        self.s.add("gold", gold);
        self.earn(now * 2);
        self.s.why("");
        self.snd("quest", None, 1.0);
        self.notice("Target drill", &[format!("{now} points, {bulls} bullseyes. {}", if now > best { "A new record!".into() } else { format!("Record: {best}.") }), format!("{gold} gold and {} XP.", now * 2)]);
    }
}
