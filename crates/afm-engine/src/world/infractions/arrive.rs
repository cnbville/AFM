//! A case that is already open when you take the job, and what a school is
//! still paying for (screen gap 4 of 22 December 2026).
//!
//! Whose case it is used to be settled once, on the day it opened, so a case
//! that was open when you walked in never became yours: nobody told you, you
//! had no part in it and its ruling came out of nowhere. A case belongs to
//! the place, and answering it to whoever runs the place now:
//!
//! - **Taking a job makes its open cases yours** (`arrive`): at a career's
//!   start, at every job change, at a promotion to head coach, and on the
//!   load of a file already in that state. As head coach you get the same
//!   people, choices and stops as in a case opened under you, from the step
//!   it is at. What happened before you came isn't held against you
//!   (`yours::on_your_watch`): no trust lost, no head coach responsibility.
//! - **Before you sign** (`disclose`): the job's file names the open cases
//!   and what still runs from the closed ones. A school tells the man it
//!   wants what it knows; one with an evasive boss calls an investigation
//!   nobody has written about routine. On the open list of jobs only what is
//!   public shows.
//! - **The first meeting** (`raise`): your boss raises it himself, before the
//!   goals.
//! - **The postseason closed** (`closed_through`): what a boss asks of you
//!   leaves out what the ruling took away.
//!
//! Every size and pick here is proposed, not confirmed.

use std::collections::HashSet;

use super::case::{self, Path, Stage};
use super::{Case, Channel, Forum, Org, Party, Penalty, yours};
use crate::calendar::Level;
use crate::calendar::infractions::{Body, RuleId as R};
use crate::calendar::text::{date_words_year, month_words};
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::count_words;
use crate::world::folk::scene::{self, Kind, Scene};

/// A boss below this honesty (1-20) doesn't tell a man he wants to hire
/// what an investigation nobody has written about is over.
const EVASIVE: f64 = 7.0;

/// The place a job is at, where cases are brought.
pub fn org_of(e: Employer) -> Option<Org> {
    match e {
        Employer::College(j) => Some(Org::Program(j)),
        Employer::HighSchool(h) => Some(Org::School(h)),
        Employer::Nfl(t) => Some(Org::Club(t)),
        Employer::Other(_) => None,
    }
}

pub(super) fn team_of(at: Org) -> Team {
    match at {
        Org::Program(j) => Team::College(j),
        Org::School(h) => Team::High(h),
        Org::Club(t) => Team::Nfl(t),
    }
}

/// A player's own betting case at the league: his, not the club's.
pub(super) fn his_own(w: &World, c: u32) -> bool {
    let x = &w.infractions.cases[c as usize];
    x.forum == Forum::Rules(Body::League)
        && x.acts.first().is_some_and(|&k| {
            let a = &w.infractions.acts[k as usize];
            a.rule == R::NflGambling && matches!(a.by, Party::Player(_))
        })
}

/// The cases open at a place that are its own to answer: past a slip's
/// letter, and not one player's.
fn open_at(w: &World, at: Org) -> Vec<u32> {
    let open = |c: u32| {
        let x = &w.infractions.cases[c as usize];
        x.at == at
            && x.steps.as_ref().is_some_and(|s| match s.stage {
                Stage::Investigation | Stage::Allegations | Stage::Resolution => true,
                Stage::Decided => s.appeal.is_some_and(|a| a.cut.is_none()),
                Stage::Letter | Stage::Closed => false,
            })
            && !his_own(w, c)
    };
    w.infractions.open.iter().copied().filter(|&c| open(c)).collect()
}

// --- Taking the job -------------------------------------------------------------------------

/// You hold a job here from today (or already did, in a file from before
/// this): its open cases are yours. `moved`: you took the job today, so your
/// boss sits you down over what he has to raise.
pub(crate) fn arrive(w: &mut World, moved: bool) {
    let Some(at) = super::your_org(w).filter(|_| w.career.is_some()) else { return };
    let today = w.today;
    // Those you have yet to hear of: all of them the day you take the job
    // (one you worked under as an assistant is yours to answer from a
    // promotion on), on a load those that never became yours.
    let told: Vec<u32> = open_at(w, at)
        .into_iter()
        .filter(|&c| {
            let x = &w.infractions.cases[c as usize];
            (moved || !x.yours) && x.opened.is_some_and(|d| d < today)
        })
        .collect();
    // A slip's letter still on its way, and a player's own case, are the
    // place's too; there is nothing to say about them yet.
    for c in w.infractions.open.clone() {
        let x = &mut w.infractions.cases[c as usize];
        if x.at == at {
            x.yours = true;
        }
    }
    for &c in &told {
        let y = yours::yours_mut(w, c);
        y.inherited = Some(today);
        y.raised = false;
        yours::inherited(w, c);
    }
    if !told.is_empty() {
        super::heard::inherited(w, &told);
    }
    let raises = told.iter().any(|&c| yours::plays(w, c)) || (moved && !running(w, at).is_empty());
    if raises && w.seat_head() {
        first_meeting(w, team_of(at));
    }
    crate::world::folk::boss::hold_to_ban(w);
}

/// Your boss sits you down the day after you start, unless a first meeting
/// is on your calendar already (`takeover::begin` files one at a career's
/// start).
fn first_meeting(w: &mut World, team: Team) {
    let first = |s: &Scene| matches!(s.kind, Kind::BossFirst | Kind::BossMeeting) && s.c == 0;
    if w.folk.scenes.iter().any(|s| !s.done && s.team == Some(team) && first(s)) {
        return;
    }
    let (title, place) = match team.level() {
        Level::Nfl => ("The owner sits you down", "The owner's suite"),
        Level::HighSchool => ("The principal sits you down", "The principal's office"),
        _ => ("The athletic director sits you down", "The athletic director's office"),
    };
    let mut s = Scene::new(Kind::BossFirst, w.today.add(1), title);
    s.team = Some(team);
    s.stops = true;
    s.place = place.into();
    scene::add(w, s);
}

/// A file loaded: a case open where you work that never became yours is
/// yours from today, and an old ruling's words get their numbers back.
pub(crate) fn after_load(w: &mut World) {
    case::renumber(w);
    arrive(w, false);
}

// --- What a place has open, and what still runs ------------------------------------------------

/// Whether a case is known outside the building: its notice went out, or
/// the press or a court brought it out.
fn public(w: &World, c: u32) -> bool {
    let x = &w.infractions.cases[c as usize];
    // The Commission's finding stays between it and the school until the
    // ruling or the arbiter.
    let private = |s: Stage| s == Stage::Investigation || s == Stage::Allegations && super::commission_seat::its(w, c);
    x.steps.as_ref().is_some_and(|s| !private(s.stage))
        || x.acts.iter().any(|&k| {
            matches!(w.infractions.acts[k as usize].out, Some(Channel::Press | Channel::Law | Channel::Paper))
        })
}

/// An open case in a line, where it stands today.
pub(super) fn open_line(w: &World, c: u32) -> String {
    let x = &w.infractions.cases[c as usize];
    let what = yours::case_words(w, c);
    let since = x.opened.map_or(String::new(), |d| format!(" since {}", month_words(d)));
    let body = body_name(x);
    let Some(s) = x.steps.as_ref() else { return String::new() };
    let commission = super::commission_seat::its(w, c);
    match s.stage {
        Stage::Allegations if commission => {
            format!("{body} says it can prove {what}. The school still has to accept it or go to the arbiter.")
        }
        Stage::Resolution if commission => {
            let how = match s.path {
                Some(Path::Arbiter) => "The school took it to a neutral arbiter",
                _ => "The school accepted it",
            };
            format!("{body} says it can prove {what}. {how}, and the ruling is still to come.")
        }
        Stage::Allegations => {
            let day = s.notice.map_or(String::new(), |d| format!(" on {}", date_words_year(d)));
            format!("{body}'s notice of allegations came{day}, over {what}. The school still has to answer it.")
        }
        Stage::Resolution => {
            let how = match s.path {
                Some(Path::Hearing) => "The school is contesting it at a hearing",
                Some(Path::Negotiated) => "The school is negotiating the penalties",
                _ => "The school has agreed to the facts",
            };
            format!("{body} has charged the program over {what}. {how}, and the decision is still to come.")
        }
        Stage::Decided => {
            let day = s.appeal.map_or(String::new(), |a| format!(" on {}", date_words_year(a.hearing)));
            format!("{body} has ruled over {what}. The appeal is heard{day}.")
        }
        _ => {
            let place = if matches!(x.at, Org::Club(_)) { "club" } else { "program" };
            format!("{body} has been investigating the {place}{since} over {what}.")
        }
    }
}

/// The body a case is before, to start a sentence.
pub(super) fn body_name(x: &Case) -> &'static str {
    match x.forum {
        Forum::Rules(Body::Association) => "The state association",
        Forum::Rules(Body::League) => "The league office",
        Forum::Rules(Body::Commission) => "The College Sports Commission",
        _ => "The NCAA",
    }
}

/// The last season a ruling closes the postseason for a team, while one is
/// still ahead.
pub fn closed_through(w: &World, team: Team) -> Option<i32> {
    match team {
        Team::College(j) => {
            let era = &w.programs.get(j)?.era;
            // A penalty for the players' grades closes one season (`apr`).
            let grades = era.apr.iter().filter(|r| r.ban).map(|r| r.season).max().unwrap_or(0);
            let until = era.ban_until.max(grades);
            (until >= case::next_postseason(w)).then_some(until)
        }
        Team::High(h) => {
            let from = crate::world::hs_year::season_at(w, h);
            w.infractions.held.banned.iter().filter(|b| b.school == h && b.season >= from).map(|b| b.season).max()
        }
        _ => None,
    }
}

/// Whether a season's postseason is closed to a team, by a ruling or (at a
/// college) by a move between levels (`Program::in_transition`). A college
/// season whose postseason is under way or over reads its own list, since a
/// ruling after it (`case::next_postseason`) closes only the ones to come.
pub fn closed_in(w: &World, team: Team, season: i32) -> bool {
    match team {
        Team::College(j) => w.programs.get(j).is_some_and(|p| {
            if season >= case::next_postseason(w) {
                return p.shut_out(season);
            }
            match [&w.college, &w.college_prev].into_iter().flatten().find(|cs| cs.year == season) {
                Some(cs) => cs.banned.get(j).copied().unwrap_or(false),
                None => p.seasons.iter().any(|s| s.year == season && s.post.closed),
            }
        }),
        Team::High(h) => {
            w.infractions.held.banned(h, season)
                || w.high_schools.get(h).is_some_and(|x| x.seasons.iter().any(|s| s.year == season && s.closed))
        }
        _ => false,
    }
}

/// What closed cases still cost a place, a line each.
pub fn running(w: &World, at: Org) -> Vec<String> {
    let today = w.today;
    let mut v = Vec::new();
    let probation = match at {
        Org::Program(j) => case::on_probation(w, j).map(|d| ("NCAA probation", d)),
        Org::School(h) => super::association::on_probation(w, h).map(|d| ("probation with the state association", d)),
        Org::Club(_) => None,
    };
    if let Some((what, d)) = probation {
        v.push(format!("On {what} until {}.", date_words_year(d)));
    }
    let grades = match at {
        Org::Program(j) => w.programs[j].era.progress(case::next_postseason(w)).filter(|r| r.ban || r.level > 0),
        _ => None,
    };
    let by_case = !matches!(at, Org::Program(j) if w.programs[j].era.ban_until < case::next_postseason(w));
    if let Some(y) = closed_through(w, team_of(at)).filter(|_| by_case) {
        let what = if matches!(at, Org::School(_)) { "No playoffs" } else { "No postseason" };
        v.push(format!("{what} through the {y} season."));
    }
    if let Some(r) = grades {
        let what = if r.ban { "No postseason and less practice" } else { "Less practice" };
        v.push(format!("{what} in {} for the players' grades (the NCAA's Academic Progress Rate).", r.season));
    }
    if let Org::Program(j) = at {
        let era = &w.programs[j].era;
        let season = w.dates.season.max(case::next_season(w));
        let n = era.cut_in(season);
        if n > 0 {
            let noun = if n == 1 { "scholarship" } else { "scholarships" };
            v.push(format!(
                "{} fewer {noun} a season through {}.",
                crate::text::upper_first(&count_words(n as usize)),
                era.cut_until
            ));
        }
    }
    for x in w.infractions.cases.iter().rev().filter(|x| x.at == at && x.ruled && !x.set_aside()) {
        for p in &x.penalties {
            match *p {
                Penalty::Calls { from, until } if (from..until).contains(&today) => {
                    v.push(format!("No recruiting calls until {}.", date_words_year(until)));
                }
                Penalty::Visits { until, .. } if today < until => {
                    v.push(format!("Fewer official visits until {}.", date_words_year(until)));
                }
                Penalty::Pick { year, round } if year >= super::league::next_draft(w) => {
                    v.push(format!("The {year} {} pick is forfeited.", super::league::round_words(round)));
                }
                _ => {}
            }
        }
    }
    v
}

/// The places with a case open or a penalty running, for a list of every
/// job (`disclose` reads the whole store for each place).
pub fn places(w: &World) -> HashSet<Org> {
    let recent = w.today.add(-365 * 12);
    let season = case::next_postseason(w);
    w.infractions
        .open
        .iter()
        .map(|&c| w.infractions.cases[c as usize].at)
        .chain(w.infractions.cases.iter().filter(|x| x.ruled && x.decided.is_some_and(|d| d >= recent)).map(|x| x.at))
        // A penalty for the players' grades is no case (`apr`).
        .chain((0..w.programs.len()).filter(|&j| w.programs[j].era.progress(season).is_some()).map(Org::Program))
        .collect()
}

/// What a man looking at a job here learns about its cases, a line each.
/// `asked`: the school wants him and tells him what it knows (a job's file,
/// an offer); else only what is public (an opening on the market).
pub fn disclose(w: &World, at: Org, asked: bool) -> Vec<String> {
    let team = team_of(at);
    let evasive = || cast::get(w, CastRef::new(team, cast::boss_role(team), 0)).honesty < EVASIVE;
    let mut v = Vec::new();
    for c in open_at(w, at) {
        if public(w, c) {
            v.push(open_line(w, c));
        } else if asked && evasive() {
            let who = crate::text::lower(cast::boss_role(team).name());
            v.push(format!("The {who} mentions a compliance matter, calls it routine and moves on."));
        } else if asked {
            v.push(open_line(w, c));
        }
    }
    v.extend(running(w, at));
    v
}

// --- Your boss raises it -----------------------------------------------------------------------

/// What your boss raises at a first or preseason meeting, in his words: each
/// inherited case once, then what still runs.
pub(crate) fn raise(w: &mut World) -> Vec<String> {
    let Some(at) = super::your_org(w) else { return Vec::new() };
    let mut v = Vec::new();
    for c in open_at(w, at) {
        if !yours::yours(w, c).is_some_and(|y| y.inherited.is_some() && !y.raised) {
            continue;
        }
        yours::yours_mut(w, c).raised = true;
        if v.is_empty() {
            v.push("Before the goals, there's something you walked into.".to_string());
        }
        v.push(open_line(w, c));
    }
    if !v.is_empty() {
        v.push(
            "It started before you took over, and nobody holds it against you. How we answer it is yours now.".into(),
        );
    }
    let still = running(w, at);
    if !still.is_empty() {
        v.push(format!("We're still paying for the last ruling. {}", still.join(" ")));
    }
    if closed_through(w, team_of(at)).is_some() {
        let what = match at {
            Org::School(_) => "the playoffs",
            at if team_of(at).plays_bowls(w) => "a bowl or a title",
            _ => "the playoffs or a title",
        };
        v.push(format!("So I'm not asking you for {what} while that runs."));
    }
    if v.is_empty() { v } else { vec![v.join(" ")] }
}

/// What a boss asks for while the postseason is closed, in place of what he
/// would (the job's file, Home, the welcome letter).
pub fn asked_instead(w: &World, team: Team) -> Option<String> {
    let y = closed_through(w, team)?;
    Some(match team {
        Team::High(_) => format!(
            "The state association closed the playoffs to us through the {y} season. Win your games, keep the kids together and keep us out of trouble."
        ),
        _ => format!(
            "The NCAA closed the postseason to us through the {y} season. Win your games, keep the roster together and keep us out of trouble."
        ),
    })
}
