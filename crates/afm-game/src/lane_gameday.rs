//! Lane commands: gameday (docs/final-build/plan.md). `call` answers the
//! commands this lane owns and returns None for any other.
//!
//! Section 9, game day control (`docs/design/game-day.md`): the game day
//! screen (your staff's opponent report, the tapes you study and their
//! hints, your plan and game rules, which snaps stop for you), your game
//! played live snap by snap, and the game page of every game you kept.

pub(crate) mod after;
pub(crate) mod fans;
pub(crate) mod film;
pub(crate) mod lineup;
pub(crate) mod option_week;
pub(crate) mod page;
pub(crate) mod talk;

use std::collections::HashMap;

use afm_engine::calendar::{Date, Level as CalLevel};
use afm_engine::game::calling::{self, FourthDown};
use afm_engine::game::live::{
    self, Ask, BracketWhen, CallClock, Input, Pending, PlanChange, Settings, StopMode, Tempo, TossChoice, View,
};
use afm_engine::game::option;
use afm_engine::game::playbook::{
    Backfield, Coverage, DefCall, DefPersonnel, Formation, FrontLook, Motion, OffCall, PASS_CONCEPTS, PlayKind,
    Pressure, RUN_CONCEPTS, RunConcept, Set, Stunt, call_family,
};
use afm_engine::game::sim::out_for;
use afm_engine::game::stats::{self, GameStats, PlayRecord, PlayType};
use afm_engine::game::win_chance;
use afm_engine::game::{GameResult, GameTeam};
use afm_engine::world::World;
use serde_json::{Value, json};

use crate::lane_boards::flow::Wp;
use crate::looks;
use crate::views::{self, TeamRef};
use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let r = match cmd {
        "gameday" => game.w().map(hub),
        // The morning after a game (sanity check J22).
        "gameday_after" => game.w().and_then(after::page),
        "gameday_now" => game.w().map(now),
        "gameday_settings" => game.wm().and_then(|w| set_settings(w, args)),
        "gameday_rules" => game.wm().and_then(|w| set_rules(w, args)),
        "gameday_plan" => game.wm().and_then(|w| set_plan(w, args)),
        "gameday_study" => game.wm().and_then(|w| study(w, args)),
        "gameday_hint" => game.wm().and_then(|w| hint(w, args)),
        "gameday_kickoff" => game.wm().and_then(|w| {
            w.start_live()?;
            live_state(w)
        }),
        "talk_room" => game.w().and_then(|w| talk::room(w, args)),
        "talk_say" => game.wm().and_then(|w| talk::say(w, args)),
        "live" => game.wm().and_then(live_state),
        "live_card" => game.wm().and_then(|w| custom_card(w, args)),
        "live_answer" => game.wm().and_then(|w| answer(w, args)),
        "live_take" => game.wm().and_then(|w| {
            let l = w.live.as_mut().ok_or("No game is being played.")?;
            l.game.ctl.take_next = true;
            live_state(w)
        }),
        "live_staff" => game.wm().and_then(|w| {
            // A game stopped for the night waits for its other day.
            if !asleep(w) {
                w.live.as_mut().ok_or("No game is being played.")?.staff_to_the_end();
            }
            live_state(w)
        }),
        "live_frames" => game.wm().and_then(|w| frames(w, args)),
        "game_page" => game.w().and_then(|w| {
            let k = args.get("index").and_then(Value::as_u64).ok_or("Missing index.")? as usize;
            page::game_page(w, k)
        }),
        "fans_game" => game.w().and_then(|w| {
            let k = args.get("index").and_then(Value::as_u64).ok_or("Missing index.")? as usize;
            fans::game(w, k)
        }),
        _ => return None,
    };
    Some(r)
}

// ------------------------------------------------------------ helpers

pub(crate) fn team_ref(level: CalLevel, t: usize) -> TeamRef {
    match level {
        CalLevel::Nfl => TeamRef::Nfl(t),
        CalLevel::HighSchool => TeamRef::HighSchool(t),
        CalLevel::Other => TeamRef::Other(t),
        _ => TeamRef::College(t),
    }
}

/// Your staff's report on any team you play, from the tapes you hold of it
/// (the schedule page's scouting link, update 2, lane 6): the same report
/// as game week's for your next opponent.
pub(crate) fn scout_report(w: &World, opp: usize) -> Option<Value> {
    let (level, t) = w.seat_team()?;
    let tapes = w.tapes_of(opp);
    let names = names(w, &[team_ref(level, t), team_ref(level, opp)]);
    // Seeded by what is held: game week's seed for your next opponent, so
    // both reports agree, and the newest tape's date for anyone else, so
    // the figures hold from day to day until a new tape comes in.
    let date = next_game(w)
        .filter(|n| n.opp == opp)
        .map(|n| n.date)
        .or_else(|| tapes.first().map(|t| t.date))
        .unwrap_or(w.today);
    Some(film::report(
        &tapes,
        opp,
        w.seat_film_study(),
        w.options.seed ^ (date.0 as u32).rotate_left(9),
        &names,
        Vec::new(),
    ))
}

/// Every player on both teams' books: id to (name, position).
pub(crate) fn names(w: &World, teams: &[TeamRef]) -> film::Names {
    let mut m = HashMap::new();
    for &t in teams {
        for k in views::roster_people(w, t) {
            let p = &w.people[k];
            m.insert(p.player.id, (p.name.clone(), p.player.position.name().to_string()));
        }
    }
    m
}

/// Players on the tapes who have left the two rosters since (drafted,
/// graduated, transferred, cut) keep their names on the film.
pub(crate) fn add_tape_names(w: &World, m: &mut film::Names, tapes: &[&afm_engine::world::tape::Tape]) {
    for t in tapes {
        let ids = t
            .protection
            .iter()
            .map(|x| x.1)
            .chain(t.rush.iter().map(|x| x.1))
            .chain(t.snaps.iter().flat_map(|x| [x.returner, x.passer, x.target, x.carrier, x.defender]).flatten());
        for id in ids {
            if m.contains_key(&id) {
                continue;
            }
            if let Some(k) = views::person_index(w, id) {
                let p = &w.people[k];
                m.insert(id, (p.name.clone(), p.player.position.name().to_string()));
            }
        }
    }
}

fn clock_text(secs: f64) -> String {
    // College and high school overtime has no clock.
    if secs >= 1.0e6 {
        return String::new();
    }
    let s = secs.max(0.0).round() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// "OWN 25", "50", "OPP 30" from yards to the goal line.
fn spot(to_goal: f64) -> String {
    let y = to_goal.round() as i32;
    if y == 50 {
        "50".into()
    } else if y > 50 {
        format!("OWN {}", 100 - y)
    } else {
        format!("OPP {y}")
    }
}

fn down_text(down: u8, togo: f64, to_goal: f64) -> String {
    let d = ["1st", "2nd", "3rd", "4th"].get(down.clamp(1, 4) as usize - 1).copied().unwrap_or("1st");
    let t = if togo >= to_goal - 0.5 {
        "goal".to_string()
    } else if togo < 0.75 {
        "inches".to_string()
    } else {
        format!("{}", togo.round().max(1.0))
    };
    format!("{d} & {t}")
}

fn quarter_text(q: u8, ot: bool) -> String {
    if ot || q > 4 { "OT".into() } else { format!("Q{q}") }
}

/// Your next game: date, opponent, home or away, neutral site, the
/// game's name and why it matters.
pub(crate) struct Next {
    pub(crate) date: Date,
    pub(crate) opp: usize,
    pub(crate) home: bool,
    pub(crate) neutral: bool,
    pub(crate) name: Option<String>,
    pub(crate) why: Vec<String>,
    pub(crate) kick: Option<String>,
    /// Kickoff, minutes after midnight (the pregame clock).
    pub(crate) kick_min: Option<u32>,
}

pub(crate) fn next_game(w: &World) -> Option<Next> {
    let (level, t) = w.seat_team()?;
    // Today's game as the day builds it (playoff rounds included).
    if let Some(s) = w.live.as_ref().filter(|l| l.date == w.today) {
        let home = s.teams[0] == t;
        return Some(Next {
            date: s.date,
            opp: s.teams[if home { 1 } else { 0 }],
            home,
            neutral: s.game.params.neutral,
            name: (level == CalLevel::College).then(|| w.college_fixture_on(t, s.date)?.name).flatten(),
            why: Vec::new(),
            kick: None,
            kick_min: None,
        });
    }
    let today = w.today;
    // Kickoffs on your local clock (the six-part day).
    let local = |d: Date, m: u32| w.local(afm_engine::calendar::Moment { date: d, minute: m as u16 }).minute as u32;
    match level {
        CalLevel::College => w
            .college_fixtures(Some(t))
            .into_iter()
            .filter(|f| f.date >= today && f.score.is_none() && !f.cancelled)
            .min_by_key(|f| f.date)
            .map(|f| Next {
                date: f.date,
                opp: if f.home == t { f.away } else { f.home },
                home: f.home == t,
                neutral: f.neutral,
                name: f.name,
                why: f.why.iter().map(|s| s.to_string()).collect(),
                kick: Some(kick_text(local(f.date, f.kickoff.0 as u32 * 60 + f.kickoff.1 as u32))),
                kick_min: Some(local(f.date, f.kickoff.0 as u32 * 60 + f.kickoff.1 as u32)),
            }),
        CalLevel::Nfl => {
            w.nfl_fixtures(Some(t)).into_iter().find(|f| !f.played && f.when.is_some_and(|d| d >= today)).map(|f| {
                Next {
                    date: f.when.unwrap_or(today),
                    opp: if f.home == t { f.away } else { f.home },
                    home: f.home == t,
                    neutral: f.neutral,
                    name: Some(format!("Week {}", f.week)),
                    why: Vec::new(),
                    kick: f.minute.map(|m| kick_text(local(f.when.unwrap_or(today), m as u32))),
                    kick_min: f.minute.map(|m| local(f.when.unwrap_or(today), m as u32)),
                }
            })
        }
        CalLevel::HighSchool => w.hs_fixtures(t).into_iter().find(|f| f.date >= today).map(|f| Next {
            date: f.date,
            opp: if f.home == t { f.away } else { f.home },
            home: f.home == t,
            neutral: false,
            name: f.playoff.then(|| "Playoffs".to_string()),
            why: Vec::new(),
            kick: Some(kick_text(19 * 60)),
            kick_min: Some(19 * 60),
        }),
        CalLevel::Other => {
            afm_engine::world::pro::other::seat_fixtures(w).into_iter().find(|f| f.0 >= today).map(|(date, h, a)| {
                Next {
                    date,
                    opp: if h == t { a } else { h },
                    home: h == t,
                    neutral: false,
                    name: None,
                    why: Vec::new(),
                    kick: None,
                    kick_min: None,
                }
            })
        }
        _ => None,
    }
    .or_else(|| {
        // A playoff game today that no schedule lists yet.
        let s = w.seat_setup_today()?;
        let home = s.teams[0] == t;
        Some(Next {
            date: today,
            opp: s.teams[if home { 1 } else { 0 }],
            home,
            neutral: s.params.neutral,
            name: Some("Playoffs".into()),
            why: Vec::new(),
            kick: None,
            kick_min: None,
        })
    })
}

/// A local kickoff minute to "8 PM" or "7:30 PM" (`calendar::text`).
fn kick_text(m: u32) -> String {
    afm_engine::calendar::clock(m as u16)
}

/// Film time for a week (lane 9, SK60): one ledger for all your film,
/// lane 7's weekly hours on the real calendar at the hours you work (game
/// prep included in a game week); a tape takes 3 of them.
fn film_budget(w: &World, _game: Date) -> (f64, f64) {
    (afm_engine::world::scouting::film::time::budget(w) as f64, 3.0)
}

// ------------------------------------------------------------ the game day screen

/// What Continue needs to know: is your game today, is it under way, and
/// do any snaps stop for you.
fn now(w: &World) -> Value {
    let live = w.live.as_ref().filter(|l| l.date == w.today).map(|l| {
        let mut g = l.game.clone();
        match g.run().pending {
            // Lightning stopped it for the night: Continue plays the day on.
            p if w.live_sleeps(p.as_ref()) => "asleep",
            Some(_) => "live",
            None => "final",
        }
    });
    let today = live.is_some() || w.seat_setup_today().is_some();
    let stop = match w.gameday.settings.stop {
        StopMode::Situations => "situations",
        StopMode::EverySnap => "every",
        StopMode::Off => "off",
    };
    // The clock stands at your kickoff (the six-part day: the game plays in
    // its kickoff's section; the sections before it are game morning).
    let at_kick = w.kickoff_come();
    json!({ "today": today, "live": live.unwrap_or("none"), "stop": stop, "at_kick": at_kick,
        "kick": w.seat_kickoff(w.today).map(|k| w.clock_of(k)) })
}

/// Why your team has no next game to show, in the same words on every page
/// that plans for one: Game day, the game plan, the next opponent.
pub(crate) fn no_game(w: &World) -> String {
    w.seat_team().map_or_else(|| "You have no team.".into(), |(level, t)| no_game_why(w, level, t))
}

/// What Game day says with no game of yours on a schedule (sanity check
/// O2, with H2's last part): it reads the calendar for the season your
/// next game belongs to (`World::seat_season_ahead`), when that season
/// opens and when its schedule is set. "Your season is over" only for a
/// season you coached a game of: a coach hired today reads where his
/// first game comes.
fn no_game_why(w: &World, level: CalLevel, t: usize) -> String {
    let now = w.season_now();
    let ahead = w.seat_season_ahead();
    let day = views::date_text;
    let coached = w.seat_games().iter().any(|g| g.level == level && g.teams.contains(&t) && w.season_of(g.date) == now);
    let over = if coached { format!("Your {now} season is over. ") } else { String::new() };
    // In the playoff with the round before still to play: a bye, or a win
    // before the other game.
    if level == CalLevel::College
        && let Some(r) = w.playoff_road(t)
    {
        let place = r.ground().map_or_else(String::new, |g| match g.as_str() {
            "Home" => " at your place".into(),
            "Away" => " on the road".into(),
            g => format!(" at {g}"),
        });
        let meets = match (r.opponent(w), r.known) {
            (Some(o), Some(k)) => format!("You meet {o}, who play on {}.", day(k)),
            (Some(o), None) => format!("You meet {o}."),
            _ => "Who you meet is settled in the round before.".to_string(),
        };
        let bye = if r.bye {
            format!("You are the No. {} seed with a bye in the first round. ", r.seed)
        } else {
            String::new()
        };
        return format!("{bye}Your next game is the {}{place} on {}. {meets}", r.name, day(r.date));
    }
    // College: the regular season played, the bowls and the playoff still
    // to be picked.
    if level == CalLevel::College && w.awaiting_pick(t) {
        let regular = if coached { "Your regular season is over. " } else { "" };
        return format!(
            "{regular}Postseason games are set by {}: the conference title games first, then the bowls and the playoff. A game of yours shows here once it is set.",
            day(w.dates.selection_day)
        );
    }
    let d = w.season_dates(ahead);
    // The NFL's dates come out in May: until then a club knows its
    // opponents, not its days.
    if level == CalLevel::Nfl && w.today < d.schedule_release {
        let first = if coached { String::new() } else { format!("Your first game comes in the {ahead} season. ") };
        return format!(
            "{over}{first}The league releases the {ahead} schedule on {}; the season opens on {}.",
            day(d.schedule_release),
            day(d.nfl_kickoff)
        );
    }
    if ahead == now {
        // Still alive with no game set: a playoff round still to be drawn.
        return "Your next game is in the playoffs: it is set when this round ends.".into();
    }
    let opens = match level {
        CalLevel::Nfl => Some(d.nfl_kickoff),
        CalLevel::College => d.cfb_opener(),
        CalLevel::HighSchool => w
            .high_schools
            .get(t)
            .and_then(|h| w.states.get(h.state))
            .map(|s| afm_engine::world::hs_year::state_season_dates(&s.code, ahead).0),
        _ => None,
    };
    let set = w.football_year_start(ahead);
    let first = if coached { String::new() } else { format!("Your first game comes in the {ahead} season. ") };
    match opens {
        Some(o) => {
            format!("{over}{first}The {ahead} season opens on {}; your schedule is set on {}.", day(o), day(set))
        }
        None => format!("{over}{first}Your next game shows here once the {ahead} schedule is set."),
    }
}

fn hub(w: &World) -> Value {
    let Some((level, t)) = w.seat_team() else {
        return json!({ "has_game": false, "why": "You have no team." });
    };
    let me = team_ref(level, t);
    let settings = settings_json(w, &w.gameday.settings);
    let rules = rules_json(w);
    let mut calling = calling_record(w);
    let Some(n) = next_game(w) else {
        calling["season_over"] = json!(w.seat_season_ahead() > w.season_now());
        let why = no_game_why(w, level, t);
        return json!({ "has_game": false, "why": why, "me": views::team_brief(w, me), "settings": settings, "rules": rules, "calling": calling, "after": after::open(w) });
    };
    let opp = team_ref(level, n.opp);
    let mut names = names(w, &[me, opp]);
    let today = n.date == w.today;
    // The day's game as it will be played (game morning only).
    let setup = if today { w.seat_setup_today() } else { None };
    let tapes = w.tapes_of(n.opp);
    add_tape_names(w, &mut names, &tapes);
    let side = |tp: &afm_engine::world::tape::Tape| tp.side_of(n.opp).unwrap_or(0);
    let studied = |tp: &afm_engine::world::tape::Tape| {
        w.gameday.studied.iter().any(|s| s.0 == n.date && s.1 == tp.date && [s.2, s.3] == tp.teams)
    };
    let (budget, per) = film_budget(w, n.date);
    let used = afm_engine::world::scouting::film::time::used(w) as f64;
    let plan = &w.gameday.plan;
    let plan_now = plan.date == Some(n.date);
    let added = |tp: &afm_engine::world::tape::Tape, key: &str| {
        plan_now && plan.hints.iter().any(|h| h.0 == tp.date && [h.1, h.2] == tp.teams && h.3 == key)
    };
    // Each tape, and your finds on the tapes you studied (one hint a key:
    // the same habit on several tapes is one stronger hint).
    let mut finds: Vec<(film::Hint, Vec<Value>, bool)> = Vec::new();
    let tape_rows: Vec<Value> = tapes
        .iter()
        .map(|tp| {
            let s = side(tp);
            let other = tp.teams[1 - s as usize];
            let won = tp.score[s as usize] > tp.score[1 - s as usize];
            let st = studied(tp);
            let hints: Vec<Value> = if st {
                film::hints(tp, s, &names)
                    .into_iter()
                    .map(|h| {
                        let on = added(tp, &h.key);
                        let src = json!({ "date": tp.date.0, "home": tp.teams[0], "away": tp.teams[1] });
                        let v = hint_json(&h, &names, on, &src);
                        match finds.iter_mut().find(|f| f.0.key == h.key) {
                            Some(f) => {
                                f.0.hit += h.hit;
                                f.0.of += h.of;
                                f.1.push(src);
                                f.2 |= on;
                            }
                            None => finds.push((h, vec![src], on)),
                        }
                        v
                    })
                    .collect()
            } else {
                Vec::new()
            };
            json!({
                "date": views::date_text(tp.date),
                "key": { "date": tp.date.0, "home": tp.teams[0], "away": tp.teams[1] },
                "vs": tp.names[1 - s as usize],
                "vs_ref": views::team_brief(w, team_ref(level, other)),
                "home": s == 0,
                "score": format!("{} {}-{}", if won { "W" } else if tp.score[0] == tp.score[1] { "T" } else { "L" }, tp.score[s as usize], tp.score[1 - s as usize]),
                "snaps": tp.snaps.iter().filter(|x| !x.null && x.kind <= 1).count(),
                "studied": st,
                "hints": hints,
            })
        })
        .collect();
    let finds: Vec<Value> = finds
        .iter()
        .map(|(h, src, on)| {
            let mut v = hint_json(h, &names, *on, &src[0]);
            v["tapes"] = json!(src.len());
            v["sources"] = json!(src);
            if src.len() > 1 {
                v["text"] = json!(format!("{} Seen on {} tapes ({} of {} in all).", h.text, src.len(), h.hit, h.of));
            }
            v
        })
        .collect();
    // Who is out: your staff's list and theirs as public. Injury reports
    // come out in game week; months ahead there's nothing to report.
    let game_week = w.today.days_to(n.date) <= 7;
    let out_of = |tr: TeamRef| -> Vec<Value> {
        if !game_week {
            return Vec::new();
        }
        let r = views::roster(w, tr);
        r["rows"]
            .as_array()
            .map(|rows| {
                rows.iter()
                    .filter(|x| x["status"].as_str().is_some_and(|s| !s.is_empty()))
                    .take(14)
                    .map(|x| json!({ "id": x["id"], "text": format!("{} ({}): {}", x["name"].as_str().unwrap_or(""), x["pos"].as_str().unwrap_or(""), x["status"].as_str().unwrap_or("")) }))
                    .collect()
            })
            .unwrap_or_default()
    };
    let report = film::report(
        &tapes,
        n.opp,
        w.seat_film_study(),
        w.options.seed ^ (n.date.0 as u32).rotate_left(9),
        &names,
        out_of(opp),
    );
    // The plan's choices: their corners, receivers and quarterback (as
    // they dress today, else from their roster), and their returner.
    let options = plan_options(
        w,
        opp,
        setup.as_ref().map(|s| if s.teams[0] == n.opp { &s.home } else { &s.away }),
        &names,
        &tapes,
    );
    let pick = |x: Option<Option<u32>>| match x {
        None => json!("staff"),
        Some(None) => json!("none"),
        Some(Some(id)) => json!(id),
    };
    let weather = setup.as_ref().map(|s| weather_json(&s.params.cond, s.params.rules.level, n.home || n.neutral));
    let live = w.live.as_ref().filter(|l| l.date == w.today).map(|l| {
        let mut g = l.game.clone();
        let step = g.run();
        json!({ "over": step.pending.is_none(), "asleep": w.live_sleeps(step.pending.as_ref()), "score": step.view.score, "quarter": quarter_text(step.view.quarter, step.view.overtime), "clock": clock_text(step.view.clock) })
    });
    // Before a team's first game its record is last season's: say so.
    let records = [me, opp].map(|t| {
        let (text, when) = views::season_record(w, t);
        if when == "this season" { text } else { format!("{text} {when}") }
    });
    json!({
        "has_game": true,
        "job": w.game_job().map(|j| json!({ "offense": j.offense, "defense": j.defense, "covers": w.your_controls() })),
        // Suspended that day: who has it, and when you are back.
        "sits": crate::lane_compliance::sits::on_game(w, n.date),
        "today": today,
        "date": views::date_text(n.date),
        "in": w.today.days_to(n.date),
        "kick": n.kick,
        "level": match level {
            CalLevel::Nfl => "NFL",
            CalLevel::HighSchool => "High school",
            CalLevel::Other => afm_engine::world::pro::other::league_short(afm_engine::world::pro::other::league_of(t)),
            _ => "College",
        },
        "name": n.name,
        "why": n.why,
        "me": views::team_brief(w, me),
        "opp": views::team_brief(w, opp),
        "home": n.home,
        "neutral": n.neutral,
        "records": records,
        "weather": weather,
        "live": live,
        "can_kick_off": today && setup.is_some() && w.kickoff_come(),
        // The call sheet's parts you haven't looked at, for the hand-over.
        "unchecked": afm_engine::world::for_you::plan_waiting(w),
        "settings": settings,
        "rules": rules,
        "plan": {
            "now": plan_now,
            "target_cb": if plan_now { pick(plan.target_cb) } else { json!("staff") },
            "bracket": if plan_now { pick(plan.bracket) } else { json!("staff") },
            "bracket_when": if plan_now { plan.bracket_when } else { BracketWhen::default() },
            "spy": if plan_now { json!(plan.spy) } else { Value::Null },
            "kick_away": if plan_now { json!(plan.kick_away) } else { Value::Null },
            "draws": if plan_now { json!(plan.draws) } else { Value::Null },
            "options": options,
            "hints": if plan_now { plan.hints.len() } else { 0 },
        },
        "report": report,
        "option": option_week::next(w),
        "tapes": tape_rows,
        "finds": finds,
        "film": { "used": used, "budget": budget, "per_tape": per, "staff_eye": report["staff"] },
        "out_mine": out_of(me),
        "prep_mine": crate::lane_training::prep_report(w),
        "calling": calling,
        "after": after::open(w),
    })
}

fn hint_json(h: &film::Hint, n: &film::Names, added: bool, src: &Value) -> Value {
    json!({
        "key": h.key,
        "kind": h.kind,
        "unit": h.unit,
        "text": h.text,
        "tip": h.tip,
        "hit": h.hit,
        "of": h.of,
        "snaps": h.snaps,
        "effect": h.effect.words(n),
        "plan": h.effect != film::Effect::Note,
        "added": added,
        "src": src,
    })
}

/// Whether your sideline talks to the field by helmet radio (minor bug
/// B22): the NFL's, and college's from 2024; high schools signal it in
/// (the NFHS bars in-helmet audio). Of the other leagues, the AAF, the
/// XFL of 2020 and 2023, the USFL and the UFL had them; for the rest the
/// screen stays neutral (None).
fn helmet_radio(w: &World) -> Option<bool> {
    use afm_engine::world::pro::other;
    match w.seat_team() {
        Some((CalLevel::Nfl, _)) => Some(true),
        Some((CalLevel::College, _)) => Some(w.year >= 2024),
        Some((CalLevel::Other, f)) => {
            matches!(other::league_of(f), other::AAF | other::XFL20 | other::XFL23 | other::USFL22 | other::UFL24)
                .then_some(true)
        }
        _ => Some(false),
    }
}

fn settings_json(w: &World, s: &Settings) -> Value {
    json!({
        "radio": helmet_radio(w),
        "stop": match s.stop { StopMode::Situations => "situations", StopMode::EverySnap => "every", StopMode::Off => "off" },
        "situations": {
            "third_down": s.situations.third_down,
            "fourth_down": s.situations.fourth_down,
            "red_zone": s.situations.red_zone,
            "goal_line": s.situations.goal_line,
            "two_minute": s.situations.two_minute,
            "decisions": s.situations.decisions,
        },
        "clock": match s.clock { CallClock::Realism => "realism", CallClock::Learning => "learning" },
    })
}

/// The rules this game is played to: your standing rules, or this game's
/// own when game day changed them.
fn rules_json(w: &World) -> Value {
    let date = next_game(w).map_or(w.today, |n| n.date);
    let r = w.gameday.rules_for(date);
    let mut v = crate::lane_gameplan::rules::rules_json(&r);
    v["level"] = json!(w.seat_team().map(|x| x.0 == CalLevel::HighSchool));
    v["changed"] = json!(matches!(w.gameday.week_rules, Some((d, _)) if d == date));
    v["standing"] = crate::lane_gameplan::rules::rules_json(&w.gameday.rules);
    v
}

fn tempo_name(t: Tempo) -> &'static str {
    match t {
        Tempo::Normal => "normal",
        Tempo::Hurry => "hurry",
        Tempo::Milk => "milk",
    }
}

fn tempo_of(s: &str) -> Tempo {
    match s {
        "hurry" => Tempo::Hurry,
        "milk" => Tempo::Milk,
        _ => Tempo::Normal,
    }
}

fn weather_json(c: &afm_engine::game::Conditions, level: afm_engine::player::Level, home_end: bool) -> Value {
    let indoor = c.temperature >= 69.9 && c.temperature <= 72.1 && c.wind < 0.5 && !c.rain && !c.snow;
    let sky = if c.snow {
        "snow"
    } else if c.rain {
        "rain"
    } else if indoor {
        "indoors"
    } else {
        "dry"
    };
    // The kicking line from warmups (topic 3): about 50 yards for a good
    // NFL kicker in still air, each mph of wind along the field a yard
    // (proposed, not confirmed; the engine's own make chance decides).
    let base: f64 = match level {
        afm_engine::player::Level::NFL => 53.0,
        afm_engine::player::Level::HS => 38.0,
        _ => 47.0,
    };
    // Along the field in mph: `wind_along` is the share of it.
    let along = c.wind_along * c.wind;
    let cold = if c.temperature < 40.0 { (40.0 - c.temperature) / 10.0 } else { 0.0 };
    let alt = c.altitude / 1000.0;
    let with = (base + along.abs() * 0.6 - cold + alt).round();
    let against = (base - along.abs() * 0.6 - cold + alt).round();
    json!({
        "text": if indoor { "Indoors: no wind, 72°F".to_string() } else { format!("{:.0}°F, wind {:.0} mph, {sky}", c.temperature, c.wind) },
        "temperature": c.temperature.round(),
        "wind": c.wind.round(),
        "sky": sky,
        "crowd": (c.crowd * 100.0).round(),
        "kicking": if indoor || along.abs() < 3.0 {
            json!([format!("Field-goal line about {base:.0} yards toward either end")])
        } else {
            let (toward, away) = if (along > 0.0) == home_end { ("the open end", "the closed end") } else { ("the closed end", "the open end") };
            json!([format!("{with:.0} yards with the wind (toward {toward})"), format!("{against:.0} yards into it (toward {away})")])
        },
    })
}

/// The corners of a team you are about to play, the ones on their tapes most
/// first, for "whoever he covers" on your sheet.
pub(crate) fn corners_of(w: &World, level: CalLevel, opp: usize) -> Vec<(u32, String)> {
    let r = team_ref(level, opp);
    let v = plan_options(w, r, None, &names(w, &[r]), &w.tapes_of(opp));
    let list = v["corners"].as_array().cloned().unwrap_or_default();
    list.iter().filter_map(|c| Some((c["id"].as_u64()? as u32, c["name"].as_str()?.to_string()))).collect()
}

/// The matchup plan's choices.
fn plan_options(
    w: &World,
    opp: TeamRef,
    dressed: Option<&GameTeam>,
    names: &film::Names,
    tapes: &[&afm_engine::world::tape::Tape],
) -> Value {
    use afm_engine::positions::Position;
    // Who showed up on their tapes: starters play the snaps.
    let mut seen: HashMap<u32, u32> = HashMap::new();
    for t in tapes {
        for s in &t.snaps {
            for id in [s.passer, s.target, s.carrier, s.defender, s.returner].into_iter().flatten() {
                *seen.entry(id).or_default() += 1;
            }
        }
    }
    let pool: Vec<(u32, Position)> = match dressed {
        Some(t) => t.players.iter().map(|p| (p.id, p.position)).collect(),
        None => {
            views::roster_people(w, opp).iter().map(|&k| (w.people[k].player.id, w.people[k].player.position)).collect()
        }
    };
    let list = |ps: &[Position], n: usize| -> Vec<Value> {
        let mut v: Vec<(u32, u32)> =
            pool.iter().filter(|x| ps.contains(&x.1)).map(|x| (x.0, seen.get(&x.0).copied().unwrap_or(0))).collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.into_iter()
            .take(n)
            .map(|(id, k)| {
                let (nm, p) = names.get(&id).cloned().unwrap_or((format!("No. {id}"), String::new()));
                json!({ "id": id, "name": nm, "pos": p, "seen": k })
            })
            .collect()
    };
    json!({
        "corners": list(&[Position::CB], 4),
        "receivers": list(&[Position::WR, Position::TE], 5),
        "qbs": list(&[Position::QB], 2),
    })
}

/// Your play calling so far this season and in your career's kept games:
/// your own snaps against your staff's (topic 12: the world judges you by
/// results).
fn calling_record(w: &World) -> Value {
    let Some((_, t)) = w.seat_team() else { return Value::Null };
    let mut mine = (0u32, 0.0f64, 0u32);
    let mut staff = (0u32, 0.0f64, 0u32);
    let mut games = 0;
    for g in w.seat_games().iter().filter(|g| g.date.parts().0 >= w.year - 1 || g.date >= w.today.add(-200)) {
        let Some(side) = g.teams.iter().position(|&x| x == t) else { continue };
        let mut any = false;
        for r in &g.stats.plays {
            if !matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) || r.nullified {
                continue;
            }
            let yours = (r.offense == side && r.yours & 1 != 0) || (r.offense != side && r.yours & 2 != 0);
            let epa = if r.offense == side { r.epa } else { -r.epa };
            let ok = success(r) == (r.offense == side);
            let e = if yours { &mut mine } else { &mut staff };
            e.0 += 1;
            e.1 += epa;
            e.2 += ok as u32;
            any |= yours;
        }
        games += any as u32;
    }
    let row = |x: (u32, f64, u32)| json!({ "snaps": x.0, "epa": if x.0 > 0 { x.1 / x.0 as f64 } else { 0.0 }, "success": if x.0 > 0 { 100.0 * x.2 as f64 / x.0 as f64 } else { 0.0 } });
    json!({ "games": games, "yours": row(mine), "staff": row(staff) })
}

/// A successful snap for the offense: 40% of the distance on 1st down,
/// 60% on 2nd, all of it on 3rd and 4th (the usual definition).
pub(crate) fn success(r: &PlayRecord) -> bool {
    r.on_schedule()
}

// ------------------------------------------------------------ the week's work

fn set_settings(w: &mut World, a: &Value) -> Reply {
    let s = &mut w.gameday.settings;
    if let Some(v) = a.get("stop").and_then(Value::as_str) {
        s.stop = match v {
            "every" => StopMode::EverySnap,
            "off" => StopMode::Off,
            _ => StopMode::Situations,
        };
    }
    if let Some(x) = a.get("situations") {
        let b = |k: &str, d: bool| x.get(k).and_then(Value::as_bool).unwrap_or(d);
        let t = &mut s.situations;
        t.third_down = b("third_down", t.third_down);
        t.fourth_down = b("fourth_down", t.fourth_down);
        t.red_zone = b("red_zone", t.red_zone);
        t.goal_line = b("goal_line", t.goal_line);
        t.two_minute = b("two_minute", t.two_minute);
        t.decisions = b("decisions", t.decisions);
    }
    if let Some(v) = a.get("clock").and_then(Value::as_str) {
        s.clock = if v == "realism" { CallClock::Realism } else { CallClock::Learning };
    }
    let now = *s;
    // A game under way takes the new settings from its next snap on.
    if let Some(l) = w.live.as_mut() {
        l.game.ctl.settings = now;
    }
    Ok(json!({ "settings": settings_json(w, &now) }))
}

/// Game day changes the rules for this one game only (update 2, G4): the
/// standing rules stay on the Plans page and come back the week after.
/// A new 4th-down preset here keeps your own chart cells.
fn set_rules(w: &mut World, a: &Value) -> Reply {
    let mut a = a.clone();
    if let Some(o) = a.as_object_mut() {
        o.insert("week".into(), json!(true));
        o.entry("keep_cells").or_insert(json!(true));
    }
    crate::lane_gameplan::rules::set(w, &a)?;
    Ok(hub(w))
}

/// The week's plan is for your next game; a plan for an older game is
/// dropped.
fn plan_for_next(w: &mut World) -> Result<Date, String> {
    let d = next_game(w).ok_or("No game left on your schedule.")?.date;
    if w.gameday.plan.date != Some(d) {
        w.gameday.plan = Default::default();
        w.gameday.plan.date = Some(d);
    }
    Ok(d)
}

fn pick_of(v: &Value) -> Option<Option<u32>> {
    match v {
        Value::Number(n) => Some(n.as_u64().map(|x| x as u32)),
        Value::String(s) if s == "none" => Some(None),
        _ => None,
    }
}

/// An assistant plans his own side: the corner to throw at and the draws
/// are the offense's, the bracket and the spy the defense's, the kicks the
/// head coach's.
fn plan_job(w: &World, j: &live::Job, has: impl Fn(&str) -> bool) -> Result<(), String> {
    let theirs = (!j.offense && (has("target_cb") || has("draws")))
        || (!j.defense && (has("bracket") || has("bracket_when") || has("spy")))
        || has("kick_away");
    if theirs {
        return Err(format!("That isn't your part of the plan. Your job covers {}.", w.your_controls()));
    }
    Ok(())
}

fn set_plan(w: &mut World, a: &Value) -> Reply {
    if w.live.as_ref().is_some_and(|l| l.date == w.today) {
        return Err("The game is under way: change the plan from the sideline.".into());
    }
    if let Some(j) = w.game_job() {
        plan_job(w, &j, |k| a.get(k).is_some())?;
    }
    plan_for_next(w)?;
    let p = &mut w.gameday.plan;
    if let Some(v) = a.get("target_cb") {
        p.target_cb = pick_of(v);
    }
    if let Some(v) = a.get("bracket") {
        p.bracket = pick_of(v);
    }
    if let Some(v) = a.get("bracket_when") {
        p.bracket_when = serde_json::from_value(v.clone()).map_err(|_| "No such choice.")?;
    }
    if let Some(v) = a.get("spy") {
        p.spy = v.as_bool();
    }
    if let Some(v) = a.get("kick_away") {
        p.kick_away = v.as_bool();
    }
    if let Some(v) = a.get("draws") {
        p.draws = v.as_bool();
    }
    Ok(hub(w))
}

fn tape_key(a: &Value) -> Result<(Date, usize, usize), String> {
    let n = |k: &str| a.get(k).and_then(Value::as_u64).ok_or(format!("Missing {k}."));
    Ok((Date(n("date")? as i32), n("home")? as usize, n("away")? as usize))
}

fn study(w: &mut World, a: &Value) -> Reply {
    let (d, h, aw) = tape_key(a)?;
    let next = next_game(w).ok_or("No game left on your schedule.")?;
    if !w.gameday.tapes.iter().any(|t| t.date == d && t.teams == [h, aw]) {
        return Err("That tape is no longer in your film room.".into());
    }
    if w.gameday.studied.iter().any(|s| s.0 == next.date && s.1 == d && [s.2, s.3] == [h, aw]) {
        return Ok(hub(w));
    }
    let (budget, per) = film_budget(w, next.date);
    let used = afm_engine::world::scouting::film::time::used(w) as f64;
    if afm_engine::world::scouting::film::time::rested(w) {
        return Err("You're home resting: no film until you're back.".into());
    }
    if used + per > budget + 0.01 {
        return Err(format!("Your film time this week is spent: {used:.0} of {budget:.0} hours."));
    }
    afm_engine::world::scouting::film::time::charge(w, per as f32, None);
    w.gameday.studied.push((next.date, d, h, aw));
    // Only this season's study is kept.
    let cut = w.today.add(-200);
    w.gameday.studied.retain(|s| s.0 >= cut);
    Ok(hub(w))
}

pub(crate) fn hint(w: &mut World, a: &Value) -> Reply {
    let (d, h, aw) = tape_key(a)?;
    let key = a.get("key").and_then(Value::as_str).ok_or("Missing key.")?.to_string();
    let add = a.get("add").and_then(Value::as_bool).unwrap_or(true);
    if w.live.as_ref().is_some_and(|l| l.date == w.today) {
        return Err("The game is under way: the plan is set.".into());
    }
    let next = plan_for_next(w)?;
    let (level, t) = w.seat_team().ok_or("You have no team.")?;
    let tape = w.gameday.tapes.iter().find(|x| x.date == d && x.teams == [h, aw]).ok_or("That tape is gone.")?;
    let opp = next_game(w).map(|n| n.opp).ok_or("No game.")?;
    let side = tape.side_of(opp).ok_or("That tape isn't of your next opponent.")?;
    let mut names = names(w, &[team_ref(level, t), team_ref(level, opp)]);
    add_tape_names(w, &mut names, &[tape]);
    let found =
        film::hints(tape, side, &names).into_iter().find(|x| x.key == key).ok_or("That hint is not on this tape.")?;
    if found.effect == film::Effect::Note {
        return Err("Nothing in the plan answers that one: the battles decide it.".into());
    }
    let part = match found.effect {
        film::Effect::TargetCb(_) => "target_cb",
        film::Effect::Bracket(_) => "bracket",
        film::Effect::Spy => "spy",
        film::Effect::KickAway => "kick_away",
        film::Effect::Draws => "draws",
        _ => "",
    };
    if let Some(j) = w.game_job() {
        plan_job(w, &j, |k| k == part)?;
    }
    let p = &mut w.gameday.plan;
    p.hints.retain(|x| !(x.0 == d && [x.1, x.2] == [h, aw] && x.3 == key));
    // The same habit on another tape still in the plan keeps its change.
    let still = p.hints.iter().any(|x| x.3 == key);
    if add {
        match found.effect {
            film::Effect::TargetCb(id) => p.target_cb = Some(Some(id)),
            film::Effect::Bracket(id) => p.bracket = Some(Some(id)),
            film::Effect::Spy => p.spy = Some(true),
            film::Effect::KickAway => p.kick_away = Some(true),
            film::Effect::Draws => p.draws = Some(true),
            _ => {}
        }
        p.hints.push((d, h, aw, key, found.snaps));
    } else if !still {
        // Taking a hint out gives its part of the plan back to your staff.
        match found.effect {
            film::Effect::TargetCb(id) if p.target_cb == Some(Some(id)) => p.target_cb = None,
            film::Effect::Bracket(id) if p.bracket == Some(Some(id)) => p.bracket = None,
            film::Effect::Spy if p.spy == Some(true) => p.spy = None,
            film::Effect::KickAway if p.kick_away == Some(true) => p.kick_away = None,
            film::Effect::Draws if p.draws == Some(true) => p.draws = None,
            _ => {}
        }
    }
    let _ = next;
    Ok(hub(w))
}

// ------------------------------------------------------------ the live game

/// What you can order on an option, empty on any other play.
fn orders_json(c: &OffCall) -> Vec<&'static str> {
    match c.kind {
        PlayKind::Run(rc) => option::orders(rc).iter().map(|o| o.name()).collect(),
        _ => Vec::new(),
    }
}

/// Your order on the call, "read" or nothing for his own read.
fn with_order(mut c: OffCall, a: &Value) -> Result<OffCall, String> {
    let Some(o) = a.get("order").and_then(Value::as_str).filter(|o| !matches!(*o, "" | "read")) else { return Ok(c) };
    c.order = option::Order::of(o);
    if c.ordered().is_none() {
        return Err(format!("He can't {o} it on that play."));
    }
    Ok(c)
}

/// The first look you named on a call (`looks::parse`); nothing sent leaves
/// the one on the card.
fn with_look(mut c: OffCall, a: &Value) -> Result<OffCall, String> {
    if let Some(l) = a.get("look").and_then(Value::as_str) {
        c.look = looks::parse(l)?;
        if c.look.is_some() && !afm_engine::game::first_look::can_name(&c) {
            return Err("Only a pass that is read in order takes a first look.".into());
        }
    }
    Ok(c)
}

fn off_json(c: &OffCall, today: &[&PlayRecord]) -> Value {
    let f = c.formation;
    let back = match f.backfield {
        Backfield::Shotgun => "shotgun",
        Backfield::Pistol => "pistol",
        Backfield::UnderCenter => "under center",
    };
    let play = c.describe();
    // How it has worked today: the same play from your side.
    let same: Vec<&&PlayRecord> = today.iter().filter(|r| r.call.contains(&play)).collect();
    let yds: f64 = same.iter().map(|r| r.yards).sum();
    let run = matches!(c.kind, PlayKind::Run(_));
    json!({
        "look": format!("{} personnel, {back}, {}", f.personnel.name(), f.set.name()),
        "play": play,
        "why": c.why,
        "family": call_family(c.kind).name(),
        "run": run,
        // On an option: what you can order instead of his read.
        "orders": orders_json(c),
        "kind": match c.kind { PlayKind::Run(_) => "run", PlayKind::Pass(_) => "pass", PlayKind::Rpo(..) => "RPO", PlayKind::Kneel => "kneel", PlayKind::Spike => "spike" },
        "today": if same.is_empty() { Value::Null } else { json!({ "n": same.len(), "yds": yds / same.len() as f64 }) },
    })
}

fn def_json(c: &DefCall, today: &[&PlayRecord]) -> Value {
    let text = c.describe();
    let same: Vec<&&PlayRecord> = today.iter().filter(|r| r.defense_call == text).collect();
    let yds: f64 = same.iter().map(|r| r.yards).sum();
    json!({
        "text": text,
        "personnel": format!("{:?}", c.personnel),
        "coverage": c.coverage.name(),
        "pressure": c.pressure.name(),
        "front": c.front.name(),
        "stunt": c.stunt.name(),
        "disguise": c.disguise,
        "spy": c.spy,
        "man": c.coverage.is_man(),
        "deep": c.coverage.high(),
        "today": if same.is_empty() { Value::Null } else { json!({ "n": same.len(), "yds": yds / same.len() as f64 }) },
    })
}

fn toss_name(t: TossChoice) -> &'static str {
    match t {
        TossChoice::Receive => "receive",
        TossChoice::Defer => "defer",
        TossChoice::Kick => "kick",
        TossChoice::Goal => "goal",
        TossChoice::DefenseFirst => "defense_first",
        TossChoice::OffenseFirst => "offense_first",
    }
}

fn fourth_name(f: FourthDown) -> &'static str {
    match f {
        FourthDown::Go => "go",
        FourthDown::Punt => "punt",
        FourthDown::FieldGoal => "fg",
    }
}

/// The home side's win chance now, on the same model as the chart and the
/// feed: before the snap, the try or the kickoff that comes next, and the
/// final once it is over.
fn live_wp(m: &Wp, s: &GameStats, step: &live::Step, over: bool) -> f64 {
    let v = &step.view;
    if over {
        return match s.score[0].cmp(&s.score[1]) {
            std::cmp::Ordering::Greater => 1.0,
            std::cmp::Ordering::Less => 0.0,
            _ => 0.5,
        };
    }
    let o = v.poss.min(1);
    let state = win_chance::State {
        quarter: v.quarter,
        clock: v.clock.max(0.0),
        lead: (v.score[o] - v.score[1 - o]) as f64,
        down: v.down.max(1),
        togo: if v.togo > 0.0 { v.togo } else { 10.0 },
        yl: (100.0 - v.x).clamp(0.5, 99.5),
        timeouts: [v.timeouts[o], v.timeouts[1 - o]],
        spread: 0.0,
        answering: false,
    };
    let next = match step.pending.as_ref().map(|p| p.ask) {
        Some(Ask::Pat) => win_chance::Next::Try { two: false },
        Some(Ask::Onside | Ask::Toss | Ask::Halftime) => win_chance::Next::Kickoff,
        _ => win_chance::Next::Snap,
    };
    win_chance::home_now(&m.p, &s.plays, next, o, state, m.home_spread)
}

fn view_json(v: &View, mine: usize, rules_q: f64, wp_home: f64) -> Value {
    let to_goal = 100.0 - v.x;
    json!({
        "quarter": v.quarter,
        "q": quarter_text(v.quarter, v.overtime),
        "clock": clock_text(v.clock),
        "secs": v.clock,
        "overtime": v.overtime,
        "poss": v.poss,
        "ours": v.poss == mine,
        "x": v.x,
        "ball_y": v.ball_y,
        "spot": spot(to_goal),
        "down": v.down,
        "dd": down_text(v.down, v.togo, to_goal),
        "togo": v.togo,
        "to_goal": to_goal,
        "score": v.score,
        "timeouts": v.timeouts,
        "challenges": v.challenges,
        "running": v.running,
        "wp_home": wp_home,
        "wp_mine": if mine == 0 { wp_home } else { 1.0 - wp_home },
        "plays": v.plays,
        "tempo": tempo_name(v.tempo),
        "wind_home": v.wind_home,
        "quarter_len": rules_q,
    })
}

fn pending_json(
    p: &Pending,
    mine: usize,
    rules_q: f64,
    today: &[&PlayRecord],
    names: &film::Names,
    can_defer: bool,
    wp_home: f64,
) -> Value {
    let ask = match p.ask {
        Ask::Snap => "snap",
        Ask::Defense => "defense",
        Ask::Pat => "pat",
        Ask::Onside => "onside",
        Ask::Toss => "toss",
        Ask::Challenge => "challenge",
        Ask::Halftime => "halftime",
        Ask::EndEarly => "end_early",
        Ask::Overnight => "overnight",
    };
    let mut offense: Vec<Value> = Vec::new();
    if let Some(c) = &p.staff_off {
        let mut v = off_json(c, today);
        v["staff"] = json!(true);
        offense.push(v);
    }
    offense.extend(p.off_options.iter().map(|c| off_json(c, today)));
    let name = |id: u32| names.get(&id).map_or(format!("No. {id}"), |x| x.0.clone());
    for (v, c) in offense.iter_mut().zip(&p.cards) {
        v["first"] = looks::live_card(c, today, &name);
    }
    let mut defense: Vec<Value> = Vec::new();
    if let Some(c) = &p.staff_def {
        let mut v = def_json(c, today);
        v["staff"] = json!(true);
        defense.push(v);
    }
    defense.extend(p.def_options.iter().map(|c| def_json(c, today)));
    let toss: Vec<&str> = if p.ask == Ask::Toss {
        if p.view.overtime {
            if p.view.quarter >= 5
                && p.staff_toss.is_some_and(|t| matches!(t, TossChoice::DefenseFirst | TossChoice::OffenseFirst))
            {
                vec!["defense_first", "offense_first"]
            } else {
                vec!["receive", "kick"]
            }
        } else if can_defer {
            vec!["receive", "defer", "kick", "goal"]
        } else {
            vec!["receive", "kick", "goal"]
        }
    } else {
        Vec::new()
    };
    json!({
        "ask": ask,
        "view": view_json(&p.view, mine, rules_q, wp_home),
        "staff_fourth": p.staff_fourth.map(fourth_name),
        "staff_two": p.staff_two,
        // Their foul on your touchdown, yours to take on the try or later.
        "td_foul": p.td_foul.map(|f| json!({
            "text": page::with_names(&format!("{} on #{}", f.kind.name(), f.player), names),
            "yards": f.yards,
            "later": match f.later {
                live::TdFoulLater::Kickoff => "kickoff",
                live::TdFoulLater::Series => "series",
            },
            "two_from": f.two_from,
            "kick_from": f.kick_from,
            "staff_try": f.staff_try,
        })),
        // A flag on your try: what it leaves you.
        "try_foul": p.try_foul.map(|f| json!({
            "text": page::with_names(&format!("{} on #{}", f.kind.name(), f.player), names),
            "theirs": f.theirs,
            "two": f.two,
            "good": f.good,
            "carry": f.carry.map(|(yards, on)| json!({
                "yards": yards,
                "on": match on {
                    live::TdFoulLater::Kickoff => "kickoff",
                    live::TdFoulLater::Series => "series",
                },
            })),
            "two_from": f.two_from,
            "kick_from": f.kick_from,
            "staff_keep": f.staff_keep,
        })),
        "staff_onside": p.staff_onside,
        "staff_end": p.staff_end,
        "staff_toss": p.staff_toss.map(toss_name),
        "staff_challenge": p.staff_challenge,
        "free_kick": p.free_kick,
        "offense": offense,
        "defense": defense,
        "their_personnel": p.their_personnel.map(|x| x.name()),
        "advice": p.advice.iter().map(|a| page::with_names(a, names)).collect::<Vec<_>>(),
        "ruling": p.ruling.as_ref().map(|r| page::with_names(r, names)),
        "fourth_wp": p.fourth_wp,
        "no_punt": p.no_punt,
        "fg_make": p.fg_make,
        "toss": toss,
        "rattled": p.rattled.filter(|_| matches!(p.ask, Ask::Snap | Ask::Defense)).map(|r| rattled_json(&r, p.ask, &name)),
    })
}

/// The passer who just went down, by name with who got him, and what most
/// callers do next (Gen 2 D07). Your own call is never changed.
fn rattled_json(r: &live::Rattled, ask: Ask, name: &dyn Fn(u32) -> String) -> Value {
    let by = r.by.map_or(String::new(), |b| format!(" by {}", name(b)));
    let what = if r.sack { "was just sacked" } else { "was just hit as he threw" };
    let hint = match (ask, r.sack) {
        (Ask::Snap, true) => "He gets rid of the next one a little sooner. Most callers go short here.",
        (Ask::Snap, false) => "He gets rid of the next one a little sooner.",
        _ => "Look for something short or a screen.",
    };
    json!({
        "id": r.id,
        "text": format!("{} {what}{by}.", name(r.id)),
        "hint": hint,
        "tip": r.sack.then_some("In the NFL the throw after a sack travels 0.6 yards less, and one deep ball in seven isn't thrown."),
    })
}

/// A play for the feed: what happened, who called it and how it changed
/// the game.
fn play_row(r: &PlayRecord, names: &film::Names, sides: &[String; 2], mine: usize, wp: f64) -> Value {
    let name = |id: u32| names.get(&id).map_or(format!("No. {id}"), |x| x.0.clone());
    let downless = stats::downless(r);
    let off = r.offense.min(1);
    let key = r.touchdown
        || r.turnover
        || r.safety
        || r.kind == PlayType::Sack
        || r.yards >= 20.0
        || (r.kind == PlayType::FieldGoal)
        || r.officiating.as_ref().is_some_and(|o| o.reviewer != live::Reviewer::None)
        || !r.injuries.is_empty()
        || (r.down == 4 && matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble));
    json!({
        "n": r.n,
        "q": quarter_text(r.quarter, r.quarter > 4),
        "clock": clock_text(r.clock),
        "off": sides[off],
        "ours": off == mine,
        "dd": if downless { String::new() } else { format!("{} at {}", down_text(r.down, r.togo, r.yardline_100), spot(r.yardline_100)) },
        "text": views::play_text(r, &name),
        "call": r.call,
        "defense": r.defense_call,
        "why": r.call_why,
        "read": page::read_words(r, names),
        "yours": r.yours,
        "off_sheet": r.off_sheet,
        "staff_call": r.staff_call,
        "epa": r.epa,
        "score": r.score,
        "key": key,
        "td": r.touchdown,
        "turnover": r.turnover,
        "officiating": r.officiating.as_ref().map(|o| page::with_names(&o.note, names)),
        "injuries": r.injuries.iter().map(|i| format!("{} is hurt ({}, about {})", name(i.id), i.kind.name(), out_for(i.days()))).collect::<Vec<_>>(),
        "wp_home": wp,
        "x": 100.0 - r.yardline_100,
        "gain": r.yards,
        "kind": format!("{:?}", r.kind),
        "who": page::who(r, names),
    })
}

/// Whether your live game is stopped for the night, its rest not begun.
fn asleep(w: &mut World) -> bool {
    let step = w.live.as_mut().map(|l| l.game.run());
    w.live_sleeps(step.and_then(|s| s.pending).as_ref())
}

fn live_state(w: &mut World) -> Reply {
    let Some(l) = w.live.as_mut() else {
        return Ok(json!({ "status": "none" }));
    };
    let step = l.game.run();
    let (level, teams, sides_names, date, mine) = (l.level, l.teams, l.names.clone(), l.date, l.game.ctl.team);
    let settings = l.game.ctl.settings;
    let rules_q = l.game.params.rules.quarter;
    let kickoff = l.game.params.cond;
    let neutral = l.game.params.neutral;
    let take_next = l.game.ctl.take_next;
    let job = l.game.ctl.job.clone();
    // Lightning stopped it tonight, and the rest is played another day.
    let begun = l.begun;
    // An NFL toss winner may defer only from 2008.
    let can_defer = level != CalLevel::Nfl || l.game.home.staff.year >= 2008;
    let w: &World = w;
    let asleep = w.live_sleeps(step.pending.as_ref());
    let refs = [team_ref(level, teams[0]), team_ref(level, teams[1])];
    let names = names(w, &refs);
    let r = &step.result;
    // The weather now: it can have turned since the kickoff.
    let cond = r.stats.weather_at(u32::MAX, kickoff);
    let m = Wp::new(w, level, teams, date, neutral);
    let over = step.pending.is_none();
    let bar = live_wp(&m, &r.stats, &step, over);
    let today: Vec<&PlayRecord> = r.stats.plays.iter().filter(|p| p.offense == mine).collect();
    let today_def: Vec<&PlayRecord> = r.stats.plays.iter().filter(|p| p.offense != mine && p.offense < 2).collect();
    let pending = step.pending.as_ref().map(|p| {
        let pool = if p.ask == Ask::Defense { &today_def } else { &today };
        pending_json(p, mine, rules_q, pool, &names, can_defer, bar)
    });
    let home = m.series(&r.stats.plays);
    // The home crowd (people topic 9): its line after a play rides on that
    // play's row; its signs go up before the kickoff.
    let (signs, crowd) = fans::live(w, date, level, teams, &r.stats.plays, over.then_some(r.stats.score));
    let feed: Vec<Value> = r
        .stats
        .plays
        .iter()
        .zip(&home)
        .map(|(p, &h)| {
            let mut row = play_row(p, &names, &sides_names, mine, h);
            let said: Vec<&str> = crowd.iter().filter(|c| c.0 == p.n).map(|c| c.1.as_str()).collect();
            if !said.is_empty() {
                row["crowd"] = json!(said.join(" "));
            }
            row
        })
        .collect();
    let log: Vec<Value> =
        r.log.iter().map(|(n, t, what)| json!({ "n": n, "team": t, "text": page::with_names(what, &names) })).collect();
    let totals = page::totals(&r.stats, &sides_names);
    let after = if over { Some(page::after_game(w, r, mine, &names, &sides_names, &m, date)) } else { None };
    let halftime = step.pending.as_ref().filter(|p| p.ask == Ask::Halftime).map(|p| {
        let mut h = page::halftime(r, mine, &names, &sides_names);
        h["talked"] = json!(p.talked.is_some());
        h
    });
    let words = step.pending.as_ref().map_or(Vec::new(), |p| talk::words_json(w, &p.words, &r.stats.plays, &names));
    let ball = step.pending.as_ref().and_then(|p| p.ball.as_ref()).map(|b| talk::ball_json(w, b, &names));
    let talks = talk::record_json(w, &r.talks, Some(mine), &names);
    let roster: Vec<Value> = {
        let l = w.live.as_ref().unwrap();
        let them = if mine == 0 { &l.game.away } else { &l.game.home };
        them.players
            .iter()
            .filter(|p| matches!(p.position.name(), "CB" | "WR" | "TE" | "QB"))
            .map(|p| {
                let (nm, pos) =
                    names.get(&p.id).cloned().unwrap_or((format!("No. {}", p.id), p.position.name().into()));
                let touches = r
                    .stats
                    .plays
                    .iter()
                    .filter(|x| x.target == Some(p.id) || x.defender == Some(p.id) || x.carrier == Some(p.id))
                    .count();
                json!({ "id": p.id, "name": nm, "pos": pos, "today": touches })
            })
            .collect()
    };
    Ok(json!({
        "status": if over { "final" } else { "live" },
        "date": views::date_text(date),
        "asleep": asleep,
        "void": over && r.stats.finish() == stats::Finish::NoContest,
        "begun": begun.map(views::date_text),
        "home": views::team_brief(w, refs[0]),
        "away": views::team_brief(w, refs[1]),
        "names": sides_names,
        "mine": mine,
        "neutral": neutral,
        "view": view_json(&step.view, mine, rules_q, bar),
        "pending": pending,
        "plays": feed,
        "log": log,
        "totals": totals,
        "wp": page::wp_series(&r.stats, &m),
        "settings": settings_json(w, &settings),
        "take_next": take_next,
        "job": job.map(|j| json!({ "offense": j.offense, "defense": j.defense, "covers": w.your_controls() })),
        "weather": weather_json(&cond, level_of(level), mine == 0 || neutral),
        "their_players": roster,
        "after": after,
        "halftime": halftime,
        "words": words,
        "ball": ball,
        "lineup": step.pending.as_ref().map(|p| lineup::json(p, &r.stats.subs, mine, &names)),
        "official": crate::live_talk::persona::gameday::official_json(w, &step),
        "talks": talks,
        "frames": r.frames.iter().map(|f| f.0).collect::<Vec<_>>(),
        "signs": signs,
        "crowd": crowd.iter().rev().take(4).map(|c| c.1.clone()).collect::<Vec<_>>(),
        "toss": r.toss.map(|(t, c)| json!({ "winner": sides_names[t], "choice": toss_name(c), "mine": t == mine })),
        "sheet": sheet(matches!(level, CalLevel::Nfl | CalLevel::Other)),
    }))
}

fn level_of(l: CalLevel) -> afm_engine::player::Level {
    match l {
        CalLevel::Nfl | CalLevel::Other => afm_engine::player::Level::NFL,
        CalLevel::HighSchool => afm_engine::player::Level::HS,
        _ => afm_engine::player::Level::FBS,
    }
}

/// The option's plays for the pickers (option offense lane OP3): the orders
/// each takes and the groups that can run it, among the ones on the menu.
pub(crate) fn option_plays(groups: &[&str]) -> Value {
    let mut m = serde_json::Map::new();
    for rc in RUN_CONCEPTS {
        let orders: Vec<&str> = option::orders(rc).iter().map(|o| o.name()).collect();
        let fits: Vec<&str> =
            groups.iter().copied().filter(|g| calling::run_fits(crate::lane_training::personnel_of(g), rc)).collect();
        if !orders.is_empty() || fits.len() < groups.len() {
            m.insert(rc.name().into(), json!({ "orders": orders, "groups": fits }));
        }
    }
    Value::Object(m)
}

/// The groups on a menu: the flexbone below the NFL, whose clubs run no
/// option offense.
pub(crate) fn groups(nfl: bool) -> Vec<&'static str> {
    let mut v = vec!["11", "12", "21", "10", "22", "13"];
    if !nfl {
        v.push("flexbone");
    }
    v
}

/// The whole play sheet for the picker: every formation piece and play.
fn sheet(nfl: bool) -> Value {
    let groups = groups(nfl);
    let runs: Vec<&str> = RUN_CONCEPTS.iter().map(|r| r.name()).collect();
    let passes: Vec<Value> = PASS_CONCEPTS
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.name.starts_with("RPO"))
        .map(|(i, c)| json!({ "i": i, "name": c.name, "family": afm_engine::game::playbook::pass_family(c).name() }))
        .collect();
    let rpos: Vec<Value> = PASS_CONCEPTS
        .iter()
        .enumerate()
        .filter(|(_, c)| c.name.starts_with("RPO"))
        .map(|(i, c)| json!({ "i": i, "name": c.name }))
        .collect();
    json!({
        "personnel": groups,
        "options": option_plays(&groups),
        "backfield": ["under center", "shotgun", "pistol"],
        "set": ["doubles", "trips", "bunch", "stack", "empty", "wing"],
        "motion": ["none", "jet", "orbit", "across", "shift"],
        "runs": runs,
        "passes": passes,
        "rpos": rpos,
        "def_personnel": ["Base", "Nickel", "Dime", "GoalLine"],
        "coverages": Coverage::ALL.iter().map(|c| c.name()).collect::<Vec<_>>(),
        "pressures": ["four-man rush", "linebacker blitz", "DB blitz", "double-A blitz", "simulated pressure", "fire zone"],
        "fronts": ["over", "under", "wide nine", "odd", "tite", "bear"],
        "stunts": ["none", "T-E stunt", "E-T stunt", "tackle twist"],
    })
}

/// The card of a call you are building on the full sheet (`LiveGame::card`).
fn custom_card(w: &mut World, a: &Value) -> Reply {
    let c = a.get("custom").ok_or("Pick a play.")?;
    let call = with_look(with_order(custom_off(c)?, c)?, c)?;
    let l = w.live.as_mut().ok_or("No game is being played.")?;
    let (level, teams, mine) = (l.level, l.teams, l.game.ctl.team);
    let Some(card) = l.game.card(call) else { return Ok(Value::Null) };
    let step = l.game.run();
    let w: &World = w;
    let names = names(w, &[team_ref(level, teams[0]), team_ref(level, teams[1])]);
    let today: Vec<&PlayRecord> = step.result.stats.plays.iter().filter(|p| p.offense == mine).collect();
    Ok(looks::live_card(&card, &today, &|id| names.get(&id).map_or(format!("No. {id}"), |x| x.0.clone())))
}

/// A call you built on the full sheet.
fn custom_off(a: &Value) -> Result<OffCall, String> {
    let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("");
    let personnel = crate::lane_training::personnel_of(s("personnel"));
    let backfield = match s("backfield") {
        "under center" => Backfield::UnderCenter,
        "pistol" => Backfield::Pistol,
        _ => Backfield::Shotgun,
    };
    let set = match s("set") {
        "trips" => Set::Trips,
        "bunch" => Set::Bunch,
        "stack" => Set::Stack,
        "empty" => Set::Empty,
        "wing" => Set::Wing,
        _ => Set::Doubles,
    };
    let motion = match s("motion") {
        "jet" => Motion::Jet,
        "orbit" => Motion::Orbit,
        "tail" => Motion::Tail,
        "across" => Motion::Across,
        "shift" => Motion::Shift,
        _ => Motion::None,
    };
    let dir = if s("dir") == "right" { -1.0 } else { 1.0 };
    let play = s("play");
    let run = |n: &str| RUN_CONCEPTS.iter().copied().find(|r| r.name() == n);
    let pass = |n: &str| PASS_CONCEPTS.iter().position(|c| c.name == n);
    let kind = match s("kind") {
        "run" => PlayKind::Run(run(play).ok_or("Pick a run.")?),
        "rpo" => PlayKind::Rpo(
            run(s("run")).unwrap_or(afm_engine::game::playbook::RunConcept::InsideZone),
            pass(play).ok_or("Pick an RPO.")?,
        ),
        "kneel" => PlayKind::Kneel,
        "spike" => PlayKind::Spike,
        _ => PlayKind::Pass(pass(play).ok_or("Pick a pass concept.")?),
    };
    let strength = if s("strength") == "right" { -1.0 } else { 1.0 };
    if let PlayKind::Run(rc) = kind
        && !calling::run_fits(personnel, rc)
    {
        let why = if rc == RunConcept::RocketToss { "a slotback to run it" } else { "a man to pitch to" };
        return Err(format!("The {} needs {why}: {} personnel has none.", rc.name(), personnel.name()));
    }
    if let PlayKind::Pass(i) = kind {
        crate::lane_training::runs_from(afm_engine::training::seat::SheetKind::Pass(i as u16), personnel)?;
    }
    let f = Formation { personnel, backfield, set, strength, motion };
    let mut c = OffCall::new(f, kind, dir, false);
    calling::option_look(&mut c);
    if matches!(kind, PlayKind::Rpo(..)) {
        // The run goes away from a bubble tagged on it, whatever the menu says.
        calling::run_away(&mut c);
        return Ok(c);
    }
    if c.dir != dir {
        // The option goes away from its tail man, so your side of the field
        // decides where the strength is.
        c.formation.strength = -strength;
        calling::option_look(&mut c);
    }
    Ok(c)
}

fn custom_def(a: &Value) -> Result<DefCall, String> {
    let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("");
    let personnel = match s("personnel") {
        "Base" => DefPersonnel::Base,
        "Dime" => DefPersonnel::Dime,
        "GoalLine" => DefPersonnel::GoalLine,
        _ => DefPersonnel::Nickel,
    };
    let coverage = Coverage::ALL.iter().copied().find(|c| c.name() == s("coverage")).ok_or("Pick a coverage.")?;
    let pressure = [
        Pressure::Four,
        Pressure::LbBlitz,
        Pressure::DbBlitz,
        Pressure::DoubleA,
        Pressure::Simulated,
        Pressure::FireZone,
    ]
    .into_iter()
    .find(|p| p.name() == s("pressure"))
    .unwrap_or(Pressure::Four);
    let front = [FrontLook::Over, FrontLook::Under, FrontLook::Wide, FrontLook::Odd, FrontLook::Tite, FrontLook::Bear]
        .into_iter()
        .find(|f| f.name() == s("front"))
        .unwrap_or(FrontLook::Over);
    let stunt = [Stunt::TackleEnd, Stunt::EndTackle, Stunt::Twist]
        .into_iter()
        .find(|x| x.name() == s("stunt"))
        .unwrap_or(Stunt::None);
    let mut d = DefCall::new(personnel, coverage, pressure);
    d.front = front;
    d.stunt = stunt;
    d.disguise = a.get("disguise").and_then(Value::as_bool).unwrap_or(false);
    d.spy = a.get("spy").and_then(Value::as_bool).unwrap_or(false);
    Ok(d)
}

fn plan_change(a: &Value, them: &GameTeam) -> PlanChange {
    let at = |v: &Value| -> Option<Option<usize>> {
        match pick_of(v)? {
            None => Some(None),
            Some(id) => them.players.iter().position(|p| p.id == id).map(Some),
        }
    };
    PlanChange {
        target_cb: a.get("target_cb").and_then(at),
        bracket: a.get("bracket").and_then(at),
        spy: a.get("spy").and_then(Value::as_bool),
        kick_away: a.get("kick_away").and_then(Value::as_bool),
        draws: a.get("draws").and_then(Value::as_bool),
        ..PlanChange::default()
    }
}

fn answer(w: &mut World, a: &Value) -> Reply {
    let waits = asleep(w);
    let l = w.live.as_mut().ok_or("No game is being played.")?;
    let step = l.game.run();
    let p = step.pending.ok_or("The game is over.")?;
    let kind = a.get("kind").and_then(Value::as_str).unwrap_or("staff");
    if p.ask == Ask::Overnight {
        if waits {
            return Err(
                "Lightning stopped this one for the night. The rest is played another day: press Continue.".into()
            );
        }
        l.game.answer(Input::Resume);
        return live_state(w);
    }
    let opt = a.get("option").and_then(Value::as_u64).map(|x| x as usize);
    // An assistant answers for his own job: his side's play and his side's
    // part of the plan, a word with his men, or the staff's call.
    if let Some(j) = l.game.ctl.job.as_ref() {
        let plan = |k: &str| a.get(k).is_some_and(|v| !v.is_null());
        let kick = a.get("fourth").and_then(Value::as_str).is_some_and(|f| f != "go");
        let ok = match kind {
            "call" => j.offense && p.ask == Ask::Snap && !kick,
            "tempo" => j.offense,
            "defense" => j.defense && p.ask == Ask::Defense,
            "plan" => {
                (j.offense || !(plan("target_cb") || plan("draws")))
                    && (j.defense || !(plan("bracket") || plan("spy")))
                    && !plan("kick_away")
            }
            "word" | "said" => {
                let id = a.get("id").and_then(Value::as_u64).map(|x| x as u32);
                p.words.iter().any(|x| Some(x.id) == id)
            }
            // A man of his who needs the ball: a call for him is the play
            // caller's.
            "ball" => j.offense || a.get("how").and_then(Value::as_str) != Some("feed"),
            // Only his own men are in the picker.
            "lineup" => true,
            "staff" => true,
            _ => false,
        };
        if !ok {
            return Err("That's the head coach's call on the sideline, not yours.".into());
        }
    }
    let offense = |p: &Pending| -> Result<Option<OffCall>, String> {
        if let Some(c) = a.get("custom") {
            return with_look(with_order(custom_off(c)?, c)?, c).map(Some);
        }
        let call = match opt {
            None => None,
            Some(0) if p.staff_off.is_some() => p.staff_off,
            Some(k) => {
                let k = if p.staff_off.is_some() { k - 1 } else { k };
                Some(*p.off_options.get(k).ok_or("No such call.")?)
            }
        };
        call.map(|c| with_look(with_order(c, a)?, a)).transpose()
    };
    let input = match kind {
        "timeout" => {
            if p.view.timeouts[l.game.ctl.team] == 0 {
                return Err("You have no timeouts left in this half.".into());
            }
            Input::Timeout
        }
        "tempo" => Input::Tempo(tempo_of(a.get("tempo").and_then(Value::as_str).unwrap_or("normal"))),
        "plan" | "halftime" => {
            let them = if l.game.ctl.team == 0 { &l.game.away } else { &l.game.home };
            let pc = plan_change(a, them);
            if kind == "halftime" { Input::Halftime(pc) } else { Input::Plan(pc) }
        }
        "call" => {
            let fourth = match a.get("fourth").and_then(Value::as_str) {
                Some("punt") => Some(FourthDown::Punt),
                Some("fg") => Some(FourthDown::FieldGoal),
                Some("go") => Some(FourthDown::Go),
                _ => None,
            };
            let off = if fourth.is_some_and(|f| f != FourthDown::Go) { None } else { offense(&p)? };
            Input::Call { fourth, offense: off, defense: None }
        }
        "defense" => {
            let d = if let Some(c) = a.get("custom") {
                custom_def(c)?
            } else {
                match opt {
                    Some(0) | None => p.staff_def.ok_or("No call to make.")?,
                    Some(k) => *p.def_options.get(k - 1).ok_or("No such call.")?,
                }
            };
            Input::Call { fourth: None, offense: None, defense: Some(d) }
        }
        "pat" => {
            let two = a.get("two").and_then(Value::as_bool).unwrap_or(false);
            let on_try = a.get("on_try").and_then(Value::as_bool);
            Input::Pat { two, offense: if two { offense(&p)? } else { None }, on_try }
        }
        "onside" => Input::Onside(a.get("onside").and_then(Value::as_bool).unwrap_or(false)),
        "toss" => Input::Toss(match a.get("choice").and_then(Value::as_str).unwrap_or("defer") {
            "receive" => TossChoice::Receive,
            "kick" => TossChoice::Kick,
            "goal" => TossChoice::Goal,
            "defense_first" => TossChoice::DefenseFirst,
            "offense_first" => TossChoice::OffenseFirst,
            _ => TossChoice::Defer,
        }),
        "challenge" => Input::Challenge(a.get("throw").and_then(Value::as_bool).unwrap_or(false)),
        "end_early" => Input::EndEarly(a.get("end").and_then(Value::as_bool).unwrap_or(false)),
        "talk" => {
            if p.ask != Ask::Halftime || p.talked.is_some() {
                return Err("The talk is for halftime, once.".into());
            }
            talk::halftime_input(a)
        }
        "word" => talk::word_input(a)?,
        "said" => talk::said_input(a)?,
        "ball" => talk::ball_input(a, &p)?,
        "bench_flag" => Input::BenchFlag,
        "lineup" => lineup::input(a, &p)?,
        _ => Input::Staff,
    };
    // Settings may come with the answer (the stop mode changed on the
    // sideline).
    if let Some(stop) = a.get("stop").and_then(Value::as_str) {
        l.game.ctl.settings.stop = match stop {
            "every" => StopMode::EverySnap,
            "off" => StopMode::Off,
            _ => StopMode::Situations,
        };
    }
    l.game.answer(input);
    live_state(w)
}

/// The tracking of one play of your live game, for the 2D and 3D views
/// (Lane 13): the plays since your last decision are kept.
fn frames(w: &mut World, a: &Value) -> Reply {
    let n = a.get("play").and_then(Value::as_u64).ok_or("Missing play.")? as u32;
    let l = w.live.as_mut().ok_or("No game is being played.")?;
    let r: GameResult = l.game.run().result;
    let f = r
        .frames
        .iter()
        .find(|x| x.0 == n)
        .ok_or("That play's tracking is not kept: only the plays since your last call are.")?;
    let play = r.stats.plays.iter().find(|p| p.n == n);
    Ok(json!({
        "play": n,
        "frames": f.1,
        "on_field": play.map(|p| p.on_field.clone()),
        "offense": play.map(|p| p.offense),
        "los": play.map(|p| 100.0 - p.yardline_100),
    }))
}
