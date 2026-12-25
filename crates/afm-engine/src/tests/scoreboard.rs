//! One scoreboard for the job (sanity check J14): on the day your boss
//! judges the season, every one of his goals reads on the board as his
//! review then judges it, each goal kind judges its own words, and while
//! the season runs each light follows where its goal is heading.

use super::legacy::seat;
use crate::calendar::Date;
use crate::game::stats::GameStats;
use crate::world::World;
use crate::world::data::Division;
use crate::world::folk::boss::{self, Goal, GoalKind};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, facts, standing};
use crate::world::legacy::Played;
use crate::world::program::ProgramSeason;
use crate::world::scoreboard::{self, Group, Light};
use crate::world::seat::SeatGame;
use crate::world::storylines::team_key;

fn set_goals(w: &mut World, goals: &[GoalKind], season: i32) {
    w.folk.goals.clear();
    let today = w.today;
    for k in goals {
        w.folk.goals.push(Goal { kind: *k, season, deal: 0, met: None, set_on: today, talk: false, tier: 0 });
    }
}

/// A finished college season in the program's book.
fn season_row(w: &mut World, p: usize, year: i32, wins: u32, losses: u32) {
    w.programs[p].seasons.push(ProgramSeason {
        year,
        wins,
        losses,
        conference_title: false,
        national_title: false,
        coach: None,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: None,
        points: [0, 0],
        share: None,
        vacated: 0,
        post: Default::default(),
        sides: None,
        rooms: None,
    });
}

/// Your games so far this season, after camp opened.
fn results(w: &mut World, wins: u32, losses: u32) {
    let team = Team::seat(w).expect("your team");
    let (_, p) = team.parts();
    let opp = (0..w.programs.len()).find(|&q| q != p).unwrap();
    for k in 0..wins + losses {
        let score = if k < wins { [31, 10] } else { [10, 31] };
        w.seat_games.push(SeatGame {
            date: w.dates.fall_camp.add(k as i32),
            level: crate::calendar::Level::College,
            teams: [p, opp],
            names: ["Home".into(), "Away".into()],
            stats: GameStats { score, ..Default::default() },
            replay: Vec::new(),
            marks: Vec::new(),
            gone: Vec::new(),
            spread: None,
            neutral: false,
            talks: Default::default(),
            whistle: None,
            mine: None,
            hurt: Vec::new(),
            rested: Vec::new(),
        });
    }
    // The world's own results, which the pace reads.
    let mut c = w.college.take().unwrap_or_else(|| crate::world::college::new_season(w));
    (c.results[p].wins, c.results[p].losses) = (wins, losses);
    w.college = Some(c);
}

/// One of your games against a team, as the legacy keeps it.
fn played(w: &mut World, team: Team, opp: Team, season: i32, date: Date, us: u8, them: u8) {
    w.legacy.games.push(Played {
        season,
        date,
        team: team_key(team),
        opp: team_key(opp),
        coach: None,
        us,
        them,
        post: false,
        title: false,
        conf: false,
        rivalry: true,
        playoff: false,
    });
}

/// The review as the calendar holds it on its day.
fn hold_review(w: &mut World, team: Team, season: i32) -> Scene {
    let mut s = Scene::new(Kind::BossMeeting, w.today, "The season review");
    s.c = 2;
    s.b = season as u64;
    s.team = Some(team);
    s.stops = false;
    let id = scene::add(w, s);
    scene::open(w, id).expect("the review opens")
}

/// Your boss's goals on the board: (its words, its light).
fn boss_lights(w: &World) -> Vec<(String, Light)> {
    scoreboard::board(w)
        .expect("a board")
        .rows
        .iter()
        .filter(|r| r.group == Group::Boss && r.light != Light::Coming)
        .map(|r| (r.goal.clone(), r.light))
        .collect()
}

/// The college seat at the end of an 8-4 year, picked for a bowl, with
/// home crowds at 95% of the seats.
fn college_year() -> (World, Team, usize) {
    let mut w = seat("college");
    let team = Team::seat(&w).expect("your team");
    let p = w.seat.and_then(|s| s.program).expect("your program");
    let year = w.year;
    season_row(&mut w, p, year, 8, 4);
    if let Some(cs) = w.college.as_mut().filter(|c| c.year == year) {
        cs.bowl_teams.insert(p);
    }
    if let Some(d) = w.finance.college.get_mut(p) {
        let seats = w.programs[p].stadium;
        d.now.year = year;
        d.home_games = 6;
        d.attendance = (0.95 * 6.0 * seats as f64) as u32;
    }
    // Lost to the rival this season.
    if let Some((r, ..)) = facts::rival(&w, team) {
        let d = w.dates.fall_camp.add(80);
        played(&mut w, team, r, year, d, 17, 24);
    }
    (w, team, p)
}

#[test]
fn on_the_review_day_each_light_is_the_verdict() {
    let goals = [
        GoalKind::Wins(8),
        GoalKind::Wins(10),
        GoalKind::Postseason,
        GoalKind::Title,
        GoalKind::BeatRival,
        GoalKind::Recruiting(6),
        GoalKind::Clean,
        GoalKind::Grades,
        GoalKind::Develop,
        GoalKind::Crowds,
    ];
    let (mut w, team, _) = college_year();
    let year = w.year;
    set_goals(&mut w, &goals, year);
    let review = standing::review_day(&w, team, year).expect("a review day");
    w.today = review;
    let before = boss_lights(&w);
    assert_eq!(before.len(), goals.len(), "every goal on the board: {before:?}");
    for (g, l) in &before {
        assert!(l.decided(), "{g}: {l:?} on the day it is judged");
    }
    // Each kind judged its own words.
    let light = |k: GoalKind| {
        let words = crate::text::upper_first(&k.words(team.level()));
        before.iter().find(|x| x.0 == words).map(|x| x.1).unwrap_or_else(|| panic!("{words} on the board"))
    };
    assert_eq!(light(GoalKind::Wins(8)), Light::Met, "8 wins of 8");
    assert_eq!(light(GoalKind::Wins(10)), Light::Missed, "8 wins of 10");
    assert_eq!(light(GoalKind::Postseason), Light::Met, "picked for a bowl");
    assert_eq!(light(GoalKind::Title), Light::Missed, "no conference title");
    // The empty world has no young men to judge: nothing held against you
    // (how the goal judges them is `tests::develop_goal`).
    assert_eq!(light(GoalKind::Develop), Light::Met, "no young men");
    if facts::rival(&w, team).is_some() {
        assert_eq!(light(GoalKind::BeatRival), Light::Missed, "lost the game");
    }
    if !w.finance.college.is_empty() {
        assert_eq!(light(GoalKind::Crowds), Light::Met, "95% of the seats");
    }
    // The review judges the season: every verdict is the light it showed.
    let s = hold_review(&mut w, team, year);
    let doc = s.docs.iter().find(|d| d.title == format!("The {year} review")).expect("the review's sheet");
    for (g, l) in &before {
        let row = doc.rows.iter().find(|r| &r.cells[0] == g).unwrap_or_else(|| panic!("{g} on his sheet"));
        let ended = if *l == Light::Met { "Met" } else { "Missed" };
        assert_eq!(row.cells[2], ended, "{g}: the board read {l:?}");
    }
    for g in w.folk.goals.iter().filter(|g| g.season == year) {
        assert_eq!(g.met, Some(standing::of(&w, team, g.kind, year).pass), "{:?}", g.kind);
    }
    // After the review the board shows what he judged.
    assert_eq!(boss_lights(&w), before);
}

#[test]
fn a_season_is_judged_once_even_when_you_skip_the_review() {
    let (mut w, team, p) = college_year();
    let year = w.year;
    set_goals(&mut w, &[GoalKind::Wins(10)], year);
    w.today = standing::review_day(&w, team, year).unwrap();
    let key = boss::boss(&w, team).key();
    let trust = |w: &World| w.folk.mine.trust_of(key).unwrap_or(0.5);
    let t0 = trust(&w);
    // You sent word you couldn't make it: he judges the season anyway.
    let mut s = Scene::new(Kind::BossMeeting, w.today, "The season review");
    s.c = 2;
    s.b = year as u64;
    s.team = Some(team);
    boss::hand(&mut w, &mut s);
    assert_eq!(w.folk.goals[0].met, Some(false), "judged without you");
    let t1 = trust(&w);
    assert!(t1 < t0 - 0.1, "a season of goals missed and a meeting skipped: {t0} to {t1}");
    // A judged season keeps its verdict and moves his trust once.
    w.programs[p].seasons.retain(|s| s.year != year);
    season_row(&mut w, p, year, 10, 2);
    assert_eq!(
        boss::judge(&mut w, team, year),
        vec![boss::Verdict { kind: GoalKind::Wins(10), tier: 0, met: Some(false) }]
    );
    assert_eq!(trust(&w), t1);
}

#[test]
fn the_college_postseason_is_the_bowl_not_six_wins() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let p = w.seat.and_then(|s| s.program).unwrap();
    let year = w.year;
    if !w.college.as_ref().is_some_and(|c| c.year == year) {
        eprintln!("the tiny world keeps no college season: nothing to pick");
        return;
    }
    // Six wins and left out on selection day: missed.
    season_row(&mut w, p, year, 6, 6);
    w.today = w.dates.selection_day.add(1);
    let r = standing::of(&w, team, GoalKind::Postseason, year);
    assert!(r.decided && !r.pass, "left out at 6-6: {r:?}");
    // Before selection day the same record is eligible, not yet in.
    w.today = w.dates.selection_day.add(-3);
    let r = standing::of(&w, team, GoalKind::Postseason, year);
    assert!(!r.decided && !r.pass && r.heading, "eligible: {r:?}");
    // Five wins and picked to fill a place: met.
    w.programs[p].seasons.clear();
    season_row(&mut w, p, year, 5, 7);
    w.college.as_mut().unwrap().bowl_teams.insert(p);
    let r = standing::of(&w, team, GoalKind::Postseason, year);
    assert!(r.decided && r.pass, "picked at 5-7: {r:?}");
}

#[test]
fn fill_the_stadium_reads_the_home_crowds_against_the_seats() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let p = w.seat.and_then(|s| s.program).unwrap();
    let year = w.year;
    if w.finance.college.is_empty() {
        eprintln!("the tiny world keeps no books");
        return;
    }
    let seats = w.programs[p].stadium as f64;
    let mut at = |share: f64, games: u8| {
        let d = &mut w.finance.college[p];
        d.now.year = year;
        d.home_games = games;
        d.attendance = (share * games as f64 * seats) as u32;
        standing::of(&w, team, GoalKind::Crowds, year)
    };
    let full = at(0.97, 6);
    assert!(full.pass && !full.close, "{full:?}");
    let short = at(0.75, 6);
    assert!(!short.pass && !short.close, "{short:?}");
    // One more full house or one empty one from the mark: at risk.
    let edge = at(standing::FULL_SHARE - 0.01, 6);
    assert!(!edge.pass && edge.close && edge.light() == Light::Risk, "{edge:?}");
    // Before the first home game there is nothing to read.
    let none = at(0.0, 0);
    assert_eq!(none.light(), Light::NotStarted, "{none:?}");
}

#[test]
fn the_rival_goal_reads_this_seasons_game() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let Some((r, ..)) = facts::rival(&w, team) else {
        eprintln!("no rival in the tiny world");
        return;
    };
    let year = w.year;
    // Last season's win doesn't count for this one.
    let last = w.dates.fall_camp.add(-300);
    played(&mut w, team, r, year - 1, last, 30, 3);
    let open = standing::of(&w, team, GoalKind::BeatRival, year);
    assert!(!open.decided, "{open:?}");
    let d = w.dates.fall_camp.add(85);
    played(&mut w, team, r, year, d, 14, 21);
    let lost = standing::of(&w, team, GoalKind::BeatRival, year);
    assert!(lost.decided && !lost.pass && lost.on == Some(d), "{lost:?}");
    assert_eq!(lost.light(), Light::Missed);
}

#[test]
fn a_wins_goal_reads_the_pace_his_check_in_reads() {
    for (wins, losses) in [(6, 0), (3, 3), (0, 6), (5, 1)] {
        let mut w = seat("college");
        let team = Team::seat(&w).unwrap();
        let year = w.year;
        results(&mut w, wins, losses);
        set_goals(&mut w, &[GoalKind::Wins(8)], year);
        let pace = boss::pace(&w, team).expect("a pace after six games");
        let r = standing::of(&w, team, GoalKind::Wins(8), year);
        let want = match pace {
            boss::Pace::Ahead => Light::On,
            boss::Pace::On => Light::Risk,
            boss::Pace::Behind => Light::Off,
        };
        assert_eq!(r.light(), want, "{wins}-{losses} against 8: {pace:?}, {r:?}");
        assert_eq!(r.now, format!("{wins}-{losses}"));
    }
    // Wins don't come off: the goal is met the day of the last one it needed.
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    results(&mut w, 8, 0);
    let r = standing::of(&w, team, GoalKind::Wins(8), w.year);
    assert_eq!(r.light(), Light::Met, "{r:?}");
}

#[test]
fn the_nfl_review_judges_the_season_just_played() {
    let mut w = seat("nfl");
    let team = Team::seat(&w).unwrap();
    let Team::Nfl(t) = team else { panic!("an NFL seat") };
    let year = w.year;
    let (_, _, post) = boss::meeting_days(&w, team, year).unwrap();
    assert!(post > w.dates.black_monday, "after Black Monday");
    assert!(post < w.dates.super_bowl, "inside the football year {year}");
    // The calendar sets the review the day before: it is this season's.
    w.today = post.add(-1);
    w.folk.mine.since = Some(w.today.add(-200));
    let eve = w.today;
    boss::day(&mut w, eve);
    let s = w.folk.scenes.iter().rev().find(|s| s.kind == Kind::BossMeeting && s.c == 2).expect("the review set");
    assert_eq!(s.b as i32, year, "the review judges {year}");
    // The field decides the playoffs, the seed the division.
    if let Some(s) = w.nfl_season.as_mut().filter(|s| s.year == year) {
        s.booked = true;
        s.seed[t] = Some(6);
        let r = standing::of(&w, team, GoalKind::Postseason, year);
        assert!(r.decided && r.pass, "the 6th seed made it: {r:?}");
        let r = standing::of(&w, team, GoalKind::Title, year);
        assert!(r.decided && !r.pass, "a wild card is not the division: {r:?}");
        w.nfl_season.as_mut().unwrap().seed[t] = Some(2);
        assert!(standing::of(&w, team, GoalKind::Title, year).pass, "the 2nd seed won its division");
    }
}

#[test]
fn the_board_holds_every_group_and_its_next_verdict() {
    let (mut w, team, _) = college_year();
    let year = w.year;
    set_goals(&mut w, &[GoalKind::Wins(8), GoalKind::Grades], year);
    w.today = w.dates.fall_camp.add(20);
    let b = scoreboard::board(&w).expect("a board");
    assert!(b.heads.iter().any(|h| h.group == Group::Boss), "your boss's group");
    assert!(b.rows.iter().all(|r| !r.goal.is_empty() && !r.now.contains(['{', '}'])), "rows read whole");
    // A goal still open has a light that says where it is heading.
    assert!(b.rows.iter().filter(|r| r.group == Group::Boss).all(|r| r.light != Light::Coming), "set goals");
    // The next verdict is the nearest day an open goal is judged, and names it.
    if let Some(n) = &b.next {
        assert!(n.day >= w.today && !n.goals.is_empty(), "{n:?}");
        let open = b.rows.iter().filter(|r| !r.light.decided() && r.light != Light::Coming);
        assert!(open.filter_map(|r| r.day).all(|d| d >= n.day || d < w.today), "the nearest: {n:?}");
    }
    let _ = team;
}

#[test]
fn the_grades_goal_reads_your_level_and_leaves_sitting_transfers_out() {
    let mut w = seat("scholarship");
    let team = Team::seat(&w).expect("your team");
    let (_, p) = team.parts();
    let roster = team.roster(&w);
    for &i in &roster {
        w.people[i].cal.academic_sit = false;
        w.people[i].cal.fall_ineligible = false;
        w.people[i].cal.hs_grade_out = 0;
    }
    // One more than a typical team your level and size has: more of the
    // roster at a junior college than at an FBS school.
    let most = standing::grades_most(&w, team);
    assert_eq!(most, (0.026 * roster.len() as f64).round() as u32 + 1);
    w.programs[p].division = Division::JUCO;
    assert!(standing::grades_most(&w, team) > most, "{} men", roster.len());
    w.programs[p].division = Division::FBS;
    // A transfer sitting out his year is no grades case.
    w.people[roster[0]].cal.academic_sit = true;
    w.people[roster[0]].cal.sitting_transfer = true;
    assert_eq!(standing::ruled_out_for_grades(&w, team), 0);
    // The goal holds at its mark and is missed one past it.
    for &i in &roster[1..=most as usize] {
        w.people[i].cal.fall_ineligible = true;
    }
    let year = w.year;
    assert!(standing::of(&w, team, GoalKind::Grades, year).pass, "{most} at most");
    w.people[roster[most as usize + 1]].cal.academic_sit = true;
    assert!(!standing::of(&w, team, GoalKind::Grades, year).pass, "one past {most}");
}
