//! A workbench for looking at figures from all sides. Run with --lab.

use crate::actors::{anim::*, body::*, clips, hair, outfit::*, person::*};
use ink::{gl, mesh::*, render::*, *};
use std::rc::Rc;

pub fn shot(path: &str, w: u32, h: u32) {
    let px = gl::capture(w, h);
    let mut o = format!("P6 {w} {h} 255\n").into_bytes();
    o.extend(px);
    std::fs::write(path, o).unwrap();
}
/// --lab file key=value ...
pub fn run(args: &[String]) {
    let get = |k: &str| args.iter().find_map(|a| a.strip_prefix(k)?.strip_prefix('=').map(str::to_string));
    let num = |k: &str, d: f32| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let mut w = crate::app::window(1280, 720);
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    r.configure(Graphics { hair: num("hairwind", 3.).clamp(0., 3.) as u8, ..Graphics::default() });
    let view = get("view").unwrap_or("body".into());
    let mut looks = Vec::new();
    let mut face_rng = get("faces").and_then(|seed| seed.parse().ok()).map(Rng::new);
    let outfits = [Outfit::Traveller, Outfit::Knight, Outfit::Mage, Outfit::Ranger, Outfit::Gown, Outfit::Villager, Outfit::Smith, Outfit::Guard, Outfit::Raider];
    let colours = [(0x2f4f86, 0x7c4a34), (0x35507f, 0xa53038), (0x5b3f86, 0x2c2440), (0x4d7a4a, 0x35523a), (0x9a2f44, 0x2c2440), (0x6a7f4a, 0x9a5a3a), (0xc9b48a, 0x5a4a4a), (0xa53038, 0x35507f), (0x7a3f34, 0x4a3a34)];
    let hairs = [0x7a4a2c, 0xb93a34, 0x35304a, 0xe8c878, 0x9a5a34, 0x5a3b2a, 0x3a3038, 0xc9763a, 0];
    let races = [Race::Human, Race::Elf, Race::Orc, Race::Goblin, Race::Demon, Race::Beast, Race::Dwarf];
    let all: Vec<usize> = get("o").map_or(vec![0], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let scout = get("scout");
    let sexes = get("sex").unwrap_or_else(|| match scout.as_deref() {
        Some("pair") => "fm",
        Some(path) if !path.ends_with("ScoutFemale.eld") => "m",
        _ => "f",
    }.into());
    let read = |file| std::fs::read(file).expect("Cannot read Scout export");
    let exports = scout.as_deref().map(|path| {
        if path == "pair" {
            [read("art/Scout.eld"), read("art/ScoutFemale.eld")]
        } else {
            let mut files = [Vec::new(),Vec::new()];
            files[usize::from(sexes == "f")] = read(path);
            files
        }
    });
    let list = |k: &str| get(k).map(|v| v.split(',').map(|x| x.parse::<usize>().unwrap()).collect::<Vec<_>>());
    let (styles, tops, bottoms, legs, shoes, shows) = (list("hair"), list("top"), list("bottom"), list("legs"), list("shoes"), list("show"));
    let (lingerie, beards) = (list("lingerie"), list("beard"));
    let skins = get("skin").map(|v| v.split(',').map(|x| u32::from_str_radix(x, 16).unwrap()).collect::<Vec<_>>());
    let many = [&beards, &lingerie, &styles, &tops, &bottoms, &legs, &shoes, &shows].iter().filter_map(|l| l.as_ref().map(|l| l.len())).max().unwrap_or(1).max(all.len()).max(skins.as_ref().map_or(0, |l| l.len()));
    let of = |l: &Option<Vec<usize>>, i: usize, d: usize| l.as_ref().map_or(d, |l| l[i % l.len()]);
    for i in 0..many {
        let o = all[i % all.len()];
        for c in sexes.chars() {
            let female = c == 'f';
            let race = races[num("race", 0.0) as usize];
            let style = of(&styles, i, if female { i % 5 } else { 5 + i % 3 });
            let skin = match race {
                _ if skins.is_some() => hex(skins.as_ref().unwrap()[i % skins.as_ref().unwrap().len()]),
                Race::Orc => hex(0x8fae62),
                Race::Goblin => hex(0x9cc05a),
                _ => hex(0xf6d3b8),
            };
            looks.push(Look { build: Build { female, race, bust: num("bust", 0.45), bust_width: num("bust_width", 0.5), projection: num("projection", 0.5), spacing: num("spacing", 0.5), drape: num("drape", 0.5), muscle: num("muscle", 0.35), hips: num("hips", 0.5), seat: num("seat", 0.5), jaw: num("jaw", 0.5), nose: num("nose", 0.4), nose_y: num("nose_y", 0.5), chin: num("chin", 0.5), point: num("point", 0.5), width: num("width", 0.5), head: num("head", 0.5), gap: num("gapx", 0.5), eye_y: num("eye_y", 0.5), mouth_y: num("mouth_y", 0.5), wide: num("wide", 0.5), ..Default::default() }, skin, outfit: outfits[o], main: hex(colours[o].0), second: hex(colours[o].1), hair: hex(hairs[style % 8]), style: hair::STYLES[style], fringe: num("fringe", 0.5), extra: Extra { kin: num("kin", 0.0) as u8, full: num("full", 0.0) > 0.0, horns: num("horns", 0.0), wings: num("wings", 0.0), glasses: num("glasses", 0.0) > 0.0, makeup: num("makeup", 0.0) > 0.0, beard: of(&beards, i, 0) as u8, scar: num("scar", 0.0) > 0.0, mark: hex(num("mark", 0.0) as u32 * 0xff4a5a), ..Default::default() }, ..Default::default() });
            let look = looks.last_mut().unwrap();
            look.build.ears = num("ears", 0.5).clamp(0.,1.);
            look.build.ear_length = num("ear_length",0.5).clamp(0.,1.);
            look.build.ribcage = num("ribcage", 0.5);
            look.build.waist = num("waist", 0.5);
            look.build.thigh_width = num("thigh", 0.5);
            look.build.calf_width = num("calf", 0.5);
            look.tall = num("tall", 0.5).clamp(0., 1.);
            if scout.is_some() {
                look.extra.kin = 0;
                look.extra.horns = 0.;
                look.extra.wings = 0.;
                match race {
                    Race::Beast => look.extra.kin = num("kin", 3.).clamp(1., 6.) as u8,
                    Race::Demon => {
                        look.extra.horns = num("horns", 0.65).clamp(0., 1.);
                        look.extra.wings = num("wings", 0.85).clamp(0., 1.);
                    }
                    Race::Human | Race::Dwarf | Race::Elf => (),
                    _ => panic!("Scout supports race=0,1,4,5,6"),
                }
            }
            if let Some(r) = &mut face_rng {
                crate::lobby::randomize_face(look, r);
            }
            let w = &mut look.wear;
            if tops.is_some() || get("wear").is_some() || shows.is_some() {
                *w = Wear { own: num("wear", if tops.is_some() { 2.0 } else { 0.0 }) as u8, top: of(&tops, i, 2) as u8, bottom: of(&bottoms, i, 0) as u8, legs: of(&legs, i, 1) as u8, shoes: of(&shoes, i, 0) as u8, show: of(&shows, i, 1) as u8, chosen: true, lingerie: [of(&lingerie, i, 0).min(10) as u8, of(&lingerie, i, 0).min(10) as u8], briefs: get("underwear").is_some_and(|v| v == "1"), bra: get("underwear").is_some_and(|v| v == "1"), cape_cut: num("cape", 0.).clamp(0., 2.) as u8, scarf_cut: num("scarf", 0.).clamp(0., 2.) as u8, cape: get("cape").map(|_| hex(0x7c2f38)), scarf: get("scarf").map(|_| hex(0xa93a3f)), hat: get("hat").is_some(), hold: num("hold", 0.0) as u8, tier: num("tier", 0.0) as u8, ..Default::default() };
            }
        }
    }
    // whole classes, with what they carry: gear=knight,hunter arms=rest|hand|ready, all of one tier or tiers=14,97 for each
    let gear: Vec<String> = get("gear").map_or(Vec::new(), |v| v.split(',').map(str::to_string).collect());
    let assets = (!gear.is_empty()).then(crate::play::assets::Assets::new);
    let how = get("arms").unwrap_or("rest".into());
    let made: Vec<usize> = get("tiers").map_or(vec![num("tier", 0.0) as usize], |v| v.split(',').map(|n| n.parse().unwrap()).collect());
    let made = |i: usize| made[i % made.len()];
    if !gear.is_empty() {
        looks = gear.iter().enumerate().flat_map(|(i, c)| sexes.chars().map(move |s| (i, c, s == 'f'))).map(|(i, c, f)| {
            let mut l = crate::lobby::model_of(crate::play::kinds::class(c).id);
            (l.build.female, l.build.race) = (f, races[num("race", l.build.race as u8 as f32) as usize]);
            crate::play::fighter::attire(&l, c, made(i))
        }).collect();
    }
    let t = std::time::Instant::now();
    let casts: Vec<Rc<Cast>> = looks.iter().map(|l| {
        let draft = if let Some(files) = &exports {
            let data = &files[usize::from(l.build.female)];
            let shape = ["chest", "waist", "arms", "jaw", "lips", "nose_y"].map(|k| num(k, if matches!(k, "nose_y" | "waist") { 0.5 } else { 0.0 }));
            Draft::scout(data, l, shape, num("tunic", 1.0) > 0.0, num("belt", num("tunic", 1.0)) > 0.0).expect("Invalid Scout export or slider outside 0..1")
        } else {
            Draft::new(*l, num("fine", 1.0))
        };
        Rc::new(draft.finish(640))
    }).collect();
    eprintln!("{} made in {:?}, {} corners in the first", casts.len(), t.elapsed(), casts[0].mesh.count);
    let mut g = Builder::new();
    g.cube(v3(0., -0.5, 0.), v3(60., 1., 60.), hex(0x9fae9a), mat::PLAIN);
    let ground = g.upload();
    let e = Env { moon: false, sun: v3(0.45, 0.62, 0.55).norm(), sun_col: v3(1.04, 1.0, 0.94), top: v3(0.45, 0.62, 0.8), low: v3(0.7, 0.8, 0.88), shade: v3(0.66, 0.62, 0.78), night: 0., fog: 0.001, time: num("t", 1.), wind: [0.5*num("wind", 1.), 0.2*num("wind", 1.)], rain: 0., waves: [[0.; 4]; 3], wakes: [[0.; 4]; 6], wet: 0., hurt: 0., lamps: vec![], dusk: 0., sea: -1e9, push: [0.; 4], ink: 1., cloud: 0., flash: 0., speed: 0., dim: 0., cut: [[0.; 4]; 2], show: [0.; 4] };
    let yaws: Vec<f32> = get("yaw").map_or(if matches!(view.as_str(), "hand" | "grip") { vec![0.] } else if casts.len() > 1 { vec![0.35] } else { vec![0.0, 0.7, 1.57, PI] }, |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let prop = get("prop");
    let tool = prop.as_ref().map(|k| k.strip_prefix("hand.").map_or_else(|| crate::world::wares::held(k, 2).unwrap().mesh, crate::play::props::make).upload());
    let archery = (gear.is_empty() && get("clip").as_deref() == Some("draw")).then(crate::play::assets::Assets::new);
    let mut people = Vec::new();
    let gap = num("gap", if view == "face" { 0.42 } else { 0.95 });
    let n = casts.len() * yaws.len();
    for (i, c) in casts.iter().enumerate() {
        for (j, y) in yaws.iter().enumerate() {
            let mut p = Person::new(c.clone(), if get("ready").is_some() { Stance::Sword } else { Stance::None }, 0.3);
            p.pos = v3(((i * yaws.len() + j) as f32 - (n - 1) as f32 * 0.5) * gap, 0., 0.);
            p.yaw = *y;
            // one for each picture of the same person: how far to the left they look, and how far down
            if let Some(l) = get("look") {
                let l: Vec<f32> = l.split(',').map(|v| v.parse().unwrap()).collect();
                p.anim.look = [l[j * 2 % l.len()], l[(j * 2 + 1) % l.len()]];
            }
            // the same for the mouth: how far it is open and how wide it is
            if let Some(l) = get("lips") {
                let l: Vec<f32> = l.split(',').map(|v| v.parse().unwrap()).collect();
                p.anim.mouth.part(crate::actors::mouth::Lips { open: l[j * 2 % l.len()], wide: l[(j * 2 + 1) % l.len()] }, 1e9);
            }
            if let Some(m) = get("mood") {
                p.anim.humour = m.parse().unwrap();
            }
            p.anim.plain = get("plain").is_some();
            p.anim.hands = match get("hands").as_deref() { Some("hips") => Some(Hands::OnHips), Some("crossed") => Some(Hands::Crossed), _ => None };
            if let Some(c) = get("clip") {
                use crate::actors::gestures as g;
                let c = match c.as_str() {
                    "lute" => &g::STRUM, "smith" => &g::FORGE, "wipe" => &g::SCRUB, "write" => &g::PEN, "stir" => &clips::STIR, "toast" => &clips::TOAST,
                    "talk1" => &clips::TALK1, "talk2" => &clips::TALK2, "clap" => &clips::CLAPPING, "warm" => &g::WARM, "think" => &g::THINK, "shrug" => &g::SHRUG,
                    "point" => &g::POINT, "salute" => &clips::SALUTE, "cheer" => &clips::CHEER, "raise" => &clips::RAISE, "cast" => &clips::CAST, "channel" => &clips::CHANNEL, "bow" => &g::BOW, "clapped" => &g::CLAPPED, "tend" => &g::TEND, "sup" => &g::SUP, "rise" => &g::RISE, "harp" => &g::HARPING, "flute" => &g::PIPING, "drum" => &g::DRUMMING, "sit" => &clips::SITCHAIR,
                    "heavy1" => &clips::HEAVY1,
                    "heavy2" => &clips::HEAVY2,
                    "draw" => {
                        p.anim.bow = true;
                        p.anim.left_grip = true;
                        p.anim.grip = false;
                        &clips::DRAW
                    }
                    "slash1" => &clips::SLASH1,
                    "slash2" => &clips::SLASH2,
                    "slash3" => &clips::SLASH3,
                    "roll" => &clips::ROLL,
                    "die" => &clips::DIE,
                    _ => &clips::WAVE,
                };
                p.anim.play(c, 1.0);
            }
            if let Some(k) = &prop {
                if k == "hand.hammer" {
                    p.anim.stance = Stance::Axe;
                }
                crate::play::props::grip(&mut p, k);
            }
            if let (Some(a), Some(c)) = (&assets, gear.get(i / sexes.len())) {
                let (c, tier) = (crate::play::kinds::class(c), made(i / sexes.len()));
                p.anim.rest = crate::play::fighter::rest_of(c.id, tier);
                p.anim.stow = if matches!(c.id, "mage" | "alchemist") { 0.0 } else { num("stow", (how == "rest") as u8 as f32) };
                let out = !p.anim.stowed() && c.id != "alchemist";
                p.anim.bow = c.id == "hunter" && out;
                p.anim.stance = if out && c.id != "hunter" { crate::play::fighter::stance_of(c.stance) } else { Stance::None };
                p.anim.grip = out && c.id != "hunter";
                p.anim.left_grip = p.anim.bow || c.id == "knight" && out;
                p.anim.sheath = matches!(c.id, "swordsman" | "knight");
                p.anim.load = match c.id { "hunter" => 1, "knight" if !out => 2, "smith" if !out => 3, _ => 0 };
                if c.id == "mage" {
                    p.anim.cane = -a.models.get(&crate::play::scene::weapon_of("mage", tier)).span().0.y;
                }
            }
            people.push(p);
        }
    }
    let speed = num("speed", 0.0);
    let until = num("t", 1.0);
    let mut time = 0.0;
    let t = std::time::Instant::now();
    let mut k = 0;
    while time < until {
        time += 1.0 / 60.0;
        k += 1;
        for p in &mut people {
            p.pos += Vec3::heading(p.yaw) * (speed / 60.0) * num("move", 0.0);
            p.update(1.0 / 60.0, time, Gait { speed, ready: get("ready").is_some(), ..Default::default() }, v3(0.5, 0., 0.2) * num("wind", 1.0), true);
        }
    }
    eprintln!("a moment for everyone takes {:?}", t.elapsed() / k);
    let mut s = Scene { fixed: vec![Fixed { mesh: &ground, model: Mat4::ID, centre: Vec3::ZERO, radius: 60., shadow: true, two_sided: false, flash: [0.; 4] }], ..Default::default() };
    for p in &people {
        p.draw(&mut s, time, v3(0., 1., 3.));
        if let Some(assets) = &archery {
            use crate::play::scene::{arms, Arms};
            arms(assets, &mut s, p, "hunter", 1, Arms { out: true, ready: true, held: true });
        }
        if let (Some(m), Some(k)) = (&tool, &prop) {
            crate::play::props::put(&mut s, p, k, m);
        }
    }
    if let Some(a) = &assets {
        for (i, p) in people.iter().enumerate() {
            let n = i / yaws.len() / sexes.len();
            let c = crate::play::kinds::class(&gear[n]).id;
            let out = !p.anim.stowed();
            crate::play::scene::arms(a, &mut s, p, c, made(n), crate::play::scene::Arms { out: out && c != "hunter", ready: if c == "knight" { out } else { how == "ready" }, held: out });
            crate::play::scene::pads(a, &mut s, p, made(n));
        }
    }
    let b = &casts[0].body;
    let k = casts[0].look.scale();
    let (eye, to, fov) = match view.as_str() {
        "face" => (v3(num("x", 0.), b.skull.y * k, 3.2), v3(num("x", 0.), (b.skull.y - num("at", 0.02)) * k, 0.), num("fov", 0.18)),
        "hand" | "grip" => {
            use crate::actors::rig::{HAND_L, HAND_R};
            let right = view == "grip";
            let bone = if right { HAND_R } else { HAND_L };
            // Person::at already includes the character's world translation.
            let at = people[0].at(bone, v3(0., -0.093, 0.));
            let side = if right { -1.0 } else { 1.0 };
            (at + v3(side, 0.0, num("angle", 0.25)), at, num("fov", 0.26))
        }
        "torso" => (v3(0., 1.33 * k, 3.2), v3(0., 1.33 * k, 0.), num("fov", 0.205)),
        "bust" => (v3(0., (b.skull.y - 0.02) * k, 3.2), v3(0., (b.skull.y - 0.12) * k, 0.), 0.30),
        "belly" => (v3(0., (b.at.hip.y + 0.26) * k, 3.2), v3(0., (b.at.hip.y + 0.22) * k, 0.), num("fov", 0.18)),
        "legs" => (v3(0., 0.8 * k, 3.6), v3(0., 0.62 * k, 0.), 0.36),
        _ => (v3(0., 1.15, 6.), v3(0., num("centre", 0.92), 0.), num("fov", 0.36)),
    };
    r.frame(&Camera { eye, to, fov }, &e, &s);
    shot(&args[1], sw, sh);
    w.swap();
}
/// --rack file [tier] [night]: swords, bows, hammers and shoulder pieces in every manner there is, side by side.
pub fn rack(args: &[String]) {
    use crate::actors::arsenal;
    use lore::arms;
    let tier: usize = args.get(2).map_or(13, |t| t.parse().unwrap());
    let night = args.get(3).is_some();
    let mut w = crate::app::window(1600, 900);
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    let mut l: Vec<(ink::gl::Mesh, Mat4, Vec3)> = Vec::new();
    let at = |x: f32, y: f32, k: f32| (Mat4::trs(v3(x, y, 0.), Quat::axis(Vec3::Y, 0.35), Vec3::ONE * k), v3(x, y, 0.));
    for m in 1..arms::BLADES.len() {
        let n = arms::number(tier.max(arms::BLADES[m].from), m);
        let x = (m as f32 - 5.5) * 0.62;
        for (b, dx, y, k) in [(arsenal::sword(n), -0.13, 1.65, 1.0), (arsenal::bow(n), 0.17, 2.15, 0.72), (crate::play::forge::hammer(n), -0.10, 0.62, 0.52), (arsenal::ornament(n), 0.17, 1.12, 0.17)] {
            let (q, c) = at(x + dx, y, k);
            l.push((b.upload(), q, c));
        }
    }
    for m in 1..arms::PLATES.len() {
        let (q, c) = at((m as f32 - 4.5) * 0.62, 0.02, 0.2);
        l.push((arsenal::shoulder(arms::number(tier.max(arms::PLATES[m].from), m)).upload(), q, c));
    }
    let mut e = crate::world::sky::env(if night { 23.0 } else { 11.0 }, 20.0);
    e.night = night as u8 as f32;
    let fixed = l.iter().map(|(m, q, c)| Fixed { mesh: m, model: *q, centre: *c, radius: 2., shadow: false, two_sided: false, flash: [0.; 4] }).collect();
    let s = Scene { fixed, ..Default::default() };
    for _ in 0..2 {
        r.frame(&Camera { eye: v3(0., 1.45, 4.6), to: v3(0., 1.45, 0.), fov: 0.76 }, &e, &s);
    }
    shot(&args[1], sw, sh);
    w.swap();
}
/// --view file x z yaw hour [height] [pitch]: a picture of a place.
pub fn view(args: &[String]) {
    use crate::world::*;
    let n: Vec<f32> = args[2..].iter().map(|a| a.parse().unwrap()).collect();
    let mut w = crate::app::window(1280, 720);
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    let t = std::time::Instant::now();
    let fonts = crate::ui::fonts();
    let mut world = crate::play::World::new(&fonts[2], &fonts[0], &mut |_| {});
    eprintln!("town in {:?}: {} pieces, {} corners", t.elapsed(), world.built.still.len(), world.built.still.iter().map(|s| s.mesh.count).sum::<usize>());
    let p = v3(n[0], world.solids.height(n[0], n[1]), n[1]);
    while world.ground.update(p, true) < 1.0 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    eprintln!("ground in {:?}", t.elapsed());
    world.flora.update(p, &mut world.solids, 999);
    eprintln!("flora in {:?}", t.elapsed());
    let mut e = sky::env(n[3], 20.0);
    let mut l: Vec<Vec3> = world.built.lamps.iter().map(|l| l.pos).collect();
    l.sort_by(|a, b| (*a - p).len().total_cmp(&(*b - p).len()));
    e.lamps = l.iter().take(8).map(|q| Lamp::new(*q, 9.0 * (0.25 + 0.75 * e.night))).collect();
    e.dusk = e.night;
    let mut s = Scene { focus: p, ..Default::default() };
    let eye = p + v3(0., n.get(4).copied().unwrap_or(1.7), 0.);
    let d = Vec3::heading(n[2]);
    let pitch = n.get(5).copied().unwrap_or(0.0);
    world.draw(&mut s, eye, 3.0, e.night, eye.x > crate::world::map::DEPTH);
    for _ in 0..2 {
        r.frame(&Camera { eye, to: eye + v3(d.x * pitch.cos(), pitch.sin(), d.z * pitch.cos()), fov: 1.0 }, &e, &s);
    }
    shot(&args[1], sw, sh);
    eprintln!("all in {:?}", t.elapsed());
    w.swap();
}
/// --map file x z metres …: pieces of the map beside the ground as it looks from straight above.
pub fn map(args: &[String]) {
    use crate::world::*;
    let mut w = crate::app::window(700, 700);
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    let fonts = crate::ui::fonts();
    let mut world = crate::play::World::new(&fonts[2], &fonts[0], &mut |_| {});
    if std::env::var("MOVED").is_ok() {
        // what was built where the ground has been dug or banked since
        let list = |what: &str, l: Vec<(f32, f32)>| for (x, z) in l {
            let d = map::soil64(x as f64, z as f64) - map::bare(x as f64, z as f64);
            if d.abs() > 0.10 && x < map::DEPTH {
                println!("{what} {x:.1} {z:.1} moved {d:.2}");
            }
        };
        list("block", world.solids.all().map(|b| (b.x, b.z)).collect());
        list("lamp", world.built.lamps.iter().map(|l| (l.pos.x, l.pos.z)).collect());
        list("fire", world.built.fires.iter().map(|l| (l.pos.x, l.pos.z)).collect());
        list("spot", world.built.spots.values().map(|l| (l.pos.x, l.pos.z)).collect());
        list("porch", world.built.porches.iter().map(|l| (l.x, l.z)).collect());
    }
    let paint = crate::play::atlas::Paint::new(&world.solids, &world.flora.city);
    let save = |path: String, n: usize, px: &[[u8; 3]]| std::fs::write(path, [format!("P6 {n} {n} 255\n").into_bytes(), px.concat()].concat()).unwrap();
    for (i, v) in args[2..].chunks(3).enumerate() {
        let n: Vec<f32> = v.iter().map(|a| a.parse().unwrap()).collect();
        let t = std::time::Instant::now();
        save(format!("{}{i}-map.ppm", args[1]), 700, &paint.piece((n[0] - n[2] * 0.5) as f64, (n[1] - n[2] * 0.5) as f64, n[2] as f64, 700));
        eprintln!("painted in {:?}", t.elapsed());
        let p = v3(n[0], world.solids.height(n[0], n[1]), n[1]);
        while world.ground.update(p, true) < 1.0 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        world.flora.update(p, &mut world.solids, 999);
        let e = sky::env(12.0, 20.0);
        let mut s = Scene { focus: p, ..Default::default() };
        let eye = p + v3(0., n[2] * 1.2, 2.0);
        world.draw(&mut s, eye, 3.0, 0.0, false);
        for _ in 0..2 {
            r.frame(&Camera { eye, to: p, fov: 2.0 * (0.5f32 / 1.2).atan() }, &e, &s);
        }
        shot(&format!("{}{i}-eye.ppm", args[1]), sw, sh);
        w.swap();
    }
}
/// --zoo file: every creature that came over from the first game, side by side.
pub fn zoo(args: &[String]) {
    use crate::actors::{anim::*, models::*};
    let mut w = crate::app::window(1280, 720);
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    let models = Models::load();
    let mut l = Vec::new();
    let names = args[2..].to_vec();
    for (i, n) in names.iter().enumerate() {
        let (n, c) = n.split_once(':').unwrap_or((n, "0"));
        let mut p = Puppet::new(models.get(n), c.parse().unwrap(), 1.0, i as f32 * 0.17);
        let at = v3((i as f32 - (names.len() as f32 - 1.0) * 0.5) * std::env::var("GAP").ok().and_then(|v| v.parse().ok()).unwrap_or(if n == "dragon" { 9.0 } else { 2.3 }), 0., 0.);
        for k in 0..60 {
            let t = k as f32 / 60.0;
            let a = Act { speed: if i % 2 == 1 { 3.0 } else { 0.0 }, ..Default::default() };
            match n {
                "slime" => p.slime(1.0 / 60.0, at, 0.5, a),
                "dragon" => p.dragon(1.0 / 60.0, t, Mat4::trs(at, Quat::axis(Vec3::Y, 0.7), Vec3::ONE), Drake { fold: i as f32, ..Default::default() }),
                "spider" | "broodqueen" => p.spider(1.0 / 60.0, at, 0.5, a),
                "wraith" => p.wraith(1.0 / 60.0, at, 0.5, a),
                _ if p.anim.is_some() => p.walk(1.0 / 60.0, t, at, 0.4, Gait { speed: a.speed, ready: true, ..Default::default() }),
                _ => p.beast(1.0 / 60.0, t, at, 0.9, a),
            }
        }
        l.push((p, at));
    }
    let env = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let far = env("FAR", if names.iter().any(|n| n.starts_with("dragon")) { 24.0 } else { 9.0 });
    let mut s = Scene::default();
    l.iter().for_each(|(p, at)| p.draw(&mut s, *at, [0.0; 4]));
    let e = crate::world::sky::env(11.0, 3.0);
    r.frame(&Camera { eye: v3(0., far * 0.22, far), to: v3(0., env("UP", 1.2), 0.), fov: 0.75 }, &e, &s);
    shot(&args[1], sw, sh);
    w.swap();
}
/// --blind x z secs: the world without anybody looking at it, to see what it costs.
pub fn blind(args: &[String]) {
    gl::blind();
    let n: Vec<f32> = args[1..].iter().map(|a| a.parse().unwrap()).collect();
    let kb = || std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines().find(|l| l.starts_with("VmRSS")).map_or(String::new(), |l| l[6..].trim().into());
    let t = std::time::Instant::now();
    eprintln!("at first {}", kb());
    let fonts = crate::ui::fonts();
    eprintln!("fonts {:?}, {}", t.elapsed(), kb());
    let world = crate::play::World::new(&fonts[2], &fonts[0], &mut |_| {});
    eprintln!("world {:?}, {}", t.elapsed(), kb());
    eprintln!("{}", world.solids.weigh());
    let assets = std::rc::Rc::new(crate::play::assets::Assets::new());
    eprintln!("assets {:?}, {}", t.elapsed(), kb());
    let mut p = crate::play::Play::new(crate::save::Save::fresh("Nobody", "swordsman", "human"), world, assets);
    eprintln!("play {:?}, {}", t.elapsed(), kb());
    p.place(0, n[0], n[1]);
    p.arrive();
    p.god = true;
    eprintln!("arrived {:?}, {}", t.elapsed(), kb());
    for k in 0..(n[2] / 5.0).ceil() as usize {
        let (t, mut worst) = (std::time::Instant::now(), 0.0f32);
        for _ in 0..150 {
            let t = std::time::Instant::now();
            p.update(1.0 / 30.0);
            (p.out.clear(), p.cries.clear());
            worst = worst.max(t.elapsed().as_secs_f32() * 1e3);
        }
        eprintln!("{:>3} s: {:.2} ms each, the worst {worst:.1}, {} folk, {} foes, {}", (k + 1) * 5, t.elapsed().as_secs_f32() * 1e3 / 150.0, p.folk.len(), p.foes.len(), kb());
    }
}
