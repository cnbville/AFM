//! "Finish the day" after your game names what it skips (lane T5) as far as
//! it plays: to the morning after at 8 AM on your clock (J22).

use super::legacy::seat;
use crate::calendar::zone;
use crate::world::folk::press;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::{college, decisions};

/// A 7:30 PM kickoff out West ends after 1 AM Eastern, so the podium misses
/// the night's sweep and the office hour takes it the next morning, after 5
/// AM on your clock but before the morning after (Pacific and Mountain).
#[test]
fn a_late_games_press_conference_is_named_before_the_day_is_finished() {
    // (state, the kickoff, 7:30 PM there, on Eastern clocks).
    for (state, kickoff) in [("CA", (22, 30)), ("CO", (21, 30))] {
        let mut w = seat("scholarship");
        let p = w.seat.and_then(|s| s.program).unwrap();
        w.programs[p].state = w.states.iter().position(|s| s.code == state).unwrap();
        let mut season = college::new_season(&w);
        let game = season.games.iter_mut().find(|g| g.involves(p)).expect("a game of yours");
        game.kickoff = kickoff;
        let day = game.date;
        w.college = Some(season);
        w.today = day;
        w.folk.mine.since = Some(day.add(-60));
        press::podium(&mut w, day);
        // The final whistle.
        let (_, whistle) = w.seat_game_window(day).expect("your game");
        w.played = zone::day_minute(day, whistle).expect("the same world day") + 1;
        let named = decisions::tonight(&w);
        assert!(named.iter().any(|x| x.kind == "A press conference"), "{state}: {named:?}");
    }
}

/// The morning after plays through the office hour out West, which hands on
/// a meeting whose hour has passed. One made that same morning (a
/// coordinator's case at 7 AM) is still yours: you haven't stood anywhere
/// since it was made, so it could not be named either.
#[test]
fn the_morning_after_keeps_the_meeting_it_made() {
    let mut w = seat("scholarship");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.programs[p].state = w.states.iter().position(|s| s.code == "CO").unwrap();
    // Just past the first stop, 5 AM in Colorado, as `next_day` leaves it.
    w.played = w.seat_zone().stops(w.today)[0] + 1;
    let mut s = Scene::new(Kind::StaffMeeting, w.today, "Staff meeting: your OC wants a change");
    s.place = "The staff room, 7 AM".into();
    let id = scene::add(&mut w, s);
    w.on_to_morning_after();
    let s = w.folk.scenes.iter().find(|s| s.id == id).expect("the meeting");
    assert!(!s.done, "handed to {:?}", s.handed);
}
