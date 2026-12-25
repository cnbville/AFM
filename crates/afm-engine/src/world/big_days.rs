//! Huge moments and whose they are (the seed 402 sanity check, lane T3).
//!
//! Holiday mode used to come back for any calendar line marked huge,
//! whoever's day it was: another level's title game, the NFL playoffs and
//! the draft for a college coach (38 returns in a run, 47 of them with no
//! reason). A huge moment is yours when it is about your team (your game,
//! your club's or school's event, a game that names you as a side) or a
//! day at your own level that belongs to everyone there (the draft and the
//! cutdown for an NFL coach). The rest are other people's big days: they
//! don't bring a holiday back (unless you switch one on in the holiday
//! dialog) and they come in the recap of what you missed.
//!
//! `ahead` is the dialog's list: every huge date a holiday would pass, from
//! the calendar's own lines and the year's fixed dates.

use super::World;
use super::desk::Also;
use crate::calendar::{Date, Event, Kind, Level, Link, Loudness, Moment};

/// Whether a huge moment is yours. With no seat everything is (the tools).
pub fn yours(seat: Option<super::Seat>, e: &Event) -> bool {
    let Some(s) = seat else { return true };
    // Lines the calendar writes for your own school or career.
    if matches!(e.rule, "Your school" | "Your career") {
        return true;
    }
    let own_team = e.nfl_team.is_some() && e.nfl_team == s.nfl_team;
    let own_school = e.program.is_some() && e.program == s.college();
    if own_team || own_school {
        return true;
    }
    // A game names both sides in its links, though the event is tagged with
    // one of them.
    let named = e.refs.iter().any(|r| match r.to {
        Link::Club(t) => s.nfl_team == Some(t as usize),
        Link::Program(p) => s.level == Level::College && s.program == Some(p as usize),
        _ => false,
    });
    if named {
        return true;
    }
    // About another team, or a game between others.
    if e.nfl_team.is_some() || e.program.is_some() || e.kind == Kind::Game {
        return false;
    }
    e.level == s.level
}

/// The huge moments between two stops that are not yours: the recap's "Big
/// days elsewhere" (other teams' and levels' title games, the NFL's
/// playoffs, the draft for a college coach). Oldest first.
pub fn elsewhere(w: &World, from: Moment, to: Moment) -> Vec<Also> {
    let mut rows: Vec<Also> = w
        .calendar
        .between(from, to)
        .into_iter()
        .filter(|e| e.loud == Loudness::Huge && !yours(w.seat, e))
        .map(|e| Also {
            kind: "elsewhere".into(),
            at: e.when,
            text: e.text.clone(),
            refs: e.refs.clone(),
            program: e.program,
            nfl_team: e.nfl_team,
            note: String::new(),
        })
        .collect();
    rows.sort_by_key(|r| r.at);
    rows
}

/// One huge date a holiday would pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigDay {
    pub date: Date,
    pub text: String,
    /// It is yours: the holiday comes back for it unless you switch it off.
    pub mine: bool,
}

/// Every huge date after today, up to and including `until`: the lines the
/// calendar already holds (the draft, the Super Bowl), the year's fixed days
/// (cutdown, the trade deadline, the playoff rounds, conference title day,
/// the College Football Playoff) and your own team's scheduled games that
/// carry stakes, and your boss's meetings. Oldest first, one line a day and
/// text.
pub fn ahead(w: &World, until: Date) -> Vec<BigDay> {
    let seat = w.seat;
    let mut out: Vec<BigDay> = Vec::new();
    let mut put = |date: Date, text: String, mine: bool| {
        if date > w.today && date <= until && !out.iter().any(|b| b.date == date && b.text == text) {
            out.push(BigDay { date, text, mine });
        }
    };
    // What the calendar already holds.
    let mut d = w.today.add(1);
    while d <= until {
        for e in w.calendar.on(d).iter().filter(|e| e.loud == Loudness::Huge && !e.regular) {
            put(d, super::folk::plain(&e.text), yours(seat, e));
        }
        d = d.add(1);
    }
    let nfl = seat.is_some_and(|s| s.level == Level::Nfl);
    let college = seat.is_some_and(|s| s.level == Level::College);
    let in_field = |round: u32| {
        let (Some(t), Some(s)) = (seat.and_then(|s| s.nfl_team), w.nfl_season.as_ref()) else { return false };
        s.seed.get(t).is_some_and(Option::is_some) && s.out_round.get(t).is_some_and(|&o| o == 0 || o >= round)
    };
    // The year's fixed days, this football year's and the next one's.
    for s in [w.season_of(w.today), w.season_of(w.today) + 1] {
        let y = w.season_dates(s);
        put(y.cutdown.date, "NFL cutdown day: rosters go to the limit.".into(), nfl);
        put(y.trade_deadline.date, "The NFL trade deadline.".into(), nfl);
        put(y.wild_card, "The NFL playoffs open with wild card weekend.".into(), in_field(1));
        put(y.divisional, "The NFL's divisional round.".into(), in_field(2));
        put(y.conference_title_games, "The NFL's conference title games.".into(), in_field(3));
        // A college team plays in the postseason only if its games say so.
        let plays = |from: Date, to: Date| {
            college
                && w.college.as_ref().is_some_and(|c| {
                    c.games.iter().any(|g| {
                        g.kind != super::schedule::GameKind::Regular
                            && g.date >= from
                            && g.date <= to
                            && w.seat_college().is_some_and(|p| p == g.home || p == g.away)
                    })
                })
        };
        let c = y.conference_championships;
        put(c, "Conference championship day.".into(), plays(c, c));
        let mut rounds = vec![("The College Football Playoff's first round.", y.cfp_first_round)];
        if w.rules.cfb_postseason == crate::calendar::CfbPostseason::TwentyFourTeam {
            rounds.push(("The College Football Playoff's second round.", y.cfp_second_round));
        }
        for (text, (a, b)) in rounds.into_iter().chain([
            ("The College Football Playoff's quarterfinals.", y.cfp_quarterfinals),
            ("The College Football Playoff's semifinals.", y.cfp_semifinals),
        ]) {
            put(a, text.into(), plays(a, b));
        }
        put(y.title_game, "The national title game.".into(), plays(y.title_game, y.title_game));
    }
    // Your own team's games with stakes (huge for a side, or for everyone).
    if let (true, Some(c), Some(me)) = (college, w.college.as_ref(), seat.and_then(|s| s.college())) {
        for g in c.games.iter().filter(|g| g.played.is_none() && g.date > w.today && g.date <= until) {
            let side = if g.home == me {
                0
            } else if g.away == me {
                1
            } else {
                continue;
            };
            if g.huge_for[side] || g.loud == Loudness::Huge {
                let (a, b) = (&w.programs[g.home].real_name, &w.programs[g.away].real_name);
                put(g.date, format!("{a} play {b}, a game with a lot on it for you."), true);
            }
        }
    }
    // Your boss's meetings, which are filed only the day before: missing one
    // costs you with him.
    let meetings = super::folk::boss::ahead(w, until);
    if let (false, Some(team)) = (meetings.is_empty(), super::folk::Team::run(w)) {
        let boss = crate::text::lower(&super::folk::boss::boss(w, team).title);
        for (date, title, stops) in meetings {
            put(date, format!("{title}, a meeting with your {boss}."), stops);
        }
    }
    out.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.text.cmp(&b.text)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Seat;

    fn nfl_seat() -> Seat {
        Seat { level: Level::Nfl, nfl_team: Some(3), program: None, other: None }
    }

    fn college_seat() -> Seat {
        Seat { level: Level::College, nfl_team: None, program: Some(7), other: None }
    }

    fn event(level: Level, kind: Kind) -> Event {
        Event::new(Date(100), level, kind, Loudness::Huge, "text".to_string())
    }

    /// The finding's list: a college coach's holiday no longer stops for the
    /// NFL's big days, the title games of others or conference title day
    /// when he is not in it; it stops for his own team's.
    #[test]
    fn a_huge_moment_is_yours_only_when_it_is() {
        let col = Some(college_seat());
        let nfl = Some(nfl_seat());
        // Another level's draft and Super Bowl.
        assert!(!yours(col, &event(Level::Nfl, Kind::Date)));
        assert!(!yours(col, &event(Level::Nfl, Kind::Game)));
        // The same day at your own level.
        assert!(yours(nfl, &event(Level::Nfl, Kind::Date)));
        assert!(yours(nfl, &event(Level::Nfl, Kind::Deadline)));
        // A title game of two other schools at your level.
        assert!(!yours(col, &event(Level::College, Kind::Game).program(9)));
        // Your own team's, as the winner and as the loser (named in links).
        assert!(yours(col, &event(Level::College, Kind::Game).program(7)));
        assert!(yours(col, &event(Level::College, Kind::Game).program(9).school_link(7, "text")));
        assert!(yours(nfl, &event(Level::Nfl, Kind::Game).team(3)));
        assert!(!yours(nfl, &event(Level::Nfl, Kind::Game).team(4)));
        assert!(yours(nfl, &event(Level::Nfl, Kind::Game).team(4).club_link(3, "text")));
        // Another club's story at your level (a relocation vote).
        assert!(!yours(nfl, &event(Level::Nfl, Kind::News).team(4)));
        // No seat (the tools): everything.
        assert!(yours(None, &event(Level::Nfl, Kind::Game)));
    }
}
