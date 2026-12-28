//! Severe weather and the games it moves (A38): a blizzard or a hurricane
//! at the place and the hour a game is due puts it off, brings it forward,
//! sends it to a stadium under a roof or calls it off, by each level's own
//! rules. The day's weather is the same whoever asks and whenever
//! (`calendar::weather`), so the morning a storm is forecast the leagues
//! decide before anybody plays: two days ahead of snow, three ahead of a
//! landfall. A game no storm reaches is never touched.
//!
//! - The NFL calls nothing off (Rule 17: the commissioner's decision; the
//!   policy is to reschedule within two days if it can). A game waits a day
//!   or two at home; when the stadium itself is buried, or no day fits, it
//!   goes to the nearest free stadium under a roof (Buffalo's 2014 and 2022
//!   games in Detroit). A landfall can also send it to a later week both
//!   clubs have off (Miami and Tampa Bay in 2017).
//! - A college game moves a day or two, up a day, or to a Saturday both
//!   schools have open; with none left it is a no contest (NCAA Rule 3-3-3
//!   leaves it to the schools and their conference).
//! - A high school association moves a whole round of its playoffs. In the
//!   regular season the schools in the storm move their own game, up to
//!   Thursday ahead of a landfall or to Saturday, Monday or Tuesday; some
//!   games that count for no district are called off.
//!
//! The odds and the lead are proposed, not confirmed.

use super::college::CollegeSeason;
use super::nfl_year::Window;
use super::schedule::{self, Game, GameKind, Played};
use super::{World, franchise, geo, key_uniform, moved};
use crate::calendar::data::{INDOOR_PROGRAMS, et_offset};
use crate::calendar::weather::{self, Severe};
use crate::calendar::{Date, Event, Kind, Level, Loudness, Moment, Weekday, date_text};
use crate::same::Same;

/// A game severe weather moved: the day it was due, and the storm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Storm {
    pub from: Date,
    pub why: Severe,
}

impl Storm {
    /// For a schedule row: "Moved from Sun 26 Dec, blizzard".
    pub fn note(&self) -> String {
        format!("Moved from {}, {}", crate::calendar::day_text(self.from), name(self.why))
    }
}

/// "blizzard", "hurricane".
pub fn name(s: Severe) -> &'static str {
    match s {
        Severe::Hurricane => "hurricane",
        Severe::Blizzard => "blizzard",
    }
}

/// Lightning stopped a game: its rest `on` another day, or never.
pub(crate) fn stopped_words(home: &str, away: &str, on: Option<Date>) -> String {
    match on {
        Some(c) => format!("{away} at {home} is stopped by lightning. The rest is played on {}.", date_text(c)),
        None => format!("{away} at {home} is stopped by lightning and can't be finished: a no contest."),
    }
}

/// How many days ahead a storm's games are decided.
fn lead(why: Severe) -> i32 {
    match why {
        Severe::Hurricane => 3,
        Severe::Blizzard => 2,
    }
}
const LEAD_MOST: i32 = 3;

/// Days a college team needs between two games, and an NFL club (a Sunday
/// game to a Thursday night's).
const COLLEGE_REST: i32 = 5;
const NFL_REST: i32 = 4;
/// Days between a high school's games (a Monday game to a Friday's).
const HS_REST: i32 = 4;

/// The share of blizzards that bury an NFL stadium or shut its city down
/// for days, so its game goes to a roof (Buffalo's two; the other snow
/// games since 2010 waited a day or two, once the snow broke the roof).
const BURIED: f64 = 0.4;

/// The share of a storm's games that count for no district that are called
/// off, not made up.
const CALLED_OFF: f64 = 0.3;

/// Severe weather over a town at an hour: a landfall reaches its state's
/// coastal plain, roof or none; a blizzard stops a game in the open.
fn over(w: &World, state: usize, town: &str, d: Date, hour: u32, roof: bool) -> Option<Severe> {
    let code = w.states.get(state)?.code.as_str();
    match weather::weather_in(w.options.seed as u64, state, code, town, d, hour).severe? {
        Severe::Hurricane => weather::hurricane_reaches(code, town).then_some(Severe::Hurricane),
        Severe::Blizzard => (!roof).then_some(Severe::Blizzard),
    }
}

/// The days a game can move to, in the order they are tried: each asked
/// against the rest.
fn first(d: Date, from: Date, steps: &[i32], ok: impl Fn(Date) -> bool) -> Option<Date> {
    steps.iter().map(|&n| from.add(n)).find(|&c| c > d && ok(c))
}

/// Each morning, before the day's games are read or played.
pub(crate) fn morning(w: &mut World, d: Date) {
    college(w, d);
    nfl(w, d);
    high_schools(w, d);
}

// --- College ---------------------------------------------------------------

/// The storm at a college game were it played on `d`.
pub(crate) fn at_college(w: &World, g: &Game, d: Date) -> Option<Severe> {
    let home = &w.programs[g.home];
    let (state, town, roof) = match g.site {
        Some(s) => (s.state, s.town, s.indoor),
        None => (home.state, home.city.as_str(), INDOOR_PROGRAMS.contains(&home.real_name.as_str())),
    };
    let hour = (g.kickoff.0 as i32 - et_offset(&w.states.get(state)?.code)).clamp(9, 23) as u32;
    over(w, state, town, d, hour, roof)
}

/// Where a college game goes: another day, or None (called off).
fn college_day(w: &World, cs: &CollegeSeason, k: usize, why: Severe, d: Date) -> Option<Date> {
    let g = &cs.games[k];
    let others: Vec<Date> = cs
        .games
        .iter()
        .enumerate()
        .filter(|&(j, o)| j != k && (o.involves(g.home) || o.involves(g.away)))
        .filter(|(_, o)| o.played.is_none_or(|p| !p.cancelled))
        .map(|(_, o)| o.date)
        .collect();
    let y = &w.dates;
    // The last day it can still count: the regular season's end, the day
    // before the field is picked for a title game, and for a bowl or a
    // playoff game before the next round's week.
    let last = match g.kind {
        GameKind::Regular => {
            [g.home, g.away].map(|t| schedule::regular_end(w.programs[t].division, y)).into_iter().min()?
        }
        GameKind::ConferenceTitle => schedule::field_day(g.division, y).add(-1).max(g.date),
        _ => g.date.add(2),
    };
    let ok = |c: Date| {
        c <= last && others.iter().all(|o| o.days_to(c).abs() >= COLLEGE_REST) && at_college(w, g, c).is_none()
    };
    // Ahead of a landfall a game is played early where it can be.
    let steps: &[i32] = if why == Severe::Hurricane { &[-1, 1, 2] } else { &[1, -1, 2] };
    first(d, g.date, steps, ok).or_else(|| {
        let later = g.kind == GameKind::Regular;
        y.cfb_weeks.iter().copied().filter(|_| later).find(|&c| c > g.date && ok(c))
    })
}

pub(crate) fn college(w: &mut World, d: Date) {
    let Some(cs) = w.college.as_ref().filter(|c| c.started && !c.finished) else { return };
    let hit: Vec<(usize, Severe)> = cs
        .games
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            g.played.is_none() && g.storm.is_none() && g.begun.is_none() && (0..=LEAD_MOST).contains(&d.days_to(g.date))
        })
        .filter_map(|(k, g)| Some((k, at_college(w, g, g.date).filter(|&s| d.days_to(g.date) <= lead(s))?)))
        .collect();
    for (k, why) in hit {
        let cs = w.college.as_ref().unwrap();
        let g = &cs.games[k];
        let (a, b, from, kind) = (g.home, g.away, g.date, g.kind);
        let to = college_day(w, cs, k, why, d);
        // A title game or a playoff game with no other day is played in it.
        if to.is_none() && !matches!(kind, GameKind::Regular | GameKind::Bowl(_) | GameKind::Celebration) {
            continue;
        }
        let (an, bn) = (w.programs[a].real_name.clone(), w.programs[b].real_name.clone());
        let storm = name(why);
        let text = match to {
            Some(c) => format!("{bn} at {an} moves from {} to {} because of a {storm}.", date_text(from), date_text(c)),
            None => format!("{bn} at {an} on {} is called off because of a {storm}: a no contest.", date_text(from)),
        };
        let g = &mut w.college.as_mut().unwrap().games[k];
        g.storm = Some(Storm { from, why });
        match to {
            Some(c) => {
                g.date = c;
                w.log.weather_moves += 1;
            }
            None => {
                g.played = Some(Played { cancelled: true, moved: true, ..Played::default() });
                w.log.weather_cancels += 1;
            }
        }
        // Your own game is your news wherever it was to be played.
        let whose = w.seat_college().filter(|&t| t == a || t == b).unwrap_or(a);
        w.calendar.post(
            Event::new(d, Level::College, Kind::Weather, Loudness::Medium, text)
                .program(whose)
                .school_link(b, &bn)
                .school_link(a, &an),
        );
        moved::game(w, Level::College, [a, b], from, to);
        if to.is_none() {
            super::college::advance_brackets(w);
        }
    }
}

// --- The NFL ---------------------------------------------------------------

/// The storm at a club's home stadium at a kickoff.
pub(crate) fn at_club(w: &World, h: usize, at: Moment) -> Option<Severe> {
    let (town, code) = super::finance::nfl::city(w, h, w.year);
    let state = geo::state_index(&code)?;
    let hour = ((at.minute / 60) as i32 - et_offset(&code)).clamp(9, 23) as u32;
    let roof = super::finance::nfl::roof(w, h, w.year) != franchise::Roof::Open;
    over(w, state, &town, at.date, hour, roof)
}

/// The nearest stadium under a roof with no game of its own that day, out
/// of the storm: its town.
fn roof_near(w: &World, home: usize, at: Moment) -> Option<String> {
    let s = w.nfl_season.as_ref()?;
    let place = |t: usize| {
        let (town, code) = super::finance::nfl::city(w, t, w.year);
        let state = geo::state_index(&code)?;
        Some((geo::place(state, &town), town))
    };
    let (here, own) = place(home)?;
    let used = |t: usize| {
        s.weeks
            .iter()
            .flatten()
            .zip(s.slots.iter().flatten())
            .any(|(g, x)| g.0 == t && x.at.date == at.date && x.site.is_none())
    };
    (0..w.nfl.len())
        .filter(|&t| t != home && s.active.get(t).copied().unwrap_or(false) && !used(t))
        .filter(|&t| super::finance::nfl::roof(w, t, w.year) != franchise::Roof::Open)
        .filter(|&t| at_club(w, t, at).is_none())
        .filter_map(|t| {
            place(t).filter(|(_, town)| *town != own).map(|(p, town)| (geo::miles_between(here, p), t, town))
        })
        .min_by(|a, b| a.0.same_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|x| x.2)
}

/// Where a storm sends an NFL game.
enum Sent {
    /// Another day at home.
    Day(Date),
    /// Week `k`, which both clubs have off.
    Week(usize),
    /// The same kickoff at another club's stadium.
    Roof(String),
}

fn nfl_place(w: &World, k: usize, g: usize, why: Severe, d: Date) -> Option<Sent> {
    let s = w.nfl_season.as_ref()?;
    let (h, a) = s.weeks[k][g];
    let at = s.slots[k][g].at;
    let ours = |x: &(usize, usize)| [x.0, x.1].iter().any(|&t| t == h || t == a);
    let others: Vec<Date> = s
        .weeks
        .iter()
        .zip(&s.slots)
        .flat_map(|(wk, sl)| wk.iter().zip(sl))
        .filter(|&(x, sl)| ours(x) && *x != (h, a) || *x == (h, a) && sl.at != at)
        .map(|(_, sl)| sl.at.date)
        .collect();
    let y = &w.dates;
    let clear = |c: Date, hour: u16| {
        others.iter().all(|o| o.days_to(c).abs() >= NFL_REST) && at_club(w, h, Moment::at(c, hour, 0)).is_none()
    };
    let key = w.options.seed as u64 ^ (at.date.0 as u64) << 24 ^ h as u64;
    let buried = why == Severe::Blizzard && key_uniform(key ^ 0xB041, a as u64) < BURIED;
    // Every game of the last weekend is over before Monday: the field is
    // set on it.
    if !buried && let Some(c) = first(d, at.date, &[1, 2], |c| c < y.black_monday && clear(c, 19)) {
        return Some(Sent::Day(c));
    }
    let off = |j: usize| s.weeks[j].iter().all(|x| !ours(x));
    let bye = (k + 1..s.weeks.len()).find(|&j| off(j) && y.nfl_weeks.get(j).is_some_and(|&c| clear(c, 13)));
    if why == Severe::Hurricane
        && let Some(j) = bye
    {
        return Some(Sent::Week(j));
    }
    roof_near(w, h, at).map(Sent::Roof)
}

pub(crate) fn nfl(w: &mut World, d: Date) {
    let Some(s) = w.nfl_season.as_ref().filter(|s| s.started) else { return };
    let due = |at: Moment| (0..=LEAD_MOST).contains(&d.days_to(at.date));
    let hits = |h: usize, at: Moment| at_club(w, h, at).filter(|&x| d.days_to(at.date) <= lead(x));
    let mut hit: Vec<((usize, usize), Severe)> = Vec::new();
    for (k, week) in s.weeks.iter().enumerate() {
        for (x, &(h, a)) in s.slots[k].iter().zip(week) {
            if !x.played
                && x.site.is_none()
                && x.storm.is_none()
                && due(x.at)
                && let Some(why) = hits(h, x.at)
            {
                hit.push(((h, a), why));
            }
        }
    }
    let rounds: Vec<(usize, Severe)> = s
        .round_games
        .iter()
        .enumerate()
        .filter(|(_, g)| due(g.4) && !s.round_storms.iter().any(|x| (x.0, x.1) == (g.0, g.2)))
        .filter_map(|(n, g)| Some((n, hits(g.2, g.4)?)))
        .collect();
    for (pair, why) in hit {
        // Found again by its clubs: a game sent to a later week leaves its place.
        let s = w.nfl_season.as_ref().unwrap();
        let found = (0..s.weeks.len()).find_map(|k| {
            let g = s.weeks[k].iter().zip(&s.slots[k]).position(|(x, sl)| *x == pair && !sl.played && due(sl.at))?;
            Some((k, g))
        });
        let Some((k, g)) = found else { continue };
        let Some(sent) = nfl_place(w, k, g, why, d) else { continue };
        let from = w.nfl_season.as_ref().unwrap().slots[k][g].at.date;
        let sundays = w.dates.nfl_weeks.clone();
        let s = w.nfl_season.as_mut().unwrap();
        let x = &mut s.slots[k][g];
        x.storm = Some(Storm { from, why });
        let mut c = None;
        let to = match sent {
            Sent::Day(day) => {
                x.at = Moment::at(day, 19, 0);
                x.window = Window::Other;
                c = Some(day);
                format!("moves from {} to {}", date_text(from), date_text(day))
            }
            Sent::Roof(town) => {
                let text = format!("moves to {town}, still on {}", date_text(from));
                x.site = Some(town);
                // The line had the home crowd in it.
                if x.line.take().is_some() {
                    super::nfl_year::hang_lines(w, k);
                }
                text
            }
            Sent::Week(j) => {
                let mut x = s.slots[k].remove(g);
                s.weeks[k].remove(g);
                x.at = Moment::at(sundays[j], 13, 0);
                x.window = Window::Sunday;
                x.line = None;
                c = Some(sundays[j]);
                s.weeks[j].push(pair);
                s.slots[j].push(x);
                for t in [pair.0, pair.1] {
                    s.byes[t] = sundays.get(k).copied();
                }
                format!("moves from {} to {}, a week both clubs had off", date_text(from), date_text(sundays[j]))
            }
        };
        nfl_news(w, d, pair, to, why);
        if let Some(c) = c {
            moved::game(w, Level::Nfl, [pair.0, pair.1], from, Some(c));
        }
    }
    // The playoffs: a day or two, never into the next round's week.
    for (n, why) in rounds {
        let s = w.nfl_season.as_ref().unwrap();
        let (round, _, h, a, at) = s.round_games[n];
        let y = &w.dates;
        let next = [y.divisional, y.conference_title_games, y.super_bowl][(round.clamp(1, 3) - 1) as usize];
        let ok = |c: Date| c.days_to(next) >= NFL_REST && at_club(w, h, Moment::at(c, 16, 30)).is_none();
        let Some(c) = first(d, at.date, &[1, 2], ok) else { continue };
        let s = w.nfl_season.as_mut().unwrap();
        s.round_games[n].4 = Moment::at(c, 16, 30);
        s.round_storms.push((round, h, Storm { from: at.date, why }));
        nfl_news(w, d, (h, a), format!("moves from {} to {}", date_text(at.date), date_text(c)), why);
        moved::game(w, Level::Nfl, [h, a], at.date, Some(c));
    }
}

fn nfl_news(w: &mut World, d: Date, (h, a): (usize, usize), to: String, why: Severe) {
    w.log.weather_moves += 1;
    let (hn, an) = (w.nfl[h].name, w.nfl[a].name);
    let text = format!("The {an} at the {hn} {to} because of a {}.", name(why));
    let whose = if w.seat_club(a) { a } else { h };
    w.calendar.post(
        Event::new(d, Level::Nfl, Kind::Weather, Loudness::Medium, text).team(whose).club_link(a, an).club_link(h, hn),
    );
}

// --- High school -----------------------------------------------------------

/// The states whose finals are under a roof (Detroit, Minneapolis, Fargo,
/// Vermillion, Cedar Falls, Syracuse): snow outside moves nothing.
const FINALS_INDOORS: [&str; 6] = ["MI", "MN", "ND", "SD", "IA", "NY"];

pub(crate) fn high_schools(w: &mut World, d: Date) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    let due = |c: Date| (0..=LEAD_MOST).contains(&d.days_to(c));
    let mut weeks: Vec<(usize, usize, Severe)> = Vec::new();
    let mut rounds: Vec<(usize, usize, Severe)> = Vec::new();
    for (s, st) in hs.states.iter().enumerate().filter(|(_, st)| !st.done) {
        let code = w.states[s].code.as_str();
        let storm = |c: Date| {
            let x = weather::weather_at(w.options.seed as u64, s, code, c, 19).severe?;
            (d.days_to(c) <= lead(x)).then_some(x)
        };
        for (k, &c) in st.weeks.iter().enumerate() {
            if due(c)
                && !st.later.iter().any(|x| x.week as usize == k)
                && let Some(why) = storm(c)
            {
                weeks.push((s, k, why));
            }
        }
        for (r, &c) in st.rounds.iter().enumerate() {
            let roof = r + 1 == st.rounds.len() && FINALS_INDOORS.contains(&code);
            if due(c)
                && !st.moved.iter().any(|x| x.0 as usize == r)
                && let Some(why) = storm(c)
                && !(roof && why == Severe::Blizzard)
            {
                rounds.push((s, r, why));
            }
        }
    }
    for (s, k, why) in weeks {
        hs_week(w, d, s, k, why);
    }
    for (s, r, why) in rounds {
        hs_round(w, d, s, r, why);
    }
}

/// The day a state's games move to, clear of the storm, of a Sunday and of
/// the state's other game days.
fn hs_day(w: &World, d: Date, s: usize, from: Date, why: Severe) -> Option<Date> {
    let st = &w.hs_season.as_ref()?.states[s];
    let code = w.states[s].code.as_str();
    let days = || st.weeks.iter().chain(&st.rounds).filter(|&&x| x != from);
    let ok = |c: Date| {
        c.weekday() != Weekday::Sun
            && days().all(|x| x.days_to(c).abs() >= HS_REST)
            && weather::weather_at(w.options.seed as u64, s, code, c, 19).severe.is_none()
    };
    // Ahead of a landfall the games are played early; snow is waited out.
    let steps: &[i32] = if why == Severe::Hurricane { &[-1, -2, 1, 3] } else { &[1, 3, -1, 2, 4] };
    first(d, from, steps, ok)
}

/// A regular week in a storm: the games it reaches move or are called off.
fn hs_week(w: &mut World, d: Date, s: usize, k: usize, why: Severe) {
    let hs = w.hs_season.as_ref().unwrap();
    let from = hs.states[s].weeks[k];
    let to = hs_day(w, d, s, from, why);
    let seed = w.options.seed as u64;
    let share = match why {
        Severe::Hurricane => weather::hurricane_school_share(&w.states[s].code),
        Severe::Blizzard => 1.0,
    };
    // A landfall reaches the coastal schools only (part B 41).
    let reached = |h: usize| key_uniform(seed ^ 0xC0A5, h as u64) < share;
    let week = seed ^ (w.year as u64) << 24 ^ (k as u64) << 8 ^ 0x6761;
    let mut later: Vec<super::hs_year::Later> = Vec::new();
    for &(h, a) in hs.week_games(s, k) {
        if !reached(h) && !reached(a) {
            continue;
        }
        let league = hs.district_of(h).is_some_and(|x| hs.district_of(a) == Some(x));
        let off = !league && key_uniform(week ^ 0x51, (h as u64) << 20 ^ a as u64) < CALLED_OFF;
        let on = if off { None } else { to };
        later.push(super::hs_year::Later {
            week: k as u8,
            home: h as u32,
            away: a as u32,
            on,
            why: Some(why),
            begun: None,
        });
    }
    let seat = w.seat_school();
    let yours = later.iter().find(|x| seat.is_some_and(|m| x.home as usize == m || x.away as usize == m)).copied();
    let off = later.iter().filter(|x| x.on.is_none()).count();
    let moved = later.len() - off;
    // Homecoming and senior night go with their game.
    let hs = w.hs_season.as_mut().unwrap();
    for x in &later {
        if let (Some(c), Some(Some(m))) = (x.on, hs.marks.get_mut(x.home as usize)) {
            if m.0 == from {
                m.0 = c;
            }
            if m.1 == from {
                m.1 = c;
            }
        }
    }
    hs.states[s].later.extend(later);
    w.log.hs_no_contests += off as u32;
    if let Some(x) = yours {
        moved::game(w, Level::HighSchool, [x.home as usize, x.away as usize], from, x.on);
    }
    if !w.recording || moved + off == 0 {
        return;
    }
    let (code, storm) = (w.states[s].code.clone(), name(why));
    let text = match to.filter(|_| moved > 0) {
        Some(c) => format!(
            "{code} high school football: a {storm} moves {moved} games from {} to {}; {off} are called off.",
            date_text(from),
            date_text(c)
        ),
        None => format!("{code} high school football: a {storm} calls off {off} games on {}.", date_text(from)),
    };
    w.calendar.post(Event::new(d, Level::HighSchool, Kind::Weather, Loudness::Medium, text));
    if let Some(x) = yours {
        let (h, a) = (x.home as usize, x.away as usize);
        let (hn, an) = (w.school_name(h).to_string(), w.school_name(a).to_string());
        let text = match x.on {
            Some(c) => format!("{an} at {hn} moves from {} to {} because of a {storm}.", date_text(from), date_text(c)),
            None => format!("{an} at {hn} on {} is called off because of a {storm}: a no contest.", date_text(from)),
        };
        w.calendar.post(
            Event::new(d, Level::HighSchool, Kind::Weather, Loudness::Medium, text)
                .rule("Your school")
                .hs_link(a, &an)
                .hs_link(h, &hn),
        );
    }
}

/// A playoff round in a storm: the association moves it for the state.
fn hs_round(w: &mut World, d: Date, s: usize, r: usize, why: Severe) {
    let from = w.hs_season.as_ref().unwrap().states[s].rounds[r];
    let Some(c) = hs_day(w, d, s, from, why) else { return };
    // Yours in the round, once its bracket has it.
    let yours = w.seat_school().filter(|&h| w.high_schools[h].state == s);
    let yours = yours.and_then(|h| w.hs_playoff_next(h)).filter(|g| g.0 == from);
    let st = &mut w.hs_season.as_mut().unwrap().states[s];
    st.rounds[r] = c;
    let rounds = st.rounds.len();
    if r + 1 == rounds {
        st.finals = c;
    }
    st.moved.push((r as u8, Storm { from, why }));
    if let Some((_, h, a)) = yours {
        moved::game(w, Level::HighSchool, [h, a], from, Some(c));
    }
    if !w.recording {
        return;
    }
    let round = match rounds - r {
        1 => "the state finals".to_string(),
        2 => "the semifinals".to_string(),
        3 => "the quarterfinals".to_string(),
        _ => format!("round {} of the playoffs", r + 1),
    };
    let text = format!(
        "{} high school football: a {} moves {round} from {} to {}.",
        w.states[s].code,
        name(why),
        date_text(from),
        date_text(c)
    );
    let mut e = Event::new(d, Level::HighSchool, Kind::Weather, Loudness::Medium, text);
    // Yours while you are still in it (or the field isn't drawn yet).
    if w.seat_school().is_some_and(|h| w.high_schools[h].state == s && w.hs_next_round(h).is_some()) {
        e = e.rule("Your school");
    }
    w.calendar.post(e);
}
