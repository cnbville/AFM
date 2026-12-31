//! Yours this week (sanity check seed 402, hands-on J23): one row on Home
//! with what is yours to do this week and not yet done, each with its
//! door. The report's five: the team talk, film hours left, the plan's
//! parts not yet looked at, game rules still on "Staff" and a wet sheet
//! never opened. It is not the list of what needs you (`needs`): nothing
//! on it stops Continue. One lever has a stop of "Next for you" behind it:
//! the plan, until it is checked or handed over (`for_you::plan_here`).
//!
//! A lever goes when you use it or hand it to your staff for the week;
//! one you leave to your staff on purpose can come off the row for the
//! season. Handing a lever over changes nothing your staff does: a lever
//! you never touch was always theirs. The marks are kept with your plans
//! (`plans::Levers`). Sizes (the two weeks ahead, the 3 hours a tape) are
//! the built ones or Claude's, proposed, not confirmed.

use afm_engine::calendar::{Date, day_text};
use afm_engine::game::live::{FourMinute, FourthChart, Tempo, TimeoutRule, TwoChart};
use afm_engine::world::World;
use afm_engine::world::folk::scene::Kind;
use afm_engine::world::folk::{Team, talks};
use afm_engine::world::plans::{self, WET, YOURS};
use afm_engine::world::scouting::film::time;
use afm_engine::world::{for_you, side_plan};
use serde_json::{Value, json};

use crate::Reply;

pub const TALK: u8 = plans::TALK_LEVER;
pub const FILM: u8 = 1;
pub const PLAN: u8 = plans::PLAN_LEVER;
pub const RULES: u8 = 3;
pub const WET_SHEET: u8 = 4;

/// The levers' keys on the screens, in the row's order.
const KEYS: [&str; 5] = ["talk", "film", "plan", "rules", "wet"];
const NAMES: [&str; 5] = ["The team talk", "Film", "The plan", "Game rules", "The wet sheet"];

/// The row shows from two weeks before your next game (a game week and a
/// week without one; proposed, not confirmed).
const AHEAD: i32 = 14;
/// What one opponent tape costs to study (`lane_gameday`, `film_budget`).
const TAPE_HOURS: f32 = 3.0;
/// A man below this mood is unhappy (Home's room slide, `hero.rs`).
const UNHAPPY: f32 = -0.25;

/// The week the row is about: your next game and where you stand to it.
struct Week {
    next: plans::Next,
    opp: String,
    /// Plan day has come: the game's week, with its film and plan.
    plan_week: bool,
    head: bool,
    /// The sides of the plan that are yours: a coordinator's own.
    sides: [bool; 2],
    /// Another man has the team (`World::seat_acting`): the interim, or your
    /// acting head coach.
    acting: bool,
    monday: Date,
    season: i32,
}

fn week(w: &World) -> Option<Week> {
    w.career.as_ref()?;
    let next = plans::next_game(w)?;
    if w.today.days_to(next.date) > AHEAD {
        return None;
    }
    Some(Week {
        opp: plans::team_name(w, next.level, next.opp),
        plan_week: w.today >= plans::plan_day(next.level, next.date),
        head: w.seat_head(),
        sides: w.plan_sides(),
        acting: w.seat_acting().is_some(),
        monday: time::monday(w.today),
        season: w.season_now(),
        next,
    })
}

/// The day a lever is kept for: the team talk's week, else the game's.
fn day_of(wk: &Week, k: u8) -> Date {
    if k == TALK { wk.monday } else { wk.next.date }
}

/// One lever as the row shows it.
struct Lever {
    k: u8,
    state: String,
    why: String,
    used: bool,
}

/// The team talk: once a week, half an hour (`talks::start_team_talk`).
fn talk(w: &World, wk: &Week) -> Lever {
    let this_week = |d: Date| time::monday(d) == wk.monday;
    let given = w.folk.scenes.iter().rev().find(|s| s.kind == Kind::TeamTalk && s.done && this_week(s.date));
    if let Some(s) = given {
        let (state, why) = match &s.handed {
            Some(who) => (format!("{who} talked to them"), "Your staff held it for you.".to_string()),
            None => (
                format!("Given {}", s.date.weekday().name()),
                s.outcome.first().cloned().unwrap_or_else(|| "The room heard you this week.".into()),
            ),
        };
        return Lever { k: TALK, state, why, used: true };
    }
    let open = w.folk.scenes.iter().any(|s| s.kind == Kind::TeamTalk && !s.done);
    let team = Team::seat(w);
    let mood = team.map_or(0.0, |t| talks::team_mood(w, t));
    let words = talks::mood_words(mood);
    let short = words.split([':', ',']).next().unwrap_or(words).trim();
    let unhappy = team.map_or(0, |t| t.roster(w).iter().filter(|&&i| w.people[i].mood < UNHAPPY).count());
    let room = match unhappy {
        0 => format!("The room is {short}."),
        n => format!("The room is {short}, {n} unhappy."),
    };
    let before = if wk.plan_week { format!(" Before {}.", wk.opp) } else { String::new() };
    Lever {
        k: TALK,
        state: if open { "Under way, not finished".into() } else { "Not given this week".into() },
        why: format!("{room}{before} Once a week, half an hour of your week."),
        used: false,
    }
}

/// Film: the opponent's tapes for this game and the week's hours. None
/// when there is no tape of them yet.
fn film(w: &World, wk: &Week) -> Option<Lever> {
    let tapes = w.tapes_of(wk.next.opp);
    if tapes.is_empty() {
        return None;
    }
    let studied = |tp: &afm_engine::world::tape::Tape| {
        w.gameday.studied.iter().any(|s| s.0 == wk.next.date && s.1 == tp.date && [s.2, s.3] == tp.teams)
    };
    let all = tapes.len();
    let open = tapes.iter().filter(|tp| !studied(tp)).count();
    let (left, budget) = (time::left(w), time::budget(w));
    let state = format!("{left:.0} of {budget:.0} hours left");
    let tape_word = |n: usize| if n == 1 { "tape" } else { "tapes" };
    if open == 0 {
        let why = format!("All {all} {} {} studied.", wk.opp, tape_word(all));
        return Some(Lever { k: FILM, state, why, used: true });
    }
    if left < TAPE_HOURS {
        let why = format!("{open} of {all} {} {} not studied, and no hours left for one.", wk.opp, tape_word(all));
        return Some(Lever { k: FILM, state, why, used: true });
    }
    let of = if open == all { format!("{all}") } else { format!("{open} of {all}") };
    let why = format!(
        "{of} {} {} not studied. A tape takes {TAPE_HOURS:.0} hours and shows what you find on it.",
        wk.opp,
        tape_word(all)
    );
    Some(Lever { k: FILM, state, why, used: false })
}

/// The parts of the week's plan you changed from your staff's: your answer
/// to their personnel, snap limits, the matchups, the if-thens, player
/// instructions, the quarterback's checks and special teams.
pub fn plan_changes(w: &World, game: Date) -> usize {
    let mut n = 0;
    let wk = &w.plans.week;
    if wk.game == Some(game) {
        n += usize::from(wk.answers.iter().any(|a| *a != Default::default()));
        n += usize::from(!wk.limits.is_empty() || !wk.rest.is_empty());
        n += usize::from(wk.ifs.is_some());
        n += usize::from(!wk.orders.is_empty() || !wk.extra.is_empty() || !wk.base_only.is_empty());
        n += usize::from(wk.checks.is_some());
        n += usize::from(wk.teams != Default::default());
    }
    let p = &w.gameday.plan;
    if p.date == Some(game)
        && (p.target_cb.is_some()
            || p.bracket.is_some()
            || p.spy.is_some()
            || p.kick_away.is_some()
            || p.draws.is_some()
            || !p.hints.is_empty())
    {
        n += 1;
    }
    n
}

/// The plan's parts, as game day's Game plan tab lays them out, but the
/// game rules (a lever of their own).
const PLAN_PARTS: usize = 8;

/// A coordinator's: what of his own side still waits for him, and what his
/// head coach wants in it first (`side_plan`).
fn own_side(w: &World, wk: &Week) -> Lever {
    let lever = |state: String, why: String, used: bool| Lever { k: PLAN, state, why, used };
    if let Some((a, x)) = side_plan::waiting(w) {
        let by = x.due.add(-1).weekday().name();
        return lever(side_plan::title(w, a, x), format!("Do it his way or make your case by {by}."), false);
    }
    let reads = side_plan::yours(w).map_or(String::new(), |(_, hc)| {
        let last = afm_engine::world::names::surname_of(&w.coaches[hc].name);
        format!(" {last} reads the whole plan on {}.", side_plan::days(w, &wk.next).sign.weekday().name())
    });
    if w.plans.draft.as_ref().is_none_or(|d| d.game != wk.next.date || d.opp != wk.next.opp) {
        return lever("Not drawn up yet".into(), format!("Your position coaches draft it overnight.{reads}"), false);
    }
    match for_you::plan_waiting(w) {
        0 => lever("Your side is ready".into(), format!("Every part has had your look.{reads}"), true),
        n => lever(
            format!("{n} of {} parts to check", plans::PARTS.len()),
            format!("What you leave goes in as your position coaches drew it.{reads}"),
            false,
        ),
    }
}

fn plan(w: &World, wk: &Week) -> Lever {
    if !wk.head {
        return own_side(w, wk);
    }
    let game = wk.next.date;
    let changed = plan_changes(w, game);
    let locked = w.plans.week.game == Some(game) && w.plans.week.locked;
    let opened = w.plans.levers.is_opened(PLAN, game);
    if !(opened || changed > 0 || locked) {
        return Lever {
            k: PLAN,
            state: format!("{PLAN_PARTS} parts as your staff drew them"),
            why: "Not opened yet: their personnel, snap limits, matchups, if-thens, instructions, the quarterback's checks, special teams, the keys.".into(),
            used: false,
        };
    }
    let state = match changed {
        0 => "Opened, as your staff drew it".to_string(),
        1 => "Opened, 1 change".to_string(),
        n => format!("Opened, {n} changes"),
    };
    let why = if locked {
        "Locked for the game.".to_string()
    } else {
        "Your staff's version stands wherever you made no change.".to_string()
    };
    Lever { k: PLAN, state, why, used: true }
}

fn rules(w: &World, wk: &Week) -> Lever {
    let r = w.gameday.rules_for(wk.next.date);
    let staff = [
        (r.fourth == FourthChart::Staff, "fourth downs"),
        (r.two == TwoChart::Staff, "two-point tries"),
        (r.timeouts == TimeoutRule::Staff, "timeouts"),
        (r.four == FourMinute::Staff, "the four-minute plan"),
        (r.tempo == Tempo::Normal, "tempo"),
    ];
    let on: Vec<&str> = staff.iter().filter(|x| x.0).map(|x| x.1).collect();
    let mine: Vec<&str> = staff.iter().filter(|x| !x.0).map(|x| x.1).collect();
    if on.is_empty() {
        return Lever {
            k: RULES,
            state: "All 5 are yours".into(),
            why: "Your own rules go into the game.".into(),
            used: true,
        };
    }
    let list = |v: &[&str]| {
        let s = match v {
            [] => String::new(),
            [a] => (*a).to_string(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        };
        afm_engine::text::upper_first(&s)
    };
    let state =
        if mine.is_empty() { "5 of 5 on Staff".to_string() } else { format!("{} of 5 still on Staff", on.len()) };
    let why = if mine.is_empty() {
        format!("{}.", list(&on))
    } else {
        format!("{}. {} {} yours.", list(&on), list(&mine), if mine.len() == 1 { "is" } else { "are" })
    };
    Lever { k: RULES, state, why, used: false }
}

/// The bad-weather sheet of the sides that are yours: None when this week's
/// draft has none.
fn wet(w: &World, wk: &Week) -> Option<Lever> {
    let d = w.plans.draft.as_ref().filter(|d| d.game == wk.next.date && d.opp == wk.next.opp)?;
    let mine = [&d.off, &d.def].into_iter().zip(wk.sides).filter(|x| x.1);
    let wet: Vec<_> = mine.flat_map(|x| x.0).filter(|e| e.marks & WET != 0).collect();
    if wet.is_empty() {
        return None;
    }
    let opened = w.plans.levers.is_opened(WET_SHEET, wk.next.date);
    let yours = wet.iter().filter(|e| e.marks & YOURS != 0).count();
    let why = "Your callers use it in rain, snow or wind of 15 mph or more.".to_string();
    Some(match (opened, yours) {
        (false, 0) => Lever { k: WET_SHEET, state: "Never opened".into(), why, used: false },
        (_, 0) => Lever { k: WET_SHEET, state: "Opened".into(), why, used: true },
        (_, n) => Lever { k: WET_SHEET, state: format!("Opened, {n} of yours on it"), why, used: true },
    })
}

/// The row for Home, or null when it has nothing to show (no game in the
/// next two weeks, or no career).
pub fn row(w: &World) -> Value {
    let Some(wk) = week(w) else { return Value::Null };
    let mut all: Vec<Lever> = Vec::new();
    if wk.head {
        all.push(talk(w, &wk));
    }
    if wk.plan_week {
        all.extend(film(w, &wk));
        if wk.sides.contains(&true) && !wk.acting {
            all.push(plan(w, &wk));
            if wk.head {
                all.push(rules(w, &wk));
            }
            all.extend(wet(w, &wk));
        }
    }
    let marks = &w.plans.levers;
    let (off, on): (Vec<Lever>, Vec<Lever>) = all.into_iter().partition(|l| marks.is_off(l.k, wk.season));
    if on.is_empty() && off.is_empty() {
        return Value::Null;
    }
    let lever = |l: &Lever| {
        let handed = !l.used && marks.is_handed(l.k, day_of(&wk, l.k));
        let k = l.k as usize;
        json!({
            "k": KEYS[k],
            "name": NAMES[k],
            "state": if handed { "Left to your staff this week".to_string() } else { l.state.clone() },
            "why": l.why,
            "used": l.used || handed,
            "handed": handed,
        })
    };
    // Still yours first, then what you used, each in the row's order.
    let mut levers: Vec<Value> = on.iter().map(lever).collect();
    levers.sort_by_key(|v| v["used"].as_bool().unwrap_or(false));
    let used = levers.iter().filter(|v| v["used"] == json!(true)).count();
    let days = w.today.days_to(wk.next.date);
    let sub = if !wk.plan_week {
        format!("no game this week · {}, {}, in {days} days", wk.opp, day_text(wk.next.date))
    } else if days == 0 {
        format!("game day · {}, today", wk.opp)
    } else {
        format!("game week · {}, {} · nothing here stops Continue", wk.opp, day_text(wk.next.date))
    };
    let opens = (!wk.plan_week).then(|| {
        let what = match (wk.sides.contains(&true) && !wk.acting, wk.head) {
            (true, true) => "film, the plan, game rules and the wet sheet",
            (true, false) => "film, your side of the plan and the wet sheet",
            _ => "film",
        };
        format!(
            "The {} week opens on plan day, {}: {what} come back then.",
            wk.opp,
            day_text(plans::plan_day(wk.next.level, wk.next.date))
        )
    });
    json!({
        "sub": sub,
        "count": format!("{used} of {} used", levers.len()),
        "levers": levers,
        "season": off.iter().map(|l| json!({ "k": KEYS[l.k as usize], "name": NAMES[l.k as usize] })).collect::<Vec<_>>(),
        "opens": opens,
    })
}

fn key_of(a: &Value) -> Result<u8, String> {
    let k = a.get("k").and_then(Value::as_str).ok_or("Missing k.")?;
    KEYS.iter().position(|x| *x == k).map(|i| i as u8).ok_or_else(|| format!("No lever called {k}."))
}

/// `lever_set`: hand a lever to your staff for the week ("week") or take
/// it back ("back"); leave it to them for the season ("season") or put it
/// back on the row ("row"). Answers with the row.
pub fn set(w: &mut World, a: &Value) -> Reply {
    let k = key_of(a)?;
    let wk = week(w).ok_or("No game in the next two weeks.")?;
    let day = day_of(&wk, k);
    let today = w.today;
    let marks = &mut w.plans.levers;
    match a.get("to").and_then(Value::as_str).unwrap_or("") {
        "week" => marks.hand(k, day, true, today),
        "back" => marks.hand(k, day, false, today),
        "season" => marks.leave(k, wk.season, true),
        "row" => marks.leave(k, wk.season, false),
        x => return Err(format!("No way to set a lever called {x}.")),
    }
    Ok(json!({ "levers": row(w) }))
}

/// You opened a lever's screen this week (the plan, the wet sheet).
pub fn opened(w: &mut World, k: u8) {
    let Some(wk) = week(w) else { return };
    let today = w.today;
    w.plans.levers.open(k, day_of(&wk, k), today);
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::world::plans::Levers;

    #[test]
    fn a_hand_lasts_its_week_and_a_season_off_its_season() {
        let today = Date(10_000);
        let game = today.add(5);
        let mut m = Levers::default();
        m.hand(FILM, game, true, today);
        assert!(m.is_handed(FILM, game));
        assert!(!m.is_handed(FILM, game.add(7)), "next week's game is yours again");
        m.hand(FILM, game, false, today);
        assert!(!m.is_handed(FILM, game));
        m.leave(WET_SHEET, 2027, true);
        assert!(m.is_off(WET_SHEET, 2027) && !m.is_off(WET_SHEET, 2028));
        m.leave(WET_SHEET, 2027, false);
        assert!(!m.is_off(WET_SHEET, 2027));
        m.open(PLAN, game, today);
        m.open(PLAN, game, today);
        assert_eq!(m.opened.len(), 1);
        // Six weeks on, the old marks are gone.
        m.open(PLAN, game.add(42), today.add(42));
        assert_eq!(m.opened, vec![(PLAN, game.add(42))]);
    }
}
