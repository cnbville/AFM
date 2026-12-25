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
//! the calendar's own lines, the year's fixed dates, your team's own
//! postseason games at every level (`own_games`) and the playoff rounds it
//! can still reach (`reach`): their dates are known, whether you play isn't,
//! so the holiday comes back only if you do. `morning` is the holiday's own
//! read of a new day: what of yours falls on it, known only once the day is
//! here (a bowl picked while you were away, a round your team won its way
//! into).

use super::desk::Also;
use super::folk::standing::BOWL_WINS;
use super::schedule::GameKind;
use super::{Division, World, college, league_rules, nfl_year, plans, postseason, pro, rest};
use crate::calendar::{CfbPostseason, Date, Event, Kind, Level, Link, Loudness, Moment, YearDates};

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

/// One huge date a holiday would pass: one row a date, whatever falls on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigDay {
    pub date: Date,
    pub text: String,
    /// It is yours: the holiday comes back for it unless you switch it off.
    pub mine: bool,
    /// Yours only if your team gets there: the holiday comes back on the
    /// morning of your game, and passes when there is none, unless you
    /// switch it off.
    pub maybe: bool,
    /// The last day it can fall on (a round played over a weekend).
    pub last: Date,
}

/// Whose a row is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Whose {
    Yours,
    /// Yours if your team gets there.
    Maybe,
    Others,
}

/// The dialog's rows as they are gathered, one a date.
struct Rows {
    after: Date,
    until: Date,
    out: Vec<BigDay>,
}

impl Rows {
    fn put(&mut self, date: Date, text: String, whose: Whose) {
        if date <= self.after || date > self.until {
            return;
        }
        let (mine, maybe) = (whose == Whose::Yours, whose == Whose::Maybe);
        let Some(b) = self.out.iter_mut().find(|b| b.date == date) else {
            self.out.push(BigDay { date, text, mine, maybe, last: date });
            return;
        };
        if !b.text.contains(&text) {
            // Yours is said first.
            b.text = if mine && !b.mine { format!("{text} {}", b.text) } else { format!("{} {text}", b.text) };
        }
        b.mine |= mine;
        b.maybe = !b.mine && (b.maybe || maybe);
    }

    /// A round your team can still reach, on its first day still ahead.
    fn reach(&mut self, r: Reach) {
        // One under way as you leave is still ahead on its later days.
        let from = r.from.max(self.after.add(1));
        if from > r.to || from > self.until {
            return;
        }
        self.put(from, r.text, Whose::Maybe);
        if let Some(b) = self.out.iter_mut().find(|b| b.date == from) {
            b.last = b.last.max(r.to);
        }
    }
}

/// A postseason round your team can still reach: its days and its words, the
/// fixed day's own where it has one, so its row says it once.
struct Reach {
    from: Date,
    to: Date,
    text: String,
}

/// Every huge date after today, up to and including `until`: the lines the
/// calendar already holds (the draft, the Super Bowl), the year's fixed days
/// (cutdown, the trade deadline, the playoff rounds, conference title day,
/// the College Football Playoff), your own team's scheduled games that carry
/// stakes, its postseason games once they are set, the rounds it can still
/// reach, and your boss's meetings. Oldest first, one row a date.
pub fn ahead(w: &World, until: Date) -> Vec<BigDay> {
    let seat = w.seat;
    let mut rows = Rows { after: w.today, until, out: Vec::new() };
    let whose = |mine: bool| if mine { Whose::Yours } else { Whose::Others };
    // What the calendar already holds.
    let mut d = w.today.add(1);
    while d <= until {
        for e in w.calendar.on(d).iter().filter(|e| e.loud == Loudness::Huge && !e.regular) {
            rows.put(d, super::folk::plain(&e.text), whose(yours(seat, e)));
        }
        d = d.add(1);
    }
    let nfl = seat.is_some_and(|s| s.level == Level::Nfl);
    let seasons = w.season_of(w.today)..=w.season_of(until);
    // The fixed days of every football year the span touches.
    for s in seasons.clone() {
        let y = w.season_dates(s);
        rows.put(y.cutdown.date, CUTDOWN.into(), whose(nfl));
        rows.put(y.trade_deadline.date, DEADLINE.into(), whose(nfl));
        rows.put(y.wild_card, WILD_CARD.into(), Whose::Others);
        rows.put(y.divisional, DIVISIONAL.into(), Whose::Others);
        rows.put(y.conference_title_games, NFL_TITLES.into(), Whose::Others);
        rows.put(y.conference_championships, LEAGUE_TITLES.into(), Whose::Others);
        for (text, (a, _)) in cfp_rounds(w, &y) {
            rows.put(a, text.into(), Whose::Others);
        }
        rows.put(y.title_game, NATIONAL_TITLE.into(), Whose::Others);
    }
    for (d, text) in stake_games(w).into_iter().chain(own_games(w)) {
        rows.put(d, text, Whose::Yours);
    }
    for s in seasons {
        for r in reach(w, s) {
            rows.reach(r);
        }
    }
    // Your boss's meetings, which are filed only the day before: missing one
    // costs you with him.
    let meetings = super::folk::boss::ahead(w, until);
    if let (false, Some(team)) = (meetings.is_empty(), super::folk::Team::run(w)) {
        let boss = crate::text::lower(&super::folk::boss::boss(w, team).title);
        for (date, title, stops) in meetings {
            rows.put(date, format!("{title}, a meeting with your {boss}."), whose(stops));
        }
    }
    rows.out.sort_by_key(|b| b.date);
    rows.out
}

const CUTDOWN: &str = "NFL cutdown day: rosters go to the limit.";
const DEADLINE: &str = "The NFL trade deadline.";
const WILD_CARD: &str = "The NFL playoffs open with wild card weekend.";
const DIVISIONAL: &str = "The NFL's divisional round.";
const NFL_TITLES: &str = "The NFL's conference title games.";
const LEAGUE_TITLES: &str = "Conference championship day.";
const NATIONAL_TITLE: &str = "The national title game.";

/// The College Football Playoff's rounds before its title game, on a year's
/// dates.
fn cfp_rounds(w: &World, y: &YearDates) -> Vec<(&'static str, (Date, Date))> {
    let mut v = vec![("The College Football Playoff's first round.", y.cfp_first_round)];
    if w.rules.cfb_postseason == CfbPostseason::TwentyFourTeam {
        v.push(("The College Football Playoff's second round.", y.cfp_second_round));
    }
    v.push(("The College Football Playoff's quarterfinals.", y.cfp_quarterfinals));
    v.push(("The College Football Playoff's semifinals.", y.cfp_semifinals));
    v
}

/// What of yours falls on today, read on the day's first morning: your
/// team's postseason game, a game with a lot on it, a huge line of yours the
/// calendar holds for today, and for an NFL seat cutdown day and the trade
/// deadline. A holiday comes back for it before it happens, not after.
pub(crate) fn morning(w: &World) -> Vec<String> {
    let d = w.today;
    let mut out: Vec<String> =
        own_games(w).into_iter().chain(stake_games(w)).filter(|g| g.0 == d).map(|g| g.1).collect();
    let game = !out.is_empty();
    let lines = w.calendar.on(d);
    for e in lines.iter().filter(|e| e.loud == Loudness::Huge && yours(w.seat, e)) {
        // Your game is named above.
        if !(game && e.kind == Kind::Game) {
            out.push(super::folk::plain(&e.text));
        }
    }
    if w.seat.is_some_and(|s| s.level == Level::Nfl) {
        let y = w.season_dates(w.season_of(d));
        for (day, text) in [(y.cutdown.date, CUTDOWN), (y.trade_deadline.date, DEADLINE)] {
            if day == d {
                out.push(text.into());
            }
        }
    }
    out
}

/// Your college team's regular games with stakes still to play (huge for
/// your side, or for everyone).
fn stake_games(w: &World) -> Vec<(Date, String)> {
    let (Some(c), Some(me)) = (w.college.as_ref(), w.seat_college()) else { return Vec::new() };
    c.games
        .iter()
        .filter(|g| g.played.is_none() && g.kind == GameKind::Regular && g.involves(me) && g.date >= w.today)
        .filter(|g| g.huge_for[usize::from(g.away == me)] || g.loud == Loudness::Huge)
        .map(|g| {
            let opp = &w.programs[g.opponent(me)].real_name;
            (g.date, format!("Your team plays {opp}, a game with a lot on it for you."))
        })
        .collect()
}

/// Your team's postseason games already set and not played yet, at every
/// level: a league title game, a bowl, a playoff round, a title game.
fn own_games(w: &World) -> Vec<(Date, String)> {
    let Some((level, t)) = w.seat_team() else { return Vec::new() };
    let capital = |s: &str| s.chars().take(1).flat_map(char::to_uppercase).chain(s.chars().skip(1)).collect::<String>();
    let line = |name: &str, opp: String| format!("{}: your team plays {opp}.", capital(name));
    match level {
        Level::College => {
            let Some(cs) = w.college.as_ref() else { return Vec::new() };
            cs.games
                .iter()
                .filter(|g| g.played.is_none() && g.kind != GameKind::Regular && g.involves(t) && g.date >= w.today)
                .map(|g| {
                    let name = postseason::billing(w, cs, g).0.unwrap_or_else(|| "The bowl game".into());
                    (g.date, line(&name, w.program_name(g.opponent(t)).to_string()))
                })
                .collect()
        }
        Level::Nfl => {
            let Some(n) = nfl_year::next_round(w, t) else { return Vec::new() };
            let names =
                ["", "Wild card weekend", "The divisional round", "The conference title game", "The Super Bowl"];
            n.game.map(|(d, o)| (d, line(names[n.round as usize], w.nfl[o].name.to_string()))).into_iter().collect()
        }
        Level::HighSchool => {
            let name = |d: Date| hs_round(w, t, d).unwrap_or_else(|| "The state playoffs".into());
            if let Some((d, h, a)) = w.hs_playoff_next(t) {
                return vec![(d, line(&name(d), w.school_name(if h == t { a } else { h }).to_string()))];
            }
            // The field its results have it in, before the state draws the
            // bracket, or the round after one it has off.
            let next = hs_waits(w, t).then(|| w.hs_next_round(t)).flatten();
            next.map(|d| (d, format!("{}: your team is in the field.", name(d)))).into_iter().collect()
        }
        Level::Other => pro::other::seat_rounds(w)
            .into_iter()
            .filter_map(|r| Some((r.date, line(&r.name, plans::team_name(w, level, r.opp?)))))
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether a high school's regular season is over and its state's playoffs
/// are not: its next round can be read.
fn hs_waits(w: &World, h: usize) -> bool {
    let state = w.high_schools.get(h).map(|x| x.state);
    state
        .and_then(|s| w.hs_season.as_ref()?.states.get(s))
        .is_some_and(|st| !st.done && !st.rounds.is_empty() && st.weeks.iter().all(|&d| d < w.today))
}

/// A high school playoff day by its round's name.
fn hs_round(w: &World, h: usize, d: Date) -> Option<String> {
    let st = w.hs_season.as_ref()?.states.get(w.high_schools.get(h)?.state)?;
    let k = st.rounds.iter().position(|&x| x == d)?;
    Some(format!("the state playoffs' {}", postseason::round_word(st.rounds.len() - k, st.rounds.len())))
}

/// The postseason rounds of a season your team can still reach but isn't
/// set to play yet. A season that hasn't started is open to everyone.
fn reach(w: &World, season: i32) -> Vec<Reach> {
    let Some((level, t)) = w.seat_team() else { return Vec::new() };
    match level {
        Level::Nfl => reach_nfl(w, t, season),
        Level::College => reach_college(w, t, season),
        Level::HighSchool => reach_school(w, t, season),
        Level::Other if season == w.season_of(w.today) => pro::other::seat_rounds(w)
            .into_iter()
            .filter(|r| r.opp.is_none())
            .map(|r| Reach { from: r.date, to: r.date, text: format!("If your team gets there: {}.", r.name) })
            .collect(),
        _ => Vec::new(),
    }
}

fn reach_nfl(w: &World, t: usize, season: i32) -> Vec<Reach> {
    // The first round it can still play and isn't set for.
    let first = match w.nfl_season.as_ref().filter(|s| s.year == season) {
        Some(s) if s.champion.is_some() => return Vec::new(),
        Some(s) if s.booked => match nfl_year::next_round(w, t) {
            Some(n) => n.round + 1,
            None => return Vec::new(),
        },
        // Out of it on the numbers.
        Some(s) if s.stretch.race.get(t).is_some_and(|r| r.best == rest::OUT) => return Vec::new(),
        _ => 1,
    };
    let y = w.season_dates(season);
    let round = |from: Date, days: i32, text: &str| Reach { from, to: from.add(days), text: text.into() };
    let rounds = [
        round(y.wild_card, 2, WILD_CARD),
        round(y.divisional, 1, DIVISIONAL),
        round(y.conference_title_games, 0, NFL_TITLES),
        round(y.super_bowl, 0, "Super Bowl"),
    ];
    rounds.into_iter().skip(first as usize - 1).collect()
}

fn reach_college(w: &World, t: usize, season: i32) -> Vec<Reach> {
    let y = w.season_dates(season);
    let pr = &w.programs[t];
    let state = pr.division == Division::JUCO && crate::calendar::rules::cccaa_region(&pr.conference).is_some();
    let cs = w.college.as_ref().filter(|c| c.year == season);
    if cs.is_some_and(|c| c.finished || c.banned.get(t).copied().unwrap_or(false)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut add = |(from, to): (Date, Date), text: String| out.push(Reach { from, to, text });
    // Its league's title game, until the leagues' are set.
    let titles_set =
        cs.is_some_and(|c| c.games.iter().any(|g| g.kind == GameKind::ConferenceTitle && g.division == pr.division));
    let league = league_rules::leagues(w, pr.division).remove(&pr.conference);
    if !titles_set && league.is_some_and(|m| league_rules::race(w, &pr.conference, &m, season).game) {
        let c = y.conference_championships;
        add((c, c), LEAGUE_TITLES.into());
    }
    let rounds: Vec<(String, (Date, Date))> = match pr.division {
        Division::FBS => cfp_rounds(w, &y)
            .into_iter()
            .chain([(NATIONAL_TITLE, (y.title_game, y.title_game))])
            .map(|(text, days)| (text.to_string(), days))
            .collect(),
        d => {
            let days = college::division_rounds(&y, d, state);
            let n = days.len();
            let name = |k: usize| postseason::playoff_name(d, state, n - k, n, None);
            days.iter().enumerate().map(|(k, &x)| (format!("If your team gets there: {}.", name(k)), (x, x))).collect()
        }
    };
    // The playoff rounds from the first it can play and isn't set for: the
    // day the round it waits for is played, or the day after the round it
    // is set to play.
    let tomorrow = w.today.add(1);
    let drawn = cs.is_some_and(|c| c.brackets.iter().any(|b| b.division == pr.division && b.state == state));
    let first = match cs {
        Some(c) if drawn => postseason::alive(c, t).map(|_| {
            let set = c
                .games
                .iter()
                .filter(|g| g.involves(t) && g.played.is_none() && g.kind != GameKind::Regular)
                .map(|g| g.date)
                .max();
            match set {
                Some(d) => rounds.iter().find(|r| r.1.0 <= d && d <= r.1.1).map_or(d, |r| r.1.1).add(1),
                None => w.playoff_road(t).map_or(tomorrow, |r| r.date),
            }
        }),
        // Halfway through its season a team out of its division's race is
        // not told about the playoff.
        Some(c) if c.results.get(t).is_some_and(|r| r.games() >= 7) => {
            let race = match pr.division {
                Division::FBS => college::still_contending(c, t, w.rules.cfp_teams as usize),
                d => college::contends(c, d, t),
            };
            race.then_some(tomorrow)
        }
        _ => Some(tomorrow),
    };
    if let Some(first) = first {
        for (text, days) in rounds.into_iter().filter(|r| r.1.1 >= first) {
            add(days, text);
        }
    }
    // A bowl, until selection day picks them, for a team that has or can
    // still get the wins.
    let picked = cs.is_some_and(|c| {
        c.brackets.iter().any(|b| b.division == Division::FBS)
            || c.games.iter().any(|g| matches!(g.kind, GameKind::Bowl(_)))
    });
    let wins = cs.is_none_or(|c| {
        let left = c.games.iter().filter(|g| g.involves(t) && g.played.is_none()).count() as u32;
        c.results.get(t).is_none_or(|r| r.wins + left >= BOWL_WINS)
    });
    if pr.division == Division::FBS && !picked && wins {
        add(y.bowl_season, "Bowl season opens: a bowl if your team is picked.".into());
    }
    out
}

fn reach_school(w: &World, h: usize, season: i32) -> Vec<Reach> {
    let state = w.high_schools.get(h).map(|x| x.state);
    let Some((hs, s)) = w.hs_season.as_ref().zip(state) else { return Vec::new() };
    let Some(st) = hs.states.get(s).filter(|st| !st.done) else { return Vec::new() };
    if season != w.season_of(w.today) {
        return Vec::new();
    }
    let after = if hs_waits(w, h) {
        // Its own next round is among its games.
        match w.hs_playoff_next(h).map(|x| x.0).or_else(|| w.hs_next_round(h)) {
            Some(d) => d,
            None => return Vec::new(),
        }
    } else {
        w.today
    };
    st.rounds
        .iter()
        .filter(|&&d| d > after)
        .filter_map(|&d| {
            Some(Reach { from: d, to: d, text: format!("If your team gets there: {}.", hs_round(w, h, d)?) })
        })
        .collect()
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
