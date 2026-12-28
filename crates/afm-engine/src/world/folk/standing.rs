//! Where each of your boss's goals stands on a day (sanity check J14): one
//! reading per goal kind, and that reading is his verdict on the day he
//! judges the season (`boss::goal_met`), so the scoreboard and his review
//! cannot disagree. Public numbers show exactly; his patience never does.
//!
//! Each kind judges its own words: "win at least 8 games" by the wins, "go
//! to a bowl" by the bowl, "make the playoffs" by the field, "win the
//! conference" by the conference title (the division in the NFL, the
//! district in high school), "beat the rival" by this season's game with
//! him, "fill the stadium" by the home crowds against the seats, "develop
//! the young players" by how many of the young men you start the season
//! with grow faster than men their age at the level (`develop`). While a
//! goal is still open its light reads where it is heading: wins by the
//! AD's own pace at his midseason check-in (`boss::pace_to`), a race by the
//! field or the table as they stand today, one result from flipping either
//! way being at risk.

use super::Team;
use super::boss::{self, GoalKind, Pace};
use super::{bar_goals, facts};
use crate::calendar::{Date, YearDates, day_text};
use crate::same::Same;
use crate::world::World;
use crate::world::bar::{self, Rung};
use crate::world::data::Division;
use crate::world::schedule::field_day;
use crate::world::scoreboard::{Reading, Scale};
use crate::world::storylines::team_key;

/// "Fill the stadium" is met at this share of the seats across the season's
/// home games: a season of full houses reads about here, a sellout or two
/// short (proposed, not confirmed).
pub const FULL_SHARE: f64 = 0.9;

/// The bowl line: six wins make a team eligible, and five-win teams fill
/// only the last places (`college::selection_day`).
pub const BOWL_WINS: u32 = 6;

/// A day of a season's football year: its own dates while it is the year
/// under way, the calendar's anchors for any other.
pub fn on_dates<T>(w: &World, season: i32, f: impl Fn(&YearDates) -> T) -> T {
    if season == w.year { f(&w.dates) } else { f(&YearDates::new(season)) }
}

/// The day your boss judges a season: his review meeting (`boss::day`).
pub fn review_day(w: &World, team: Team, season: i32) -> Option<Date> {
    boss::meeting_days(w, team, season).map(|m| m.2)
}

/// The days a season's goals answer for: from the day after the last
/// season's review to this season's review, so the seasons tile.
fn window(w: &World, team: Team, season: i32) -> Option<(Date, Date)> {
    let to = review_day(w, team, season)?;
    let from = review_day(w, team, season - 1).map_or(on_dates(w, season, |y| y.start), |d| d.add(1));
    Some((from, to))
}

/// The goal as it stands on today's world. On and after the review day the
/// reading is final: it is what the review judged.
pub fn of(w: &World, team: Team, k: GoalKind, season: i32) -> Reading {
    let k = bar_goals::at_level(w, team, k);
    let mut r = read(w, team, k, season);
    // A playoff milestone still being played for stays open past the review
    // (an owner reviews on Black Monday, an AD in the first week of January):
    // the last game settles it (`boss::settle`).
    if !outlives_review(k) && review_day(w, team, season).is_some_and(|d| w.today >= d) {
        r.decided = true;
        r.started = true;
    }
    r
}

/// A goal the last game settles, not his review: a playoff milestone, or a
/// season without a loss.
pub fn outlives_review(k: GoalKind) -> bool {
    matches!(k, GoalKind::Reach(_) | GoalKind::Unbeaten)
}

fn read(w: &World, team: Team, k: GoalKind, season: i32) -> Reading {
    // A season still to come has nothing to read on the field.
    let ahead = season > w.year;
    match k {
        GoalKind::Wins(n) if !ahead => wins(w, team, season, n as u32),
        GoalKind::Postseason if !ahead => postseason(w, team, season),
        GoalKind::Title if !ahead => title(w, team, season),
        GoalKind::BeatRival if !ahead => rival(w, team, season),
        GoalKind::Crowds if !ahead => crowds(w, team, season),
        GoalKind::Reach(x) if !ahead => reach(w, team, season, x),
        GoalKind::Unbeaten if !ahead => unbeaten(w, team, season),
        GoalKind::Wins(_)
        | GoalKind::Postseason
        | GoalKind::Title
        | GoalKind::BeatRival
        | GoalKind::Crowds
        | GoalKind::Reach(_)
        | GoalKind::Unbeaten => Reading { now: format!("The {season} season hasn't started"), ..Reading::default() },
        GoalKind::Recruiting(n) => recruiting(w, team, season, n as u32),
        GoalKind::Clean => clean(w, team, season),
        GoalKind::Grades => grades(w, team),
        // The young men you start the season with, each against men his
        // age at the level who started the year near him (`develop`).
        GoalKind::Develop => super::develop::reading(w, team, season),
        GoalKind::Measure(u) => measure(w, team, season, &u, ahead),
        GoalKind::Campaign(a) => {
            let met = crate::world::ground::campaign::met(w, team, &a);
            Reading { pass: met, heading: met, started: true, ..Reading::default() }
        }
    }
}

/// How a record heads against a bar: ahead is on course, within a win
/// either way is at risk, behind is off course.
fn set_pace(r: &mut Reading, p: Option<Pace>) {
    match p {
        Some(Pace::Ahead) => r.heading = true,
        Some(Pace::On) => {
            r.heading = true;
            r.close = true;
        }
        Some(Pace::Behind) | None => {}
    }
}

/// A season's wins and losses: its book once written, else its games so
/// far while it is the season under way.
pub fn record(w: &World, team: Team, season: i32) -> (u32, u32) {
    if let Some(s) = facts::seasons(w, team, 64).into_iter().find(|s| s.year == season) {
        return (s.wins, s.losses);
    }
    if season == w.year { facts::record_now(w, team) } else { (0, 0) }
}

/// The day of a season's nth win.
fn nth_win(w: &World, team: Team, season: i32, n: u32) -> Option<Date> {
    let key = team_key(team);
    let mut k = 0;
    for g in w.legacy.games.iter().filter(|g| g.season == season && g.team == key) {
        if g.won() {
            k += 1;
            if k >= n {
                return Some(g.date);
            }
        }
    }
    None
}

/// The games a season's schedule holds, for the scale: its games while it
/// is the season under way, else the ones it played.
fn schedule(w: &World, team: Team, season: i32, played: u32) -> f64 {
    let all = if season == w.year { facts::team_games(w, team).len() as u32 } else { 0 };
    all.max(played).max(1) as f64
}

fn wins(w: &World, team: Team, season: i32, n: u32) -> Reading {
    let (wn, l) = record(w, team, season);
    let mut r = Reading {
        pass: wn >= n,
        started: wn + l > 0,
        now: format!("{wn}-{l}"),
        scale: Some(Scale {
            have: wn as f64,
            mark: n as f64,
            top: schedule(w, team, season, wn + l).max(n as f64),
            low: false,
        }),
        ..Reading::default()
    };
    if r.pass {
        // Wins don't come off: the goal is met the day of the last one it needed.
        r.decided = true;
        r.heading = true;
        r.on = nth_win(w, team, season, n);
    } else if season == w.year {
        set_pace(&mut r, boss::pace_to(w, team, Some(n as f64)));
    }
    r
}

/// The college season of a year, while the world keeps it.
fn college_of(w: &World, season: i32) -> Option<&crate::world::college::CollegeSeason> {
    [w.college.as_ref(), w.college_prev.as_ref()].into_iter().flatten().find(|cs| cs.year == season)
}

/// Games ahead of (+) or behind (-) another team, by wins and losses.
fn games_apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0) + (b.1 - a.1)) / 2.0
}

fn postseason(w: &World, team: Team, season: i32) -> Reading {
    let (wn, l) = record(w, team, season);
    let mut r = Reading { started: wn + l > 0, now: format!("{wn}-{l}"), ..Reading::default() };
    match team {
        Team::College(p) => match college_of(w, season) {
            Some(cs) => {
                let picked = crate::world::postseason::picked(cs, p);
                let banned = cs.banned.get(p).copied().unwrap_or(false);
                let selection = on_dates(w, season, |y| y.selection_day);
                if picked || banned || w.today > selection {
                    r.pass = picked;
                    r.decided = true;
                    r.started = true;
                    r.now = if picked {
                        format!("{wn}-{l} · picked for the postseason")
                    } else if banned {
                        match w.programs[p].waiting.filter(|x| (x.0..=x.1).contains(&season)) {
                            Some((_, last)) => format!("No postseason until {}: new at this level", last + 1),
                            None => "Banned from the postseason".into(),
                        }
                    } else {
                        format!("{wn}-{l} · left out")
                    };
                } else if wn >= BOWL_WINS {
                    r.heading = true;
                    r.now = format!("{wn}-{l} · bowl eligible, selection day {}", day_text(selection));
                } else {
                    set_pace(&mut r, boss::pace_to(w, team, Some(BOWL_WINS as f64)));
                    r.now = format!("{wn}-{l} · {BOWL_WINS} wins make a team eligible");
                }
                if !r.decided {
                    let top = schedule(w, team, season, wn + l).max(BOWL_WINS as f64);
                    r.scale = Some(Scale { have: wn as f64, mark: BOWL_WINS as f64, top, low: false });
                }
            }
            // A season the world no longer keeps whole: the bowl line.
            None => {
                r.pass = wn >= BOWL_WINS;
                r.decided = true;
                r.started = true;
            }
        },
        Team::Nfl(t) => match w.nfl_season.as_ref().filter(|s| s.year == season) {
            Some(s) if s.booked => {
                let seed = s.seed.get(t).copied().flatten();
                r.pass = seed.is_some();
                r.decided = true;
                r.started = true;
                r.now =
                    seed.map_or(format!("{wn}-{l} · out of the field"), |k| format!("{wn}-{l} · the No. {k} seed"));
            }
            Some(s) if s.started => {
                let race = nfl_race(w, s, t);
                r.heading = race.in_field;
                r.close = race.field_gap.abs() <= 1.0;
                r.now = match race.seed {
                    Some(k) => format!("{wn}-{l} · the No. {k} seed today"),
                    None => format!("{wn}-{l} · out of the field today"),
                };
            }
            Some(_) => {}
            None => {
                if let Some(row) = w.nfl_seasons.iter().find(|x| x.year == season && x.team == t) {
                    r.pass = row.round > 0;
                    r.decided = true;
                    r.started = true;
                }
            }
        },
        Team::High(h) => {
            let desk = &w.front_office.school;
            let live = desk.school == Some(h) && desk.year == season && w.hs_record(h).is_some();
            if live && hs_field_set(w, h) {
                r.pass = desk.in_playoffs;
                r.decided = true;
                r.started = true;
                r.now = if desk.in_playoffs {
                    format!("{wn}-{l} · in the field")
                } else {
                    format!("{wn}-{l} · left out")
                };
            } else if live {
                // Before the field: a winning record is the line most states'
                // brackets take (proposed, not confirmed).
                set_pace(&mut r, boss::pace_to(w, team, None));
            } else {
                // Someone else's school, or a past season: its own book.
                r.pass = w.high_schools[h].seasons.iter().any(|s| s.year == season && s.playoffs);
                r.decided = !live && season < w.year;
            }
        }
        Team::Other(_) => {
            let s = facts::seasons(w, team, 64).into_iter().find(|s| s.year == season);
            r.pass = s.as_ref().is_some_and(|s| !s.note.is_empty());
            r.decided = s.is_some();
        }
    }
    r
}

/// Where a college below the FBS stands for its division's playoff by the
/// latest weekly ranking: in the field if it were picked today, at its edge,
/// and its place in words. None in the FBS and before the first ranking.
fn field_today(w: &World, team: Team, season: i32) -> Option<(bool, bool, String)> {
    let Team::College(p) = team else { return None };
    let poll = crate::world::college::division_poll_of(college_of(w, season)?, w.programs[p].division)?;
    let name = poll.division.name();
    let place = match poll.top.iter().position(|&t| t == p) {
        Some(k) => format!("{} in the {name} ranking", super::persona::review::ordinal(k + 1)),
        None => format!("outside the {name} top {}", poll.top.len()),
    };
    Some((poll.field.contains(&p), poll.edge.contains(&p), place))
}

/// Your high school state's bracket is out.
fn hs_field_set(w: &World, h: usize) -> bool {
    let state = w.high_schools[h].state;
    w.hs_season.as_ref().is_some_and(|s| s.brackets.iter().any(|b| b.state as usize == state))
}

/// Where an NFL team stands in the race today: its seed if the regular
/// season ended now, and how many games it is from the field's edge and
/// from its division's lead.
struct Race {
    seed: Option<usize>,
    in_field: bool,
    field_gap: f64,
    leads_division: bool,
    division_gap: f64,
}

fn nfl_race(w: &World, s: &crate::world::nfl_year::NflSeason, t: usize) -> Race {
    let (alive, seed) = crate::world::nfl_year::field(w, s);
    let rec = |x: usize| (s.wins[x] as f64 + 0.5 * s.ties[x] as f64, s.losses[x] as f64 + 0.5 * s.ties[x] as f64);
    let c = s.conf.get(t).copied().unwrap_or(0).min(1);
    let mine = seed.get(t).copied().flatten();
    // The edge of the field: the best team out when you are in, the last
    // team in when you are not.
    let edge = |o: usize| games_apart(rec(t), rec(o));
    let field_gap = match mine {
        Some(_) => (0..s.wins.len())
            .filter(|&o| o != t && s.active[o] && s.conf[o] == c && seed[o].is_none())
            .map(edge)
            .fold(f64::INFINITY, f64::min),
        None => alive[c].last().map_or(0.0, |&x| edge(x)),
    };
    let leader = alive[c].iter().take(4).find(|&&x| s.div[x] == s.div[t]).copied();
    let leads_division = leader == Some(t);
    let division_gap = if leads_division {
        (0..s.wins.len())
            .filter(|&x| x != t && s.active[x] && s.div[x] == s.div[t])
            .map(|x| games_apart(rec(t), rec(x)))
            .fold(f64::INFINITY, f64::min)
    } else {
        leader.map_or(0.0, |x| games_apart(rec(t), rec(x)))
    };
    Race {
        seed: mine,
        in_field: mine.is_some(),
        field_gap: if field_gap.is_finite() { field_gap } else { 99.0 },
        leads_division,
        division_gap: if division_gap.is_finite() { division_gap } else { 99.0 },
    }
}

fn title(w: &World, team: Team, season: i32) -> Reading {
    let (wn, l) = record(w, team, season);
    let mut r = Reading { started: wn + l > 0, now: format!("{wn}-{l}"), ..Reading::default() };
    match team {
        Team::College(p) => match college_of(w, season) {
            Some(cs) => {
                // The season's own leagues where it keeps them (realignment),
                // else today's.
                let conf_of = |q: usize| cs.confs.get(q).map_or(w.programs[q].conference.as_str(), |c| c.1.as_str());
                let conf = conf_of(p).to_string();
                let mates: Vec<usize> = (0..cs.results.len()).filter(|&q| conf_of(q) == conf).collect();
                let me = &cs.results[p];
                if mates.len() <= 1 || conf.contains("Independent") {
                    r.started = false;
                    r.now = "No conference to win".into();
                } else if mates.iter().any(|&q| cs.results[q].conference_title) {
                    r.pass = me.conference_title;
                    r.decided = true;
                    r.started = true;
                    r.now = if me.conference_title {
                        format!("{wn}-{l} · {conf} champions")
                    } else {
                        let champ = mates.iter().find(|&&q| cs.results[q].conference_title).copied().unwrap_or(p);
                        format!("{wn}-{l} · {} won the {conf}", w.program_name(champ))
                    };
                } else {
                    // The race for the league's places in its title game (two
                    // from the table, or each division's winner), or for the
                    // title itself without one.
                    let race = crate::world::league_rules::race(w, &conf, &mates, season);
                    let group = race.group_of(p).cloned();
                    let places = group.as_ref().map_or(1, |g| g.places);
                    let (mates, table) = match group.filter(|g| !g.name.is_empty()) {
                        Some(g) => (g.members, format!("{conf} {}", g.name)),
                        None => (mates, "table".to_string()),
                    };
                    let rec = |q: usize| (cs.results[q].conf_wins as f64, cs.results[q].conf_losses as f64);
                    let ahead = mates.iter().filter(|&&q| q != p && games_apart(rec(q), rec(p)) > 0.0).count();
                    let mut others: Vec<f64> =
                        mates.iter().filter(|&&q| q != p).map(|&q| games_apart(rec(p), rec(q))).collect();
                    others.sort_by(|a, b| a.same_cmp(b));
                    // The best other team left without a place is the line.
                    let line = others.get(places - 1).copied().unwrap_or(0.0);
                    r.heading = ahead < places;
                    r.close = line.abs() <= 1.0;
                    r.started = me.conf_wins + me.conf_losses > 0;
                    r.now = format!(
                        "{}-{} in the {conf} · {} in the {table}",
                        me.conf_wins,
                        me.conf_losses,
                        crate::world::folk::persona::review::ordinal(ahead + 1)
                    );
                }
            }
            None => {
                r.pass = w.programs[p].seasons.iter().any(|s| s.year == season && s.conference_title);
                r.decided = true;
                r.started = true;
            }
        },
        Team::Nfl(t) => match w.nfl_season.as_ref().filter(|s| s.year == season) {
            Some(s) if s.booked => {
                let won = s.seed.get(t).copied().flatten().is_some_and(|k| k <= 4);
                r.pass = won;
                r.decided = true;
                r.started = true;
                r.now = if won {
                    format!("{wn}-{l} · division champions")
                } else {
                    format!("{wn}-{l} · not the division")
                };
            }
            Some(s) if s.started => {
                let race = nfl_race(w, s, t);
                r.heading = race.leads_division;
                r.close = race.division_gap.abs() <= 1.0;
                r.now = if race.leads_division {
                    format!("{wn}-{l} · leading the division")
                } else {
                    format!("{wn}-{l} · {} back in the division", games_words(-race.division_gap))
                };
            }
            Some(_) => {}
            None => {
                r.pass = crate::world::legacy::nfl::div_champs(w, season).contains(&t);
                r.decided = w.nfl_seasons.iter().any(|x| x.year == season);
                r.started = r.decided;
            }
        },
        Team::High(h) => {
            let desk = &w.front_office.school;
            if season == w.year && w.hs_record(h).is_some() {
                let leads = crate::world::hs_year::district_champion(w, h);
                r.pass = leads;
                r.heading = leads;
                r.decided = desk.school == Some(h) && desk.year == season && desk.regular_wins.is_some();
                r.now = format!("{wn}-{l} · {} the district", if leads { "leading" } else { "behind in" });
            } else {
                r.pass = w.high_schools[h].seasons.iter().any(|s| s.year == season && s.district_title);
                r.decided = season < w.year;
            }
        }
        Team::Other(_) => {
            let s = facts::seasons(w, team, 64).into_iter().find(|s| s.year == season);
            r.pass = s.as_ref().is_some_and(|s| s.note.contains("champion") || s.note.contains("won"));
            r.decided = s.is_some();
        }
    }
    r
}

/// The milestones a team's season has reached by today, and whether its
/// last game is played (lane PB3): the season under way from its own
/// results, a finished one from its book.
pub fn reached(w: &World, team: Team, season: i32) -> (Vec<Rung>, bool) {
    match team {
        Team::College(p) => match college_of(w, season) {
            Some(cs) => {
                use crate::world::schedule::GameKind;
                let r = &cs.results[p];
                let mut out = bar::college_rungs(r.wins, r.losses, r.post, r.conference_title, r.national_title);
                let post = |k: GameKind| matches!(k, GameKind::Playoff(_) | GameKind::Title);
                let mine = || cs.games.iter().filter(|g| g.home == p || g.away == p);
                // In the bracket is in the playoff, before its first game.
                let picked = cs.brackets.iter().any(|b| b.seed.contains_key(&p));
                if picked && !out.contains(&Rung::Playoffs) {
                    out.push(Rung::Playoffs);
                }
                if cs.bowl_teams.contains(&p) && !out.contains(&Rung::Bowl) {
                    out.push(Rung::Bowl);
                }
                let lost_out = mine()
                    .filter(|g| post(g.kind))
                    .any(|g| g.played.as_ref().is_some_and(|x| x.home_won != (g.home == p)));
                let to_play = mine().any(|g| g.played.is_none());
                // Below the FBS its division's field is picked weeks before;
                // the Celebration Bowl's teams wait for selection day.
                let division = cs.confs.get(p).map_or(w.programs[p].division, |c| c.0);
                let selected = w.today > on_dates(w, season, |y| field_day(division, y)) && !w.awaiting_pick(p);
                let over = cs.finished || r.national_title || (selected && !to_play && (!picked || lost_out));
                (out, over)
            }
            None => {
                // A season nobody has scheduled yet has everything ahead of it.
                let row = w.programs[p].seasons.iter().find(|s| s.year == season);
                (row.map_or_else(Vec::new, bar::reached_college), row.is_some() || season < w.year)
            }
        },
        Team::Nfl(t) => {
            let row = w.nfl_seasons.iter().rev().find(|x| x.year == season && x.team == t);
            let Some(s) = w.nfl_season.as_ref().filter(|s| s.year == season && s.champion.is_none()) else {
                return (row.map_or_else(Vec::new, bar::reached_nfl), row.is_some());
            };
            let mut out = Vec::new();
            if s.wins[t] > s.losses[t] {
                out.push(Rung::Winning);
            }
            let seed = s.seed.get(t).copied().flatten().filter(|_| s.booked);
            if seed.is_some_and(|k| k <= 4) {
                out.push(Rung::DivisionTitle);
            }
            let gone = s.out_round.get(t).copied().unwrap_or(0);
            if seed.is_some() {
                out.push(Rung::Playoffs);
                // The round after the last one he won; a bye counts as
                // reaching the round after it once he has played it.
                let won = s
                    .playoffs
                    .iter()
                    .filter(|g| (g.home == t && g.home_won) || (g.away == t && !g.home_won))
                    .map(|g| g.round + 1)
                    .max();
                let deepest = if gone > 0 { gone } else { won.unwrap_or(1) };
                for k in (4u32.saturating_sub(deepest.min(4)) as u8)..bar::ROUNDS {
                    out.push(Rung::Round(k));
                }
            }
            (out, gone > 0 || (s.booked && seed.is_none()))
        }
        Team::High(h) => match w.high_schools[h].seasons.iter().rev().find(|x| x.year == season) {
            Some(s) => (bar::reached_hs(s), true),
            None => {
                // The run so far, from his state's bracket.
                let mut out = Vec::new();
                if let Some(hs) = w.hs_season.as_ref().filter(|_| season == w.year) {
                    for b in &hs.brackets {
                        let Some(k) = b.seeds.iter().position(|&x| x as usize == h) else { continue };
                        out.push(Rung::Playoffs);
                        if let Some(&d) = b.reach.get(k).filter(|&&d| d != u8::MAX) {
                            out.extend((d..bar::ROUNDS).map(Rung::Round));
                        }
                        if b.champion as usize == h {
                            out.push(Rung::Title);
                        }
                    }
                }
                (out, season < w.year)
            }
        },
        Team::Other(_) => (Vec::new(), season < w.year),
    }
}

/// A milestone of the ladder: met the day the season reaches it, open while
/// there is a game left to reach it in, and until then on course when the
/// record is on course for what seasons that reach it win at this level.
fn reach(w: &World, team: Team, season: i32, x: Rung) -> Reading {
    let (wn, l) = record(w, team, season);
    let (got, over) = reached(w, team, season);
    let mut r = Reading { pass: got.contains(&x), started: wn + l > 0, now: format!("{wn}-{l}"), ..Reading::default() };
    // A crown is the season's last word: a team still playing has not lost it.
    r.decided = r.pass || over;
    if r.pass {
        r.heading = true;
        r.now = format!("{wn}-{l} · done");
    } else if over {
        r.now = format!("{wn}-{l} · it ended short");
    } else if got.contains(&Rung::Playoffs) {
        r.heading = true;
        r.close = true;
        r.now = format!("{wn}-{l} · still in the playoffs");
    } else if x == Rung::Playoffs
        && let Some((in_it, edge, place)) = field_today(w, team, season)
    {
        // Below the FBS the division's own ranking says who is in.
        r.heading = in_it;
        r.close = edge;
        let word = if in_it { "in the field today" } else { "out of the field today" };
        r.now = format!("{wn}-{l} · {place}, {word}");
    } else {
        let wins = bar::at(w, team).and_then(|(level, _)| {
            let worth = bar::ahead(w, level, season)[x.index()]?;
            Some(bar::share_at(w, level, worth)? * schedule(w, team, season, wn + l))
        });
        set_pace(&mut r, boss::pace_to(w, team, wins));
    }
    r
}

/// An unbeaten season: gone with the first loss, met with the last game.
fn unbeaten(w: &World, team: Team, season: i32) -> Reading {
    let (wn, l) = record(w, team, season);
    let (_, over) = reached(w, team, season);
    Reading {
        pass: over && l == 0 && wn > 0,
        decided: over || l > 0,
        heading: l == 0,
        close: l == 0,
        started: wn + l > 0,
        now: format!("{wn}-{l}"),
        ..Reading::default()
    }
}

/// "a game", "1.5 games".
fn games_words(g: f64) -> String {
    let g = g.max(0.0);
    if (g - 1.0).abs() < 0.01 {
        "a game".into()
    } else if (g - g.round()).abs() < 0.01 {
        format!("{} games", g.round() as i32)
    } else {
        format!("{g:.1} games")
    }
}

/// This season's game with the rival: met when you won it. A season with
/// no game against him is not held against you (proposed, not confirmed).
fn rival(w: &World, team: Team, season: i32) -> Reading {
    let Some((r, game, ..)) = facts::rival(w, team) else {
        return Reading { pass: true, heading: true, now: "No rival".into(), ..Reading::default() };
    };
    let (me, them) = (team_key(team), team_key(r));
    let met: Vec<&crate::world::legacy::Played> =
        w.legacy.games.iter().filter(|g| g.season == season && g.team == me && g.opp == them).collect();
    // The rivalry game itself, not a rematch in the postseason.
    if let Some(g) = met.iter().find(|g| !g.post).or(met.first()) {
        return Reading {
            pass: g.won(),
            decided: true,
            heading: g.won(),
            started: true,
            now: format!("{} {}-{}", if g.won() { "Won" } else { "Lost" }, g.us, g.them),
            on: Some(g.date),
            ..Reading::default()
        };
    }
    let next = if season == w.year {
        facts::team_games(w, team).into_iter().find(|x| x.1 == r && x.0 >= w.today)
    } else {
        None
    };
    match next {
        Some((d, ..)) => Reading { now: format!("{game}: {}", day_text(d)), on: None, ..Reading::default() },
        None => Reading { pass: true, heading: true, now: "No game with him this season".into(), ..Reading::default() },
    }
}

fn recruiting(w: &World, team: Team, season: i32, n: u32) -> Reading {
    let Team::College(p) = team else { return Reading::on("No class to sign") };
    let conf = w.programs[p].conference.clone();
    let size = w.programs.iter().filter(|q| q.conference == conf).count();
    let signing = crate::world::ground::campaign::signing_of(season);
    let ord = |k: u32| crate::world::folk::persona::review::ordinal(k as usize);
    if w.today > signing {
        let rank = boss::class_rank(w, p, season);
        return Reading {
            pass: rank.is_some_and(|k| k <= n),
            heading: rank.is_some_and(|k| k <= n),
            decided: true,
            started: true,
            now: rank.map_or("No class signed".into(), |k| {
                format!("{} of {size} in the {conf} · needed {}", ord(k), ord(n))
            }),
            on: Some(signing),
            scale: rank.map(|k| Scale { have: k as f64, mark: n as f64, top: size as f64, low: true }),
            ..Reading::default()
        };
    }
    // The class as it stands today: commitments and signatures.
    let scores = crate::world::class_rank::scores(w, season);
    let rank =
        scores.iter().filter(|(_, j)| w.programs[*j].conference == conf).position(|x| x.1 == p).map(|k| k as u32 + 1);
    Reading {
        pass: rank.is_some_and(|k| k <= n),
        heading: rank.is_some_and(|k| k <= n),
        close: rank.is_some_and(|k| k == n || k == n + 1),
        started: rank.is_some(),
        now: rank
            .map_or("No commitments yet".into(), |k| format!("{} of {size} in the {conf} · needs {}", ord(k), ord(n))),
        scale: rank.map(|k| Scale { have: k as f64, mark: n as f64, top: size as f64, low: true }),
        ..Reading::default()
    }
}

/// No case opened against a man on the roster in the season's days: a
/// case can't be taken back, so the first one decides it.
fn clean(w: &World, team: Team, season: i32) -> Reading {
    let Some((from, to)) = window(w, team, season) else { return Reading::on("No cases this season") };
    let ids: std::collections::HashSet<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
    let n = w
        .folk
        .courts
        .closed
        .iter()
        .chain(w.folk.courts.open.iter())
        .filter(|c| c.opened >= from && c.opened <= to && ids.contains(&c.id))
        .count();
    if n == 0 {
        return Reading::on("No cases this season");
    }
    Reading {
        decided: true,
        started: true,
        now: format!("{n} {} this season", super::noun(n as i64, "case")),
        ..Reading::default()
    }
}

/// The share of a roster a typical team has ruled out for grades, by level
/// (`grades_check` on current rules, seed 839, scale 0.05; proposed, not
/// confirmed). The NFL and other leagues set no grades goal.
fn grades_typical(w: &World, team: Team) -> f64 {
    match team {
        Team::College(p) => match w.programs[p].division {
            Division::FBS => 0.026,
            Division::FCS => 0.029,
            Division::D2 => 0.031,
            Division::NAIA => 0.049,
            Division::D3 => 0.040,
            Division::JUCO => 0.074,
        },
        Team::High(_) => 0.014,
        Team::Nfl(_) | Team::Other(_) => 0.0,
    }
}

/// The most men ruled out for grades a grades goal allows: one more than a
/// typical team of your level and roster size has, so only a team clearly
/// worse than most misses it.
pub fn grades_most(w: &World, team: Team) -> u32 {
    (grades_typical(w, team) * team.roster(w).len() as f64).round() as u32 + 1
}

/// The men on your roster your boss counts as ruled out for grades. A
/// transfer sitting out his year sits under the transfer rules, not for
/// grades (his `academic_sit` only keeps his season of eligibility).
pub fn ruled_out_for_grades(w: &World, team: Team) -> u32 {
    team.roster(w)
        .iter()
        .filter(|&&i| {
            let c = &w.people[i].cal;
            (c.academic_sit && !c.sitting_transfer) || c.fall_ineligible || c.hs_grade_out > 0
        })
        .count() as u32
}

fn grades(w: &World, team: Team) -> Reading {
    let n = ruled_out_for_grades(w, team);
    let most = grades_most(w, team);
    let ok = n <= most;
    Reading {
        pass: ok,
        heading: ok,
        close: n == most || n == most + 1,
        started: true,
        now: format!("{n} ruled out · {most} at most"),
        scale: Some(Scale { have: n as f64, mark: most as f64, top: (n.max(most) + 2) as f64, low: true }),
        ..Reading::default()
    }
}

/// Home crowds against the seats over the season's home games: (home
/// games, people, seats a game).
fn gates(w: &World, team: Team, season: i32) -> (u32, u64, u32) {
    match team {
        Team::College(p) => {
            let Some(d) = w.finance.college.get(p) else { return (0, 0, 0) };
            let seats = w.programs[p].stadium;
            if d.now.year == season {
                (d.home_games as u32, d.attendance as u64, seats)
            } else {
                d.seasons
                    .iter()
                    .find(|s| s.year == season)
                    .map_or((0, 0, seats), |s| (s.home_games as u32, s.attendance as u64, seats))
            }
        }
        Team::Nfl(t) => {
            let Some(c) = w.finance.nfl.get(t) else { return (0, 0, 0) };
            if c.now.year == season {
                let reg: Vec<&crate::world::finance::nfl::Gate> =
                    c.gates.iter().filter(|g| !g.preseason && !g.playoff).collect();
                (reg.len() as u32, reg.iter().map(|g| g.attendance as u64).sum(), c.home.capacity)
            } else {
                c.seasons
                    .iter()
                    .find(|s| s.year == season)
                    .map_or((0, 0, c.home.capacity), |s| (s.home_games as u32, s.attendance as u64, s.capacity))
            }
        }
        _ => (0, 0, 0),
    }
}

/// "Fill the stadium": the home crowds at `FULL_SHARE` of the seats or
/// more across the season. At risk when one more home game a tenth of the
/// seats above or below the mark would flip it.
fn crowds(w: &World, team: Team, season: i32) -> Reading {
    let (games, people, seats) = gates(w, team, season);
    if games == 0 || seats == 0 {
        return Reading { now: "No home game yet".into(), ..Reading::default() };
    }
    let all = games as f64 * seats as f64;
    let share = people as f64 / all;
    let ok = share >= FULL_SHARE;
    let spare = people as f64 - FULL_SHARE * all;
    Reading {
        pass: ok,
        heading: ok,
        close: spare.abs() < 0.1 * seats as f64,
        started: true,
        now: format!(
            "{:.0}% full over {games} home {} · {:.0}% the mark",
            100.0 * share,
            super::noun(games as i64, "game"),
            100.0 * FULL_SHARE
        ),
        scale: Some(Scale { have: share.min(1.0), mark: FULL_SHARE, top: 1.0, low: false }),
        ..Reading::default()
    }
}

/// A season term you bargained (lane N2): the term's own verdict
/// (`terms::met`), heading by the record where it is about wins, a
/// postseason or a title.
fn measure(w: &World, team: Team, season: i32, u: &super::usage::Usage, ahead: bool) -> Reading {
    use super::usage::What;
    let met = super::terms::met(w, super::terms::Who::Team(team), u, season) == Some(true);
    let mut r = match u.what {
        _ if ahead => Reading { now: format!("The {season} season hasn't started"), ..Reading::default() },
        What::Wins if !u.most => wins(w, team, season, u.n.round().max(0.0) as u32),
        What::Postseason => read(w, team, bar_goals::at_level(w, team, GoalKind::Postseason), season),
        What::Title => title(w, team, season),
        _ => {
            let v = super::terms::value(w, super::terms::Who::Team(team), u, season);
            Reading {
                heading: met,
                started: v.is_some(),
                now: v.map_or(String::new(), |v| format!("{v:.0} now")),
                ..Reading::default()
            }
        }
    };
    // The verdict is the term's own.
    r.pass = met;
    if r.decided && !ahead {
        r.heading = met;
    }
    r
}
