//! What a hero can do with what they have: eat, walk, jog and sprint, and read on the first page what it all comes to.
use eldoria::play::{assets::Assets, fighter::{self, Hit}, kinds::Who, Play, World};
use eldoria::save::Save;
use ink::*;

fn play(class: &str) -> Box<Play> {
    ink::gl::blind();
    let f = eldoria::ui::fonts();
    let w = World::new(&f[2], &f[0], &mut |_| {});
    let mut p = Box::new(Play::new(Save::fresh("Nobody", class, "human"), w, std::rc::Rc::new(Assets::new())));
    p.update(1.0 / 60.0);
    p
}
fn go(p: &mut Play, t: f32) {
    for _ in 0..(t * 60.0) as usize {
        p.update(1.0 / 60.0);
    }
}
#[test]
fn food_is_eaten_straight_from_the_bag() {
    let mut p = play("swordsman");
    p.s.set("bag.berries", 2.0);
    p.s.set("bag.game", 1.0);
    for k in ["food", "water"] {
        p.s.set(k, 40.0);
    }
    assert!(!p.eat("game"), "nobody eats raw venison");
    assert!(p.eat("berries"));
    go(&mut p, 2.0);
    assert_eq!((p.s.have("berries"), p.s.have("game")), (1, 1));
    assert!(p.s.get("food") > 46.0 && p.s.get("water") > 46.0, "{} {}", p.s.get("food"), p.s.get("water"));
}
#[test]
fn agility_gives_energy_to_sprint_longer_with() {
    let mut p = play("hunter");
    let mut far = |agi: f32| {
        p.s.set("stats.agi", agi as f64);
        let s = p.s.clone();
        p.men[0].measure(Some(&s));
        p.men[0].energy = 1e9f32.min(p.men[0].stamina);
        let (all, mut t) = (p.men[0].energy, 0.0);
        while p.men[0].energy >= 1.0 && t < 60.0 {
            (p.men[0].sprint, p.men[0].rush, p.men[0].wish) = (true, true, Some(v3(0., 0., 1.)));
            p.update(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        p.men[0].wish = None;
        go(&mut p, 40.0);
        assert_eq!(p.men[0].energy, all, "and all of it comes back");
        (all, t)
    };
    let (few, many) = (far(0.0), far(20.0));
    assert_eq!((few.0, many.0), (100.0, 140.0));
    assert!(many.1 > few.1 * 1.35, "{few:?} {many:?}");
}
/// How fast the hero goes when they have got up speed.
fn pace(p: &mut Play, jog: bool, rush: bool) -> f32 {
    p.place(0, 0.0, -30.0);
    p.men[0].energy = 100.0;
    for _ in 0..90 {
        (p.men[0].sprint, p.men[0].rush, p.men[0].wish) = (jog || rush, rush, Some(v3(0., 0., 1.)));
        p.update(1.0 / 60.0);
    }
    p.men[0].vel.flat()
}
#[test]
fn points_in_agility_make_the_sprint_faster_and_nothing_else() {
    for class in ["knight", "hunter"] {
        let mut p = play(class);
        let l = |p: &mut Play| [pace(p, false, false), pace(p, true, false), pace(p, false, true)];
        let before = l(&mut p);
        p.s.set("stats.agi", 50.0);
        let after = l(&mut p);
        assert!((after[0] - before[0]).abs() < 0.05 && (after[1] - before[1]).abs() < 0.05, "{class} {before:?} {after:?}");
        assert!((after[2] / before[2] - 1.2).abs() < 0.02, "{class} {before:?} {after:?}");
        // and each of the three is easy to tell from the others
        assert!(before[1] > before[0] * 1.35 && before[2] > before[1] * 1.35 && before[1] < 4.5, "{class} {before:?}");
        let says = fighter::speeds(p.men[0].cls, p.s.run_speed());
        assert!(says.iter().zip(after).all(|(a, b)| (a - b).abs() < 0.1), "{says:?} {after:?}");
    }
}
#[test]
fn the_page_says_what_a_blow_really_does() {
    let mut p = play("swordsman");
    for (k, v) in [("bag.a.swordsman.4", 1.0), ("stats.vit", 30.0), ("craft.defence", 60.0), ("exp", 900000.0)] {
        p.s.set(k, v);
    }
    assert!(p.wear("a.swordsman.4"));
    let s = p.s.clone();
    p.men[0].measure(Some(&s));
    p.men[0].life = p.men[0].max;
    p.men[0].immune = 0.0;
    let was = p.men[0].life;
    p.hurt(0, 1000.0, Hit { src: Who::None, ..Default::default() });
    let left = (was - p.men[0].life) / 1000.0;
    let says = p.figures();
    let line = |g: &str, k: &str| says.iter().find(|l| l.0 == g).unwrap().1.iter().find(|l| l.0 == k).unwrap().1.clone();
    assert_eq!(line("Defence", "Defence"), format!("{:.1} %", (1.0 - left) * 100.0));
    assert!(left < 0.85);
}
#[test]
fn a_hero_can_go_without_a_weapon_and_without_armour() {
    let mut p = play("hunter");
    p.men[0].calm = 99.0;
    let life = p.men[0].max;
    p.take_off("Weapon");
    assert!(p.wear("a.hunter.0"));
    p.take_off("Outfit");
    assert_eq!((p.s.have("w.hunter.0"), p.s.have("a.hunter.0"), p.men[0].bare), (1, 1, [true, true]));
    assert!(p.men[0].max <= life);
    let arrows = p.s.arrows();
    p.press(0, "lmb");
    p.release(0, "lmb");
    go(&mut p, 1.0);
    assert!(p.s.arrows() == arrows && p.men[0].action.is_none(), "nobody shoots with empty hands");
    // twice is no more than once
    p.take_off("Weapon");
    assert_eq!(p.s.have("w.hunter.0"), 1);
    assert!(p.wear("w.hunter.0") && p.wear("a.hunter.0"));
    assert_eq!((p.s.have("w.hunter.0"), p.s.have("a.hunter.0"), p.men[0].bare, p.men[0].max), (0, 0, [false, false], life));
}
#[test]
fn clothes_go_between_the_body_and_the_bag() {
    let mut p = play("mage");
    let names = |p: &Play| eldoria::lobby::wardrobe::worn(&p.s.look).iter().map(|c| c.place()).collect::<Vec<_>>();
    // what one had on from the beginning
    let first = names(&p);
    let all = p.closet().len();
    for place in first.clone() {
        p.take_off(place);
    }
    assert!(names(&p).is_empty(), "{:?}", names(&p));
    assert!(p.men[0].look.wear.briefs);
    assert_eq!((p.closet().len(), p.spare_clothes().len()), (all, all), "nothing is lost");
    for c in p.spare_clothes().into_iter().filter(|c| first.contains(&c.place())) {
        p.put_on(c);
    }
    let mut now = names(&p);
    now.sort();
    let mut was = first;
    was.sort();
    assert_eq!(now, was);
    // and something one does not have is not put on
    let odd = eldoria::lobby::wardrobe::Cloth::read("closet.top.24.983957").unwrap();
    p.put_on(odd);
    assert!(!eldoria::lobby::wardrobe::worn(&p.s.look).contains(&odd));
    p.s.set("closet.top.24.983957", 1.0);
    p.put_on(odd);
    assert!(eldoria::lobby::wardrobe::worn(&p.s.look).contains(&odd) && !p.spare_clothes().contains(&odd));
    // it is still so when the hero has been written down and read again
    let t = Save::parse(&p.s.text());
    assert!(t.look.wear == p.s.look.wear && t.word("closet.first") == p.s.word("closet.first"));
}

#[test]
fn armour_replaces_layers_and_resistance_changes_hits() {
    use eldoria::{lobby::wardrobe::{worn,Cloth},play::kinds::Elem};
    let mut p=play("smith");
    let id="closet.jacket.7.234567";
    let c=Cloth::read(id).unwrap();
    p.s.set(id,7.);
    p.s.set("exp",900000.);
    p.put_on(c);
    assert!(p.s.on("off.a") && worn(&p.s.look).contains(&c));
    let measure=|p:&mut Play,elem|{
        let s=p.s.clone();
        p.men[0].measure(Some(&s));
        p.men[0].life=p.men[0].max;
        p.men[0].immune=0.;
        let before=p.men[0].life;
        p.hurt(0,200.,Hit{src:Who::None,elem,..Default::default()});
        before-p.men[0].life
    };
    let physical=measure(&mut p,Elem::None);
    let fire=measure(&mut p,Elem::Fire);
    assert!(fire<physical && fire>0.);
    assert!(p.wear("a.smith.0"));
    assert!(p.spare_clothes().contains(&c));
    p.put_on(c);
    assert_eq!(p.s.have("a.smith.0"),1);
    p.take_off("Jacket");
    assert!(!worn(&p.s.look).contains(&c));
    assert!(measure(&mut p,Elem::Fire)>fire);
}

#[test]
fn the_tenant_can_install_work_and_pack_at_the_anvil() {
    let mut p=play("smith");
    let lot=&lore::rooms::LOTS[0];
    p.s.set("gold",100000.);
    p.place(0,lot.x,lot.z);
    p.men[0].yaw=0.;
    assert!(p.rent(0));
    p.s.set("bag.workshop",1.);
    p.install_forge();
    assert!(p.near_forge());
    go(&mut p,0.2);
    assert_eq!(p.zone_name,"Your workshop");
    p.reach_out();
    assert_eq!(p.offers[0].as_ref().unwrap().text,"Work the forge");
    p.pack_forge();
    assert_eq!(p.s.have("workshop"),1);
    assert!(!p.near_forge());
}
