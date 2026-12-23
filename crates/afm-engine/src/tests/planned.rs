//! Planned cuts and releases (summer start, lane SS4; Cain "agreed to all",
//! 2026-12-18): a move filed today lands on its day unless you take it off,
//! he isn't told before, and the places read it from the day you file it.

use super::legacy::seat;
use crate::calendar::{Date, YearDates};
use crate::player::PlayingTime;
use crate::world::coach::Employer;
use crate::world::counts;
use crate::world::folk::scene::Kind as Meet;
use crate::world::folk::{Team, facts, staffing};
use crate::world::front_office::planned::{self, When, Who};
use crate::world::schedule::{GameKind, Played};
use crate::world::staff::deals;
use crate::world::{Stage, World};

/// Your program in early September with two young players on it.
fn fall() -> (World, usize, usize, usize) {
    let mut w = seat("scholarship");
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    for &i in &men {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        w.programs[j].roster.push(i);
    }
    w.today = Date::ymd(w.dates.season, 9, 1);
    (w, j, men[0], men[1])
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// The lines the plans have written for you.
fn lines(w: &World) -> Vec<String> {
    let all = w.calendar.events.values().flatten().filter(|e| e.rule == "Your front office");
    all.map(|e| e.text.clone()).collect()
}

/// One day of the plans: ten in the morning, then five.
fn play(w: &mut World, d: Date) {
    w.today = d;
    planned::day(w, d);
    planned::land(w, d);
}

#[test]
fn a_cut_lands_on_its_day_and_the_places_read_it_from_today() {
    let (mut w, j, i, _) = fall();
    let who = Who::Player(id(&w, i));
    let day = Date::ymd(w.dates.season, 11, 30);
    let next = counts::next_fall(&w);
    let (now, fall_before) = (counts::places_used(&w, j, w.dates.season), counts::places_next(&w, j, next));
    let (trust, lean) = (w.people[i].trust, w.people[i].cal.lean);

    let text = planned::file(&mut w, who, When::On(day), None).unwrap();
    assert!(text.contains("30 Nov") && text.contains("isn't told"), "{text}");

    // He takes his place today and is out of next fall's.
    let after = counts::places_used(&w, j, w.dates.season);
    assert_eq!((after.used, after.planned), (now.used, 1));
    assert!(after.after_planned().unwrap().contains("after 1 planned cut"), "{:?}", after.after_planned());
    let fall_after = counts::places_next(&w, j, next);
    assert_eq!(fall_after.used + 1, fall_before.used);
    assert!(fall_after.words().contains("after 1 planned cut"), "{}", fall_after.words());
    // Nothing about him moves before the day.
    assert_eq!((w.people[i].trust, w.people[i].cal.lean), (trust, lean));

    // A line a week ahead, once.
    for n in [8, 7, 6] {
        play(&mut w, day.add(-n));
        let got = lines(&w).iter().filter(|t| t.contains("planned cut")).count();
        assert_eq!(got, usize::from(n <= 7), "{n} days ahead: {:?}", lines(&w));
    }
    assert!(w.people[i].cut_here().is_none());

    // The morning line, then five o'clock.
    w.today = day;
    planned::day(&mut w, day);
    assert!(lines(&w).iter().any(|t| t.contains("is cut at 5 PM today")), "{:?}", lines(&w));
    assert!(w.people[i].cut_here().is_none(), "not before five");
    planned::land(&mut w, day);
    assert!(w.people[i].cut_here().is_some(), "cut through the move's own command");
    assert!(planned::list(&w).is_empty());
}

#[test]
fn a_plan_can_go_off_and_on_and_come_off_that_morning() {
    let (mut w, _, i, k) = fall();
    let (a, b) = (Who::Player(id(&w, i)), Who::Player(id(&w, k)));
    let day = w.today.add(20);
    planned::file(&mut w, a, When::On(day), None).unwrap();
    planned::file(&mut w, b, When::On(day), Some(true)).unwrap();

    // Off, it lands nothing and frees nothing; on again, it stands.
    planned::set_on(&mut w, a, false).unwrap();
    assert!(!planned::is_on(&w, a) && planned::leaving_before(&w, w.dates.season + 1) == vec![id(&w, k)]);
    planned::set_on(&mut w, a, true).unwrap();
    assert!(planned::is_on(&w, a));
    planned::set_on(&mut w, a, false).unwrap();

    // The morning: yours to tell is a meeting, and taking it off drops it.
    w.today = day;
    planned::day(&mut w, day);
    assert!(planned::of(&w, a).is_none(), "an off plan's day goes by");
    let telling = |w: &World| w.folk.scenes.iter().any(|s| s.title.starts_with("Telling") && s.a == id(w, k) as u64);
    assert!(telling(&w), "your meeting with him");
    planned::take_off(&mut w, b).unwrap();
    assert!(!telling(&w));
    planned::land(&mut w, day);
    assert!(w.people[i].cut_here().is_none() && w.people[k].cut_here().is_none());
}

#[test]
fn a_plan_that_makes_no_sense_is_refused() {
    let (mut w, _, i, _) = fall();
    let who = Who::Player(id(&w, i));
    let today = w.today;
    for (when, why) in [
        (When::On(today), "after today"),
        (When::On(today.add(400)), "within a year"),
        (When::Contract, "after the season or on a date"),
    ] {
        let no = planned::file(&mut w, who, when, None).unwrap_err();
        assert!(no.contains(why), "{no}");
    }
    // His last season: the end of it needs no plan.
    w.people[i].class_of = w.year - 4;
    let no = planned::file(&mut w, who, When::Season, None).unwrap_err();
    assert!(no.contains("last season"), "{no}");
}

/// "After the season" is read from the season: the day after the last
/// regular game for a team with no bowl to wait for, the day after its last
/// postseason game for one still playing.
#[test]
fn after_the_season_waits_for_a_team_still_playing() {
    let (mut w, j, i, k) = fall();
    w.college = Some(crate::world::college::new_season(&w));
    let who = Who::Player(id(&w, i));
    let team = Team::College(j);
    planned::file(&mut w, who, When::Season, None).unwrap();
    let last = {
        let g = &w.college.as_ref().unwrap().games;
        g.iter().filter(|g| g.involves(j) && g.kind == GameKind::Regular).map(|g| g.date).max().unwrap()
    };
    assert!(!planned::season_over(&w, team, last), "the last game is still to come");
    // No wins on the board: no bowl can pick you.
    assert!(planned::season_over(&w, team, last.add(1)));

    // Six wins: you wait for selection day.
    let cs = w.college.as_mut().unwrap();
    let mine = cs.games.iter_mut().filter(|g| g.involves(j) && g.kind == GameKind::Regular);
    for (n, g) in mine.enumerate() {
        let score = if (g.home == j) == (n < 6) { [24, 10] } else { [10, 24] };
        g.played = Some(Played { score, ..Default::default() });
    }
    assert!(!planned::season_over(&w, team, last.add(1)));
    assert!(planned::season_over(&w, team, w.dates.selection_day.add(1)), "not picked");

    // Picked for a game in late December: the day after it.
    let bowl = Date::ymd(w.dates.season, 12, 27);
    let mut g = w.college.as_ref().unwrap().games.iter().find(|g| g.involves(j)).unwrap().clone();
    (g.kind, g.date, g.played) = (GameKind::Bowl(0), bowl, None);
    w.college.as_mut().unwrap().games.push(g);
    let picked = w.dates.selection_day.add(1);
    play(&mut w, picked);
    let day = planned::day_of(&w, planned::of(&w, who).unwrap());
    assert_eq!(day.date, Some(bowl.add(1)));
    play(&mut w, bowl);
    assert!(w.people[i].cut_here().is_none());
    play(&mut w, bowl.add(1));
    assert!(w.people[i].cut_here().is_some());
    // Once it is over there is nothing to wait for.
    let other = Who::Player(id(&w, k));
    let no = planned::file(&mut w, other, When::Season, None).unwrap_err();
    assert!(no.contains("season is over"), "{no}");
}

#[test]
fn a_coach_is_let_go_on_his_day_and_a_hired_one_costs_nothing() {
    let (mut w, j, _, _) = fall();
    let team = Team::College(j);
    let men: Vec<usize> = facts::assistants(&w, team).into_iter().map(|x| x.0).take(3).collect();
    let (a, b, c) = (men[0], men[1], men[2]);
    let day = w.today.add(10);
    for &m in &[a, b] {
        planned::file(&mut w, Who::Coach(m), When::On(day), None).unwrap();
    }

    // Gap 10's twin for a deal: when it ends, nothing is owed.
    let through = deals::of(&w, c).unwrap().through;
    planned::file(&mut w, Who::Coach(c), When::Contract, None).unwrap();
    let p = planned::of(&w, Who::Coach(c)).unwrap().clone();
    let want = if through == w.year { w.dates.super_bowl.add(1) } else { YearDates::new(through + 1).start };
    assert_eq!(planned::day_of(&w, &p).date, Some(want));
    assert_eq!(planned::owed_then(&w, &p, c), 0.0);

    // Another school hires the second man: the plan drops, nothing owed.
    let owed = w.finance.severance.len();
    let other = w.programs.iter().position(|p| p.id != j).unwrap();
    w.coaches[b].job.as_mut().unwrap().employer = Employer::College(other);
    play(&mut w, day.add(-3));
    assert!(planned::of(&w, Who::Coach(b)).is_none());
    assert!(
        lines(&w).iter().any(|t| t.contains("Your plan to let him go is off, and you owe him nothing")),
        "{:?}",
        lines(&w)
    );
    assert_eq!(w.finance.severance.len(), owed);

    // The first man: the talk that morning, out by five.
    w.today = day;
    planned::day(&mut w, day);
    let talk = |w: &World| w.folk.scenes.iter().any(|s| s.kind == Meet::Firing && s.a == a as u64 && !s.done);
    assert!(talk(&w) && staffing::on_your_staff(&w, a));
    planned::land(&mut w, day);
    assert!(!staffing::on_your_staff(&w, a) && !talk(&w));
}
