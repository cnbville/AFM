//! Where the public ranks a man and where the mocks have him: both today's,
//! on one price of his position.

use super::legacy::seat;
use crate::calendar::Weekday;
use crate::positions::Position;
use crate::world::nfl_year;
use crate::world::scouting::board;
use crate::world::scouting::public::{self, DeskKind, MockSpot, Reading};
use crate::world::{DraftRead, Stage, World};

/// The first `n` pros of a tiny world sent back into this spring's class,
/// each a point behind the man before him.
fn class(w: &mut World, n: usize) -> Vec<usize> {
    // A tiny world opens without its public desks or a draft order.
    public::staff_desks(w);
    let mut season = nfl_year::new_season(w);
    season.last_order = Some((0..w.nfl.len()).collect());
    w.nfl_season = Some(season);
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(n).collect();
    for (k, &i) in men.iter().enumerate() {
        let p = &mut w.people[i];
        p.stage = Stage::Declared;
        p.pro = None;
        let grade = 85.0 - k as f64;
        p.cal.draft_read = Some(DraftRead { grade, score: grade, round: 1 });
        for c in &mut w.clubs {
            c.roster.retain(|&k| k != i);
        }
    }
    men
}

#[test]
fn boards_ranks_and_mocks_price_a_position_on_one_day() {
    let mut w = seat("nfl");
    let men = class(&mut w, 30);
    // A Thursday in February: every desk's mock is drawn.
    let mut d = w.dates.combine_end;
    while d.weekday() != Weekday::Thu {
        d = d.add(1);
    }
    w.today = d;
    let read = |w: &mut World| {
        let pool = public::prospects(w);
        let reading = Reading::of(w, &pool);
        let scores: Vec<Option<f64>> = men.iter().map(|&i| reading.score(w, i)).collect();
        let desk = w.scouting.desks.iter().find(|x| x.kind == DeskKind::Analyst && x.active(w.year)).cloned().unwrap();
        let order = public::big_board(w, &desk, &pool, d.0 / 7);
        w.scouting.public = Default::default();
        let ranks = board::public_ranks(w);
        public::day(w, d);
        (scores, order, ranks, w.scouting.public.mocks.clone())
    };
    let before = read(&mut w);
    assert!(before.3.iter().any(|m| !m.2.is_empty()), "the desks mocked the class");
    // December's score was priced on December's class. Whatever it says, the
    // public reads him on today's.
    for (k, &i) in men.iter().enumerate() {
        w.people[i].cal.draft_read.as_mut().unwrap().score = k as f64 * 9.0;
    }
    assert_eq!(before, read(&mut w));
}

#[test]
fn a_mock_prices_a_position_as_the_latest_boards_do() {
    let mut w = seat("nfl");
    let men = class(&mut w, 30);
    let mut tuesday = w.dates.combine_end;
    while tuesday.weekday() != Weekday::Tue {
        tuesday = tuesday.add(1);
    }
    w.today = tuesday;
    public::day(&mut w, tuesday);
    let score = |w: &World| {
        let reading = Reading::standing(w, &public::prospects(w));
        men.iter().map(|&i| reading.score(w, i)).collect::<Vec<_>>()
    };
    let drawn = score(&w);
    // Contracts run out on Wednesday: whole rooms stand empty.
    w.today = tuesday.add(1);
    for c in &mut w.nfl {
        c.depth[Position::QB.index()].clear();
    }
    let pool = public::prospects(&w);
    let anew = Reading::of(&w, &pool);
    assert_ne!(drawn, men.iter().map(|&i| anew.score(&w, i)).collect::<Vec<_>>(), "the open places moved");
    assert_eq!(drawn, score(&w), "Thursday's mocks and the ranks stand on Tuesday's boards");
    // The next boards read the league as it is then.
    w.today = tuesday.add(7);
    public::day(&mut w, tuesday.add(7));
    assert_ne!(drawn, score(&w));
}

#[test]
fn a_mock_spot_is_todays() {
    let mut w = seat("nfl");
    let men = class(&mut w, 3);
    let [dropped, one, both] = [0, 1, 2].map(|k| w.people[men[k]].player.id);
    let d = w.dates.combine_end;
    w.today = d;
    let s = &mut w.scouting.public;
    s.year = d.parts().0;
    s.mocks = vec![(0, d, vec![dropped, one, both])];
    assert_eq!(public::mock_spots(&w)[&dropped].text(), "1");
    // The next week that desk has let the first man go and a second desk's
    // first mock is out.
    w.scouting.public.mocks = vec![(0, d.add(7), vec![one, both]), (1, d.add(7), vec![both])];
    let spots = public::mock_spots(&w);
    assert!(!spots.contains_key(&dropped), "nobody mocks him today");
    assert_eq!(spots[&one], MockSpot { first: 1, last: 1, desks: 1, of: 2 });
    assert_eq!(spots[&both].text(), "1-2");
    // Once the draft is over the mocks were for another class.
    w.today = w.dates.draft[2].date.add(1);
    assert!(public::mock_spots(&w).is_empty());
}
