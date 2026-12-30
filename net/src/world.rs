//! What belongs to the world and not to anybody in it. The names are those the game uses when it is saved.

/// Beginnings of the names that are the same for everybody: shops, the quest board, the dead, ore, trees, rooms to let, and
/// those who are out at work, what the villages have in their barns, the wagons, the houses people build,
/// those who besiege a town, and the orcs who settle in the wilds.
const NUMBERS: [&str; 29] = [
    "open.", "store.", "stock.", "energy.stock.", "bounty.", "grave.", "mined.", "loot.", "lid.", "felled.", "picked.", "rival.", "lot.", "goods.", "errand.", "barn.", "cart.", "site.", "room.", "own.", "town.", "siege.", "tribe.",
    // whole names
    "serial", "pact", "oathbroken", "day", "clock", "sky",
];
const WORDS: [&str; 5] = ["lot.", "ring.by", "own.", "town.", "land."];
/// These are only told by the server itself: the hour, what the shops have and pay, the board, and what has been taken.
const TOLD: [&str; 25] = ["day", "clock", "sky", "open.", "store.", "stock.", "energy.stock.", "bounty.", "serial", "mined.", "loot.", "lid.", "felled.", "picked.", "goods.", "errand.", "barn.", "cart.", "site.", "room.", "own.", "town.", "land.", "siege.", "tribe."];

fn among(l: &[&str], k: &str) -> bool {
    l.iter().any(|p| if p.ends_with('.') { k.starts_with(p) } else { k == *p })
}
/// Whether a number with this name is the world's.
pub fn number(k: &str) -> bool {
    among(&NUMBERS, k)
}
pub fn word(k: &str) -> bool {
    among(&WORDS, k)
}
/// Whether a player may change it.
pub fn free(k: &str) -> bool {
    !among(&TOLD, k) && (!k.starts_with("lot.") || k.ends_with(".markup") || k.ends_with(".name")) && k.len() <= 120 && !k.contains(char::is_whitespace) && !k.contains(char::is_control)
}
/// Whether the server's own world may change it, though no player may: how it went for those who are out at work, drive a
/// wagon or build a house, is seen there, and so is a door at an inn that somebody holds open, and what becomes of each of
/// those who besiege a town.
pub fn seen(k: &str) -> bool {
    (among(&["errand.", "cart.", "site.", "siege.i."], k) || k.starts_with("room.") && k.ends_with(".o")) && k.len() <= 40
}
/// Whether nought is the least there can be.
pub fn counted(k: &str) -> bool {
    among(&["store.", "stock.", "goods.", "barn."], k) || k.starts_with("lot.") && k.ends_with(".till")
}
/// Whether something is over once this day has come. What nobody asks about any more would otherwise be kept for ever.
pub fn over(k: &str, v: f64, day: f64) -> bool {
    if k.starts_with("picked.") {
        // told as the day after, since nought is the same as nothing
        return v > 0.0 && v + 1.0 <= day;
    }
    among(&["mined.", "loot.", "lid.", "felled."], k) && v <= day
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heroes_keep_what_is_theirs() {
        for k in ["stock.empire.kitchen.bread", "lot.mill.till", "bounty.104.n", "felled.1,2.3", "errand.83.t", "barn.12.flour", "cart.7.load.egg", "site.12-0.w", "room.3-1.t", "room.3-1.o", "own.7.x", "town.2.n", "siege.p", "siege.i.7", "tribe.1.x"] {
            assert!(number(k) && !free(k) && seen(k) == (["errand.", "cart.", "site.", "siege.i."].iter().any(|p| k.starts_with(p)) || k == "room.3-1.o"), "{k}");
        }
        for k in ["lot.mill.markup", "pact", "rival.3.elo", "grave.elf|A|1|2"] {
            assert!(number(k) && free(k), "{k}");
        }
        for k in ["gold", "bag.potion", "taken.104.n", "openly", "pact.x", "stocking", "job.104", "chest.4", "clocks"] {
            assert!(!number(k), "{k}");
        }
        assert!(word("own.7.name") && !free("own.7.name") && word("land.0.name") && !free("land.0.name"));
        assert!(word("lot.mill.name") && !word("cls") && !word("ring.bye"));
        assert!(!free("day") && !free("a b") && !free(&"x".repeat(200)));
        assert!(counted("lot.mill.till") && !counted("lot.mill.markup") && !counted("rival.1.elo"));
    }
    #[test]
    fn old_things_are_forgotten() {
        assert!(over("felled.1,2.3", 5.0, 5.0) && !over("felled.1,2.3", 5.0, 4.0));
        assert!(over("picked.1,2.3", 5.0, 6.0) && !over("picked.1,2.3", 5.0, 5.0));
        assert!(!over("stock.empire.kitchen.bread", 1.0, 900.0));
    }
}
