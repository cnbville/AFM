//! While you're suspended your acting head coach has the duties you're
//! barred from.

use super::legacy::seat;
use crate::calendar::Date;
use crate::world::folk::press;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::infractions::association::Out;
use crate::world::infractions::sitting;
use crate::world::infractions::suspension::By;
use crate::world::infractions::{self as inf, Channel, Forum, Org, Penalty};
use crate::world::{World, college};

/// Your next game's day in a season under way, with you in the job long
/// enough for the press, suspended for `games` of them.
fn suspended(games: u8) -> (World, Vec<Date>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let mut cs = college::new_season(&w);
    cs.started = true;
    let mut days: Vec<Date> = cs.games.iter().filter(|g| g.involves(p)).map(|g| g.date).collect();
    days.sort_unstable();
    w.college = Some(cs);
    w.folk.mine.since = Some(days[0].add(-60));
    let me = w.career.as_ref().unwrap().coach;
    let forum = Forum::Rules(crate::calendar::infractions::Body::Ncaa);
    let mut c = inf::Case::new(&w, forum, Org::Program(p), Channel::Paper);
    c.ruled = true;
    c.penalties.push(Penalty::Suspension {
        program: p,
        season: w.dates.season,
        interim: None,
        games,
        coach: Some(me),
        from: None,
        served: 0,
        by: By::Ruling,
    });
    w.infractions.cases.push(c);
    (w, days)
}

fn pressers(w: &World) -> Vec<&str> {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Press && !s.done).map(|s| s.title.as_str()).collect()
}

#[test]
fn a_suspended_head_coach_gets_no_postgame_press_conference() {
    let (mut w, days) = suspended(1);
    w.today = days[0];
    crate::world::folk::backchannel::day(&mut w, days[0]);
    press::podium(&mut w, days[0]);
    scene::cover(&mut w);
    assert_eq!(pressers(&w), Vec::<&str>::new(), "the man on your sideline meets the press");
}

fn filed(w: &mut World, kind: Kind, title: &str) -> u32 {
    let mut s = Scene::new(kind, w.today, title);
    s.stops = true;
    scene::add(w, s)
}

fn get(w: &World, id: u32) -> Scene {
    w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone()
}

/// The world on day `d`, the man on your sideline seated, your press
/// conference and what was on your calendar dealt with.
fn on(w: &mut World, d: Date) {
    w.today = d;
    crate::world::folk::backchannel::day(w, d);
}

#[test]
fn a_one_game_suspension_takes_game_day_and_leaves_the_week() {
    let (mut w, days) = suspended(1);
    // The practice week before it is still his (the NCAA's ban starts at
    // 12:01 a.m. on game day).
    on(&mut w, days[0].add(-2));
    assert!(!sitting::barred(&w, w.today));
    let booster = filed(&mut w, Kind::Booster, "A booster's lunch");
    scene::cover(&mut w);
    assert!(!get(&w, booster).done, "his week is his own");
    on(&mut w, days[0]);
    assert!(sitting::barred(&w, days[0]) && !sitting::barred(&w, days[0].add(1)));
    let boss = filed(&mut w, Kind::BossMeeting, "You asked for a meeting");
    let trainer = filed(&mut w, Kind::Trainer, "The trainer's report");
    let parents = filed(&mut w, Kind::Parents, "Parents at the door");
    scene::cover(&mut w);
    let p = get(&w, parents);
    let by = p.handed.expect("your acting head coach has it");
    assert!(p.done && by.ends_with("your acting head coach"), "{by}");
    assert!(get(&w, trainer).done);
    assert!(!get(&w, boss).done, "an athletic director is neither staff nor a player");
    assert!(
        crate::world::scouting::film::time::can_watch(&w, crate::world::scouting::film::session::Mode::Quick).is_err()
    );
}

#[test]
fn a_two_game_suspension_takes_the_days_between_too() {
    let (mut w, days) = suspended(2);
    let between = days[0].add(3);
    on(&mut w, between);
    assert!(between < days[1] && sitting::barred(&w, between));
    let sit = filed(&mut w, Kind::Sitdown, "A sit-down with an assistant");
    scene::cover(&mut w);
    let s = get(&w, sit);
    assert!(!s.done && s.date == days[1].add(1), "it waits until he is back: {:?}", s.date);
    // No weekly press conference of his on any day between.
    for k in 1..7 {
        press::day(&mut w, days[0].add(k));
    }
    assert_eq!(pressers(&w), Vec::<&str>::new());
    assert!(!sitting::barred(&w, days[1].add(1)));
}

#[test]
fn a_conferences_suspension_takes_only_the_games() {
    let (mut w, days) = suspended(2);
    let Penalty::Suspension { by, .. } = &mut w.infractions.cases[0].penalties[0] else { unreachable!() };
    *by = By::Conference;
    on(&mut w, days[0].add(3));
    assert!(!sitting::barred(&w, w.today), "he runs practice");
    assert!(sitting::barred(&w, days[0]) && sitting::barred(&w, days[1]));
}

/// Your coach held off the job from today, `games` games, for 30 days.
fn held(w: &mut World, games: u8) {
    let me = w.career.as_ref().unwrap().coach;
    let (from, until) = (w.today, w.today.add(30));
    w.infractions.held.coaches.push(Out { coach: me, from, until, games, case: 0 });
}

#[test]
fn an_nfl_suspension_takes_the_whole_club() {
    let mut w = seat("nfl");
    w.nfl_season = Some(crate::world::nfl_year::new_season(&w));
    held(&mut w, 4);
    let boss = filed(&mut w, Kind::BossMeeting, "You asked for a meeting");
    let booster = filed(&mut w, Kind::Media, "A sit-down with a network");
    scene::cover(&mut w);
    let b = get(&w, boss);
    assert!(!b.done && b.date == w.today.add(30), "the owner waits too: {:?}", b.date);
    assert!(get(&w, booster).done);
}

#[test]
fn a_high_school_suspension_of_a_few_games_leaves_practice() {
    let mut w = seat("hs");
    held(&mut w, 2);
    assert!(!sitting::barred(&w, w.today), "no game today: practice is his");
    w.infractions.held.coaches.clear();
    held(&mut w, 10);
    assert!(sitting::barred(&w, w.today), "a year takes everything");
}

#[test]
fn you_cant_start_a_talk_you_are_barred_from_and_are_told_when_you_can() {
    let (mut w, days) = suspended(2);
    on(&mut w, days[0].add(3));
    let why = scene::can_hold(&w, Kind::OneOnOne).unwrap_err();
    let back = crate::calendar::date_text(days[1].add(1));
    assert!(why.starts_with("You're suspended.") && why.contains(&back), "{why}");
    assert!(scene::can_hold(&w, Kind::RecruitCall).is_err() && scene::can_hold(&w, Kind::Sitdown).is_err());
    assert!(scene::can_hold(&w, Kind::Family).is_ok() && scene::can_hold(&w, Kind::BossMeeting).is_ok());
    on(&mut w, days[1].add(1));
    assert!(scene::can_hold(&w, Kind::OneOnOne).is_ok());
}

#[test]
fn a_game_day_ban_leaves_the_week_for_talks() {
    let (mut w, days) = suspended(1);
    on(&mut w, days[0].add(-2));
    assert!(scene::can_hold(&w, Kind::OneOnOne).is_ok());
    on(&mut w, days[0]);
    assert!(scene::can_hold(&w, Kind::OneOnOne).is_err());
}

#[test]
fn your_staff_has_your_duties_and_your_moves_wait_while_you_are_barred() {
    use crate::world::front_office::{Duty, Owner};
    let mut w = seat("nfl");
    w.nfl_season = Some(crate::world::nfl_year::new_season(&w));
    w.front_office.set_owner(Duty::Trades, Owner::You);
    held(&mut w, 4);
    assert_eq!(w.duty_owner(Duty::Trades), Owner::Staff);
    assert_eq!(w.duty_owner(Duty::Nil), Owner::You, "NIL is never your staff's");
    let why = scene::can_move(&w).unwrap_err();
    let back = crate::calendar::date_text(w.today.add(30));
    assert!(why.starts_with("You're suspended.") && why.contains(&back), "{why}");
    w.infractions.held.coaches.clear();
    assert_eq!(w.duty_owner(Duty::Trades), Owner::You);
    assert!(scene::can_move(&w).is_ok());
}

#[test]
fn a_game_day_ban_hands_nothing_over() {
    use crate::world::front_office::{Duty, Owner};
    let (mut w, days) = suspended(1);
    on(&mut w, days[0]);
    w.front_office.set_owner(Duty::Cutdown, Owner::You);
    assert_eq!(w.duty_owner(Duty::Cutdown), Owner::You);
    assert!(scene::can_move(&w).is_err(), "no moves on the day he is barred");
}

#[test]
fn a_trade_call_is_answered_for_you_before_it_runs_out() {
    let mut w = seat("nfl");
    w.nfl_season = Some(crate::world::nfl_year::new_season(&w));
    let me = crate::world::front_office::club(&w).unwrap();
    let i = w.clubs[me].roster[0];
    let player = w.people[i].player.id;
    let (date, until) = (w.today, w.today);
    let buyer = (me + 1) % w.clubs.len();
    w.front_office.trades.calls.push(crate::world::front_office::deals::Call {
        date,
        until,
        buyer,
        player,
        picks: Vec::new(),
        answered: false,
        declined: false,
    });
    held(&mut w, 4);
    crate::world::front_office::day(&mut w, date);
    assert!(w.front_office.trades.calls[0].answered, "answered, not left to run out");
    assert_eq!(w.clubs[me].roster.iter().filter(|&&x| x == i).count(), 1, "nothing offered, so no trade");
}

/// A game day's morning: your own college coaching, with a schedule and a
/// stand-in only where the ban holds (the sideline is read at dawn).
fn dawn(w: &mut World, d: Date) {
    w.today = d;
    crate::world::infractions::suspension::seat(w);
}

#[test]
fn the_week_before_a_suspension_is_still_yours() {
    let (mut w, days) = suspended(1);
    let p = w.seat.and_then(|s| s.program).unwrap();
    for back in [6, 4, 2, 1] {
        dawn(&mut w, days[0].add(-back));
        assert_eq!(w.programs[p].sideline, None, "{back} days out");
        assert_eq!(w.seat_acting(), None, "{back} days out: your chart and your plan");
        assert_eq!(w.seat_interim(), None);
        assert!(w.seat_kickoff(days[0]).is_none(), "but that game is not yours");
        assert!(sitting::yours(&w)[0].interim.is_some(), "who will have it is named");
    }
    dawn(&mut w, days[0]);
    assert!(w.programs[p].sideline.is_some());
    assert_eq!(w.seat_acting(), w.programs[p].sideline, "he has the team");
    assert_eq!(w.seat_interim(), None, "he is no interim hire");
    assert!(w.seat_setup_today().is_none() && sitting::off_the_sideline(&w));
    // The game is played and sat: the next morning it is all yours.
    crate::world::infractions::suspension::played(&mut w, &[p]);
    dawn(&mut w, days[0].add(1));
    assert_eq!((w.programs[p].sideline, w.seat_acting()), (None, None));
}

/// A conference's takes the games alone: between them the team is yours.
#[test]
fn a_conference_suspension_leaves_the_days_between() {
    let (mut w, days) = suspended(2);
    let p = w.seat.and_then(|s| s.program).unwrap();
    let Some(Penalty::Suspension { by, .. }) = w.infractions.cases.last_mut().unwrap().penalties.last_mut() else {
        panic!("a suspension")
    };
    *by = By::Conference;
    dawn(&mut w, days[0]);
    assert!(w.seat_acting().is_some());
    dawn(&mut w, days[0].add(2));
    assert_eq!((w.programs[p].sideline, w.seat_acting()), (None, None));
    dawn(&mut w, days[1]);
    assert!(w.seat_acting().is_some() && w.seat_interim().is_none());
}

/// An NCAA suspension of two games holds the days between, and the stand-in
/// is still no interim hire.
#[test]
fn the_days_between_two_games_are_his_and_no_interim_card() {
    let (mut w, days) = suspended(2);
    dawn(&mut w, days[0].add(2));
    assert!(w.seat_acting().is_some(), "barred between the two");
    assert_eq!(w.seat_interim(), None, "no interim card");
    let p = w.seat.and_then(|s| s.program).unwrap();
    assert_eq!(crate::world::infractions::suspension::interim_hire(&w, p), None);
}
