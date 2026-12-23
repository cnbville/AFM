//! The engine's typical men (`game::synthetic::Typical`), read from
//! `data/typical_men.csv`.

use crate::attributes::Attr;
use crate::game::synthetic::{LEVELS, TYPICAL_CSV, Typical, typical_body, typical_starter};
use crate::player::Level;
use crate::positions::Position;

/// The file reads back as the rows it was written from, so every level has
/// every man in it.
#[test]
fn the_typical_men_read_back_as_written() {
    let mut out = Typical::header();
    for level in LEVELS {
        out += &Typical::parse(TYPICAL_CSV, level).rows(level);
    }
    for (x, y) in out.lines().zip(TYPICAL_CSV.lines()) {
        assert_eq!(x, y);
    }
    assert_eq!(out.lines().count(), TYPICAL_CSV.lines().count());
}

/// The typical starter has a world's body, not one elite shape scaled down:
/// NFL passers are big and slow, their tackles stronger than they are
/// skilled, and college receivers fast for their hands (worlds 661 and 659).
#[test]
fn the_typical_starter_is_built_like_a_worlds() {
    let nfl = |p, a| typical_starter(Level::NFL, p, a);
    assert!(nfl(Position::QB, Attr::Speed) < 58.0 && nfl(Position::QB, Attr::Strength) > 70.0);
    assert!(nfl(Position::OT, Attr::Strength) > nfl(Position::OT, Attr::PassBlocking) + 8.0);
    let fbs = |p, a| typical_starter(Level::FBS, p, a);
    assert!(fbs(Position::WR, Attr::Speed) > fbs(Position::WR, Attr::Catching) + 8.0);
    assert!(typical_body(Level::FBS, Position::WR).0 > 71.8);
}
