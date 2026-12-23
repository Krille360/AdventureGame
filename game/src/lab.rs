//! A workbench for looking at figures from all sides. Run with --lab.

use crate::actors::{anim::*, body::*, clips, hair, outfit::*, person::*};
use ink::{gl, mesh::*, platform::*, render::*, *};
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
    let mut w = Window::open("Eldoria", 1280, 720).unwrap();
    gl::load(&w).unwrap();
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    let view = get("view").unwrap_or("body".into());
    let mut looks = Vec::new();
    let outfits = [Outfit::Traveller, Outfit::Knight, Outfit::Mage, Outfit::Ranger, Outfit::Gown, Outfit::Villager, Outfit::Smith, Outfit::Guard, Outfit::Raider];
    let colours = [(0x2f4f86, 0x7c4a34), (0x35507f, 0xa53038), (0x5b3f86, 0x2c2440), (0x4d7a4a, 0x35523a), (0x9a2f44, 0x2c2440), (0x6a7f4a, 0x9a5a3a), (0xc9b48a, 0x5a4a4a), (0xa53038, 0x35507f), (0x7a3f34, 0x4a3a34)];
    let hairs = [0x7a4a2c, 0xb93a34, 0x35304a, 0xe8c878, 0x9a5a34, 0x5a3b2a, 0x3a3038, 0xc9763a, 0];
    let races = [Race::Human, Race::Elf, Race::Orc, Race::Goblin];
    let all: Vec<usize> = get("o").map_or(vec![0], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let sexes = get("sex").unwrap_or("f".into());
    for (i, &o) in all.iter().enumerate() {
        for c in sexes.chars() {
            let female = c == 'f';
            let race = races[num("race", 0.0) as usize];
            let style = get("hair").and_then(|v| v.parse::<usize>().ok()).unwrap_or(if female { i % 5 } else { 5 + i % 3 });
            let skin = match race {
                Race::Orc => hex(0x8fae62),
                Race::Goblin => hex(0x9cc05a),
                _ => hex(0xf6d3b8),
            };
            looks.push(Look { build: Build { female, race, bust: num("bust", 0.45), muscle: num("muscle", 0.35), hips: num("hips", 0.5), seat: num("seat", 0.5), jaw: num("jaw", 0.5), ..Default::default() }, skin, outfit: outfits[o], main: hex(colours[o].0), second: hex(colours[o].1), hair: hex(hairs[style]), style: hair::STYLES[style].0, ..Default::default() });
        }
    }
    let t = std::time::Instant::now();
    let casts: Vec<Rc<Cast>> = looks.iter().map(|l| Rc::new(Draft::new(*l, num("fine", 1.0)).finish(640))).collect();
    eprintln!("{} made in {:?}, {} corners in the first", casts.len(), t.elapsed(), casts[0].mesh.count);
    let mut g = Builder::new();
    g.cube(v3(0., -0.5, 0.), v3(60., 1., 60.), hex(0x9fae9a), mat::PLAIN);
    let ground = g.upload();
    let e = Env { sun: v3(0.45, 0.62, 0.55).norm(), sun_col: v3(1.04, 1.0, 0.94), top: v3(0.45, 0.62, 0.8), low: v3(0.7, 0.8, 0.88), shade: v3(0.66, 0.62, 0.78), night: 0., fog: 0.001, time: 0., wind: [1., 0.], wet: 0., hurt: 0., lamps: vec![], push: [0.; 4], ink: 1. };
    let yaws: Vec<f32> = get("yaw").map_or(if casts.len() > 1 { vec![0.35] } else { vec![0.0, 0.7, 1.57, PI] }, |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let mut people = Vec::new();
    let gap = num("gap", if view == "face" { 0.42 } else { 0.95 });
    let n = casts.len() * yaws.len();
    for (i, c) in casts.iter().enumerate() {
        for (j, y) in yaws.iter().enumerate() {
            let mut p = Person::new(c.clone(), if get("ready").is_some() { Stance::Sword } else { Stance::None }, 0.3);
            p.pos = v3(((i * yaws.len() + j) as f32 - (n - 1) as f32 * 0.5) * gap, 0., 0.);
            p.yaw = *y;
            if let Some(m) = get("mood") {
                p.anim.humour = m.parse().unwrap();
            }
            if let Some(c) = get("clip") {
                let c = match c.as_str() {
                    "slash1" => &clips::SLASH1,
                    "slash2" => &clips::SLASH2,
                    "slash3" => &clips::SLASH3,
                    "roll" => &clips::ROLL,
                    "die" => &clips::DIE,
                    _ => &clips::WAVE,
                };
                p.anim.play(c, 1.0);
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
    }
    let b = &casts[0].body;
    let k = casts[0].look.scale();
    let (eye, to, fov) = match view.as_str() {
        "face" => (v3(0., b.skull.y * k, 3.2), v3(0., (b.skull.y - 0.02) * k, 0.), 0.18),
        "bust" => (v3(0., 1.5 * k, 3.2), v3(0., 1.42 * k, 0.), 0.30),
        "legs" => (v3(0., 0.8 * k, 3.6), v3(0., 0.62 * k, 0.), 0.36),
        _ => (v3(0., 1.15, 6.), v3(0., 0.92, 0.), num("fov", 0.36)),
    };
    r.frame(&Camera { eye, to, fov }, &e, &s);
    shot(&args[1], sw, sh);
    w.swap();
}
/// --view file x z yaw hour [height] [pitch]: a picture of a place.
pub fn view(args: &[String]) {
    use crate::world::*;
    let n: Vec<f32> = args[2..].iter().map(|a| a.parse().unwrap()).collect();
    let mut w = Window::open("Eldoria", 1280, 720).unwrap();
    gl::load(&w).unwrap();
    let (sw, sh) = w.size();
    let mut r = Renderer::new(sw, sh);
    let t = std::time::Instant::now();
    let (mut k, _) = town::build();
    let trees = std::mem::take(&mut k.trees);
    let lamps = k.lamps.clone();
    let (still, mut solids) = k.finish();
    eprintln!("town in {:?}: {} pieces, {} corners", t.elapsed(), still.len(), still.iter().map(|s| s.mesh.count).sum::<usize>());
    let p = v3(n[0], solids.height(n[0], n[1]), n[1]);
    let mut g = ground::Ground::new();
    while g.update(p, true) < 1.0 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    eprintln!("ground in {:?}", t.elapsed());
    let mut f = flora::Flora::new(trees);
    f.update(p, &mut solids, 999);
    eprintln!("flora in {:?}", t.elapsed());
    let mut e = sky::env(n[3], 20.0);
    let mut l: Vec<Vec3> = lamps;
    l.sort_by(|a, b| (*a - p).len().total_cmp(&(*b - p).len()));
    e.lamps = l.iter().take(8).map(|q| [q.x, q.y, q.z, 9.0 * (0.25 + 0.75 * e.night)]).collect();
    let mut s = Scene { focus: p, ..Default::default() };
    let eye = p + v3(0., n.get(4).copied().unwrap_or(1.7), 0.);
    let d = Vec3::heading(n[2]);
    let pitch = n.get(5).copied().unwrap_or(0.0);
    g.draw(&mut s);
    f.draw(&mut s);
    still.iter().for_each(|q| q.draw(&mut s, eye, 900.0));
    for _ in 0..2 {
        r.frame(&Camera { eye, to: eye + v3(d.x * pitch.cos(), pitch.sin(), d.z * pitch.cos()), fov: 1.0 }, &e, &s);
    }
    shot(&args[1], sw, sh);
    eprintln!("all in {:?}", t.elapsed());
    w.swap();
}
