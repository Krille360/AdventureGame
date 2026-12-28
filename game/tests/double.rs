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
