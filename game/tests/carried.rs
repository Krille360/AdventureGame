//! What people carry on their backs, laid out on every kind of back there is. Nothing is drawn: it needs no window.

use eldoria::actors::{anim::Stance, body::Race, person::*};
use eldoria::play::{assets::held_shield, forge};
use ink::{mesh::Builder, *};
use std::collections::HashMap;
use std::rc::Rc;

#[test]
fn a_hammer_and_a_shield_on_the_same_back_never_touch() {
    gl::blind();
    let (shield, mut inside, mut least) = (held_shield(), None, f32::MAX);
    for race in [Race::Human, Race::Elf, Race::Orc, Race::Goblin, Race::Dwarf, Race::Beast, Race::Demon] {
        for (female, muscle) in [(false, 0.0), (false, 1.0), (true, 0.5)] {
            let mut l = Look::default();
            (l.build.race, l.build.female, l.build.muscle) = (race, female, muscle);
            let p = Person::new(Rc::new(Draft::bare(l)), Stance::None, 0.0);
            for tier in 0..14 {
                let size = forge::size(tier);
                let to = p.shield_rest(size).inv_rigid() * p.hammer_rest(size);
                // the farthest out the hammer comes and the farthest in the shield does, in small squares over the shield
                let over = |b: &Builder, m: Mat4, pick: fn(f32, f32) -> f32| {
                    let mut o: HashMap<(i32, i32), f32> = HashMap::new();
                    for t in b.idx.chunks(3) {
                        let c = [0, 1, 2].map(|i| m.point(b.verts[t[i] as usize].pos));
                        for (i, j) in (0..=9).flat_map(|i| (0..=9 - i).map(move |j| (i, j))) {
                            let q = c[0] + (c[1] - c[0]) * (i as f32 / 9.0) + (c[2] - c[0]) * (j as f32 / 9.0);
                            let e = o.entry(((q.x * 70.0).floor() as i32, (q.y * 70.0).floor() as i32)).or_insert(q.z);
                            *e = pick(*e, q.z);
                        }
                    }
                    o
                };
                let inside = inside.get_or_insert_with(|| over(&shield, Mat4::ID, f32::min));
                let out = over(&forge::hammer(tier), to, f32::max);
                let near = out.iter().filter_map(|(c, z)| inside.get(c).map(|s| s - z)).fold(f32::MAX, f32::min);
                least = least.min(near);
                assert!(near > 0.0015, "{race:?}, {female}, {muscle}, hammer {tier}: {near}");
            }
        }
    }
    println!("the least there is between them is {:.1} mm", least * 1000.0);
}
