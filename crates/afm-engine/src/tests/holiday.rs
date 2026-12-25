//! A holiday's own days: the huge dates its dialog lists for your team, the
//! morning it comes back for a game set on the way, and one played a stop at
//! a time.

use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::tests::legacy::seat;
use crate::world::big_days::{self, BigDay};
use crate::world::nfl_year::{NextRound, next_round};
use crate::world::rest::{OUT, Race};
use crate::world::schedule::GameKind;
use crate::world::{Back, World};

fn on(list: &[BigDay], d: Date) -> &BigDay {
    let rows: Vec<&BigDay> = list.iter().filter(|b| b.date == d).collect();
    assert_eq!(rows.len(), 1, "one row on {d:?}: {rows:?}");
    rows[0]
}

/// Your bowl, with everything else on your schedule played.
fn with_bowl(w: &mut World, d: Date) -> usize {
    let me = w.seat_college().unwrap();
    w.college = Some(crate::world::college::new_season(w));
    let cs = w.college.as_mut().unwrap();
    let mut g = cs.games.iter().find(|g| g.home == me || g.away == me).expect("a game of yours").clone();
    let opp = g.opponent(me);
    cs.games.retain(|g| g.home != me && g.away != me);
    (g.kind, g.date, g.played, g.name) = (GameKind::Bowl(0), d, None, None);
    cs.games.push(g);
    opp
}

/// A bowl of yours is on the list by name and brings the holiday back on its
/// morning, before it is played (it used to come back only once it was over,
/// and for a bowl outside the playoff not at all).
#[test]
fn a_holiday_is_back_on_the_morning_of_your_bowl() {
    let mut w = seat("college");
    // Past the year's first days, which set the season up.
    w.next_day();
    w.next_day();
    let day = w.today.add(4);
    let opp = with_bowl(&mut w, day);
    let list = big_days::ahead(&w, w.today.add(10));
    let row = on(&list, day);
    assert!(row.mine && !row.maybe, "{row:?}");
    assert!(row.text.contains(&format!("your team plays {}", w.program_name(opp))), "{row:?}");
    let until = w.today.add(10);
    let mut back = w.holiday_plan(until, &[], &mut |_| {});
    // A letter of the first week may bring you back sooner.
    for _ in 0..6 {
        if w.today >= day {
            break;
        }
        back = w.holiday_plan(until, &[], &mut |_| {});
    }
    let g = w.college.as_ref().unwrap().games.last().map(|g| (g.kind, g.date, g.played.is_some()));
    assert_eq!(back.day, day, "{back:?} {g:?}");
    assert!(back.why.iter().any(|x| x.contains("your team plays")), "{back:?}");
    let g = w.college.as_ref().unwrap().games.last().unwrap();
    assert!(g.date == day && g.played.is_none(), "before it is played");
}

/// Played a stop at a time, a holiday is the same holiday: the same day, the
/// same reason, the same world.
#[test]
fn a_holiday_played_a_stop_at_a_time_is_the_same_holiday() {
    let set = || {
        let mut w = seat("college");
        let me = w.seat_college().unwrap();
        let d = w.today.add(5);
        let line = Event::new(d, Level::College, Kind::Date, Loudness::Huge, "Your school's day.").program(me);
        w.calendar.post(line);
        w
    };
    let (mut a, mut b) = (set(), set());
    let until = a.today.add(8);
    let one = a.holiday_plan(until, &[], &mut |_| {});
    let mut h = b.holiday_start(until, &[]);
    let mut stops = 0;
    let two: Back = loop {
        assert!(h.holds(&b), "nothing else moved the clock");
        if let Some(back) = h.step(&mut b, &mut |_| {}) {
            break back;
        }
        stops += 1;
    };
    assert!(stops > 0, "it can be watched on the way");
    assert_eq!(one, two);
    assert_eq!((a.now(), a.played, a.calendar.events.len()), (b.now(), b.played, b.calendar.events.len()));
    b.next_day();
    assert!(!h.holds(&b), "a day played by something else ends it");
}

/// The NFL's rounds: before the field is set they are yours if you get
/// there, not at all once you are out of it; once set, your game by name on
/// its own day, a bye passes to the next round, and two top seeds waiting on
/// a bye are not yet in the Super Bowl.
#[test]
fn the_nfl_rounds_follow_your_place_in_the_field() {
    let mut w = seat("nfl");
    let t = w.seat.unwrap().nfl_team.unwrap();
    w.today = w.dates.wild_card.add(-10);
    let y = w.season_dates(w.season_of(w.today));
    let until = y.super_bowl.add(1);
    let n = w.nfl.len();
    w.nfl_season = Some(crate::world::nfl_year::new_season(&mut w));
    let s = w.nfl_season.as_mut().unwrap();
    assert_eq!(s.year, y.season, "this season's");
    s.booked = false;
    s.stretch.race = vec![Race { best: 1, worst: OUT, ..Race::default() }; n];
    let rounds = [y.wild_card, y.divisional, y.conference_title_games, y.super_bowl];
    let list = big_days::ahead(&w, until);
    for d in rounds {
        assert!(on(&list, d).maybe && !on(&list, d).mine, "{:?}", on(&list, d));
    }
    assert_eq!(on(&list, y.wild_card).last, y.wild_card.add(2), "its Monday night game too");
    // Out of it on the numbers.
    w.nfl_season.as_mut().unwrap().stretch.race[t].best = OUT;
    let list = big_days::ahead(&w, until);
    assert!(!list.iter().any(|b| rounds.contains(&b.date) && (b.maybe || b.mine)), "{list:?}");

    // The field: you the top seed, with the week off.
    let others: Vec<usize> = (0..n).filter(|&x| x != t).collect();
    let mine: Vec<usize> = [t].into_iter().chain(others[..6].iter().copied()).collect();
    let s = w.nfl_season.as_mut().unwrap();
    s.booked = true;
    s.round_games.clear();
    s.alive = [mine.clone(), others[6..13].to_vec()];
    assert_eq!(next_round(&w, t), Some(NextRound { round: 1, game: None }), "a bye, not the Super Bowl");
    assert_eq!(next_round(&w, others[20]), None, "not in the field");
    assert_eq!(next_round(&w, others[0]).unwrap().game.map(|g| g.1), Some(others[5]), "2 hosts 7");
    let list = big_days::ahead(&w, until);
    assert!(!on(&list, y.wild_card).maybe, "you don't play that weekend");
    assert!(on(&list, y.divisional).maybe);
    // The divisional round is known the night the first one ends.
    w.nfl_season.as_mut().unwrap().alive[0] = vec![t, others[0], others[1], others[2]];
    w.nfl_season.as_mut().unwrap().alive[1].truncate(4);
    w.today = y.divisional.add(-3);
    let (d, opp) = next_round(&w, t).unwrap().game.expect("set");
    assert!((d, opp) == (y.divisional, others[2]), "1 hosts the lowest seed left on Saturday");
    let list = big_days::ahead(&w, until);
    let row = on(&list, d);
    assert!(row.mine && row.text.contains(&w.nfl[opp].name.to_string()), "{row:?}");
    assert!(on(&list, y.super_bowl).maybe);
    // On that morning the holiday is back for it.
    w.today = d;
    assert!(big_days::morning(&w).iter().any(|x| x.contains("your team plays")), "{:?}", big_days::morning(&w));
    // One left on each side: the Super Bowl is yours.
    let s = w.nfl_season.as_mut().unwrap();
    s.alive = [vec![t], vec![others[9]]];
    assert_eq!(next_round(&w, t), Some(NextRound { round: 4, game: Some((y.super_bowl, others[9])) }));
    w.today = y.super_bowl.add(-5);
    assert!(on(&big_days::ahead(&w, until), y.super_bowl).mine);
}

/// A college coach's December: the title game and the playoff are his if his
/// team gets there, and a season not started yet is open to everyone; a team
/// whose postseason a ruling closed is told of none.
#[test]
fn a_college_team_sees_the_rounds_it_can_still_reach() {
    let mut w = seat("scholarship");
    let me = w.seat_college().unwrap();
    let y = w.season_dates(w.year);
    w.today = y.conference_championships.add(-120);
    let list = big_days::ahead(&w, y.title_game);
    for d in [y.cfp_quarterfinals.0, y.cfp_semifinals.0, y.title_game, y.bowl_season.0] {
        assert!(on(&list, d).maybe, "{:?}", on(&list, d));
    }
    assert!(!list.iter().any(|b| b.maybe && b.mine));
    w.college = Some(crate::world::college::new_season(&w));
    assert!(on(&big_days::ahead(&w, y.title_game), y.title_game).maybe, "with its season under way too");
    w.college.as_mut().unwrap().banned[me] = true;
    assert!(big_days::ahead(&w, y.title_game).iter().all(|b| !b.maybe), "a closed postseason");
}

/// A high school's state rounds, which no list named and no holiday came
/// back for: yours if you get there, and by name once your season's results
/// put you in the field.
#[test]
fn a_high_schools_state_rounds_are_on_the_list() {
    let mut w = seat("hs");
    let h = w.seat.unwrap().program.unwrap();
    w.hs_season = Some(crate::world::hs_year::new_season(&w));
    let st = &w.hs_season.as_ref().unwrap().states[w.high_schools[h].state];
    let (rounds, weeks) = (st.rounds.clone(), st.weeks.clone());
    w.today = weeks[0].add(-5);
    let list = big_days::ahead(&w, *rounds.last().unwrap());
    for &d in &rounds {
        assert!(on(&list, d).maybe, "{:?}", on(&list, d));
    }
    assert!(on(&list, *rounds.last().unwrap()).text.contains("the state playoffs' final"));
}
