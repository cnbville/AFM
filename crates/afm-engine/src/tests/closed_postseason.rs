//! A season whose postseason a ruling closed: judged on the games it
//! played, never on a bowl or a playoff nobody could reach, and a ban ruled
//! in season is served in that season.

use super::program_heat::season;
use crate::calendar::Date;
use crate::world::bar;
use crate::world::coach::{Employer, Job, Role};
use crate::world::college;
use crate::world::data::Division;
use crate::world::folk::{Team, boss};
use crate::world::high_school::HsSeason;
use crate::world::infractions::{arrive, case};
use crate::world::program::Post;
use crate::world::staff::review;
use crate::world::{World, WorldOptions};

const CLOSED: Post = Post { bowl: false, title_game: false, playoff: None, closed: true };
const BOWL: Post = Post { bowl: true, title_game: false, playoff: None, closed: false };

/// An FBS field with ten seasons to 2024 booked: team `k` wins the same
/// games each year. Two in twelve win ten, and one of the two makes the
/// playoff.
fn field() -> (World, Vec<usize>) {
    let mut w = World::empty(WorldOptions { scale: 0.004, ..Default::default() });
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS).collect();
    for year in 2015..=2024 {
        for (k, &p) in fbs.iter().enumerate() {
            let wins = wins_of(k);
            w.programs[p].seasons.push(season(year, wins, 12 - wins, k, post_of(k)));
        }
        bar::book_college(&mut w, year);
    }
    w.year = 2025;
    (w, fbs)
}

fn wins_of(k: usize) -> u32 {
    [10, 10, 9, 8, 7, 6, 6, 5, 4, 3, 2, 4][k % 12]
}

fn post_of(k: usize) -> Post {
    let best = k.is_multiple_of(12);
    Post { bowl: wins_of(k) >= 6, title_game: best, playoff: best.then_some(2), closed: false }
}

/// The 2025 season: every team as before but `p`, which goes `wins` with
/// `post`; booked.
fn play(w: &mut World, fbs: &[usize], p: usize, wins: u32, post: Post) -> bar::Marked {
    for (k, &q) in fbs.iter().enumerate() {
        let n = if q == p { wins } else { wins_of(k) };
        // A new coach, with no goodwill banked yet.
        let coach = if q == p { fbs.len() } else { k };
        let s = season(2025, n, 12 - n, coach, if q == p { post } else { post_of(k) });
        w.programs[q].seasons.push(s);
    }
    bar::book_college(w, 2025);
    *w.bars.college[p].seasons.last().unwrap()
}

#[test]
fn a_banned_season_is_marked_on_its_record() {
    // The playoff program (k = 0) goes 10-2 again and can't play on.
    let run = |k: usize, wins, post| {
        let (mut w, fbs) = field();
        let m = play(&mut w, &fbs, fbs[k], wins, post);
        (m, w.bars.college[fbs[k]].bar.unwrap())
    };
    let (open, _) = run(0, 10, post_of(0));
    let (closed, bar_closed) = run(0, 10, CLOSED);
    let (missed, bar_missed) = run(0, 10, BOWL);
    // What 10-2 teams reach: some of them the playoff, some a bowl.
    assert!(missed.mark + 0.2 < closed.mark && closed.mark < open.mark, "{missed:?} {closed:?} {open:?}");
    assert!(closed.heat.unwrap() < 0.5 * missed.heat.unwrap(), "{closed:?} {missed:?}");
    assert!(bar_closed > bar_missed, "nor does the program's bar fall for it: {bar_closed} {bar_missed}");

    // A bowl program (k = 5) wins its six: no heat under a ban, as with the
    // bowl; without a ban and without the bowl the shortfall is his.
    let (closed, _) = run(5, 6, CLOSED);
    let (open, _) = run(5, 6, BOWL);
    assert!(closed.mark >= open.mark - 1e-6, "{closed:?} {open:?}");
    assert!((closed.heat.unwrap() - open.heat.unwrap()).abs() < 0.01, "{closed:?} {open:?}");

    // A ban excuses the bowl, not the losing: 2-10 there is still heat.
    let (closed, _) = run(5, 2, CLOSED);
    assert!(closed.heat.unwrap() > 0.0, "{closed:?}");
    // A ruling never makes a season better than the same one left open.
    let (left, _) = run(5, 2, Post::default());
    assert!((closed.mark - left.mark).abs() < 0.25, "{closed:?} {left:?}");
}

#[test]
fn the_review_reads_a_banned_season_on_its_record_too() {
    // Computer coaches and you: the same review.
    let (mut w, fbs) = field();
    let (p, c) = (fbs[0], fbs.len());
    w.coaches[c].recent.clear();
    let job = Job { employer: Employer::College(p), role: Role::HeadCoach, since: 2021, first: 2022 };
    let mut read = |wins: u32, post| {
        w.programs[p].seasons.push(season(2025, wins, 12 - wins, c, post));
        let r = review::college(&w, c, p, job, 0.0, 0.0, 0.0);
        w.programs[p].seasons.pop();
        r
    };
    let (closed, open) = (read(10, CLOSED), read(10, Post::default()));
    assert!(closed.mark > open.mark, "{closed:?} {open:?}");
    assert!(closed.heat < open.heat && closed.chance(0.0) < open.chance(0.0), "{closed:?} {open:?}");
    let losing = read(3, CLOSED);
    assert!(losing.heat > 1.0, "3-9 is his to answer for: {losing:?}");
}

#[test]
fn a_high_school_shut_out_of_the_playoffs_is_marked_on_its_record() {
    let mut w = World::empty(WorldOptions { scale: 0.004, ..Default::default() });
    let s = (0..w.states.len()).max_by_key(|&s| w.states[s].schools.len()).unwrap();
    let schools = w.states[s].schools.clone();
    assert!(schools.len() >= 5, "{}", schools.len());
    let row = |year, wins: u32, playoffs: bool, closed| HsSeason {
        year,
        wins,
        losses: 10 - wins,
        state_title: false,
        coach: Some(0),
        points: [0, 0],
        playoff_wins: 0,
        semifinal: false,
        title: None,
        unit: Default::default(),
        sos: None,
        pass_share: None,
        playoffs,
        reached: playoffs.then_some(3),
        district_title: false,
        vacated: 0,
        closed,
    };
    for &h in &schools {
        w.high_schools[h].seasons.clear();
    }
    w.bars = Default::default();
    let mut mark = |year: i32, playoffs: bool, closed: bool| {
        for (k, &h) in schools.iter().enumerate() {
            let wins = [8, 6, 4, 2][k % 4];
            let me = k == 0 && year == 2025;
            w.high_schools[h].seasons.push(row(year, wins, if me { playoffs } else { wins >= 8 }, me && closed));
        }
        bar::book_hs(&mut w, s, year);
        let m = *w.bars.hs[schools[0]].seasons.last().unwrap();
        if year == 2025 {
            for &h in &schools {
                w.high_schools[h].seasons.pop();
            }
        }
        m
    };
    for year in 2018..=2024 {
        mark(year, true, false);
    }
    let open = mark(2025, true, false);
    let missed = mark(2025, false, false);
    let closed = mark(2025, false, true);
    assert!(missed.mark < open.mark, "{missed:?} {open:?}");
    assert!((closed.mark - open.mark).abs() < 0.2, "{closed:?} {open:?}");
    assert!(closed.heat.unwrap() < missed.heat.unwrap(), "{closed:?} {missed:?}");
}

/// The tiny world at a college seat on a day of its season.
fn seated(today: Date) -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    w.year = today.year();
    w.dates.season = today.year();
    w.today = today;
    w.college = Some(college::new_season(&w));
    (w, j)
}

#[test]
fn a_ban_ruled_in_season_is_served_that_season() {
    let (mut w, j) = seated(Date::ymd(2025, 10, 10));
    assert!(!w.college.as_ref().unwrap().banned[j]);
    w.programs[j].era.ban_until = 2025;
    case::day(&mut w);
    assert!(w.college.as_ref().unwrap().banned[j], "ruled in October, out in December");
    assert!(arrive::closed_in(&w, Team::College(j), 2025) && !arrive::closed_in(&w, Team::College(j), 2026));
    // Nothing left to play for, whatever the poll says.
    let cs = w.college.as_mut().unwrap();
    let (points, firsts) = (Vec::new(), Vec::new());
    cs.polls.push(college::Poll { date: w.today, kind: college::PollKind::Ap, top: vec![j], points, firsts });
    assert!(!college::still_contending(w.college.as_ref().unwrap(), j, 12));
    w.college.as_mut().unwrap().banned[j] = false;
    assert!(college::still_contending(w.college.as_ref().unwrap(), j, 12));
}

#[test]
fn a_ban_ruled_in_december_starts_next_season() {
    let (mut w, j) = seated(Date::ymd(2025, 12, 10));
    w.programs[j].era.ban_until = 2026;
    case::day(&mut w);
    assert!(!w.college.as_ref().unwrap().banned[j], "this season's bowls are on");
    let team = Team::College(j);
    assert!(!arrive::closed_in(&w, team, 2025) && arrive::closed_in(&w, team, 2026));
}

#[test]
fn your_boss_measures_a_closed_season_on_its_record() {
    let (mut w, j) = seated(Date::ymd(2025, 12, 10));
    let you = w.career.as_ref().unwrap().coach;
    let fbs: Vec<usize> =
        (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS && p != j).collect();
    w.programs[j].division = Division::FBS;
    for p in &mut w.programs {
        p.seasons.clear();
    }
    w.bars = Default::default();
    for year in 2015..=2024 {
        for (k, &p) in fbs.iter().chain([&j]).enumerate() {
            let k = if p == j { 0 } else { k };
            let wins = wins_of(k);
            w.programs[p].seasons.push(season(year, wins, 12 - wins, k, post_of(k)));
        }
        bar::book_college(&mut w, year);
    }
    w.programs[j].seasons.push(season(2025, 10, 2, you, Post::default()));
    w.college.as_mut().unwrap().results[j].wins = 10;
    w.college.as_mut().unwrap().results[j].losses = 2;
    let team = Team::College(j);
    let open = boss::season_over(&w, team, 2025).unwrap();
    w.college.as_mut().unwrap().banned[j] = true;
    let closed = boss::season_over(&w, team, 2025).unwrap();
    assert!(closed > open + 0.2 && closed.abs() < 0.5, "{closed} {open}");
}
