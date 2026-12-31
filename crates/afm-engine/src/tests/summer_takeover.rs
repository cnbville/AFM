//! The summer takeover (summer start lane SS2, `docs/design/summer-start.md`):
//! a start after spring ball keeps the staff the old coach hired in the
//! winter (gap 1), a hire's coaching-change window follows the rule of its
//! day (gap 2, question 13), and AI programs lose a head coach between
//! spring ball and the season with an interim for the season (question 12).

use crate::calendar::Date;
use crate::world::coach::{Employer, Role};
use crate::world::seat::Job;
use crate::world::staff::{
    SUMMER_FAMILY, SUMMER_FOR_CAUSE, SUMMER_HEALTH, SUMMER_RESIGNED, SUMMER_RETIRED, college_searches_day, hire,
    hire_window_days, holder, leave, searches, summer_exit, summer_exits,
};
use crate::world::{World, WorldOptions};

/// A tiny world standing in `season`'s football year (an empty world's
/// clock starts its spin-up years before its start year).
fn tiny(season: i32) -> World {
    let start_year = season + crate::world::SPIN_UP_YEARS as i32;
    let w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year, ..Default::default() });
    assert_eq!(w.dates.season, season);
    w
}

fn summer_reason(why: &str) -> bool {
    [SUMMER_FOR_CAUSE, SUMMER_RESIGNED, SUMMER_RETIRED, SUMMER_HEALTH, SUMMER_FAMILY].contains(&why)
}

/// A head coach of a program (the first, or the first other than those in `not`).
fn head_of(w: &World, not: &[usize]) -> (usize, usize) {
    (0..w.programs.len())
        .filter(|p| !not.contains(p))
        .find_map(|p| w.programs[p].head_coach.map(|c| (p, c)))
        .expect("a staffed program")
}

/// Gap 2 and question 13: the window a hire opens reads the rule in force
/// on the hire's day. A July 2025 hire still falls under the windows era's
/// 30 days; from the 2026 cycle only a hire between 2 January and 30 June
/// opens one, 15 days.
#[test]
fn a_hires_window_follows_the_rule_of_its_day() {
    let mut w = tiny(2025);
    for (d, want) in [
        (Date::ymd(2025, 3, 10), Some(30)),
        (Date::ymd(2025, 7, 14), Some(30)),
        (Date::ymd(2025, 12, 1), None),
        (Date::ymd(2026, 1, 1), None),
        (Date::ymd(2026, 1, 2), Some(15)),
        (Date::ymd(2026, 1, 20), Some(15)),
    ] {
        w.today = d;
        assert_eq!(hire_window_days(&w), want, "a hire on {d:?}");
    }
    let mut w = tiny(2026);
    for (d, want) in
        [(Date::ymd(2026, 6, 30), Some(15)), (Date::ymd(2026, 7, 1), None), (w.dates.fbs_regular_end.add(3), None)]
    {
        w.today = d;
        assert_eq!(hire_window_days(&w), want, "a hire on {d:?}");
    }
}

/// Question 13 for the AI side: from the 2026 cycle the carousel opens no
/// December window; a December hire's players wait for the January window,
/// and a hire after 2 January opens his players' own fifteen days.
#[test]
fn ai_hires_open_windows_only_between_january_and_june() {
    let mut w = tiny(2030);
    w.today = w.dates.fbs_regular_end.add(3);
    let (p, a) = head_of(&w, &[]);
    let (q, b) = head_of(&w, &[p]);
    let (_, c) = head_of(&w, &[p, q]);
    leave(&mut w, a, "fired");
    leave(&mut w, b, "fired");
    assert!(w.late_windows.iter().any(|x| x.0 == p && x.1.is_none()), "the change waits for its hire");
    // A December hire: no window of his own.
    leave(&mut w, c, "left for another job");
    hire(&mut w, c, Employer::College(p), Role::HeadCoach);
    assert!(!w.late_windows.iter().any(|x| x.0 == p), "a December hire opened a window");
    // A January hire: his players' fifteen days, five days on.
    w.today = Date::ymd(w.year + 1, 1, 10);
    hire(&mut w, a, Employer::College(q), Role::HeadCoach);
    let open = w.today.add(5);
    assert!(w.late_windows.contains(&(q, Some((open, open.add(14))))), "{:?}", w.late_windows);
}

/// Gap 1: a start after spring ball keeps the men the old coach hired in
/// the winter (they coached spring ball with the players), and the man you
/// replace leaves for a summer exit's reason. Gap 6: your job counts from
/// the season you coach.
#[test]
fn a_summer_start_keeps_the_staff_hired_in_the_winter() {
    let mut w = tiny(2030);
    w.today = w.dates.spring_practice.0.add(-20);
    let (p, old) = head_of(&w, &[]);
    let e = Employer::College(p);
    let (q, h) = head_of(&w, &[p]);
    leave(&mut w, old, "fired");
    leave(&mut w, h, "left for another job");
    hire(&mut w, h, e, Role::HeadCoach);
    let oc = w.programs[p].oc.expect("an offensive coordinator");
    leave(&mut w, oc, "left for another job");
    let new_oc = (0..w.programs.len()).filter(|&x| x != p && x != q).find_map(|x| w.programs[x].oc).unwrap();
    leave(&mut w, new_oc, "left for another job");
    hire(&mut w, new_oc, e, Role::OffensiveCoordinator);

    w.today = w.dates.fall_camp.add(-21);
    let you = w.start_career(&crate::tests::legacy::you(), Job::College(p), 7);
    assert_eq!(holder(&w, e, Role::HeadCoach), Some(you));
    assert_eq!(holder(&w, e, Role::OffensiveCoordinator), Some(new_oc), "the winter's hire is a holdover");
    let ended = w.coaches[h].history.last().unwrap().ended;
    assert!(summer_reason(ended), "the man you replaced left as {ended:?}");
    let job = w.coaches[you].job.unwrap();
    assert_eq!(job.first, w.year, "your first season is this fall's");
    assert_eq!(job.since, w.year - 1, "hired in the offseason, as a winter hire is");
}

/// Question 12: AI programs lose a head coach between spring ball and the
/// season, at about one in 130 programs a summer; the staff's best
/// coordinator coaches the season as the interim, and the search waits for
/// the regular season's end, even through fall camp.
#[test]
fn ai_programs_lose_head_coaches_in_the_summer_with_an_interim_for_the_season() {
    let mut w = tiny(2030);
    w.recording = true;
    let heads: Vec<Option<usize>> = w.programs.iter().map(|p| p.head_coach).collect();
    let staffed = heads.iter().flatten().count();
    let mut d = w.dates.spring_game.add(1);
    while d < w.dates.fall_camp {
        w.today = d;
        summer_exits(&mut w);
        d = d.add(1);
    }
    let gone: Vec<usize> =
        (0..w.programs.len()).filter(|&p| heads[p].is_some() && w.programs[p].head_coach.is_none()).collect();
    let expect = staffed as f64 / 130.0;
    assert!(!gone.is_empty() && (gone.len() as f64) < 4.0 * expect + 3.0, "{} of {staffed} left", gone.len());
    for &p in &gone {
        let i = w.programs[p].sideline.expect("an interim for the season");
        let role = w.coaches[i].job.unwrap().role;
        assert!(w.coaches[i].job.unwrap().employer == Employer::College(p) && role != Role::HeadCoach);
        let last = w.coaches[heads[p].unwrap()].history.last().unwrap();
        assert!(last.employer == Employer::College(p) && summer_reason(last.ended), "{:?}", last.ended);
        // The setup page's file for the open job says who left and why.
        let left = crate::world::staff::interim::left_this_summer(&w, p);
        assert_eq!(left, Some((heads[p].unwrap(), last.ended)));
    }
    let p = gone[0];
    w.today = w.dates.fall_camp;
    college_searches_day(&mut w, true);
    assert!(w.programs[p].head_coach.is_none(), "fall camp filled the job over its interim");
    let s = searches(&w).into_iter().find(|s| s.0 == Employer::College(p) && s.1 == Role::HeadCoach).unwrap();
    assert!(s.2 > w.dates.fbs_regular_end, "the search decides after the regular season");
}

/// A summer start in a tiny world: the first staffed program, three weeks
/// before fall camp, with the career seed `seed`.
fn summer_start(season: i32, seed: u32) -> (World, usize, usize) {
    let mut w = tiny(season);
    w.recording = true;
    w.today = w.dates.fall_camp.add(-21);
    let (p, _) = head_of(&w, &[]);
    let you = w.start_career(&crate::tests::legacy::you(), Job::College(p), seed);
    (w, p, you)
}

/// Question 2: a college head job taken in the summer is an interim's: a
/// deal through the season, the job's security in doubt for the readers of
/// it, the news, and the reason the man you replaced left on the setup
/// page's file the same as the takeover's.
#[test]
fn a_summer_start_is_an_interims_job() {
    let mut w = tiny(2025);
    w.today = w.dates.fall_camp.add(-21);
    let (p, old) = head_of(&w, &[]);
    let said = crate::world::staff::interim::summer_why_for(&w, p).expect("a summer file");
    w.recording = true;
    let you = w.start_career(&crate::tests::legacy::you(), Job::College(p), 11);
    let season = w.coaches[you].job.unwrap().first_season();
    assert_eq!(w.career.as_ref().unwrap().interim, Some((p as u32, season)));
    assert!(crate::world::staff::interim::is_interim(&w, you));
    assert!(crate::world::staff::hot_seat::unsure(&w, you), "an interim's job is in doubt");
    assert!(!crate::world::staff::hot_seat::on(&w, you), "but his seat isn't hot");
    assert_eq!(w.coaches[you].contract.unwrap().through, season, "a deal through the season");
    assert_eq!(w.coaches[old].history.last().unwrap().ended, said, "the file said why he left");
    assert!(w.news.iter().any(|n| n.text.contains("interim head coach for the")), "the news names you");
    // A winter start is a head coach's, not an interim's.
    let mut w = tiny(2025);
    w.today = w.dates.signing_day.add(3);
    let (p, _) = head_of(&w, &[]);
    assert!(crate::world::staff::interim::summer_why_for(&w, p).is_none());
    let you = w.start_career(&crate::tests::legacy::you(), Job::College(p), 11);
    assert!(!crate::world::staff::interim::is_interim(&w, you));
    assert!(w.career.as_ref().unwrap().interim.is_none());
}

/// Gap 9 and question 3: the summer's welcome meetings spread as the
/// winter rush's do, the captains a few a day, and the first team meeting
/// is on report day.
#[test]
fn the_summer_welcome_spreads_to_report_day() {
    use crate::world::folk::scene::Kind;
    let (w, _, _) = summer_start(2025, 3);
    let ids = w.folk.takeover.as_ref().unwrap().scenes.clone();
    let scenes: Vec<_> = w.folk.scenes.iter().filter(|s| ids.contains(&s.id)).collect();
    let meet = scenes.iter().find(|s| s.kind == Kind::TeamMeeting).expect("a team meeting");
    let camp = w.dates.fall_camp;
    assert!(meet.date <= camp && meet.date >= camp.add(-1), "first team meeting {:?}, camp {camp:?}", meet.date);
    let caps: Vec<_> = scenes.iter().filter(|s| s.kind == Kind::Leaders).collect();
    let most = caps.iter().map(|s| caps.iter().filter(|x| x.date == s.date).count()).max().unwrap_or(0);
    assert!(caps.len() <= 3 || most < caps.len(), "{} captains, {most} on one day", caps.len());
    assert!(most <= caps.len().div_ceil(3).max(1), "{most} captains on one day of {}", caps.len());
    for s in &scenes {
        assert!(s.date <= camp, "{:?} on {:?}, after report day", s.kind, s.date);
    }
}

/// Question 2's call: after the regular season the athletic director offers
/// his interim a head coach's contract (`boss_moments`, signed here by your
/// agent) or lets him go and opens the search; over career seeds both
/// happen, and the no-fire override keeps you.
#[test]
fn the_athletic_director_decides_on_his_interim() {
    use crate::world::staff::interim::{NOT_KEPT, review};
    let (mut kept, mut gone, mut sum) = (0, 0, 0.0);
    for seed in 0..24u32 {
        let (mut w, p, you) = summer_start(2025, seed);
        let season = w.coaches[you].job.unwrap().first_season();
        w.today = w.dates.fbs_regular_end.add(1);
        let mut openings = Vec::new();
        let chance = crate::world::staff::interim::keep_chance(crate::world::staff::interim::read(&w, you, p));
        assert!((0.05..=0.9).contains(&chance), "keep chance {chance}");
        sum += chance;
        assert!(review(&mut w, you, p, &mut openings));
        if crate::world::folk::boss_moments::offer(&w).is_some() {
            assert!(crate::world::staff::interim::is_interim(&w, you), "the tag stays until you sign");
            let offers = |w: &World| {
                w.folk
                    .scenes
                    .iter()
                    .filter(|s| crate::world::folk::boss_moments::ours(s))
                    .map(|s| s.id)
                    .collect::<Vec<_>>()
            };
            assert!(review(&mut w, you, p, &mut openings));
            let filed = offers(&w);
            assert_eq!(filed.len(), 1, "the offer is made once");
            crate::world::folk::scene::hand(&mut w, filed[0]).unwrap();
        }
        assert!(w.career.as_ref().unwrap().interim.is_none(), "the call is made once");
        assert!(!crate::world::staff::interim::is_interim(&w, you));
        if holder(&w, Employer::College(p), Role::HeadCoach) == Some(you) {
            kept += 1;
            assert!(w.coaches[you].contract.unwrap().through > season, "a head coach's contract");
            assert!(openings.is_empty());
            assert!(w.news.iter().any(|n| n.text.contains("removes the interim tag")));
        } else {
            gone += 1;
            assert_eq!(w.coaches[you].history.last().unwrap().ended, NOT_KEPT);
            assert!(openings.iter().any(|o| o.employer == Employer::College(p) && o.role == Role::HeadCoach));
        }
        // The override keeps you.
        let (mut w, p, you) = summer_start(2025, seed);
        w.set_no_fire(true);
        w.today = w.dates.fbs_regular_end.add(1);
        review(&mut w, you, p, &mut Vec::new());
        assert_eq!(holder(&w, Employer::College(p), Role::HeadCoach), Some(you), "the override keeps you");
    }
    assert!(kept > 0 && gone > 0, "kept {kept}, let go {gone}, mean chance {:.2}", sum / 24.0);
}

/// AI interims get the athletic director's call too: the day its head
/// search comes due he keeps a summer exit's interim on the same keep
/// chance as yours, or passes and the search goes outside without him.
/// Before, an AI interim got the job only when every name outside said no.
#[test]
fn the_athletic_director_decides_on_ai_interims() {
    let mut w = tiny(2030);
    w.recording = true;
    w.today = w.dates.spring_game.add(10);
    let mut named = Vec::new();
    for p in 0..w.programs.len() {
        if named.len() == 40 {
            break;
        }
        let Some(c) = w.programs[p].head_coach else { continue };
        summer_exit(&mut w, p, c, SUMMER_RESIGNED);
        if let Some(i) = w.programs[p].summer_interim {
            assert_eq!(w.programs[p].sideline, Some(i), "the interim coaches the season");
            named.push((p, i));
        }
    }
    assert!(named.len() >= 20, "{} interims", named.len());
    w.today = w.dates.fbs_regular_end.add(13);
    college_searches_day(&mut w, false);
    let (mut kept, mut passed) = (0, 0);
    for &(p, i) in &named {
        assert!(w.programs[p].summer_interim.is_none(), "the call is made once");
        let name = w.programs[p].name(w.options.names).to_string();
        let coach = w.coaches[i].name.clone();
        if holder(&w, Employer::College(p), Role::HeadCoach) == Some(i) {
            kept += 1;
            let hired =
                format!("{name} hires {coach} (promoted from his own staff: {})", crate::world::staff::interim::KEPT);
            assert!(w.news.iter().any(|n| n.text.starts_with(&hired)), "no news of {coach}'s tag coming off");
        } else if w.news.iter().any(|n| n.text.starts_with(&format!("{name} passes on interim head coach {coach}"))) {
            // Passed over: the search went outside (and its new head coach
            // may let him go with the other holdovers).
            passed += 1;
            assert!(holder(&w, Employer::College(p), Role::HeadCoach).is_some_and(|h| h != i), "the search hired");
        } else {
            // Hired away by an earlier search that day: no call to make.
            let at = w.coaches[i].job.map(|j| j.employer);
            assert!(at.is_some_and(|e| e != Employer::College(p)), "{coach} got no call");
        }
    }
    assert!(kept > 0 && passed > 0, "kept {kept}, passed {passed}");
}

/// An interim named after an in-season firing gets the athletic director's
/// call on his own games and a keep chance of his own: one who wins out
/// past what the team should have won is often kept, as Danielson was at
/// Boise State in 2023; one who loses out almost never is. Before, he got
/// the job only when every name outside said no.
#[test]
fn the_athletic_director_decides_on_in_season_interims() {
    use crate::world::data::Division;
    use crate::world::staff::fire_in_season;
    let mut w = tiny(2030);
    w.recording = true;
    w.today = w.dates.fall_camp.add(60);
    let mut cs = crate::world::college::new_season(&w);
    cs.games.clear();
    cs.started = true;
    let year = cs.year;
    for r in cs.results.iter_mut() {
        (r.wins, r.losses, r.expected) = (3, 3, 3.0);
    }
    w.college = Some(cs);
    // Forty FBS head coaches fired at 1-6, where the roster should have won
    // three and a half.
    let mut named = Vec::new();
    for p in 0..w.programs.len() {
        if named.len() == 40 {
            break;
        }
        if w.programs[p].division != Division::FBS || w.programs[p].sideline.is_some() {
            continue;
        }
        let Some(c) = w.programs[p].head_coach else { continue };
        let r = &mut w.college.as_mut().unwrap().results[p];
        (r.wins, r.losses, r.expected) = (1, 6, 3.5);
        fire_in_season(&mut w, p, c);
        let f = w.programs[p].fired_interim.expect("an in-season interim is on record");
        assert_eq!(w.programs[p].sideline, Some(f.coach), "the interim coaches the games");
        assert_eq!((f.season, f.wins, f.losses), (year, 1, 6), "the record the day he took over");
        named.push((p, f.coach));
    }
    assert!(named.len() >= 30, "{} interims", named.len());
    // Half win their five games where the team should have won two; half
    // lose all five.
    for (k, &(p, _)) in named.iter().enumerate() {
        let r = &mut w.college.as_mut().unwrap().results[p];
        r.expected += 2.0;
        if k % 2 == 0 { r.wins += 5 } else { r.losses += 5 }
    }
    w.today = w.dates.fbs_regular_end.add(13);
    college_searches_day(&mut w, false);
    let (mut won, mut lost) = ([0, 0], [0, 0]);
    for (k, &(p, i)) in named.iter().enumerate() {
        assert!(w.programs[p].fired_interim.is_none(), "the call is made once");
        let name = w.programs[p].name(w.options.names).to_string();
        let coach = w.coaches[i].name.clone();
        let tally = if k % 2 == 0 { &mut won } else { &mut lost };
        if holder(&w, Employer::College(p), Role::HeadCoach) == Some(i) {
            tally[0] += 1;
            let hired =
                format!("{name} hires {coach} (promoted from his own staff: {})", crate::world::staff::interim::KEPT);
            assert!(w.news.iter().any(|n| n.text.starts_with(&hired)), "no news of {coach}'s tag coming off");
        } else if w.news.iter().any(|n| n.text.starts_with(&format!("{name} passes on interim head coach {coach}"))) {
            tally[1] += 1;
            let own = if k % 2 == 0 { "5-0" } else { "0-5" };
            let line =
                format!("{name} passes on interim head coach {coach} after going {own} in his games as the interim");
            assert!(w.news.iter().any(|n| n.text.starts_with(&line)), "the news reads his own games");
        }
    }
    assert!(won[0] > 2 * lost[0] && won[0] >= 5, "won out: kept {won:?}; lost out: kept {lost:?}");
    assert!(lost[0] <= 3, "an interim who loses out is almost never kept: {lost:?}");
}

/// The in-season keep chance sits far under a summer interim's at the same
/// read, and only a run past the roster lifts it.
#[test]
fn an_in_season_interim_needs_a_run() {
    use crate::world::staff::interim::{Read, fired_keep_chance, keep_chance};
    let even = Read { season: 0.0, win: 0.5, room: 0.5, donors: 0.5, ad: 0.5, prestige: 0.5, contending: false };
    assert!(fired_keep_chance(even) < 0.05 && keep_chance(even) > 0.3);
    // Danielson: three wins where the team should have won 1.8, read at
    // 3 / (3 + 3) of the games, and a conference title's room.
    let danielson = Read { season: 0.2, win: 0.75, room: 0.65, prestige: 0.45, ..even };
    assert!(fired_keep_chance(danielson) > 0.4, "{}", fired_keep_chance(danielson));
    // A big program reaches higher on the same run.
    assert!(fired_keep_chance(Read { prestige: 0.95, ..danielson }) < fired_keep_chance(danielson));
}

/// A high school's in-season interim gets the principal's call on his own
/// games when the school decides on the job after the season: one who wins
/// out past what the team should have won is often kept, one who loses out
/// rarely. The man he replaced is credited with his own games the day he
/// goes. Before, the interim was hired as the head coach outright and kept
/// through a new man's honeymoon nearly every time.
#[test]
fn the_principal_decides_on_high_school_interims() {
    use crate::world::staff::interim::NOT_KEPT;
    use crate::world::staff::{Scope, carousel, hs_fire};
    let mut w = tiny(2030);
    w.recording = true;
    w.today = w.dates.fall_camp.add(60);
    let mut hs = crate::world::hs_year::new_season(&w);
    for r in hs.results.iter_mut() {
        (r.wins, r.losses, r.expected) = (2, 2, 2.0);
    }
    w.hs_season = Some(hs);
    // Up to sixty head coaches fired at 1-4, where the team should have won
    // two and a half.
    let mut named = Vec::new();
    for s in 0..w.high_schools.len() {
        if named.len() == 60 {
            break;
        }
        let school = &w.high_schools[s];
        let Some(hc) = school.coach else { continue };
        if school.oc.is_none() && school.dc.is_none() {
            continue;
        }
        let r = &mut w.hs_season.as_mut().unwrap().results[s];
        (r.wins, r.losses, r.expected) = (1, 4, 2.5);
        let (won, lost) = (w.coaches[hc].wins, w.coaches[hc].losses);
        let Some(i) = hs_fire(&mut w, s, hc) else { continue };
        assert_eq!(w.high_schools[s].coach, Some(i), "the interim coaches the games");
        assert_eq!((w.coaches[hc].wins, w.coaches[hc].losses), (won + 1, lost + 4), "the fired man's games are his");
        let f = w.high_schools[s].fired_interim.expect("an in-season interim is on record");
        assert_eq!((f.coach, f.season, f.wins, f.losses), (i, w.year, 1, 4), "the record the day he took over");
        named.push((s, i));
    }
    assert!(named.len() >= 30, "{} interims", named.len());
    // Half win their five games where the team should have won two; half
    // lose all five.
    for (k, &(s, _)) in named.iter().enumerate() {
        let r = &mut w.hs_season.as_mut().unwrap().results[s];
        r.expected += 2.0;
        if k % 2 == 0 { r.wins += 5 } else { r.losses += 5 }
    }
    w.today = crate::world::clock::hs_carousel_day(&w.dates);
    carousel(&mut w, Scope::HighSchool);
    let (mut won, mut lost) = ([0, 0], [0, 0]);
    for (k, &(s, i)) in named.iter().enumerate() {
        assert!(w.high_schools[s].fired_interim.is_none(), "the call is made once");
        let tally = if k % 2 == 0 { &mut won } else { &mut lost };
        if w.high_schools[s].coach == Some(i) {
            tally[0] += 1;
        } else if w.coaches[i].history.last().is_some_and(|x| x.ended == NOT_KEPT) {
            tally[1] += 1;
        }
    }
    assert!(won[0] > 2 * lost[0] && won[0] >= 5, "won out: kept {won:?}; lost out: kept {lost:?}");
    assert!(won[1] > 0 && lost[1] > lost[0], "the call passes on men too: won {won:?}, lost {lost:?}");
}

/// A high school interim is kept more often than a college's on the same
/// run, and less often at a powerhouse.
#[test]
fn a_high_school_interim_is_kept_more_often_than_a_colleges() {
    use crate::world::staff::interim::{Read, fired_keep_chance, hs_keep_chance};
    let even = Read { season: 0.0, win: 0.5, room: 0.5, donors: 0.5, ad: 0.5, prestige: 0.5, contending: false };
    assert!(hs_keep_chance(even) > 2.0 * fired_keep_chance(even));
    assert!(hs_keep_chance(Read { prestige: 0.9, ..even }) < hs_keep_chance(Read { prestige: 0.2, ..even }));
    // Losing out reads near the floor.
    let lost = Read { season: -0.25, win: 0.19, ..even };
    assert!(hs_keep_chance(lost) < 0.06, "{}", hs_keep_chance(lost));
    // A state title under him is a run.
    assert!(hs_keep_chance(Read { contending: true, ..even }) > hs_keep_chance(even) + 0.15);
}
