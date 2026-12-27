//! The growth table kept for the screens and the clubs' passes
//! (`growth::cached`) is the one `growth::table` reads today: never the
//! table of another world on the same seed, and never one from earlier in
//! the year. The clubs' roster calls read it, so a kept table that had aged
//! made two careers on one world cut and draft different men by which of
//! them read it first.

use super::assignments::empty;
use super::spot_room::season;
use crate::player::Level;
use crate::world::{World, growth};

/// Everyone's one season on record, with `rise` points gained in it.
fn risen(w: &mut World, rise: f64) {
    for i in 0..w.people.len() {
        let mut row = season(w, i, Level::NFL, 60.0);
        row.age = 25;
        row.overall_start = 60.0;
        row.overall = 60.0 + rise;
        w.people[i].player.history = vec![row];
    }
}

fn middle(w: &World) -> f64 {
    growth::at(&growth::cached(w), 25, 2)[growth::MID]
}

#[test]
fn the_kept_growth_table_is_this_worlds_and_todays() {
    let (mut a, mut b) = (empty(), empty());
    assert_eq!((a.options.seed, a.year, a.people.len()), (b.options.seed, b.year, b.people.len()));
    risen(&mut a, 2.0);
    risen(&mut b, 5.0);
    // Two careers on one world, read in turn.
    for _ in 0..2 {
        assert_eq!(middle(&a), 2.0);
        assert_eq!(middle(&b), 5.0);
    }
    // The year's growth lands: the next read sees it.
    risen(&mut a, 3.0);
    a.today = a.today.add(1);
    assert_eq!(middle(&a), 3.0);
}
