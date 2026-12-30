//! Everything that is drawn: the world, those who live in it, and the weather around the camera.

use super::depths::*;
use super::folk::Role;
use super::*;
use crate::world::sky;
use ink::render::{Frustum, Lamp};
use ink::veil::Veil;
use lore::wells;

fn still(mesh: &gl::Mesh, model: Mat4, centre: Vec3, radius: f32) -> Fixed<'_> {
    Fixed { mesh, model, centre, radius, shadow: true, two_sided: true, flash: [0.0; 4] }
}
/// The hour of the light. The day is counted from the morning, and evening comes a little past its middle.
pub fn sun_hour(d: f32) -> f32 {
    const K: [(f32, f32); 8] = [(0.0, 7.4), (0.25, 12.5), (0.46, 16.8), (0.56, 19.4), (0.66, 21.2), (0.86, 28.4), (0.94, 30.2), (1.0, 31.4)];
    let i = K.iter().position(|k| k.0 > d).unwrap_or(7).max(1);
    let (a, b) = (K[i - 1], K[i]);
    lerp(a.1, b.1, ((d - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)) % 24.0
}
/// Which model somebody of a calling fights with.
pub fn weapon_of(cls: &str, tier: usize) -> String {
    let tier = lore::arms::tier(tier);
    match cls {
        "smith" => format!("hammer{tier}"),
        "hunter" => format!("bow{tier}"),
        "mage" => format!("staff{tier}"),
        "alchemist" => "flask".into(),
        _ => format!("sword{tier}"),
    }
}

impl World {
    /// Hangs up the walls and hills that hide what is behind them.
    fn veil(&self, v: &mut Veil, f: &Frustum, eye: Vec3, but: &impl Fn(Vec3) -> bool) {
        self.built.still.iter().for_each(|q| q.veil(v, f, eye, but));
        self.ground.veil(v, f, eye, but);
    }
    /// Everything built, with doors ajar and sails turning.
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3, time: f32, night: f32, deep: bool) {
        let b = &self.built;
        let mut upload = true;
        let horizon = s.graphics.horizon();
        b.still.iter().for_each(|q| q.draw(s, eye, horizon, &mut upload));
        let mut sheet = |mesh, p: Vec3, q: Quat, far: f32| {
            if s.sees(p, 7.) && (p - eye).flat() < far {
                s.figures.push(Figure { contact: [[0.;4];4], eyes: [0.;4], gaze: [0.;2], speech: None, only: None, shadow_mesh: None, mesh, bones: vec![Mat4::trs(p, q, Vec3::ONE)], face: Some(&b.paint), mood: [1.0, 1.0, 0.0, 0.0], flash: [0.0; 4], centre: p, radius: 7.0 });
            }
        };
        for (m, p, yaw) in &b.signs {
            sheet(m, *p, Quat::axis(Vec3::Y, *yaw), 220.0);
        }
        for (i, (p, yaw, m)) in b.hangs.iter().enumerate() {
            sheet(m, *p, Quat::axis(Vec3::Y, *yaw) * Quat::axis(v3(0., 0., 1.), (time * 1.3 + i as f32 * 2.0).sin() * 0.06), 160.0);
        }
        for d in b.doors.iter().filter(|d| (d.pos - eye).flat() < 240.0) {
            s.fixed.push(still(&b.door_mesh[d.mesh], Mat4::trs(d.pos, Quat::axis(Vec3::Y, d.base - d.side * d.open * 1.7), Vec3::ONE), d.pos, 6.0));
        }
        for p in b.pools.iter().filter(|p| (p.centre - eye).len() - p.radius < p.reach) {
            if !s.sees(p.centre, p.radius) { continue; }
            s.glass.push(still(p.mesh.get(), Mat4::ID, p.centre, p.radius));
        }
        if deep {
            return;
        }
        self.ground.draw(s);
        self.flora.draw(s);
        self.shoals.draw(s);
        for p in b.mills.iter().filter(|p| (**p - eye).flat() < horizon.min(560.0)) {
            s.fixed.push(still(&b.sails, Mat4::trs(*p, Quat::axis(v3(0., 0., 1.), time * 0.5), Vec3::ONE), *p, 7.0));
        }
        if night > 0.15 && (b.beam - eye).flat() < horizon.min(700.0) {
            for k in [0.0, PI] {
                s.glass.push(Fixed { flash: [1.0, 0.93, 0.72, -(0.05 + night * 0.16)], ..still(&b.ray, Mat4::trs(b.beam, Quat::axis(Vec3::Y, time * 0.5 + k), Vec3::ONE), b.beam, 200.0) });
            }
        }
    }
}

// Bind collision volumes to the same transforms used for visible props.
pub fn contact(s: &mut Scene, pose: Mat4, left: bool, radius: f32) {
    if let Some(f) = s.figures.last_mut() {
        let i = if left { 2 } else { 0 };
        let c = pose.pos();
        let d = pose.dir(Vec3::Y);
        f.contact[i] = [c.x,c.y,c.z,(radius + 0.0015)*d.len()];
        f.contact[i+1] = [d.x,d.y,d.z,0.];
    }
}
/// Where somebody has their weapon: drawn, ready to be used, or in hands that are free for it.
#[derive(Clone, Copy)]
pub struct Arms {
    pub out: bool,
    pub ready: bool,
    pub held: bool,
}
/// What sits on the shoulders of an armour that is not made in the plain manner.
pub fn pads<'a>(a: &'a assets::Assets, s: &mut Scene<'a>, p: &Person, n: usize) {
    if n < lore::arms::TIERS { return; }
    let mesh = a.mesh(&format!("fine.pad.{n}"), 0);
    for (bone, side) in [(crate::actors::rig::ARM_L, 1.0f32), (crate::actors::rig::ARM_R, -1.0)] {
        let m = p.hold(bone) * Mat4::trs(v3(side * 0.030, 0.040, 0.), Quat::axis(v3(0., 0., 1.), -side * 0.75), v3(0.118, 0.118, 0.118));
        s.fixed.push(still(mesh, m, p.pos, 2.5));
    }
}
/// The weapon of a class, in the hand or where it rests, and what belongs to it.
pub fn arms<'a>(a: &'a assets::Assets, s: &mut Scene<'a>, p: &Person, cls: &str, tier: usize, w: Arms) {
    let fine = tier >= lore::arms::TIERS;
    let mesh = match cls {
        "hunter" if fine => a.mesh(&format!("fine.bow.{tier}"), 0),
        "hunter" => &a.bows[tier.min(13)],
        "smith" => a.mesh(&format!("hammer{tier}"), 0),
        "swordsman" | "knight" if fine => a.mesh(&format!("fine.sword.{tier}"), 0),
        _ => a.mesh(&weapon_of(cls, tier), 0),
    };
    // a staff and a flask are made of the same as everybody's, and what is different sits on top
    let crest = (fine && matches!(cls, "mage" | "alchemist")).then(|| a.mesh(&format!("fine.crest.{tier}"), 0));
    let back = |x: f32, y: f32, z: f32, turn: Quat| p.hold(CHEST) * Mat4::trs(v3(x, y, z), turn, Vec3::ONE);
    let axis = |a: Vec3, t: f32| Quat::axis(a, t);
    let (side, z) = (v3(1., 0., 0.), v3(0., 0., 1.));
    let left = p.hold(HAND_L) * Mat4::trs(p.socket(true),axis(side, PI*0.5),Vec3::ONE);
    let shield = left * Mat4::trs(Vec3::ZERO,axis(Vec3::Y, PI*0.5),Vec3::ONE);
    if cls == "knight" && w.ready { contact(s, shield, true, 0.016); }
    if cls == "hunter" && p.anim.bow {
        contact(s, left, true, 0.016);
        if p.anim.knife {contact(s,p.hold(WEAPON),false,0.015);}
    }
    if w.out || w.held && !matches!(cls, "swordsman" | "hunter" | "knight" | "smith" | "alchemist") {
        let bottle = p.hold(HAND_R) * Mat4::trs(p.socket(false),axis(side, PI*0.5),Vec3::ONE);
        if cls != "hunter" && (cls != "alchemist" || w.ready) {
            contact(s, if cls == "alchemist" { bottle } else { p.hold(WEAPON) }, false, p.anim.handle);
        }
    }
    let mut put = |mesh: &'a gl::Mesh, m: Mat4| s.fixed.push(still(mesh, m, p.pos, 2.5));
    let strap = |from: Vec3, to: Vec3| {
        let line = to - from;
        Mat4::trs(from, Quat::between(Vec3::Y, line.norm()), v3(p.scale, line.len(), p.scale))
    };
    let anchor = |sign: f32, y: f32| p.hold(CHEST).point(v3(sign*0.104, y, p.cast.spine[0]));
    let belt = p.hold(HIPS) * Mat4::trs(Vec3::ZERO, Quat::ID, v3(p.cast.belt.x / 0.23, 1., p.cast.belt.z / 0.145));
    match cls {
        "swordsman" | "knight" => {
            let heavy = cls == "knight";
            if heavy {
                let mount = p.hold(CHEST) * p.knight_shield();
                put(&a.shield, if w.ready { shield } else { mount });
                if !w.ready {
                    for side in [-1., 1.] {
                        put(&a.hanger, strap(anchor(side, 0.106), mount.point(v3(0., side*0.075, 0.))));
                    }
                }
            }
            let hips = p.hold(HIPS);
            put(&a.suspension, belt);
            let long = a.sword_length(tier);
            let length = p.sword_length(heavy);
            let width = if heavy { 1.0 } else { 0.79 };
            let scale = length / 1.03;
            let sword = Mat4::trs(Vec3::ZERO, Quat::ID, v3(width, length/long, width));
            // the flat of it against the thigh, so that neither the edge nor the guard stands out where the arm swings
            let rest = hips * p.sheath(scale);
            let wide = (a.sword_width(tier) * width + 0.007) / 0.038;
            let scabbard = rest * Mat4::trs(Vec3::ZERO, Quat::ID, v3(wide.max(0.85), scale, 1.10));
            put(&a.scabbard, scabbard);
            for (z, y) in [(0.036, 0.175), (-0.052, 0.43)] {
                put(&a.hanger, strap(belt.point(v3(0.223,0.081,z)), scabbard.point(v3(0.,y,0.017))));
            }
            put(mesh, (if w.out { p.hold(WEAPON) } else { rest }) * sword);
        }
        "hunter" => {
            let quiver = p.hold(CHEST)*p.quiver_mount();
            put(if p.anim.quiver_empty {&a.empty_quiver} else {&a.quiver}, quiver);
            put(&a.knife_belt, belt);
            let hip = p.hold(HIPS)*p.knife_rest();
            put(&a.hanger, strap(belt.point(v3(-0.232,0.083,0.)), hip.point(v3(-0.019,0.103,0.))));
            for sign in [-1.,1.] {
                put(&a.hanger, strap(anchor(sign, sign*0.110), quiver.point(v3(0.,-sign*0.18,0.))));
                if !p.anim.bow {
                    let mount = p.hold(CHEST)*p.bow_rest();
                    put(&a.hanger, strap(quiver.pos(), mount.point(v3(0.,sign*0.083*p.bow_ratio(),0.))));
                }
            }
            put(&a.knife,if p.anim.knife {p.hold(WEAPON)}else{hip});
            put(&a.knife_sheath,hip);
            let bow = (if p.anim.bow {left} else {p.hold(CHEST)*p.bow_rest()})
                * Mat4::trs(Vec3::ZERO,Quat::ID,Vec3::ONE*p.bow_ratio());
            let (raise,draw,_)=p.anim.archery();
            // The limbs bend towards the nock, shortening the tip-to-tip span.
            let load=raise*draw;
            let bent=bow*Mat4::trs(Vec3::ZERO,Quat::ID,v3(1.,1.-0.082*load,1.+0.58*load));
            put(mesh,bent);
            let rest=bow.point(v3(0.,0.028,-0.155));
            let fingers=p.hold(HAND_R).point(p.socket(false));
            let tension=if p.anim.bow {raise*ease(0.,0.085,draw)} else {0.};
            let nock=rest.lerp(fingers,tension);
            for sign in [-1.,1.] {
                let d=bent.point(v3(0.,sign*0.68,-0.155))-nock;
                put(&a.thread,Mat4::trs(nock,Quat::between(Vec3::Y,d.norm()),v3(0.4*p.scale,d.len(),0.4*p.scale)));
            }
            if p.anim.bow && p.anim.playing(&crate::actors::clips::DRAW) && p.anim.t >= 0.135 {
                let align = ease(0.22,0.34,p.anim.t);
                let tail = fingers.lerp(nock,align);
                let forward = (bow.point(v3(-0.021,0.028,0.))-nock).norm();
                let dir = (-quiver.dir(Vec3::Y).norm()).lerp(forward,align).norm();
                let k = p.scale*p.gear_ratio();
                put(a.prop(super::fx::Prop::Arrow),Mat4::trs(tail+dir*(0.32*k),
                    Quat::between(z,dir),v3(0.24*k,0.24*k,0.71*k)));
            }
        }
        "smith" => {
            let size = super::forge::size(tier);
            let rest = p.hold(CHEST) * p.hammer_rest(size);
            if !w.out {
                for (sign, y) in [(-1., 0.12), (1., 0.50)] {
                    put(&a.hanger, strap(anchor(sign, sign*0.116), rest.point(v3(-0.046,y,0.))));
                }
            }
            // empty, they lie under a cape
            if !(w.out && p.caped()) { put(&a.hammer_loops, rest); }
            put(mesh, if w.out { p.hold(WEAPON) } else { rest });
        }
        "alchemist" => {
            if w.out && w.ready {
                let m = p.hold(HAND_R) * Mat4::trs(p.socket(false), axis(side,PI*0.5),Vec3::ONE);
                put(mesh, m);
                if let Some(c) = crest { put(c, m * Mat4::trs(v3(0., a.models.get("flask").span().1.y - 0.055, 0.), Quat::ID, Vec3::ONE * 0.052)); }
            }
        }
        _ => {
            let m = if w.out || w.held { p.hold(WEAPON) } else { back(0.10, 0.10, -0.20, axis(z, 0.4)) };
            put(mesh, m);
            if let Some(c) = crest { put(c, m * Mat4::trs(v3(0., a.models.get(&weapon_of(cls, tier)).blade_length() - 0.10, 0.), Quat::ID, Vec3::ONE * 0.175)); }
        }
    }
}

impl Play {
    /// The light just now, with clouds, storms and torches.
    /// The same light seen by the second player.
    pub fn env2(&self, e: &Env) -> Env {
        let mut e = e.clone();
        if let Some(b) = self.buddy.and_then(|id| self.men.iter().find(|m| m.id == id)) {
            let p = b.pos;
            e.push = [p.x, p.y, p.z, 0.9];
            e.show = [p.x, p.y + 1.3, p.z, e.show[3]];
            e.hurt = 0.0;
        }
        e
    }
    /// Where the hero stands. On the stairs down to a dungeon it goes from the one light to the other.
    pub fn env(&self) -> Env {
        let mut e = self.env_out();
        let Some((q, door)) = self.w.solids.shafts().iter().filter(|s| s.place == self.whereabouts()).find_map(|s| {
            let q = self.men[0].pos;
            let l = s.frame.local([q.x, q.y, q.z]);
            // right in front of the door the first torch already shines on whoever comes
            let near = s.on([q.x, q.y, q.z]).is_some() || s.along(l) > -5.0 && s.along(l) < 0.0 && (l[1] - s.frame.local(s.door().0)[1]).abs() < 3.0;
            near.then_some((l, s))
        }) else { return e };
        let deep = door.along(q);
        let aside = (q[0] - if door.lower { wells::OUT[0] } else { 0.0 }).abs();
        let inner = self.env_in(door);
        let reach = ease(-5.0, -0.5, deep) * (1.0 - if deep < 0.0 { ease(wells::HALF, 3.0, aside) } else { 0.0 });
        let outer = 1.0 - ease(0.5, 5.0, deep);
        let dim = |l: &Lamp, k: f32| Lamp { at: [l.at[0], l.at[1], l.at[2], l.at[3] * k], ..*l };
        let mut l: Vec<Lamp> = inner.lamps.iter().map(|l| dim(l, reach)).collect();
        l.extend(e.lamps.iter().map(|l| dim(l, outer)));
        l.retain(|l| l.at[3].abs() > 0.1);
        e = e.towards(&inner, ease(0.1, 3.4, deep));
        e.lamps = l;
        if deep > 0.3 {
            e.show[3] = 0.0;
        }
        e
    }
    /// The light on the stairs: torches, and at the top a little of the day.
    fn env_in(&self, s: &crate::world::map::Shaft) -> Env {
        let mut e = self.env_out();
        let d = &DUNGEONS[self.shaft_of(s)];
        let (f, glow) = (hex(d.fog).vec(), hex(d.light).vec());
        (e.top, e.low, e.night, e.fog) = (f * 0.8, f, 1.0, 0.021);
        (e.sun_col, e.sun, e.moon) = (Vec3::ZERO, Vec3::Y, false);
        e.shade = f * 1.5 + v3(0.25, 0.25, 0.30) + glow * 0.05;
        (e.wet, e.rain, e.cloud, e.flash) = (0.0, 0.0, 0.0, 0.0);
        let at = |q: Vec3| s.frame.world([q.x, q.y, q.z]);
        let day = if s.place == 0 { (1.0 - self.night) * (1.0 - 0.45 * self.sky.cloud) } else { 0.0 };
        e.lamps = crate::world::built::stairwell::lamps().iter().enumerate().map(|(i, q)| {
            let w = at(*q);
            Lamp::new(v3(w[0], w[1], w[2]), 6.2 + (self.time * 9.0 + i as f32 * 2.1).sin() * 0.35)
        }).collect();
        if day > 0.05 {
            let w = at(v3(0., 2.7, -0.7));
            e.lamps.push(Lamp::new(v3(w[0], w[1], w[2]), -5.0 * day));
        }
        e
    }
    /// Which dungeon some stairs belong to.
    pub(super) fn shaft_of(&self, s: &crate::world::map::Shaft) -> usize {
        match (s.place as usize).checked_sub(1).and_then(lore::prey::floor) {
            Some((d, _)) => d,
            None => wells::GATES.iter().position(|g| *g == s.frame).unwrap_or(0),
        }
    }
    /// The light where there are no stairs.
    fn env_out(&self) -> Env {
        let p = self.men[0].pos;
        let deep = self.deep.as_ref();
        let hour = sun_hour(self.s.f("clock"));
        let mut e = sky::env(hour, self.time);
        e.night = self.night;
        e.wind = [self.wind.x, self.wind.z];
        let inside = indoors(p.x, p.z).is_some();
        if let Some(d) = deep {
            // no sun and no sky down here, only torches
            let f = hex(d.def().fog).vec();
            let glow = hex(d.def().light).vec();
            (e.top, e.low, e.night, e.fog) = (f * 0.8, f, 1.0, 0.021);
            e.sun_col = glow * 0.16;
            e.shade = f * 1.5 + v3(0.24, 0.24, 0.29);
            e.sun = v3(0.3, 0.9, 0.2).norm();
        } else {
            e.sea = WATER;
            let (c, r) = (self.sky.cloud, self.sky.rain);
            let grey = v3(0.46, 0.52, 0.60) * ((1.0 - 0.72 * self.night) * (1.0 - 0.34 * r));
            e.top = e.top.lerp(grey, c * 0.85);
            e.low = e.low.lerp(grey, c * 0.74);
            e.sun_col = e.sun_col.lerp(v3(0.8, 0.86, 0.95) * e.sun_col.len() * 0.58, c * 0.6) * (1.0 - 0.55 * c);
            e.shade = e.shade.lerp(grey * 1.05, c * 0.5);
            let dusk = ease(0.45, 0.57, self.s.f("clock")) * (1. - ease(0.91, 0.99, self.s.f("clock")));
            let storm = r * (0.32 + 0.68 * dusk);
            e.top = e.top.lerp(v3(0.045, 0.13, 0.35), storm);
            e.low = e.low.lerp(v3(0.25, 0.34, 0.58), storm);
            let sunset = ease(17.6, 19.5, hour) * (1. - ease(19.6, 21., hour));
            e.low = e.low.lerp(v3(0.94, 0.44, 0.38), sunset * storm * 0.68);
            e.shade = e.shade.lerp(v3(0.28, 0.36, 0.57), storm * 0.82);
            e.sun_col = e.sun_col * (1. - storm * 0.52);
            e.night = e.night.max(storm * 0.68);
            e.fog = e.fog * self.graphics.haze() + r * 0.0042;
            e.wet = if inside { 0.0 } else { self.sky.surface.wet };
            e.rain = if inside || self.sky.snow { 0. } else { r };
            e.waves = self.sky.surface.waves;
            e.wakes = self.sky.surface.wakes;
            e.cloud = c;
            e.flash = self.sky.flash;
            if self.sky.flash > 0.0 {
                e.shade += v3(0.5, 0.52, 0.6) * self.sky.flash * if inside { 0.25 } else { 0.8 };
            }
        }
        // every lamp and fire that one can see throws light, and those along the streets are all lit at the same time
        let dark = e.night.max(e.rain * 0.93);
        e.dusk = ease(0.05, 0.22, dark);
        let lit = |k: f32| 0.45 * ease(0.05, 0.22, k) + 0.55 * k;
        const SEEN: f32 = 230.0;
        let ahead = Vec3::heading(self.view.yaw);
        let alone = self.buddy.is_none();
        let near = |q: Vec3| {
            let d = q - p;
            d.flat() < SEEN && d.y.abs() < 60.0 && !(alone && d.x * ahead.x + d.z * ahead.z < -40.0)
        };
        // the farthest ones fade into the haze, so that nobody sees them being lit
        let mut l: Vec<(f32, Lamp)> = Vec::new();
        let mut put = |q: Vec3, reach: f32, first: f32, room: [f32; 5]| {
            let d = (q - p).len();
            let k = 1.0 - ease(SEEN - 40.0, SEEN, d);
            // the lanterns of the elves have their own way of saying how far they reach
            let reach = if reach < -32.0 { -32.0 + (reach + 32.0) * k } else { reach * k };
            if reach.abs() > 0.1 && !(-32.1..-31.9).contains(&reach) {
                l.push((d - first, Lamp { room, ..Lamp::new(q, reach) }));
            }
        };
        const OPEN: [f32; 5] = [0.0; 5];
        if let Some(d) = deep {
            d.lamps.iter().filter(|q| near(**q)).for_each(|q| put(*q, 13.0 + (self.time * 9.0 + q.x).sin() * 0.6, 0.0, OPEN));
        } else {
            let home = lore::places::house_at(p.x, p.z);
            let steps = self.w.solids.flight(self.men[0].pos).is_some();
            for q in self.w.built.lamps.iter().filter(|q| near(q.pos)) {
                if let Some(h) = lore::places::house_at(q.pos.x, q.pos.z).filter(|_| q.room[2] > 0.0) {
                    // light in the large houses is for whoever is on that floor, or looks in through the door
                    let y = crate::world::built::houses::floor(h) + lore::places::UP - 0.6;
                    let here = home.is_some_and(|o| std::ptr::eq(o, h));
                    if !(here && (steps || (q.pos.y > y) == (p.y > y)) || !here && q.pos.y < y && (q.pos - p).flat() < 34.0) { continue; }
                }
                if !q.street {
                    // a house is lit around the clock, and its light stays in it
                    let k = if inside || q.room[2] > 0.0 { dark.max(0.62) } else { lit(dark) };
                    // a lantern in a narrow hallway is a small one
                    let narrow = q.room[2] > 0.0 && q.room[2].min(q.room[3]) < 2.6;
                    put(q.pos, if narrow { 6.5 } else { 13.0 } * k, if inside { 9.0 } else { 0.0 }, q.room);
                    continue;
                }
                let elven = lore::lands::SEATS.iter().any(|s| s.realm==lore::places::Realm::Elf && (q.pos.x as f64-s.x).hypot(q.pos.z as f64-s.z)<s.r+5.);
                let radius = 16.0 * lit(dark);
                if elven && radius > 0.01 { put(q.pos + Vec3::Y * 0.3, -32.0 - radius, 0.0, OPEN) } else { put(q.pos, radius, 0.0, OPEN) }
            }
            for (q, fire) in self.room_lights().filter(|q| near(q.0)) {
                put(q, if fire { 9.0 } else { 8.0 } * dark.max(if inside { 0.62 } else { 0.35 }), 0.0, OPEN);
            }
        }
        for (q, size) in self.fires().filter(|q| near(q.0) && lore::places::house_at(q.0.x, q.0.z).is_none()) {
            put(q + Vec3::Y, (6.0 + size * 4.0) * (0.35 + 0.65 * e.night) * (0.93 + 0.07 * (self.time * 9.0).sin() * (self.time * 5.3).sin()), 5.0, OPEN);
        }
        for s in self.shots.iter().filter(|s| !s.trail.is_empty()) {
            put(s.pos, 5.0, 500.0, OPEN);
        }
        // and weapons that shine by themselves, where it is dark enough to see that
        for (q, r) in self.gleams().filter(|q| near(q.0)) {
            put(q, r * dark.max(if inside || deep.is_some() { 0.7 } else { 0.0 }), 20.0, OPEN);
        }
        // Negative radius identifies the cool light of a fountain.
        for pool in self.w.built.basins.iter().filter(|b| near(b.pos) && b.r > 2.0) {
            put(pool.pos + Vec3::Y * (pool.level + 2.25), -(pool.r + 6.), 15.0, OPEN);
        }
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        e.lamps = l.into_iter().take(ink::render::LAMPS).map(|l| l.1).collect();
        if inside {
            // light that has bounced around a room
            e.shade = e.shade.lerp(v3(0.93, 0.85, 0.78), 0.75);
        }
        e.push = [p.x, p.y, p.z, 0.9];
        e.show = [p.x, p.y + 1.3, p.z, if inside || deep.is_some() { 0.0 } else { 1.25 }];
        let h = &self.men[0];
        let low = if h.alive && h.life < h.max * 0.25 { 0.5 + (self.time * 5.0).sin() * 0.15 } else { 0.0 };
        e.hurt = self.pain.max(low).min(1.0).max(if self.fallen > 0.0 { 1.0 } else { 0.0 });
        e.speed = if self.comfort.rush { self.fx.speed } else { 0.0 };
        e.dim = (self.dim * 2.0).min(1.0);
        // colour comes back last, when one opens one's eyes
        let open = self.eyelids();
        if open < 1.0 {
            e.dim = e.dim.max(1.0 - open * open);
        }
        if let Some(q) = &self.showing {
            e.cut = q.cut;
            (e.shade, e.push, e.wet) = (e.shade.lerp(v3(1.0, 0.94, 0.88), 0.5), [0.0; 4], 0.0);
        }
        e
    }
    pub fn scene_for<'a>(&'a self, camera: &Camera, sun: Vec3, focus: Option<Vec3>) -> Scene<'a> {
        let eye = camera.eye;
        let view = ink::render::Frustum::camera(camera, self.aspect);
        let me = &self.men[0];
        let deep = me.pos.x > DEPTH;
        let focus = focus.unwrap_or(if self.showing.is_some() { camera.to } else { me.pos });
        let doorway = self.doorway(eye);
        let light = ink::render::Frustum::light(doorway.as_ref().map_or(sun, |d| d.0.outer.sun),focus,self.graphics);
        // What large walls and hills hide is not drawn. Where there is a door to some stairs one sees through the hillside.
        let veil = self.showing.is_none().then(|| {
            let mut v = camera.veil(self.aspect);
            let door = doorway.as_ref().map(|d| d.0.at);
            let but = |q: Vec3| door.is_some_and(|d| (q - d).len() < 14.0);
            match &self.deep {
                Some(d) => d.still.iter().for_each(|q| q.veil(&mut v, &view, eye, &but)),
                None => {
                    self.w.veil(&mut v, &view, eye, &but);
                    self.homes.near.iter().for_each(|c| c.veil(&mut v, &view, eye, &but));
                }
            }
            v
        });
        let mut s = Scene { frustum: Some(view), veil, light: Some(light), graphics: self.graphics, focus, ..Default::default() };
        self.w.draw(&mut s, eye, self.time, self.night, deep);
        if let Some(d) = &self.deep {
            self.dungeon(&mut s, d, eye);
        } else if !deep {
            self.things(&mut s, eye);
        }
        if let Some((door, stairs)) = doorway {
            s.doorway = Some(door);
            s.beyond.push(stairs);
        }
        self.draw_rooms(&mut s, eye);
        // what stands in the inns and the houses of the Guild, for whoever is close enough to see in
        if !deep {
            use crate::world::built::houses;
            // whoever is on the one floor sees nothing of the other, but from the stairs
            let on = |h: &lore::places::House| (h.has(eye.x, eye.z, 0.5), eye.y > houses::floor(h) + lore::places::UP - 0.6, self.w.solids.flight(self.men[0].pos).is_some());
            for h in lore::places::HOUSES.iter().filter(|h| h.has(eye.x, eye.z, 26.0)) {
                let y = houses::floor(h);
                let (inside, up, between) = on(h);
                for i in houses::inside(h).filter(|i| between || if i.y >= lore::places::UP - 0.05 { inside && up } else { !inside || !up }) {
                    let q = h.at(i.x, i.z);
                    let p = v3(q[0], y + i.y, q[1]);
                    if s.sees(p + Vec3::Y * 0.8, 1.8) {
                        self.a.home(&mut s, i.k, i.w, i.c, Mat4::trs(p, Quat::axis(Vec3::Y, h.yaw() + i.r), Vec3::ONE), p, [0.0; 4]);
                    }
                }
            }
            for m in self.leaves() {
                let p = m.point(v3(0.5, 1.0, 0.));
                self.a.model(&mut s, &self.a.leaf, m, p, 2.);
            }
        }
        if let Some(b) = &self.notes {
            b.draw(&mut s, eye);
        }
        s.world = s.fixed.len();
        // only whoever the eye is inside of is not drawn
        let inside = |p: Vec3, k: f32| (p - eye).flat() < 0.17 * k && (-0.2..1.9 * k).contains(&(eye.y - p.y));
        for f in &self.men {
            if !s.sees(f.pos + Vec3::Y, 4.) || f.gone || f.hidden > 0.0 && f.id > 0 || (f.pos - eye).flat() > 120.0 || f.id > 0 && inside(f.pos, if let Form::Person(p) = &f.form { p.scale } else { 1.0 }) {
                continue;
            }
            if f.id == 0 && (!self.first && self.view.now < 1.0 || self.showing.is_some()) {
                continue;
            }
            self.man(&mut s, f, eye);
        }
        for f in &self.folk {
            if !s.sees(f.c.pos + Vec3::Y, 2.5) || (f.c.pos - eye).flat() > 90.0 || inside(f.c.pos, 1.0) {
                continue;
            }
            if let Form::Person(p) = &f.form {
                p.draw(&mut s, self.time, eye);
                if f.role == Role::Guard {
                    s.fixed.push(still(self.a.mesh("spear", 0), p.hold(WEAPON), p.pos, 2.5));
                } else {
                    let cls = match f.d.stance { "sword" => "swordsman", "bow" => "hunter", "staff" => "mage", "hammer" if f.prop().is_empty() => "smith", _ => "" };
                    if !cls.is_empty() {
                        arms(&self.a, &mut s, p, cls, super::folk::TIER, Arms { out: false, ready: false, held: cls == "mage" });
                    }
                    match f.prop() {
                        "" => {}
                        "mug" => if let Some(m) = self.a.meal("mug", self.graphics.surfaces > 4) {
                            props::put(&mut s, p, "mug", &m.mesh);
                        },
                        name => props::put(&mut s, p, name, self.a.mesh(name, 0)),
                    }
                }
                if let Some(u) = f.umbrella.filter(|_| p.anim.carry > 0.3) {
                    self.parasol(&mut s, p, u, p.anim.carry);
                }
            }
        }
        for f in &self.foes {
            if !f.c.active || (f.c.pos - eye).flat() > 240.0 {
                continue;
            }
            let radius = if matches!(f.sort, super::foes::Sort::Dragon(_)) { 24. }
                else { f.c.height + f.c.r + 1. };
            if !s.sees(f.c.pos + Vec3::Y, radius) { continue; }
            let t = f.c.tint();
            match &f.form {
                Form::Person(p) => {
                    p.draw(&mut s, self.time, eye);
                    if !f.holds.is_empty() && !f.c.dead {
                        s.fixed.push(Fixed { flash: t, ..still(self.a.mesh(f.holds, 0), p.hold(WEAPON), p.pos, 2.5) });
                    }
                }
                Form::Puppet(p) => p.draw(&mut s, f.c.pos + v3(0., f.c.height * 0.5, 0.), t),
                Form::None => {}
            }
            // what it has taken lies across its back
            if self.sack_of(f).is_some() {
                let m = Mat4::trs(f.c.pos + v3(0., f.c.height * 0.52, 0.), Quat::axis(Vec3::Y, f.c.yaw), Vec3::ONE * (f.c.height / 1.85).clamp(0.6, 1.5)) * Mat4::trs(v3(0., 0., -0.3), Quat::axis(v3(1., 0., 0.), -1.1), Vec3::ONE);
                self.a.model(&mut s, &self.a.wagon.freight[0], m, m.pos(), 0.8);
            }
        }
        for q in &self.shots {
            if !s.sees(q.pos, 1.5 * q.size.max(1.)) { continue; }
            let c = hex(q.colour);
            let d = q.vel.norm();
            let m = Mat4::trs(q.pos, Quat::axis(Vec3::Y, d.yaw()) * Quat::axis(v3(1., 0., 0.), -d.y.clamp(-1.0, 1.0).asin()) * Quat::axis(v3(0., 0., 1.), q.spin * q.t), Vec3::ONE * q.size);
            self.a.put(&mut s, q.prop, m, q.pos, 1.5, c, 1.0);
        }
        for t in &self.fx.things {
            if !s.sees(t.p, 6.) { continue; }
            self.a.put(&mut s, t.prop, t.model(), t.p, 6.0, t.c, t.see());
        }
        self.camping(&mut s);
        self.fx.draw(&mut s, eye);
        // Keep readable icons and all ground warnings even at the lowest budget.
        if self.graphics.particles < 2 {
            let stride = if self.graphics.particles == 0 { 4 } else { 2 };
            let mut count = 0;
            s.sprites.retain(|v| {
                count += 1;
                v.yaw >= 30. || count % stride == 1
            });
        }
        self.falling(&mut s, eye);
        // Keep off-camera architecture only as potential shadow casters.
        let (casters, veil) = (&mut s.casters, s.veil.as_ref());
        let (mut i, mut world) = (0, 0);
        s.fixed.retain(|f| {
            i += 1;
            if view.sees(f.centre, f.radius) && !veil.is_some_and(|v| v.hides(f.centre, f.radius)) {
                world += (i <= s.world) as usize;
                return true;
            }
            if self.graphics.shadows > 0 && f.shadow && light.sees(f.centre,f.radius) { casters.push(Fixed { ..*f }); }
            false
        });
        // Draw opaque surfaces front to back so depth can reject hidden fragments.
        // Those who go through doors stay apart from what stands on either side of one.
        s.world = if s.doorway.is_some() { world } else { s.fixed.len() };
        let (world, living) = s.fixed.split_at_mut(s.world);
        for l in [world, living, &mut s.land] {
            l.sort_unstable_by_key(|f| {
                let d = f.centre - eye;
                d.dot(d) as u32
            });
        }
        s
    }
    /// Somebody who fights, with what they carry.
    fn man<'a>(&'a self, s: &mut Scene<'a>, f: &'a Fighter, eye: Vec3) {
        if let Some(h) = &f.mount {
            h.draw(s, f.pos + v3(0., 1.0, 0.), [0.0; 4]);
        }
        let p = match &f.form {
            Form::Person(p) => p,
            Form::Puppet(p) => return p.draw(s, f.pos + v3(0., 0.6, 0.), if f.flash > 0.0 { [1.0, 1.0, 1.0, f.flash * 0.6] } else { [0.0; 4] }),
            Form::None => return,
        };
        let glass = matches!(f.helper, Some(Helper::Mirage));
        // whoever looks out of their own eyes sees their body, but not the head they look out of
        let own = f.id == 0 && self.first && !f.buff("giant") && self.buddy.is_none();
        p.draw_as(s, self.time, eye, own);
        if glass {
            return;
        }
        if !f.bare[1] && !own { pads(&self.a, s, p, f.tiers[1]); }
        if let Some(u) = f.umbrella.filter(|_| p.anim.carry > 0.3) {
            self.parasol(s, p, u, p.anim.carry);
        }
        if !f.tool.is_empty() || !f.eats.is_empty() {
            let name = format!("tool.{}", f.tool.trim_start_matches("tool."));
            if f.tool.is_empty() {
                if let Some(m) = self.a.meal(f.eats, self.graphics.surfaces > 4) {
                    let grip = p.hold(HAND_R) * Mat4::trs(p.socket(false), Quat::axis(v3(1.,0.,0.),PI*0.5),Vec3::ONE);
                    contact(s, grip, false, p.anim.handle);
                    let c = hex(f.sips);
                    s.fixed.push(Fixed { two_sided: true, flash: [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0, -1.0], ..still(&m.mesh, grip, p.pos, 2.5) });
                }
            } else if self.a.models.has(&name) {
                let grip = p.hold(WEAPON);
                contact(s, grip, false, p.anim.handle);
                s.fixed.push(still(self.a.mesh(&name, 0), grip, p.pos, 2.5));
            }
        }
        if f.bare[0] {
            return;
        }
        let tier = self.tier_of(f);
        let riding = f.mount.is_some();
        let busy = !f.tool.is_empty() || !f.eats.is_empty();
        arms(&self.a, s, p, f.cls.id, tier, Arms { out: p.anim.grip && !busy && !riding, ready: !busy && !riding && if f.cls.id == "knight" { !p.anim.stowed() } else { f.draw.is_some() || f.guard > 0.02 || f.calm < 3.0 }, held: !riding && !busy });
    }
    /// An umbrella in the left hand: the shaft goes through the fist, and leans a little into the wind with it.
    fn parasol<'a>(&'a self, s: &mut Scene<'a>, p: &Person, id: &'static str, open: f32) {
        let Some(m) = self.a.parasols.get(id) else { return };
        let (hand, up) = p.grasp();
        let lean = up.flat();
        let q = Quat::between(Vec3::Y, up);
        contact(s, Mat4::trs(hand,q,Vec3::ONE*p.scale),true,0.012);
        let k = ease(0.35, 1.0, open).max(0.12);
        // Fit to the animated crown, including the low rim on the windward side.
        let crown = p.at(HEAD, v3(0., 0.34, 0.));
        let height = ((crown.y - hand.y + p.scale * (0.095 + 0.60 * lean)) / up.y.max(0.5)).clamp(0.65 * p.scale, 1.25 * p.scale);
        let shaft = (height + 0.27 * p.scale) / 0.92;
        s.fixed.push(still(&m.0, Mat4::trs(hand, q, v3(p.scale, shaft, p.scale)), hand, 2.0));
        s.fixed.push(still(&m.1, Mat4::trs(hand + up * height, q, v3(k, 2.4 - 1.4 * k, k) * p.scale), hand, 1.5));
    }
    /// Chests, waystones and whatever else stands around in the open.
    fn things<'a>(&'a self, s: &mut Scene<'a>, eye: Vec3) {
        for (i, c) in CHESTS.iter().enumerate() {
            let d = (v3(c[0], 0., c[1]) - eye).flat();
            if d > 90.0 {
                continue;
            }
            let p = v3(c[0], self.w.solids.height(c[0], c[1]), c[1]);
            let m = Mat4::trs(p, Quat::axis(Vec3::Y, i as f32 * 1.3), Vec3::ONE);
            s.fixed.push(still(&self.a.chest[0], m, p, 1.5));
            s.fixed.push(still(&self.a.chest[1], m * Mat4::trs(v3(0., 0.62, -0.42), Quat::axis(v3(1., 0., 0.), -self.lid(i) * 1.9), Vec3::ONE), p, 1.5));
        }
        for (i, w) in SHRINES.iter().enumerate() {
            let (x, z) = (w.1 + 3.0, w.2);
            if (v3(x, 0., z) - eye).flat() > 130.0 {
                continue;
            }
            let p = v3(x, self.w.solids.height(x, z), z);
            let on = self.s.on(&format!("found.{i}"));
            let m = Mat4::trs(p, Quat::axis(Vec3::Y, if i > 0 && i != 5 { -PI / 2.0 } else { 0.0 }), Vec3::ONE);
            let dull = if on { [0.0; 4] } else { [0.10, 0.09, 0.14, 0.45] };
            s.fixed.push(Fixed { flash: dull, ..still(&self.a.stone[0], m, p, 3.0) });
            let t = self.time;
            let gem = if on { Mat4::trs(v3(0., 2.0 + (t * 1.6 + i as f32).sin() * 0.12, 0.), Quat::axis(Vec3::Y, t * 1.2), Vec3::ONE) } else { Mat4::at(v3(0., 1.5, 0.)) };
            s.fixed.push(Fixed { flash: dull, ..still(&self.a.stone[1], m * gem, p, 3.0) });
        }
        for f in &self.fallen_trees {
            let fall = (f.t / 1.4).clamp(0.0, 1.0).powi(2) * PI / 2.0 * 0.97;
            let sink = if f.t > 3.0 { (f.t - 3.0) * 0.8 } else { 0.0 };
            if sink > 3.0 {
                continue;
            }
            let side = Quat::axis(Vec3::Y, f.yaw + PI / 2.0).rot(v3(0., 0., 1.));
            let m = Mat4::trs(f.at.pos - v3(0., sink, 0.), Quat::axis(side, fall) * Quat::axis(Vec3::Y, f.at.yaw), Vec3::ONE * f.at.scale);
            s.fixed.push(still(self.w.flora.tree(f.kind), m, f.at.pos, 9.0));
        }
    }
    /// The nearest way down to a dungeon, or up out of it, as it is seen from somewhere: what one sees through its door, and
    /// from in there the world through it.
    fn doorway(&self, eye: Vec3) -> Option<(ink::render::Doorway, Fixed<'_>)> {
        let here = self.whereabouts();
        let e = [eye.x, eye.y, eye.z];
        let (s, away, inside) = self.w.solids.shafts().iter().filter(|s| s.place == here).map(|s| {
            let q = s.frame.local(e);
            // a little further than one can walk: the eye may hang in a corner or under the ceiling
            let h = q[1] - wells::floor(q[0], q[2]);
            let inside = s.has(q[0], q[2]) && (-1.0..wells::HIGH + 1.0).contains(&h);
            let at = s.door().0;
            (s, if inside { -1.0 } else { (v3(at[0], at[1], at[2]) - eye).len() }, inside)
        }).min_by(|a, b| a.1.total_cmp(&b.1))?;
        if away > self.graphics.horizon().min(420.0) {
            return None;
        }
        let (at, turn) = s.door();
        let (at, dir) = (v3(at[0], at[1], at[2]), Vec3::heading(turn as f32 * PI * 0.5));
        let turn = Quat::axis(Vec3::Y, s.frame.turn as f32 * PI * 0.5);
        let mid = s.frame.world(wells::MID);
        let f = s.frame.at;
        let mesh = still(self.w.built.stairs[self.shaft_of(s)].get(), Mat4::trs(v3(f[0], f[1], f[2]), turn, Vec3::ONE), v3(mid[0], mid[1], mid[2]), 12.0);
        Some((ink::render::Doorway { at, dir, inside, spun: s.frame.turn as f32 * PI * 0.5, outer: self.env_out(), within: self.env_in(s) }, Fixed { two_sided: false, shadow: false, ..mesh }))
    }
    fn dungeon<'a>(&'a self, s: &mut Scene<'a>, d: &'a Deep, eye: Vec3) {
        if let Some(at) = d.relic().filter(|_| !self.s.on("spell.skywalk")) {
            let at = at + Vec3::Y * (1.25 + 0.12 * (self.time * 2.0).sin());
            self.a.put(s, Prop::Star, Mat4::trs(at, Quat::axis(Vec3::Y,self.time),Vec3::ONE * 0.65), at, 2.0, hex(0x84eaff), 1.0);
        }
        let mut upload = true;
        d.still.iter().for_each(|q| q.draw(s, eye, 90.0, &mut upload));
        for n in &d.nodes {
            if (n.pos - eye).flat() < 60.0 {
                s.fixed.push(still(self.a.mesh(&format!("vein.{}", n.kind), 0), Mat4::trs(n.pos, Quat::axis(Vec3::Y, n.yaw), Vec3::ONE * n.size), n.pos, 1.5));
            }
        }
        for (p, yaw, open) in &d.chests {
            if (*p - eye).flat() < 60.0 {
                let dull = if *open { [0.06, 0.05, 0.05, 0.5] } else { [0.0; 4] };
                s.fixed.push(Fixed { flash: dull, ..still(self.a.mesh("coffer", 0), Mat4::trs(*p, Quat::axis(Vec3::Y, *yaw), Vec3::ONE), *p, 1.5) });
            }
        }
        // the seal in front of the stairs behind the guardian
        if d.barred {
            let k = 0.35 + 0.08 * (self.time * 2.0).sin();
            self.a.put(s, Prop::Dome, Mat4::trs(d.seal, Quat::ID, v3(1.6, 2.4, 0.25)), d.seal, 3.0, hex(d.def().light), k);
        }
    }
    /// The fire and the tent, and the line in the water.
    fn camping<'a>(&'a self, s: &mut Scene<'a>) {
        self.draw_wagons(s, self.fx.eye);
        self.draw_homes(s, self.fx.eye);
        self.draw_estate(s);
        self.draw_tribes(s, self.fx.eye);
        if let Some(q)=self.field_forge().filter(|q|s.sees(*q,4.)){
            self.a.home(s,furniture::furniture("forge").unwrap(),0,0,Mat4::trs(q,Quat::axis(Vec3::Y,self.s.f("bench.r")),Vec3::ONE),q,[0.;4]);
        }
        if let Some((p, _)) = self.camp.fire {
            s.fixed.push(still(&self.a.hearth, Mat4::at(p), p, 1.2));
        }
        if let Some((p, yaw)) = self.camp.tent {
            s.fixed.push(still(&self.a.tent, Mat4::trs(p, Quat::axis(Vec3::Y, yaw), Vec3::ONE), p, 3.0));
        }
        for p in self.others_fires().filter(|p| s.sees(*p, 6.0)).collect::<Vec<_>>() {
            s.fixed.push(still(&self.a.hearth, Mat4::at(p), p, 1.2));
        }
        for (p, yaw) in self.others_tents().filter(|t| s.sees(t.0, 6.0)).collect::<Vec<_>>() {
            s.fixed.push(still(&self.a.tent, Mat4::trs(p, Quat::axis(Vec3::Y, yaw), Vec3::ONE), p, 3.0));
        }
        for b in &self.bivouacs {
            if !s.sees(b.fire, 6.0) {
                continue;
            }
            if b.lit {
                s.fixed.push(still(&self.a.hearth, Mat4::at(b.fire), b.fire, 1.2));
            }
            if b.up {
                s.fixed.push(still(&self.a.tent, Mat4::trs(b.tent, Quat::axis(Vec3::Y, b.yaw), Vec3::ONE), b.tent, 3.0));
                let q = b.seat();
                s.fixed.push(still(&self.a.log, Mat4::trs(self.ground(q), Quat::axis(Vec3::Y, (b.fire - q).yaw()), Vec3::ONE), q, 1.0));
            }
        }
        if let Some(a) = &self.angling {
            let tip = self.rod_tip();
            s.fixed.push(still(&self.a.bob, Mat4::at(a.bob), a.bob, 0.4));
            // the line hangs in a bow between the rod and the float
            let slack = 0.5 * (1.0 - a.tension.min(1.0));
            for i in 0..12 {
                let q = |i: usize| {
                    let t = i as f32 / 12.0;
                    tip.lerp(a.bob, t) - v3(0., (t * PI).sin() * slack, 0.)
                };
                let (u, v) = (q(i), q(i + 1));
                s.fixed.push(still(&self.a.thread, Mat4::trs(u, Quat::between(Vec3::Y, (v - u).norm()), v3(1.0, (v - u).len(), 1.0)), u, 0.6));
            }
        }
    }
    /// Rain and snow in a box that follows the camera.
    fn falling(&self, s: &mut Scene, eye: Vec3) {
        let k = self.sky.rain;
        let density = [0.25, 0.6, 1., 1.65][self.graphics.weather.min(3) as usize];
        if k < 0.03 || self.sky.inside {
            return;
        }
        let snow = self.sky.snow;
        let (n, fall) = if snow { (420, -2.1) } else { (620, -19.0) };
        let drift = self.sky.surface.drift;
        let roofs: Vec<_> = crate::world::data::HALLS.iter().filter(|h| {
            let (w, d) = h.half();
            (h.x - eye.x).abs() < w + 14. && (h.z - eye.z).abs() < d + 14.
        }).collect();
        let tents: Vec<_> = self.others_tents().filter(|t| (t.0 - eye).flat() < 40.0).collect();
        let sheltered = |x: f32, z: f32, y: f32| {
            roofs.iter().any(|h| {
                let (w, d) = h.half();
                (x - h.x).abs() < w && (z - h.z).abs() < d && y < CITY.h + h.h
            }) || self.camp.tent.is_some_and(|(p, _)| (x - p.x).hypot(z - p.z) < 1.7 && y < p.y + 2.2)
            || self.bivouacs.iter().any(|b| b.covers(x, z, y))
            || tents.iter().any(|(p, _)| (x - p.x).hypot(z - p.z) < 1.7 && y < p.y + 2.2)
            || self.men.iter().take(2).any(|f| f.umbrella.is_some() && y < f.pos.y + 2.45
                && (x - f.pos.x).hypot(z - f.pos.z) < 1.05)
        };
        let mut r = Rng::new(77);
        let t = self.time as f64;
        let dim = 1.0 - self.night * 0.5;
        let c = |v: f32| (v * dim) as u8;
        let wrap = |a: f32, v: f32, e: f32, w: f32| (((a as f64 + v as f64 * t - e as f64) % w as f64 + w as f64) % w as f64) as f32 - w / 2.0 + e;
        for _ in 0..(n as f32 * k.min(1.0) * density) as usize {
            let (a, b, h, j) = (r.f() * 26.0, r.f() * 26.0, r.f() * 14.0, r.f());
            let p = v3(wrap(a + drift.x, 0., eye.x, 26.0), wrap(h, fall, eye.y, 14.0), wrap(b + drift.z, 0., eye.z, 26.0));
            let d = (p - eye).flat();
            if d < 0.7 || sheltered(p.x, p.z, p.y) {
                continue;
            }
            let i = if snow { Inst { pos: p + v3((t as f32 + j * 9.0).sin() * 0.3, 0., 0.), scale: 0.03 + j * 0.03, yaw: 90.0, tint: [c(244.), c(248.), c(252.), 210] } } else { Inst { pos: p, scale: 0.42, yaw: 20.0, tint: [c(214.), c(228.), c(242.), 105] } };
            s.sprites.push(i);
        }
        if snow {
            return;
        }
        // A persistent set of impact sites, with independently staggered
        // lifetimes, replaces the whole cloud of rings jumping nine times a second.
        let mut ring = Rng::new(5143);
        for _ in 0..(39.0 * k * density) as usize {
            let clock = self.time * 2.7 + ring.f();
            let phase = clock.fract();
            let mut rng = Rng::new((clock as u32).wrapping_mul(1769) ^ (ring.f()*100000.) as u32);
            let x = wrap(rng.f() * 20., 0., eye.x, 20.);
            let z = wrap(rng.f() * 20., 0., eye.z, 20.);
            let ground = self.w.solids.height(x, z);
            if sheltered(x, z, ground) || self.w.solids.blocked(x, z, 0.) { continue; }
            let y = self.sky.surface.height(x, z, ground).max(ground) + 0.018;
            s.sprites.push(Inst { pos: v3(x, y, z), scale: 0.033 + phase * 0.148, yaw: 110.0, tint: [c(230.), c(240.), c(248.), (152. * (1. - phase)) as u8] });
        }
    }
}
