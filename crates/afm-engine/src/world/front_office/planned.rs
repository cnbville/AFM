//! Planned cuts and planned releases (summer start, lane SS4; Cain agreed
//! to 2d and questions 9 to 11 on 2025's list, 2026-12-18): a player's cut
//! or a coach's release filed today and made on its day, unless you take
//! it off first.
//!
//! The rules it keeps:
//! - A player goes after your last game of the season or on a date; a
//!   coach after the last regular-season game, after the last game, the
//!   day his contract ends (nothing owed) or on a date (`When`).
//! - "After the season" is read from the season itself (`season_over`): a
//!   team still alive for a postseason game waits, so a playoff team's cut
//!   comes the day after its last game and the man still gets into the
//!   winter window (`recruiting::cut_enters`).
//! - It lands through the move's own command (`college::cut`,
//!   `staffing::fire`), so nothing about a planned move differs from the
//!   same move made that day.
//! - The plan is kept from the man. Your staff knows, so its roster
//!   meeting leaves him out (`roster_call::meeting_calls`). Nothing about
//!   him moves before the day.
//! - A line a week ahead and another the morning it lands (10 AM), each
//!   with the promises it breaks; neither stops Continue. The move is made
//!   at 5 PM, so that morning you can still take it off.
//! - His position coach tells a player; `myself` puts the meeting on your
//!   calendar. A coach's firing talk is set for the morning, and he's let
//!   go at 5 PM whether you held it or not.
//! - He takes his place under the limit until it lands, and is out of next
//!   fall's count from the day you file it (`leaving_before`).
//! - A man who leaves first ends the plan, and you owe a hired coach
//!   nothing.
//!
//! How it works: `docs/reference/how-it-works/recruiting.md`, "Planned
//! cuts", and `staff-and-coaches.md`, "Planned releases".

use super::college as fc;
use super::{note, tell_about};
use crate::calendar::{Date, date_text};
use crate::world::folk::parts::warn::{self, Act};
use crate::world::folk::scene::{self, Kind as Meet, Scene};
use crate::world::folk::talk_points::Topic;
use crate::world::folk::talks::Subject;
use crate::world::folk::{Team, facts, staffing};
use crate::world::schedule::GameKind;
use crate::world::{Stage, World};

/// Days ahead the first line comes (question 11).
pub const AHEAD: i32 = 7;

/// How far ahead a date can be picked: a year.
pub const FARTHEST: i32 = 366;

/// Who the plan is about: a player by his id, a coach by his place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Who {
    Player(u32),
    Coach(usize),
}

/// The day it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum When {
    /// The day after your last regular-season game (a coach's).
    Regular,
    /// The day after your last game, the postseason in.
    Season,
    /// The first day his contract no longer covers: nothing is owed.
    Contract,
    On(Date),
}

/// One planned move.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub who: Who,
    pub when: When,
    /// The football year `When::Regular` and `When::Season` speak of.
    pub season: i32,
    pub filed: Date,
    /// Your team when you filed it: another job ends the plan.
    pub team: Team,
    /// Off, it stays on the list and doesn't land.
    pub on: bool,
    /// You tell the player yourself.
    #[serde(default)]
    pub myself: bool,
    /// The week-ahead line went out (or it was filed inside the week).
    #[serde(default)]
    pub warned: bool,
    /// The day it lands: set that morning, made at 5 PM.
    #[serde(default)]
    pub today: Option<Date>,
}

/// The day a plan lands as today's schedule has it. `date` is None before
/// the schedule is out, and while your season waits on a postseason field;
/// `sure` is false while another game could move it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub date: Option<Date>,
    pub sure: bool,
}

/// Your plans, in the order you filed them.
pub fn list(w: &World) -> &[Plan] {
    &w.front_office.planned
}

/// His plan, on or off.
pub fn of(w: &World, who: Who) -> Option<&Plan> {
    w.front_office.planned.iter().find(|p| p.who == who)
}

/// Whether a plan for him is on.
pub fn is_on(w: &World, who: Who) -> bool {
    of(w, who).is_some_and(|p| p.on)
}

/// The players whose planned cuts land before the fall camp of `season`
/// (sorted ids): out of that fall's count from the day you file it. The
/// class plan, the portal's room and next fall's places all read it.
pub(crate) fn leaving_before(w: &World, season: i32) -> Vec<u32> {
    let camp = Date::ymd(season, 8, 1);
    let mut v: Vec<u32> = list(w)
        .iter()
        .filter(|p| p.on)
        .filter(|p| match p.when {
            When::On(d) => d < camp,
            _ => p.season < season,
        })
        .filter_map(|p| match p.who {
            Who::Player(id) => Some(id),
            Who::Coach(_) => None,
        })
        .collect();
    v.sort_unstable();
    v
}

// --- The season's end ----------------------------------------------------------------------

/// Your team's games of this football year on the schedule so far. The
/// season kept in the spring is still last year's, so older games are left
/// out.
fn games(w: &World, team: Team) -> Vec<Date> {
    let from = Date::ymd(w.dates.season, 7, 1);
    let mut v: Vec<Date> = facts::team_games(w, team).into_iter().map(|g| g.0).filter(|&d| d >= from).collect();
    // The schedules above are the regular season for an NFL club and a high
    // school: its next postseason game, once it has one.
    match team {
        Team::Nfl(t) => v.extend(
            w.nfl_season
                .iter()
                .flat_map(|s| &s.round_games)
                .filter(|g| g.2 == t || g.3 == t)
                .map(|g| g.4.date)
                .filter(|&d| d >= from),
        ),
        Team::High(h) if !v.is_empty() => v.extend(w.hs_next_round(h)),
        _ => {}
    }
    v
}

/// The day of the last regular-season game, once the schedule is out.
fn last_regular(w: &World, team: Team) -> Option<Date> {
    match team {
        Team::College(j) => {
            let cs = w.college.as_ref().filter(|cs| cs.year == w.dates.season)?;
            cs.games
                .iter()
                .filter(|g| g.involves(j) && g.kind == GameKind::Regular && !g.played.is_some_and(|p| p.cancelled))
                .map(|g| g.date)
                .max()
        }
        // An NFL club's and a high school's schedules are the regular season.
        _ => {
            let from = Date::ymd(w.dates.season, 7, 1);
            facts::team_games(w, team).into_iter().map(|g| g.0).filter(|&d| d >= from).max()
        }
    }
}

/// Whether a team's season is over as of the morning of `d`: no game on or
/// after it, and no postseason place still to come. A college team under
/// six wins can't be picked for a bowl (proposed, not confirmed); one with
/// six or more waits for selection day, and one alive in a bracket for its
/// next round.
pub(crate) fn season_over(w: &World, team: Team, d: Date) -> bool {
    let all = games(w, team);
    if all.is_empty() || all.iter().any(|&g| g >= d) {
        return false;
    }
    match team {
        Team::College(j) => {
            let Some(cs) = w.college.as_ref() else { return false };
            if d > w.dates.title_game {
                return true;
            }
            if cs.brackets.iter().any(|b| b.champion.is_none() && b.slots.contains(&Some(j))) {
                return false;
            }
            d > w.dates.selection_day
                || w.college_fixtures(Some(j))
                    .iter()
                    .filter(|f| f.score.is_some_and(|s| if f.home == j { s[0] > s[1] } else { s[1] > s[0] }))
                    .count()
                    < 6
        }
        // The playoff field is set the morning after the last week.
        Team::Nfl(t) => w.nfl_season.as_ref().is_some_and(|s| {
            s.booked && (s.champion.is_some() || s.out_round[t] > 0 || !s.alive.iter().any(|a| a.contains(&t)))
        }),
        Team::High(h) => w.hs_next_round(h).is_none(),
        Team::Other(_) => true,
    }
}

/// The day the plan lands as the schedule stands today.
pub fn day_of(w: &World, p: &Plan) -> Day {
    let known = |date: Option<Date>, sure: bool| Day { date: date.map(|d| d.max(w.today)), sure };
    match (p.when, p.who) {
        (When::On(d), _) => known(Some(d), true),
        (When::Contract, Who::Coach(c)) => match w.folk.staff.deal(c) {
            Some(x) if x.through < w.year => known(Some(w.today), true),
            Some(x) if x.through == w.year => known(Some(w.dates.super_bowl.add(1)), true),
            Some(x) => known(Some(crate::calendar::YearDates::new(x.through + 1).start), true),
            None => Day { date: None, sure: false },
        },
        (When::Contract, Who::Player(_)) => Day { date: None, sure: false },
        (When::Regular, _) => known(last_regular(w, p.team).map(|d| d.add(1)), true),
        (When::Season, _) => {
            if season_over(w, p.team, w.today) {
                return known(Some(w.today), true);
            }
            match games(w, p.team).into_iter().max() {
                Some(last) if last >= w.today => known(Some(last.add(1)), season_over(w, p.team, last.add(1))),
                _ => Day { date: None, sure: false },
            }
        }
    }
}

/// Whether it lands on day `d`.
fn due(w: &World, p: &Plan, d: Date) -> bool {
    match (p.when, p.who) {
        (When::On(x), _) => d >= x,
        (When::Contract, Who::Coach(c)) => match w.folk.staff.deal(c) {
            Some(x) => x.through < w.year,
            None => p.season < w.dates.season,
        },
        (When::Contract, Who::Player(_)) => false,
        // A football year that turned first (no season was played) lands it.
        (When::Regular, _) => p.season < w.dates.season || last_regular(w, p.team).is_some_and(|x| x < d),
        (When::Season, _) => p.season < w.dates.season || season_over(w, p.team, d),
    }
}

/// The day in words: "on 30 November 2026", "the day after your last game,
/// as early as 5 December 2026", "the day after your last game".
pub fn day_words(w: &World, p: &Plan) -> String {
    let day = day_of(w, p);
    let what = match p.when {
        When::Regular => "the day after your last regular-season game",
        When::Season => "the day after your last game",
        When::Contract => "the day after his contract ends",
        When::On(d) => return format!("on {}", date_text(d)),
    };
    match day.date {
        Some(d) if day.sure => format!("on {}, {what}", date_text(d)),
        Some(d) => format!("{what}, as early as {}", date_text(d)),
        None => what.to_string(),
    }
}

/// The plan's kind in a few words, for the list: "After your last game".
pub fn when_words(p: &Plan) -> String {
    match p.when {
        When::Regular => "After your last regular-season game".into(),
        When::Season => "After your last game".into(),
        When::Contract => "When his contract ends".into(),
        When::On(d) => format!("On {}", date_text(d)),
    }
}

// --- Filing ----------------------------------------------------------------------------------

/// His name.
pub fn name(w: &World, who: Who) -> String {
    match who {
        Who::Player(id) => super::index_of(w, id).map(|i| w.people[i].name.clone()),
        Who::Coach(c) => w.coaches.get(c).map(|x| x.name.clone()),
    }
    .unwrap_or_else(|| "He".into())
}

/// The days a man of yours can be planned for today, each as `When`: what
/// his move list offers beside picking a date. Empty when he can't be
/// planned at all.
pub fn choices(w: &World, who: Who) -> Vec<When> {
    let all: &[When] = match who {
        Who::Player(_) => &[When::Season],
        Who::Coach(_) => &[When::Regular, When::Season, When::Contract],
    };
    all.iter().copied().filter(|&x| preview(w, who, x).is_ok()).collect()
}

/// What a plan filed today would do, or why it can't be filed: the game's
/// question reads it before `file` does anything.
pub fn preview(w: &World, who: Who, when: When) -> Result<Plan, String> {
    let team = Team::to_run(
        w,
        match who {
            Who::Player(_) => "Planning a player's cut",
            Who::Coach(_) => "Planning to let a coach go",
        },
    )?;
    let today = w.today;
    if let When::On(d) = when {
        if d <= today {
            return Err("Pick a day after today.".into());
        }
        if today.days_to(d) > FARTHEST {
            return Err("Pick a day within a year.".into());
        }
    }
    let plan = Plan {
        who,
        when,
        season: w.dates.season,
        filed: today,
        team,
        on: true,
        myself: of(w, who).is_some_and(|p| p.myself),
        warned: false,
        today: None,
    };
    match who {
        Who::Player(id) => {
            if matches!(when, When::Regular | When::Contract) {
                return Err("A player's cut is planned for after the season or on a date.".into());
            }
            let j = super::program(w)
                .ok_or("Only a college cut can be planned ahead: in the NFL you release him on the day.")?;
            // The checks the cut itself makes.
            fc::cut_words(w, id)?;
            let i = super::index_of(w, id).ok_or("No such player.")?;
            let p = &w.people[i];
            // A plan that waits for the season's end needs a season after
            // it: the paydays he has left count the coming season until
            // 1 July (`college::payroll_seasons`).
            let waits = !matches!(when, When::On(d) if d <= w.dates.bowl_season.0);
            let ahead = u32::from(fc::payday_label(w) < w.year);
            let after = fc::payroll_seasons(w, p, j).saturating_sub(ahead);
            if crate::world::eligibility::out_of_eligibility(w, p) || waits && after == 0 {
                return Err("This is his last season: he leaves on his own when it ends.".into());
            }
        }
        Who::Coach(c) => {
            if !staffing::on_your_staff(w, c) {
                return Err("He isn't on your staff.".into());
            }
            if when == When::Contract {
                let deal = w.folk.staff.deal(c).ok_or("He has no contract: his job is year to year.")?;
                if deal.through < w.year {
                    return Err("His contract is up already: letting him go today costs nothing.".into());
                }
            }
        }
    }
    let go = if matches!(who, Who::Player(_)) { "Cut him" } else { "Let him go" };
    if matches!(when, When::Regular | When::Season) && due(w, &plan, today) {
        return Err(if when == When::Regular {
            format!("Your regular season is over. {go} today, or pick another day.")
        } else {
            format!("Your season is over. {go} today, or pick a date.")
        });
    }
    Ok(plan)
}

/// Files a plan, or moves the day of one he has.
pub fn file(w: &mut World, who: Who, when: When, myself: Option<bool>) -> Result<String, String> {
    let mut plan = preview(w, who, when)?;
    plan.myself = myself.unwrap_or(plan.myself);
    // Filed inside the week, the question has just said the day.
    plan.warned = within_week(w, &plan, w.today);
    let words = day_words(w, &plan);
    let name = name(w, who);
    drop_landing(w, who);
    w.front_office.planned.retain(|p| p.who != who);
    w.front_office.planned.push(plan);
    let text = match who {
        Who::Player(_) => format!("{name} will be cut {words}. He isn't told until then."),
        Who::Coach(_) => format!("You'll let {name} go {words}. He isn't told until then."),
    };
    note(w, format!("Planned: {text}"), player(who));
    Ok(text)
}

/// Turns a plan off (it stays on the list and doesn't land) or on again,
/// checked as if you filed it today.
pub fn set_on(w: &mut World, who: Who, on: bool) -> Result<String, String> {
    let p = of(w, who).cloned().ok_or("He has no planned move.")?;
    let name = name(w, who);
    if on {
        preview(w, who, p.when)?;
        let warned = within_week(w, &p, w.today);
        edit(w, who, |p| (p.on, p.warned) = (true, warned));
        let words = of(w, who).map(|p| day_words(w, p)).unwrap_or_default();
        return Ok(format!("The plan for {name} is on again: it lands {words}.{}", promises(w, who)));
    }
    drop_landing(w, who);
    edit(w, who, |p| (p.on, p.today) = (false, None));
    Ok(format!("The plan for {name} is off. Turn it on again any time before its day."))
}

/// Who tells the player: you, or his position coach.
pub fn set_myself(w: &mut World, id: u32, myself: bool) -> Result<String, String> {
    let who = Who::Player(id);
    let p = of(w, who).ok_or("He has no planned move.")?;
    let words = day_words(w, p);
    let landing = p.today.is_some();
    edit(w, who, |p| p.myself = myself);
    let name = name(w, who);
    if landing {
        drop_landing(w, who);
        if myself {
            your_meeting(w, id, w.today);
        }
    }
    Ok(if myself {
        format!("You'll tell {name} yourself {words}.")
    } else {
        format!("His position coach tells {name} {words}.")
    })
}

/// Takes a plan off the list for good.
pub fn take_off(w: &mut World, who: Who) -> Result<String, String> {
    of(w, who).ok_or("He has no planned move.")?;
    let name = name(w, who);
    drop_landing(w, who);
    forget(w, who);
    let text = match who {
        Who::Player(_) => format!("You took the cut of {name} off. He never knew."),
        Who::Coach(_) => format!("You took {name}'s release off. He never knew."),
    };
    note(w, text.clone(), player(who));
    Ok(text)
}

/// The move was made another way (you cut him or let him go yourself, or
/// changed your mind in the talk): his plan is done with, without a line.
pub(crate) fn forget(w: &mut World, who: Who) {
    w.front_office.planned.retain(|p| p.who != who);
}

fn player(who: Who) -> Option<u32> {
    match who {
        Who::Player(id) => Some(id),
        Who::Coach(_) => None,
    }
}

fn edit(w: &mut World, who: Who, f: impl FnOnce(&mut Plan)) {
    if let Some(p) = w.front_office.planned.iter_mut().find(|p| p.who == who) {
        f(p);
    }
}

/// Whether it could land within a week of `d`.
fn within_week(w: &World, p: &Plan, d: Date) -> bool {
    day_of(w, p).date.is_some_and(|x| d.days_to(x) <= AHEAD)
}

/// The meeting this morning set for a landing (yours with the player, the
/// firing talk) goes off the calendar.
fn drop_landing(w: &mut World, who: Who) {
    if of(w, who).is_none_or(|p| p.today.is_none()) {
        return;
    }
    let today = w.today;
    let (kind, a) = match who {
        Who::Player(id) => (Meet::OneOnOne, id as u64),
        Who::Coach(c) => (Meet::Firing, c as u64),
    };
    w.folk.scenes.retain(|s| s.done || s.opened || s.kind != kind || s.a != a || s.date != today);
}

// --- The days --------------------------------------------------------------------------------

/// The promises the move breaks, each as a sentence.
pub fn breaks(w: &World, who: Who) -> Vec<String> {
    warn::breaks(
        w,
        match who {
            Who::Player(id) => Act::Cut(id),
            Who::Coach(c) => Act::Fire(c),
        },
    )
}

/// The same, to add to a line.
fn promises(w: &World, who: Who) -> String {
    breaks(w, who).into_iter().map(|x| format!(" {x}")).collect()
}

/// Who tells a player unless you do: his position coach's name.
pub fn teller(w: &World, id: u32) -> Option<String> {
    let c = crate::world::folk::talks::position_coach_now(w, super::index_of(w, id)?)?;
    Some(w.coaches[c].name.clone())
}

/// 10 AM: the plans of men who left end, the week-ahead lines go out, and
/// today's landings are announced.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.front_office.planned.is_empty() {
        return;
    }
    let seat = Team::run(w);
    // Another job: the plans were your old team's, or the head coach's.
    w.front_office.planned.retain(|p| Some(p.team) == seat);
    let plans = w.front_office.planned.clone();
    for p in plans {
        if let Some(why) = left(w, p.who) {
            forget(w, p.who);
            if p.on {
                tell_about(w, d, why.clone(), false, &people(w, p.who));
                note(w, why, player(p.who));
            }
            continue;
        }
        if due(w, &p, d) {
            // Turned off, its day goes by.
            if p.on { announce(w, &p, d) } else { forget(w, p.who) }
        } else if p.on && !p.warned && within_week(w, &p, d) {
            edit(w, p.who, |x| x.warned = true);
            let name = name(w, p.who);
            let words = day_words(w, &p);
            let what = match p.who {
                Who::Player(_) => format!("Your planned cut of {name} lands {words}."),
                Who::Coach(c) => format!("You planned to let {name} go {words}.{}", cost(w, &p, c)),
            };
            let text = format!("{what}{} Take it off before then if you've changed your mind.", promises(w, p.who));
            tell_about(w, d, text, false, &people(w, p.who));
        }
    }
}

/// What letting a coach go on the plan's day costs, as a sentence.
fn cost(w: &World, p: &Plan, c: usize) -> String {
    match owed_then(w, p, c) {
        x if x > 0.0 => format!(" You'll owe about {} of his deal.", crate::numbers::money_said(x)),
        _ => " You'll owe him nothing.".into(),
    }
}

/// What you'll owe him if the plan lands on its day (`staffing::owed_in`):
/// a deal costs less once a season of it is over.
pub fn owed_then(w: &World, p: &Plan, c: usize) -> f64 {
    let turned = match day_of(w, p).date {
        Some(d) if d > w.dates.super_bowl => w.year + 1,
        _ => w.year,
    };
    if p.when == When::Contract { 0.0 } else { staffing::owed_in(w, c, turned) }
}

/// Another school wants a coach you planned to let go: what the plan means
/// for your answer (the carousel's warning and its page). None without a
/// plan that is on.
pub fn courted_words(w: &World, c: usize) -> Option<String> {
    let p = of(w, Who::Coach(c)).filter(|p| p.on)?;
    let saves = match owed_then(w, p, c) {
        x if x > 0.0 => format!(", and you save the {} you'd owe him", crate::numbers::money_said(x)),
        _ => String::new(),
    };
    Some(format!("You planned to let him go {}. Let him take this job and the plan is off{saves}.", day_words(w, p)))
}

/// The player a line links (a coach's lines name him plainly).
fn people(w: &World, who: Who) -> Vec<usize> {
    player(who).and_then(|id| super::index_of(w, id)).into_iter().collect()
}

/// Why his plan ended on its own: he left before its day.
fn left(w: &World, who: Who) -> Option<String> {
    let name = name(w, who);
    match who {
        Who::Player(id) => {
            let j = super::program(w);
            let p = super::index_of(w, id).map(|i| &w.people[i]);
            match p {
                Some(p) if p.stage == Stage::College && p.college == j && p.cut_here().is_none() => {
                    if p.cal.portal.is_some() {
                        Some(format!("{name} is in the transfer portal, so your plan to cut him is off."))
                    } else if p.cal.declare_plan == Some(true) {
                        Some(format!("{name} is leaving for the draft, so your plan to cut him is off."))
                    } else {
                        None
                    }
                }
                _ => Some(format!("{name} is off your roster already, so your plan to cut him is off.")),
            }
        }
        Who::Coach(c) => {
            if staffing::on_your_staff(w, c) {
                return None;
            }
            Some(match w.coaches.get(c).and_then(|x| x.job) {
                Some(job) => format!(
                    "{} hired {name} as {}. Your plan to let him go is off, and you owe him nothing.",
                    crate::world::ground::staff::men::employer_name(w, job.employer),
                    job.role.name()
                ),
                None => format!(
                    "{name} left your staff on his own. Your plan to let him go is off, and you owe him nothing."
                ),
            })
        }
    }
}

/// The morning it lands: the line, and the meeting where there is one.
fn announce(w: &mut World, p: &Plan, d: Date) {
    if p.today == Some(d) {
        return;
    }
    edit(w, p.who, |x| (x.today, x.warned) = (Some(d), true));
    let name = name(w, p.who);
    let broken = promises(w, p.who);
    let text = match p.who {
        Who::Player(id) => {
            if p.myself {
                your_meeting(w, id, d);
                format!("You cut {name} at 5 PM today, as you planned. You sit down with him first.{broken}")
            } else {
                let i = super::index_of(w, id);
                let teller = i.map_or_else(|| "Your staff".into(), |i| super::quiet_cut::coach_words(w, i));
                format!("{name} is cut at 5 PM today, as you planned. {teller} tells him.{broken}")
            }
        }
        Who::Coach(c) => {
            // The firing talk, for you to hold before five.
            let _ = staffing::start_firing(w, c);
            format!("You let {name} go at 5 PM today, as you planned.{}{broken}", cost(w, p, c))
        }
    };
    let text = format!("{text} Take it off before then if you've changed your mind.");
    tell_about(w, d, text, false, &people(w, p.who));
}

/// Your meeting with a player you tell yourself.
fn your_meeting(w: &mut World, id: u32, d: Date) {
    let Some(i) = super::index_of(w, id) else { return };
    let name = w.people[i].name.clone();
    let first = name.split_whitespace().next().unwrap_or(&name).to_string();
    let mut s = Scene::new(Meet::OneOnOne, d, format!("Telling {name} he's cut"));
    s.a = id as u64;
    s.b = Topic::Subject(Subject::Future).code();
    s.place = "Your office in the football building".into();
    s.narrate(format!(
        "{first} sits down across from you. He doesn't know yet: he is off the team today. It's yours to tell him."
    ));
    scene::add(w, s);
}

/// 5 PM: today's plans still on are made, through the move's own command.
pub(crate) fn land(w: &mut World, d: Date) {
    let now: Vec<Plan> = list(w).iter().filter(|p| p.on && p.today == Some(d)).cloned().collect();
    for p in now {
        // He left between ten and five: tomorrow morning's line says so.
        if left(w, p.who).is_some() {
            continue;
        }
        let about = people(w, p.who);
        let name = name(w, p.who);
        match p.who {
            Who::Player(id) => {
                let teller = about.first().map(|&i| super::quiet_cut::coach_words(w, i));
                let Ok(text) = fc::cut(w, id) else { continue };
                let told = match teller {
                    Some(t) if !p.myself => format!("{t} told {name} he's off the team. "),
                    _ => String::new(),
                };
                tell_about(w, d, format!("{told}{text}"), false, &about);
            }
            Who::Coach(c) => {
                // The talk is over at five, opened or not.
                w.folk.scenes.retain(|s| s.done || s.kind != Meet::Firing || s.a != c as u64);
                let text = staffing::fire(w, c, "fired");
                note(w, format!("Planned release: {text}"), None);
            }
        }
        forget(w, p.who);
    }
}
