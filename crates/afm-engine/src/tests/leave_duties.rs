//! On your doctor's orders your acting head coach has the duties of the
//! job: he meets the press, and you lose nobody's trust for being home.

use super::legacy::seat;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, press, you};
use crate::world::{World, college};

/// Your next game's day, with you in the job long enough for the press.
fn game_day(w: &mut World) -> crate::calendar::Date {
    let p = w.seat.and_then(|s| s.program).unwrap();
    let mut season = college::new_season(w);
    let game = season.games.iter_mut().find(|g| g.involves(p)).expect("a game of yours");
    let day = game.date;
    w.college = Some(season);
    w.folk.mine.since = Some(day.add(-60));
    day
}

fn pressers(w: &World) -> Vec<&str> {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Press && !s.done).map(|s| s.title.as_str()).collect()
}

#[test]
fn a_head_coach_on_leave_gets_no_press_conference() {
    let mut w = seat("college");
    let day = game_day(&mut w);
    w.today = day.add(-1);
    you::episode(&mut w, day.add(-1), 0);
    w.today = day;
    press::podium(&mut w, day);
    // The end of the clock's step: what was still open goes to your staff.
    scene::cover(&mut w);
    assert_eq!(pressers(&w), Vec::<&str>::new(), "your staff's best man meets the press");
    let before: Vec<_> =
        press::reporters(&w, Team::seat(&w).unwrap()).iter().map(|r| w.folk.mine.trust_of(r.key())).collect();
    scene::day(&mut w, day.add(1));
    let after: Vec<_> =
        press::reporters(&w, Team::seat(&w).unwrap()).iter().map(|r| w.folk.mine.trust_of(r.key())).collect();
    assert_eq!(before, after, "no trust lost for being home sick");
}

/// What you lose by a meeting your staff takes: the beat's trust in you.
fn beat(w: &World) -> Vec<Option<f32>> {
    let team = Team::seat(w).unwrap();
    press::reporters(w, team).iter().map(|r| w.folk.mine.trust_of(r.key())).collect()
}

fn filed(w: &mut World, kind: Kind, title: &str) -> u32 {
    let mut s = Scene::new(kind, w.today, title);
    s.stops = true;
    scene::add(w, s)
}

#[test]
fn what_was_on_your_calendar_goes_to_your_acting_head_coach() {
    let mut w = seat("college");
    let day = game_day(&mut w);
    w.today = day.add(-3);
    let presser = filed(&mut w, Kind::Press, "Monday press availability");
    let booster = filed(&mut w, Kind::Booster, "A booster in the locker room");
    let boss = filed(&mut w, Kind::BossMeeting, "You asked for a meeting");
    let home = filed(&mut w, Kind::Family, "At home");
    let trust = beat(&w);
    you::episode(&mut w, day.add(-3), 0);
    let back = you::out_now(&w).unwrap().back;
    scene::cover(&mut w);
    let get = |w: &World, id| w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone();
    let p = get(&w, presser);
    let by = p.handed.expect("your acting head coach has it");
    assert!(p.done && by.ends_with("your acting head coach"), "{by}");
    assert_eq!(p.outcome, [format!("{by} met the press.")]);
    assert!(get(&w, booster).done);
    assert_eq!(beat(&w), trust, "no trust lost for being home sick");
    let b = get(&w, boss);
    assert!(!b.done && b.date == back, "your boss waits for you: {:?}", b.date);
    assert!(!get(&w, home).done, "your home stays yours");
}

#[test]
fn on_leave_you_start_only_what_stays_yours() {
    let mut w = seat("college");
    let day = game_day(&mut w);
    w.today = day.add(-1);
    you::episode(&mut w, day.add(-1), 0);
    let why = scene::can_hold(&w, Kind::OneOnOne).unwrap_err();
    assert!(why.starts_with("You're home on your doctor's orders."), "{why}");
    assert!(scene::can_hold(&w, Kind::Sitdown).is_ok() && scene::can_hold(&w, Kind::Negotiation).is_ok());
}
