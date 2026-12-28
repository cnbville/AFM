//! "Develop the young players" judged as a boss judges it (logic lane L3,
//! `world/folk/develop.rs`): the young men you start the season with, each
//! against men his age at the level who started the year near him, met when
//! at least half grew faster; a man you let go counts as one who didn't.
//! Before, the goal was met in every review whatever happened.

use crate::attributes::Attr;
use crate::player::{DepthLabel, Level, OptF64, OptIdx, PlayingTime, SeasonRecord};
use crate::positions::Position;
use crate::same::Same;
use crate::tests::legacy::seat;
use crate::world::data::Division;
use crate::world::folk::boss::{self, Goal, GoalKind};
use crate::world::folk::{Team, develop, standing};
use crate::world::scoreboard::Light;
use crate::world::{Stage, World};

/// His FBS season row: the development year started at his overall now
/// less `grew`.
fn row(w: &mut World, i: usize, grew: f64) {
    let p = &mut w.people[i].player;
    let now = p.overall();
    p.history.push(SeasonRecord {
        position: p.position,
        age: p.age.saturating_sub(1),
        level: Level::FBS,
        playing_time: PlayingTime::Starter,
        overall_start: now - grew,
        overall: now,
        potential: now,
        performance: OptF64::NONE,
        level_rating: None,
        level_rating_end: None,
        coaching: 10.0,
        events: Default::default(),
        games_missed: 0,
        adjustment: OptF64::NONE,
        spring_gain: OptF64::NONE,
        spring_open: OptF64::NONE,
        team: OptIdx::NONE,
        depth: DepthLabel::NONE,
        situation: OptF64::NONE,
        results: OptF64::NONE,
    });
}

/// Your FBS program with 20 young men in their second season and five
/// other FBS programs with 20 men each and nobody else in the FBS, every
/// year so far flat; your develop goal for this season.
fn world() -> (World, Team, Vec<usize>, Vec<usize>) {
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).expect("your program");
    super::rosters::clear_all(&mut w);
    let others: Vec<usize> =
        (0..w.programs.len()).filter(|&j| j != mine && w.programs[j].division == Division::FBS).take(5).collect();
    w.add_class_aged(19);
    let free: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    assert!(free.len() >= 120, "{} boys", free.len());
    let (mut men, mut peers) = (Vec::new(), Vec::new());
    let mut k = 0;
    for (n, &j) in std::iter::once(&mine).chain(others.iter()).enumerate() {
        for m in 0..20 {
            let i = free[k];
            k += 1;
            let q = &mut w.people[i];
            q.stage = Stage::College;
            q.college = Some(j);
            q.college_seasons = 1;
            q.player.age = 19;
            // Quarterbacks to safeties: no specialists.
            q.player.position = Position::ALL[m % 11];
            w.programs[j].roster.push(i);
            row(&mut w, i, 0.0);
            if n == 0 { men.push(i) } else { peers.push(i) }
        }
    }
    let team = Team::seat(&w).expect("your team");
    let (season, today) = (w.year, w.today);
    w.folk.goals.push(Goal {
        kind: GoalKind::Develop,
        season,
        deal: 0,
        met: None,
        set_on: today,
        talk: false,
        tier: 0,
    });
    (w, team, men, peers)
}

/// He grows: every rating up by `by`.
fn grow(w: &mut World, i: usize, by: f64) {
    for a in Attr::ALL {
        w.people[i].player.attributes.add(a, by);
    }
}

/// The day the young men are taken, and they are.
fn take(w: &mut World, team: Team) {
    let on = develop::given_day(w, team, w.year).expect("its day");
    w.today = on;
    develop::day(w, team, on);
}

#[test]
fn the_young_men_you_start_with_are_judged_against_their_peers() {
    let (mut w, team, men, _) = world();
    let (year, mine) = (w.year, w.seat.and_then(|s| s.program).expect("your program"));
    let on = develop::given_day(&w, team, year).expect("its day");
    // Before the season's first game: nothing to read yet, nothing taken.
    w.today = on.add(-1);
    let eve = w.today;
    develop::day(&mut w, team, eve);
    assert!(w.folk.young.is_empty(), "taken before its day");
    assert_eq!(standing::of(&w, team, GoalKind::Develop, year).light(), Light::NotStarted);
    take(&mut w, team);
    assert_eq!(w.folk.young.len(), 1);
    assert_eq!(w.folk.young[0].men.len(), 20, "every young man on the books");
    // Nobody has grown faster than men his age elsewhere: off course.
    let r = standing::of(&w, team, GoalKind::Develop, year);
    assert!(!r.pass && r.started, "{r:?}");
    assert_eq!(develop::count(&w, team, year), develop::Count { grew: 0, counted: 20, let_go: 0 });
    // Twelve of them grow through the season: met.
    for &i in &men[..12] {
        grow(&mut w, i, 3.0);
    }
    let r = standing::of(&w, team, GoalKind::Develop, year);
    assert!(r.pass, "{r:?}");
    assert!(r.now.starts_with("12 of 20 young men"), "{}", r.now);
    // Three of the grown men let go (cut, or off to another school): each
    // counts as a man who didn't grow, so the goal is missed.
    for &i in &men[..3] {
        w.programs[mine].roster.retain(|&x| x != i);
    }
    let c = develop::count(&w, team, year);
    assert_eq!(c, develop::Count { grew: 9, counted: 20, let_go: 3 });
    assert!(!standing::of(&w, team, GoalKind::Develop, year).pass);
    assert!(standing::of(&w, team, GoalKind::Develop, year).now.ends_with("3 let go"));
    // One of them went up a level: no one's failure, he is left out.
    w.people[men[0]].stage = Stage::Pro;
    assert_eq!(develop::count(&w, team, year), develop::Count { grew: 9, counted: 19, let_go: 2 });
    // A man who came after the young men were taken isn't one he gave you.
    let late = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a boy left");
    w.people[late].stage = Stage::College;
    w.people[late].college_seasons = 0;
    w.programs[mine].roster.push(late);
    grow(&mut w, late, 5.0);
    assert_eq!(develop::count(&w, team, year).counted, 19);
    // The review judges the season and keeps its count: missed, and the
    // board after it reads what he judged.
    w.today = standing::review_day(&w, team, year).expect("a review day");
    let ended = boss::judge(&mut w, team, year);
    assert_eq!(ended, vec![boss::Verdict { kind: GoalKind::Develop, tier: 0, met: Some(false) }]);
    for &i in &men {
        grow(&mut w, i, 4.0);
    }
    let r = standing::of(&w, team, GoalKind::Develop, year);
    assert_eq!(r.light(), Light::Missed);
    assert!(r.now.starts_with("9 of 19 young men"), "{}", r.now);
}

#[test]
fn each_man_is_read_against_men_his_age_who_started_where_he_did() {
    let (mut w, team, men, peers) = world();
    let year = w.year;
    // Elsewhere the men who started the year low grew 4 points; the ones
    // who started high didn't grow.
    let mut by: Vec<usize> = peers.clone();
    by.sort_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()));
    for (k, &i) in by.iter().enumerate() {
        w.people[i].player.history.pop();
        row(&mut w, i, if k < by.len() / 2 { 4.0 } else { 0.0 });
    }
    take(&mut w, team);
    let overall = |w: &World, i: usize| w.people[i].player.overall();
    let low = *men.iter().min_by(|&&a, &&b| overall(&w, a).same_cmp(&overall(&w, b))).unwrap();
    let high = *men.iter().max_by(|&&a, &&b| overall(&w, a).same_cmp(&overall(&w, b))).unwrap();
    // Two points is short of what men who started where he did grew.
    grow(&mut w, low, 2.0);
    assert_eq!(develop::count(&w, team, year).grew, 0);
    // One point is more than the men who started near the top grew.
    grow(&mut w, high, 1.0);
    assert_eq!(develop::count(&w, team, year).grew, 1);
}

#[test]
fn a_season_with_no_young_men_holds_nothing_against_you() {
    let (mut w, team, men, _) = world();
    let year = w.year;
    for &i in &men {
        w.people[i].college_seasons = 3;
    }
    take(&mut w, team);
    assert!(w.folk.young[0].men.is_empty());
    let r = standing::of(&w, team, GoalKind::Develop, year);
    assert!(r.pass && r.now == "No young men to judge", "{r:?}");
}
