//! The world on the server, on its own: a player comes, and people and animals around them begin to move.
use eldoria::play::online::{double::*, Arrival};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use wire::*;

fn at(x: f32, z: f32, place: u16) -> Move {
    Move { place, pos: [x, 1.2, z], vel: [0.; 2], air: 0., yaw: 0., aim_yaw: 0., aim_at: [0.; 3], life: 100., max: 100., flags: doing::ALIVE, horse: 255, umbrella: 255, wanted: 255, tool: String::new(), eats: String::new(), sips: 0 }
}
#[test]
fn a_double_moves_everybody_around_its_player() {
    let (cue, cues) = channel();
    let (tell, news) = channel();
    std::thread::spawn(move || stage(cues, move |n| drop(tell.send(n))));
    let (ear, hears) = channel();
    let card = Card { name: "Åsa".into(), class: "mage".into(), level: 1, weapon: 0, armour: 0, might: 1.0, look: String::new() };
    let welcome = link::Welcome { tag: String::new(), server: "here".into(), motd: String::new(), pvp: false, wild: true, vouched: true, heroes: vec![], presets: vec![] };
    let arrival = Arrival { you: 1 | DOUBLE, name: "Åsa".into(), clock: 0.3, day: 2.0, ..Default::default() };
    ear.send(Ok(Hear::Join { id: 1, card })).unwrap();
    cue.send(Cue::Enter { id: 1, hero: "eldoria 11\nname Åsa\n= class mage\n".into(), welcome: Box::new(welcome), arrival: Box::new(arrival), ear: hears }).ok().unwrap();
    let (mut souls, mut beasts, mut below, mut last) = (std::collections::HashSet::new(), 0, 0, Instant::now());
    let end = Instant::now() + Duration::from_secs(60);
    let mut where_ = (0.0, 40.0, 0);
    while Instant::now() < end && (souls.len() < 20 || beasts == 0 || below == 0) {
        if last.elapsed().as_millis() > 50 {
            last = Instant::now();
            ear.send(Ok(Hear::Moves { at: vec![(1, at(where_.0, where_.1, where_.2))] })).unwrap();
        }
        // first the capital, then the edge of a wood, and then down into the first dungeon
        where_ = if souls.len() < 20 { (0.0, 40.0, 0) } else if beasts == 0 { (-172.0, 15.0, 0) } else { (lore::wells::PIT + 78., 66., 1) };
        match news.recv_timeout(Duration::from_millis(20)) {
            Ok(News::Say(id, m)) => {
                assert_eq!(id, 1 | DOUBLE);
                match m {
                    // the server gives it whoever nobody else moves
                    Say::Near { list } => ear.send(Ok(Hear::Yours { groups: list.into_iter().map(|g| (g.0, vec![])).collect() })).unwrap(),
                    Say::Souls { souls: l } => souls.extend(l.into_iter().map(|s| s.key)),
                    Say::Beasts { beasts: l } => {
                        let deep = l.iter().filter(|b| (FLOORS..ABOVE).contains(&b.group)).count();
                        beasts += l.len() - deep;
                        below += deep;
                    }
                    Say::Deed { .. } | Say::Save { .. } | Say::Move { .. } | Say::Claim { .. } => panic!("a double said {m:?}"),
                    _ => {}
                }
            }
            Ok(News::Fell(_)) => panic!("the world broke"),
            _ => {}
        }
    }
    assert!(souls.len() >= 20 && beasts > 0 && below > 0, "{} people, {beasts} monsters, {below} below", souls.len());
}

#[test]
fn whoever_attacks_a_town_is_moved_by_the_server() {
    use lore::sieges::{one_of, Siege, GROUP, WARNING};
    let (cue, cues) = channel();
    let (tell, news) = channel();
    std::thread::spawn(move || stage(cues, move |n| drop(tell.send(n))));
    let (ear, hears) = channel();
    let mut w = lore::books::Hero::default();
    let s = lore::sieges::begin(&mut w, 0, 9, 2, 2.3 - (WARNING + 50.0) / 1500.0, &mut || 0.5).unwrap();
    let g = s.gate();
    let card = Card { name: "Åsa".into(), class: "mage".into(), level: 9, weapon: 0, armour: 0, might: 1.0, look: String::new() };
    let welcome = link::Welcome { tag: String::new(), server: "here".into(), motd: String::new(), pvp: false, wild: true, vouched: true, heroes: vec![], presets: vec![] };
    let arrival = Arrival { you: 1 | DOUBLE, name: "Åsa".into(), clock: 0.3, day: 2.0, numbers: w.n.clone().into_iter().collect(), ..Default::default() };
    ear.send(Ok(Hear::Join { id: 1, card })).unwrap();
    cue.send(Cue::Enter { id: 1, hero: "eldoria 11\nname Åsa\n= class mage\n".into(), welcome: Box::new(welcome), arrival: Box::new(arrival), ear: hears }).ok().unwrap();
    let (mut asked, mut seen, mut last) = (false, std::collections::HashMap::new(), Instant::now());
    let end = Instant::now() + Duration::from_secs(60);
    // somebody stands a good way inside of the gate, and they come nearer
    let near = |p: [f32; 3]| (p[0] - g[0]).hypot(p[2] - g[1]);
    while Instant::now() < end && !(seen.len() >= 6 && seen.values().any(|(a, b): &(f32, f32)| a - b > 12.0)) {
        if last.elapsed().as_millis() > 50 {
            last = Instant::now();
            ear.send(Ok(Hear::Moves { at: vec![(1, at(g[0] * 0.5, g[1] * 0.5, 0))] })).unwrap();
        }
        match news.recv_timeout(Duration::from_millis(20)) {
            Ok(News::Say(_, Say::Near { list })) => {
                asked |= list.iter().any(|l| l.0 == GROUP);
                ear.send(Ok(Hear::Yours { groups: list.into_iter().map(|g| (g.0, vec![])).collect() })).unwrap()
            }
            Ok(News::Say(_, Say::Beasts { beasts })) => for b in beasts.iter().filter(|b| b.group == GROUP) {
                assert!(one_of(b.key) && b.act.len() == 2 && s.index(b.key).is_some());
                seen.entry(b.key).or_insert((near(b.pos), 0.0)).1 = near(b.pos);
            },
            Ok(News::Say(_, Say::Shout { text, .. })) => panic!("the players are told by their own programs, and not {text:?} as well"),
            Ok(News::Fell(_)) => panic!("the world broke"),
            _ => {}
        }
    }
    assert!(asked && Siege::read(&w, 2.3).is_some() && seen.len() >= 6, "{} have come: {seen:?}", seen.len());
}
