//! The Jan 1 start (Cain 2026-11-08): a world built to stop on January 1
//! stands on that morning with its history done. A college job taken then
//! packs the welcome meetings into the first two days, the staff calls
//! first; a team still playing has an interim on its sideline while you run
//! the rest; an NFL club's interim keeps its last games in the record book.
//! Builds a small world, so the quick check skips it (full tests run it).

use crate::calendar::Date;
use crate::calendar::date_text;
use crate::same::Same;
use crate::world::folk::Team;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::seat::{Job, Start, You};
use crate::world::{World, WorldOptions};

fn you() -> You {
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "ability": crate::world::ten::Ability::all(12.0), "contacts": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
    }))
    .unwrap()
}

/// One small Jan 1 world, built once and written to a file; each test
/// reads its own copy.
fn fresh() -> World {
    static FILE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    let file = FILE.get_or_init(|| {
        let w = World::new(WorldOptions {
            seed: 76,
            scale: 0.004,
            history_years: 1,
            engine_from: Some(2100),
            stop_jan1: true,
            ..Default::default()
        });
        let f = std::env::temp_dir().join(format!("afm-jan1-{}.afmworld", std::process::id()));
        crate::save::write_world(&w, &f, "test", "", None).unwrap();
        f
    });
    let mut w = crate::save::read_world(file).unwrap();
    w.after_load();
    w
}

fn scenes_of(w: &World) -> Vec<Scene> {
    let ids = &w.folk.takeover.as_ref().unwrap().scenes;
    ids.iter().map(|id| w.folk.scenes.iter().find(|s| s.id == *id).unwrap().clone()).collect()
}

fn at(s: &Scene) -> (Date, u16) {
    (s.date, s.minute.expect("a rush meeting has its hour"))
}

/// Plays the clock on to the morning of `d` (holidays stop on big days).
fn go_to(w: &mut World, d: Date) {
    for _ in 0..400 {
        if w.today >= d {
            return;
        }
        let before = w.now();
        w.holiday_to(d);
        if w.now() == before {
            w.advance_day();
        }
    }
    assert!(w.today >= d, "the clock never reached {}", date_text(d));
}

#[test]
fn a_jan1_world_stands_on_new_years_morning() {
    let w = fresh();
    assert_eq!(w.today, Date::ymd(2026, 1, 1));
    assert_eq!(w.year, 2025, "the last history season's winter");
    assert_eq!(w.history_left(), 0);
    assert!(w.options.stop_jan1);
    // The bowls and the playoff still to play, the NFL in its last weeks.
    assert!(w.college_fixtures(None).iter().any(|f| f.score.is_none() && !f.cancelled && f.date >= w.today));
    let s = w.nfl_season.as_ref().unwrap();
    assert!(s.started && !s.booked && s.champion.is_none());
    // December's signees can still be let out; the spring's can't.
    assert!(crate::world::recruiting::signees_waiting(&w, w.today));
    assert!(!crate::world::recruiting::signees_waiting(&w, w.dates.start));
}

#[test]
fn a_college_job_on_jan1_fills_two_days_staff_first_with_an_interim_on_the_sideline() {
    let mut w = fresh();
    let d0 = w.today;
    // A team still playing with a man left who coached its season (a staff
    // the December hires replaced whole has no interim: `staff::interim`).
    let p = (0..w.programs.len())
        .find(|&p| {
            w.college_fixtures(Some(p)).iter().any(|f| f.score.is_none() && !f.cancelled && f.date >= d0)
                && crate::world::staff::interim(&w, p).is_some()
        })
        .expect("a team still playing");
    let game = w.college_fixtures(Some(p)).into_iter().find(|f| f.score.is_none() && !f.cancelled).unwrap();
    let had_interim = w.programs[p].sideline.is_some();
    let c = w.start_career_as(&you(), Start::Head(Job::College(p)), 5);
    let tk = w.folk.takeover.clone().unwrap();
    assert!(tk.rush, "a winter job is the rush");

    // The interim has the bowl: his game, the last staff's chart.
    let int = w.seat_interim().expect("an interim coaches the games left");
    assert_ne!(int, c);
    assert_eq!(w.programs[p].sideline, Some(int));
    assert_eq!(w.programs[p].head_coach, Some(c));
    assert!(w.seat_kickoff(game.date).is_none());
    assert!(w.seat_order().is_empty());
    assert!(w.seat_setup_today().is_none());
    assert_eq!(w.stint_record(c), (0, 0), "the interim's games aren't yours");
    // Nothing reads the games before you arrived as yours: the regular
    // season is booked on the man you replaced, and talks see a 0-0 coach.
    let (team, e) = (Team::College(p), crate::world::coach::Employer::College(p));
    let season = crate::world::folk::facts::record_now(&w, team);
    assert!(season.0 + season.1 > 0, "a season with games");
    assert_eq!(crate::world::led::own(&w, e, c).games(), 0);
    assert_eq!(crate::world::folk::facts::coach_record(&w, team, c), (0, 0));
    let as_yours = |w: &World| {
        let row = crate::world::folk::facts::seasons(w, team, 1).pop().expect("the season's row");
        crate::world::folk::facts::his_row(w, team, c, &row)
    };
    assert_eq!(as_yours(&w), (0, 0), "the season's row is not yours to be judged on");
    // A career saved before the booked games went on the store gets them
    // back on load.
    let old_coach = tk.old_coach.unwrap();
    let kept = w.coaches[old_coach].clone();
    w.led.retain(|x| !(x.at == e && x.coach == Some(old_coach)));
    assert_ne!(as_yours(&w), (0, 0), "the old file reads it as yours");
    crate::world::led::after_load(&mut w);
    assert_eq!(as_yours(&w), (0, 0));
    assert_eq!(
        w.coaches[old_coach].history.last().map(|s| s.wins),
        kept.history.last().map(|s| s.wins),
        "credited once"
    );
    // A title his team already won stays with the man you replaced.
    let won = w.college.as_ref().unwrap().results[p].best_title();
    let kept = &w.college.as_ref().unwrap().title_credited;
    if !had_interim {
        assert_eq!(kept.contains(&(p, won)), won != crate::world::coach::TitleKind::None);
    }

    // Both days busy, at their own hours, the staff before the roster.
    let v = scenes_of(&w);
    let day = |k: i32| v.iter().filter(|s| s.date == d0.add(k)).count();
    assert!(day(0) >= 5 && day(1) >= 4, "both days busy: {} and {}", day(0), day(1));
    // The roster's day is not the whole fortnight's: the captains, the
    // boosters, the press, the tour and the plan come after it, and no day
    // holds more than a dozen (spread out, Cain 2026-12-18).
    assert!(v.iter().all(|s| s.date >= d0 && s.date <= d0.add(6)), "the first week");
    assert!((0..=6).all(|k| day(k) <= 12), "no day piles up: {:?}", (0..=6).map(day).collect::<Vec<_>>());
    let boosters: Vec<Date> = v.iter().filter(|s| s.kind == Kind::Booster).map(|s| s.date).collect();
    let evenings: Vec<Date> =
        v.iter().filter(|s| s.kind == Kind::Booster && at(s).1 >= 17 * 60).map(|s| s.date).collect();
    assert!(boosters.iter().all(|d| *d >= d0.add(2)), "boosters from the third day: {boosters:?}");
    let mut dinner = evenings.clone();
    dinner.dedup();
    assert_eq!(dinner.len(), evenings.len(), "never two boosters in an evening");
    for k in [Kind::Media, Kind::Tour, Kind::Plan] {
        let s = v.iter().find(|s| s.kind == k).unwrap();
        assert!(s.date >= d0.add(3), "{} waits for the roster's days", s.title);
    }
    let first = v.iter().find(|s| s.kind == Kind::HireReaction).unwrap();
    assert_eq!(at(first), (d0, 7 * 60));
    let press = v.iter().find(|s| s.kind == Kind::PressIntro).unwrap();
    let staff: Vec<&Scene> = v.iter().filter(|s| s.kind == Kind::Holdover).collect();
    assert!(!staff.is_empty());
    for h in &staff {
        assert!(at(h) < at(press), "{} before the press conference", h.title);
    }
    let last_staff = staff.iter().map(|s| at(s)).max().unwrap();
    for s in v.iter().filter(|s| matches!(s.kind, Kind::FlightRisks | Kind::Recruiting | Kind::Leaders)) {
        assert!(at(s) > last_staff, "{} after the staff calls", s.title);
        if s.kind == Kind::Leaders {
            assert!(s.date >= d0.add(1) && s.date <= d0.add(3), "{} over the roster days", s.title);
        } else {
            assert_eq!(s.date, d0.add(1), "{} on day two", s.title);
        }
    }
    let times: Vec<(Date, u16)> = v.iter().map(at).collect();
    assert!(times.windows(2).all(|x| x[0] <= x[1]), "the takeover's meetings are in order: {times:?}");
    // The captains come by one at a time (talk direction TD15): one
    // meeting each, him alone, each at his own time.
    let team = Team::College(p);
    let caps: Vec<u32> =
        crate::world::folk::takeover::captains_of(&w, team).into_iter().map(|i| w.people[i].player.id).collect();
    let leaders: Vec<&Scene> = v.iter().filter(|s| s.kind == Kind::Leaders).collect();
    let met: Vec<u32> = leaders.iter().filter_map(|s| crate::world::folk::takeover::one_leader(s)).collect();
    assert_eq!(met, caps, "one meeting a captain");
    let mut hours: Vec<(Date, u16)> = leaders.iter().map(|s| at(s)).collect();
    hours.dedup();
    assert_eq!(hours.len(), leaders.len(), "each at his own time");
    for s in &leaders {
        let room = crate::world::folk::persona::meetings::room(&w, s).expect("he is across");
        assert_eq!(room.present.len(), 1, "{} alone", s.title);
        assert!(!crate::world::folk::persona::meetings::is_group(s));
    }
    assert_eq!(crate::world::folk::talks::week_budget(&w), 40.0, "the arrival week's people time");

    // December signees whose coach is gone may ask out; one let go.
    let asks: Vec<Scene> = w.folk.scenes.iter().filter(|s| s.kind == Kind::SigneeRelease).cloned().collect();
    assert_eq!(asks.len(), tk.asked_out.len());
    // Two calls a night, the rest on the nights after (spread out, Cain
    // 2026-12-18), and none past signing day.
    for s in &asks {
        let night = asks.iter().filter(|x| x.date == s.date).count();
        assert!(night <= 2 || s.date == w.dates.signing_day.add(-1), "{night} calls on {:?}", s.date);
        assert!(s.date < w.dates.signing_day, "before signing day");
    }
    if let Some(s) = asks.first() {
        let i = w.people.iter().position(|x| x.player.id == s.a as u32).unwrap();
        assert_eq!(w.people[i].cal.signed.map(|x| x.program), Some(p), "he is still your signee");
        assert!(s.date > d0, "the calls come after the staff day");
        go_to(&mut w, s.date);
        let s = scene::answer(&mut w, s.id, 70).unwrap();
        assert!(s.done || s.picks.is_empty(), "{:?}", s.picks);
        assert!(w.people[i].cal.signed.is_none(), "let out of his signing");
    }
}

#[test]
fn a_takeover_meets_the_holdover_juniors_and_cleaning_house_clears_them() {
    let mut w = fresh();
    let p = (0..w.programs.len())
        .find(|&p| {
            w.programs[p].head_coach.is_some()
                && crate::world::staff::juniors_of(&w, crate::world::coach::Employer::College(p)).len() >= 2
        })
        .expect("a program with juniors");
    let e = crate::world::coach::Employer::College(p);
    let before = crate::world::staff::juniors_of(&w, e);
    w.start_career_as(&you(), Start::Head(Job::College(p)), 5);
    let v = scenes_of(&w);
    let room = v
        .iter()
        .find(|s| s.kind == Kind::Holdover && s.a == u64::MAX)
        .expect("the holdover room meets the position coaches and juniors");
    let opened = scene::open(&mut w, room.id).unwrap();
    let rows = opened.docs[0].rows.len();
    assert!(rows >= before.len(), "every junior is in the room's list: {rows} rows for {} juniors", before.len());
    // Keeping the room keeps them; cleaning house clears every one.
    let kept = scene::answer(&mut w, room.id, 34).unwrap();
    assert!(kept.done);
    assert!(crate::world::staff::juniors_of(&w, e).iter().all(|c| !before.contains(c)), "every holdover junior went");
    let tk = w.folk.takeover.as_ref().unwrap();
    assert!(before.iter().all(|c| tk.let_go.contains(c)), "the takeover keeps who you let go");
}

#[test]
fn an_nfl_club_taken_in_season_keeps_its_last_games_on_the_interims_record() {
    let mut w = fresh();
    let s = w.nfl_season.clone().unwrap();
    let t = (0..w.nfl.len()).find(|&t| s.active[t] && w.nfl[t].head_coach.is_some()).unwrap();
    let old = w.nfl[t].head_coach.unwrap();
    let before = (w.coaches[old].wins, w.coaches[old].losses);
    let c = w.start_career_as(&you(), Start::Head(Job::Nfl(t)), 5);
    // The man you replaced keeps the games already played.
    assert_eq!((w.coaches[old].wins, w.coaches[old].losses), (before.0 + s.wins[t], before.1 + s.losses[t]));
    let tk = w.folk.takeover.clone().unwrap();
    assert!(tk.rush);
    let first = tk.interim.expect("a club still playing has an interim");
    assert!(w.nfl[t].oc == Some(first) || w.nfl[t].dc == Some(first), "a coordinator");
    assert_eq!(w.seat_interim(), Some(first));
    assert_eq!(w.nfl_head(t), Some(first));
    assert_eq!(w.folk.takeover.as_ref().unwrap().team, Some(Team::Nfl(t)));
    assert_eq!(w.stint_record(c), (0, 0), "the interim's games aren't yours");
    assert!(s.wins[t] + s.losses[t] > 0);
    assert_eq!(crate::world::folk::facts::coach_record(&w, Team::Nfl(t), c), (0, 0), "nor in talks");
    // Let him go at his holdover meeting: the other coordinator takes over.
    crate::world::staff::leave(&mut w, first, "fired");
    let int = w.folk.takeover.as_ref().unwrap().interim.expect("the other coordinator");
    assert_ne!(int, first);
    assert!(w.nfl[t].oc == Some(int) || w.nfl[t].dc == Some(int));
    assert_eq!(w.seat_interim(), Some(int));
    // The first team meeting waits for the offseason program.
    let v = scenes_of(&w);
    let meet = v.iter().find(|s| s.kind == Kind::TeamMeeting).unwrap();
    assert!(meet.date > w.today.add(30), "{}", date_text(meet.date));
    assert!(v.iter().filter(|s| s.kind != Kind::TeamMeeting).all(|s| s.date <= w.today.add(1)));

    // Black Monday: the book's season is the interim's, none of it yours.
    let at = tk.nfl_at.unwrap();
    let mine = (w.coaches[c].wins, w.coaches[c].losses);
    let his = (w.coaches[int].wins, w.coaches[int].losses);
    let bm = w.dates.black_monday;
    let staff = [w.nfl[t].oc, w.nfl[t].dc];
    go_to(&mut w, bm.add(1));
    // Your coordinators are yours to fire: the owner never does.
    let here = crate::world::coach::Employer::Nfl(t);
    for a in staff.into_iter().flatten() {
        let fired = w.coaches[a].history.iter().any(|h| h.employer == here && h.ended == "fired");
        assert!(!fired, "the owner fired your coordinator {}", w.coaches[a].name);
    }
    let book = w.nfl_seasons.iter().rev().find(|x| x.team == t && x.year == s.year).expect("the season's book");
    assert_eq!(book.coach, Some(old), "the coach of most of its games, as the books have it");
    assert_eq!((w.coaches[c].wins, w.coaches[c].losses), mine, "you coached none of it");
    assert_eq!(crate::world::finance::lines::ats(&w, c), [0, 0, 0], "nor against the spread");
    assert_eq!(crate::world::folk::facts::coach_record(&w, Team::Nfl(t), c), (0, 0));
    assert!(!w.nfl_book.coach_awards.iter().any(|a| a.0 == s.year && a.4 == t && a.1 == "Coach of the Year"));
    assert_eq!(w.coaches[int].wins - his.0, book.wins - at.0);
    assert_eq!(w.coaches[int].losses - his.1, book.losses - at.1);
}

#[test]
fn an_nfl_assistant_on_jan1_works_under_the_head_coach_who_has_the_games() {
    let mut w = fresh();
    let s = w.nfl_season.clone().unwrap();
    let t = (0..w.nfl.len()).find(|&t| s.active[t] && w.nfl[t].head_coach.is_some()).unwrap();
    let head = w.nfl[t].head_coach;
    w.start_career_as(&you(), Start::Assistant(Job::Nfl(t), crate::world::coach::Role::OffensiveCoordinator), 5);
    assert_eq!(w.nfl[t].head_coach, head);
    assert!(w.folk.takeover.is_none(), "an assistant's start is no head coach's arrival");
    assert!(w.seat_interim().is_none());
    assert_eq!(w.nfl_head(t), head);
}

/// An assistant's start is no head coach's arrival (`GAPS.md`, "An
/// assistant's career start runs a head coach's arrival"): a coordinator
/// hired on January 1 opens no coaching-change window, moves no player's
/// portal lean or trust, and gets none of the head coach's meetings or the
/// signees' calls; the head coach keeps his program.
#[test]
fn a_college_assistant_on_jan1_runs_no_head_coachs_arrival() {
    use crate::world::Stage;
    let mut w = fresh();
    let d0 = w.today;
    let p = (0..w.programs.len())
        .find(|&p| {
            w.programs[p].head_coach.is_some()
                && w.people.iter().any(|q| q.stage == Stage::College && q.college == Some(p) && q.cal.lean > 0.0)
                && w.people.iter().any(|q| q.cal.signed.is_some_and(|x| x.program == p && !x.walk_on))
        })
        .expect("a program with a head coach, players and December signees");
    let head = w.programs[p].head_coach;
    let late = w.late_windows.clone();
    let room = |w: &World| -> Vec<(u32, u32, u32, usize)> {
        w.people
            .iter()
            .filter(|q| q.stage == Stage::College && q.college == Some(p))
            .map(|q| (q.player.id, q.trust_in, q.trust.same_bits(), q.cal.lean_events.len()))
            .collect()
    };
    let before = room(&w);
    let scenes = w.folk.scenes.len();
    w.start_career_as(&you(), Start::Assistant(Job::College(p), crate::world::coach::Role::DefensiveCoordinator), 5);
    assert_eq!(w.programs[p].head_coach, head, "the head coach keeps his program");
    assert!(w.folk.takeover.is_none(), "no takeover file");
    assert!(w.folk.window.is_none(), "no coaching-change window for his players");
    assert_eq!(w.late_windows, late, "the program's own late window, if any, is left alone");
    assert_eq!(room(&w), before, "no lean pushed, their trust stays in their head coach");
    let arrival = |k: Kind| {
        matches!(
            k,
            Kind::TeamMeeting
                | Kind::HireReaction
                | Kind::PressIntro
                | Kind::BossFirst
                | Kind::Holdover
                | Kind::StaffReport
                | Kind::FlightRisks
                | Kind::SigneeRelease
        )
    };
    assert!(
        !w.folk.scenes[scenes..].iter().any(|s| arrival(s.kind)),
        "none of the head coach's meetings or signee calls"
    );
    assert!(w.folk.log.iter().any(|e| e.date == Some(d0) && e.text.contains("You joined the staff")));
    // The days ahead open nothing either.
    go_to(&mut w, d0.add(8));
    assert!(w.folk.window.is_none());
}

/// Every coach's games at each team, in the job he holds and the ones he
/// left.
fn games_at(w: &World) -> std::collections::HashMap<crate::world::coach::Employer, (u32, u32)> {
    let mut m = std::collections::HashMap::new();
    let mut add = |e, wins: u32, losses: u32| {
        let r: &mut (u32, u32) = m.entry(e).or_default();
        r.0 += wins;
        r.1 += losses;
    };
    for c in &w.coaches {
        if let Some(j) = c.job {
            add(j.employer, c.wins, c.losses);
        }
        for s in &c.history {
            add(s.employer, s.wins, s.losses);
        }
    }
    m
}

/// A whole season with head coaches suspended at every level, fired and
/// hired away (`world::led`): each team's games are on its coaches' records
/// once, no more and no fewer.
#[test]
fn every_game_of_a_season_is_on_one_coachs_record() {
    use crate::world::coach::Employer;
    use crate::world::infractions::association::Out;
    use crate::world::infractions::suspension::By;
    use crate::world::infractions::{self as inf, Channel, Forum, Org, Penalty};
    let mut w = fresh();
    let y = w.today.year();
    // Past this season's last game, before the next one's first.
    while w.today < Date::ymd(y, 8, 15) {
        w.advance_day();
    }
    let before = games_at(&w);
    let clubs: Vec<usize> = (0..w.nfl.len()).filter(|&t| w.nfl[t].head_coach.is_some()).step_by(4).collect();
    let schools: Vec<usize> =
        (0..w.high_schools.len()).filter(|&h| w.high_schools[h].coach.is_some()).step_by(5).collect();
    let programs: Vec<usize> =
        (0..w.programs.len()).filter(|&p| w.programs[p].head_coach.is_some()).step_by(9).collect();
    let heads = clubs.iter().map(|&t| w.nfl[t].head_coach).chain(schools.iter().map(|&h| w.high_schools[h].coach));
    let outs: Vec<Out> = heads
        .flatten()
        .map(|coach| Out { coach, from: Date::ymd(y, 9, 20), until: Date::ymd(y, 10, 20), games: 4, case: 0 })
        .collect();
    w.infractions.held.coaches.extend(outs);
    let season = w.dates.season;
    for &p in &programs {
        let forum = Forum::Rules(crate::calendar::infractions::Body::Ncaa);
        let mut c = inf::Case::new(&w, forum, Org::Program(p), Channel::Paper);
        c.ruled = true;
        c.penalties.push(Penalty::Suspension {
            program: p,
            season,
            interim: None,
            games: 6,
            coach: None,
            from: None,
            served: 0,
            by: By::Ruling,
        });
        w.infractions.cases.push(c);
    }
    // Saved and read again halfway, with men suspended.
    while w.today < Date::ymd(y, 10, 8) {
        w.advance_day();
    }
    assert!(w.led.iter().any(|x| x.out.is_some()));
    let f = std::env::temp_dir().join(format!("afm-led-season-{}.afmworld", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let mut w = crate::save::read_world(&f).unwrap();
    std::fs::remove_file(&f).ok();
    w.after_load();
    while w.today < Date::ymd(y + 1, 2, 1) {
        w.advance_day();
    }
    let after = games_at(&w);
    let led = |e: Employer| {
        let (a, b) = (after.get(&e).copied().unwrap_or_default(), before.get(&e).copied().unwrap_or_default());
        (a.0 - b.0, a.1 - b.1)
    };
    let mut wrong = Vec::new();
    let mut seen = [0; 3];
    for (t, club) in w.nfl.iter().enumerate() {
        let Some(s) = w.nfl_seasons.iter().rev().find(|s| s.team == t && s.year == y) else { continue };
        seen[0] += 1;
        if led(Employer::Nfl(t)) != (s.wins, s.losses) {
            wrong.push(format!("{}: {:?} of {}-{}", club.name, led(Employer::Nfl(t)), s.wins, s.losses));
        }
    }
    for (p, prog) in w.programs.iter().enumerate() {
        let Some(s) = prog.seasons.iter().rev().find(|s| s.year == y) else { continue };
        seen[1] += 1;
        if led(Employer::College(p)) != (s.wins + s.vacated, s.losses) {
            let kept = led(Employer::College(p));
            wrong.push(format!("{}: {kept:?} of {}-{}", prog.real_name, s.wins + s.vacated, s.losses));
        }
    }
    for (h, school) in w.high_schools.iter().enumerate() {
        let Some(s) = school.seasons.iter().rev().find(|s| s.year == y) else { continue };
        let e = Employer::HighSchool(h);
        seen[2] += 1;
        let kept = led(e);
        if kept != (s.wins, s.losses) {
            wrong.push(format!("school {h}: {kept:?} of {}-{}", s.wins, s.losses));
        }
    }
    println!("{seen:?} teams, {} entries, {} wrong", w.led.len(), wrong.len());
    assert!(wrong.is_empty(), "{} of {seen:?}: {:#?}", wrong.len(), &wrong[..wrong.len().min(40)]);
}
