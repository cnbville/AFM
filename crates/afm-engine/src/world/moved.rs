//! A game of yours that gets another day: a storm moves it (`storms`),
//! lightning stops it for the night, or the NFL flexes it. Everything you
//! and your staff make for a game is kept under the day it is played (the
//! call sheet, the week's plan, the game rules, the matchup plan, the tapes
//! you studied, what your head coach wanted), so whatever gives a game
//! another day says so here, right after the schedule has it, and the work
//! follows the game:
//!
//! - `game` before it kicks off, `stopped` for the rest of one that
//!   lightning stopped.
//! - The coordinators' idea is for the game, not for its day: it is still
//!   read from the day the game was first due (`plans::Next::due`).
//! - A game sent past another one waits on the shelf (`Shelved`) until it
//!   is your next game again.
//! - A home game takes its recruits' visits and its donors' suite along,
//!   and your own practice week gets its game day where the game is.

use super::front_office::college::{VisitKind, VisitState};
use super::ground::week::{SlotKind, monday_of};
use super::live_seat::{GameRules, WeekPlan};
use super::plans::{self, Draft, Next, Week};
use super::{World, capital, ground, side_plan};
use crate::calendar::{Date, Level, Weekday, date_text};

/// A game of yours that got another day: when it is played now, against
/// whom, and the day its plan is read from (`plans::Next::due`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Moved {
    pub to: Date,
    pub opp: usize,
    pub due: Date,
}

/// The work done for a game that now comes after another one.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shelved {
    pub game: Date,
    pub opp: usize,
    pub draft: Option<Draft>,
    pub week: Option<Week>,
    pub rules: Option<GameRules>,
    pub plan: Option<WeekPlan>,
}

/// Days a move is remembered after its game.
const KEEP: i32 = 31;

/// Your opponent when it is your team's game.
fn yours(w: &World, level: Level, [h, a]: [usize; 2]) -> Option<usize> {
    let (l, t) = w.seat_team()?;
    (l == level && (t == h || t == a)).then_some(if t == h { a } else { h })
}

/// A game (home, away) that hasn't kicked off is played `to` another day,
/// or never (None). Called once the schedule has it there.
pub(crate) fn game(w: &mut World, level: Level, teams: [usize; 2], from: Date, to: Option<Date>) {
    let Some(opp) = yours(w, level, teams).filter(|_| to != Some(from)) else { return };
    if let Some(to) = to {
        follow(w, opp, from, to);
        practice(w, from, to);
    }
    if level == Level::College && w.seat_college() == Some(teams[0]) {
        guests(w, teams[0], from, to);
    }
}

/// Lightning stopped a game (home, away) for the night: its rest is played
/// `to`, on the same plan.
pub(crate) fn stopped(w: &mut World, level: Level, teams: [usize; 2], from: Date, to: Date) {
    if let Some(opp) = yours(w, level, teams) {
        follow(w, opp, from, to);
    }
}

/// The work goes to the game's new day; on the shelf when another game now
/// comes first.
fn follow(w: &mut World, opp: usize, from: Date, to: Date) {
    let due = match w.plans.moved.iter().position(|m| m.to == from && m.opp == opp) {
        Some(k) => w.plans.moved.remove(k).due,
        None => from,
    };
    remember(w, Moved { to, opp, due });
    carry(w, opp, from, to);
    if plans::next_game(w).is_none_or(|n| (n.date, n.opp) != (to, opp)) {
        shelve(w, opp, to);
    }
}

fn remember(w: &mut World, m: Moved) {
    let cut = w.today.add(-KEEP);
    w.plans.moved.retain(|x| x.to >= cut && (x.to, x.opp) != (m.to, m.opp));
    w.plans.moved.push(m);
}

/// Everything kept under a game's old day, put under its new one.
fn carry(w: &mut World, opp: usize, from: Date, to: Date) {
    let p = &mut w.plans;
    if let Some(d) = p.draft.as_mut().filter(|d| d.game == from && d.opp == opp) {
        d.game = to;
    }
    if p.week.game == Some(from) {
        p.week.game = Some(to);
    }
    for s in p.shelf.iter_mut().filter(|s| s.game == from && s.opp == opp) {
        s.game = to;
    }
    // His wishes for it are still settled before the game.
    for a in p.asks.iter_mut().filter(|a| a.game == from && a.opp == opp) {
        a.game = to;
        for x in a.wishes.iter_mut().filter(|x| x.open()) {
            x.due = x.due.min(to.add(-1));
        }
    }
    // The team talk's lever is its week's, not the game's.
    for x in p.levers.opened.iter_mut().chain(&mut p.levers.handed) {
        if x.0 != plans::TALK_LEVER && x.1 == from {
            x.1 = to;
        }
    }
    if w.training.plan.game == Some(from) {
        w.training.plan.game = Some(to);
    }
    let gd = &mut w.gameday;
    for s in gd.studied.iter_mut().filter(|s| s.0 == from) {
        s.0 = to;
    }
    if gd.plan.date == Some(from) {
        gd.plan.date = Some(to);
    }
    if let Some(r) = gd.week_rules.as_mut().filter(|r| r.0 == from) {
        r.0 = to;
    }
    if let Some(x) = gd.pregame.as_mut().filter(|x| x.0 == from) {
        x.0 = to;
    }
}

/// The work for a game that is no longer your next one, put away.
fn shelve(w: &mut World, opp: usize, game: Date) {
    let draft = w.plans.draft.take_if(|d| d.game == game && d.opp == opp);
    let week = (w.plans.week.game == Some(game)).then(|| std::mem::take(&mut w.plans.week));
    let rules = w.gameday.week_rules.take_if(|r| r.0 == game).map(|r| r.1);
    let plan = (w.gameday.plan.date == Some(game)).then(|| std::mem::take(&mut w.gameday.plan));
    if draft.is_none() && week.is_none() && rules.is_none() && plan.is_none() {
        return;
    }
    w.plans.shelf.push(Shelved { game, opp, draft, week, rules, plan });
    w.refresh_seat_team();
}

/// Your next game's work comes off the shelf. What you set and approved is
/// as you left it; the parts of the sheet you hadn't touched are drawn up
/// again from the latest film, and what was about that week's men (snap
/// limits, a rest, extra film) and the keys are set new.
pub(super) fn unshelve(w: &mut World, n: &Next) {
    let today = w.today;
    w.plans.shelf.retain(|s| s.game >= today);
    let Some(k) = w.plans.shelf.iter().position(|s| s.game == n.date && s.opp == n.opp) else { return };
    let s = w.plans.shelf.remove(k);
    if w.plans.week.game != Some(n.date)
        && let Some(week) = s.week
    {
        w.plans.week = Week { limits: Vec::new(), rest: Vec::new(), extra: Vec::new(), keys: Vec::new(), ..week };
    }
    if w.gameday.week_rules.is_none_or(|r| r.0 != n.date)
        && let Some(r) = s.rules
    {
        w.gameday.week_rules = Some((n.date, r));
    }
    if w.gameday.plan.date != Some(n.date)
        && let Some(p) = s.plan
    {
        w.gameday.plan = p;
    }
    let drafted = w.plans.draft.as_ref().is_some_and(|d| d.game == n.date && d.opp == n.opp);
    if let Some(d) = s.draft.filter(|_| !drafted) {
        plans::take_up(w, n, d);
    }
    // Your head coach reads the plan again before this one.
    let sign = side_plan::days(w, n).sign;
    for a in w.plans.asks.iter_mut().filter(|a| a.game == n.date && a.opp == n.opp) {
        a.signed = None;
        for x in a.wishes.iter_mut().filter(|x| x.open()) {
            x.due = x.due.max(sign);
        }
    }
    w.refresh_seat_team();
}

/// Your own practice week has its game day where the game is: the two days
/// that changed are your staff's, the rest stays as you wrote it. A week
/// your staff writes follows the schedule by itself.
fn practice(w: &mut World, from: Date, to: Date) {
    let Some((monday, mut wk)) = w.training.this_week.take() else { return };
    if let Some(st) = w.training_team() {
        let staff = crate::training::seat::planned(w, &st, monday).week;
        for d in [from, to] {
            let k = monday.days_to(d);
            if (0..7).contains(&k) {
                wk.days[k as usize] = staff.days[k as usize].clone();
            }
        }
    }
    w.training.this_week = Some((monday, wk));
}

/// The recruits and donors a home game brings. In the fall an unofficial
/// visit is the game day itself, an official one starts the day before it
/// and lasts two nights (`front_office::college::visit_rule`).
fn guests(w: &mut World, prog: usize, from: Date, to: Option<Date>) {
    let today = w.today;
    let fall = (9..=11).contains(&from.month());
    let set = |v: &&mut super::front_office::college::Plan| fall && v.state == VisitState::Set && v.date > today;
    for v in w.front_office.college.visits.iter_mut().filter(set) {
        let day = match (v.kind, to) {
            (VisitKind::Unofficial, _) if v.date == from => to,
            (VisitKind::Official, _) if v.date != from.add(-1) => continue,
            (VisitKind::Official, Some(c)) if (0..=2).contains(&v.date.days_to(c)) => continue,
            (VisitKind::Official, Some(c)) if c < v.date => Some(c.add(-1)),
            (VisitKind::Official, Some(c)) => Some(c.on_or_before(Weekday::Fri)),
            (VisitKind::Official, None) => None,
            _ => continue,
        };
        match day {
            Some(c) if c == v.date || c <= today => {}
            Some(c) => {
                v.date = c;
                v.note = format!("The game moved, so he comes on {} instead.", date_text(c));
            }
            None => {
                v.state = VisitState::Off;
                v.note = "The game was called off, so he didn't come. You can ask him again.".into();
            }
        }
    }
    let Some(monday) = w.ground.week.monday else { return };
    let minute = to.map(|c| capital::week::suite_minute(w, prog, c));
    let mut slots = std::mem::take(&mut w.ground.week.slots);
    slots.retain_mut(|s| {
        let suite = s.kind == SlotKind::DonorRoom && s.title.starts_with(capital::week::SUITE_TITLE);
        if !suite || s.date != from || s.line.is_some() || ground::scenes::made(w, s).is_some() {
            return true;
        }
        match (to, minute) {
            (Some(c), Some(m)) if monday_of(c) == monday => {
                (s.date, s.minute) = (c, m);
                true
            }
            _ => false,
        }
    });
    slots.sort_by_key(|s| (s.date, s.minute));
    w.ground.week.slots = slots;
}

/// A career saved before the work followed its game: your games still to
/// play that a storm moved or lightning stopped, and what is still under
/// their old days. A plan the staff has already drawn up for the new day
/// stays the one it is.
pub(crate) fn after_load(w: &mut World) {
    let Some((level, _)) = w.seat_team() else { return };
    for (teams, days, to) in games(w) {
        let Some(opp) = yours(w, level, teams) else { continue };
        if to.is_some_and(|to| w.plans.moved.iter().any(|m| m.to == to && m.opp == opp)) {
            continue;
        }
        let first = days[0];
        if let Some(to) = to {
            let redrawn = w.plans.draft.as_ref().is_some_and(|d| d.game == to && d.opp == opp);
            remember(w, Moved { to, opp, due: if redrawn { to } else { first } });
            for &from in &days {
                carry(w, opp, from, to);
            }
            if plans::next_game(w).is_none_or(|n| (n.date, n.opp) != (to, opp)) {
                shelve(w, opp, to);
            }
        }
        if level == Level::College && w.seat_college() == Some(teams[0]) && first > w.today {
            guests(w, teams[0], first, to);
        }
    }
}

/// Your team's games that lost their day and aren't over: the teams (home,
/// away), the days they had, first to last, and the day they have now.
fn games(w: &World) -> Vec<([usize; 2], Vec<Date>, Option<Date>)> {
    let Some((level, t)) = w.seat_team() else { return Vec::new() };
    let mut out: Vec<([usize; 2], Vec<Date>, Option<Date>)> = Vec::new();
    match level {
        Level::College => {
            for g in w.college.iter().flat_map(|c| &c.games).filter(|g| g.involves(t)) {
                let off = g.played.is_some_and(|p| p.cancelled);
                if g.played.is_none() || off {
                    let days = g.storm.map(|x| x.from).into_iter().chain(g.begun.map(|x| x.0)).collect();
                    out.push(([g.home, g.away], days, (!off).then_some(g.date)));
                }
            }
        }
        Level::Nfl => {
            let Some(s) = w.nfl_season.as_ref() else { return out };
            for (&(h, a), x) in s.weeks.iter().flatten().zip(s.slots.iter().flatten()).filter(|x| !x.1.played) {
                out.push(([h, a], x.storm.map(|y| y.from).into_iter().collect(), Some(x.at.date)));
            }
            for g in &s.round_games {
                let days = s.round_storms.iter().filter(|x| (x.0, x.1) == (g.0, g.2)).map(|x| x.2.from).collect();
                out.push(([g.2, g.3], days, Some(g.4.date)));
            }
        }
        Level::HighSchool => {
            let st = w.high_schools.get(t).and_then(|h| w.hs_season.as_ref()?.states.get(h.state));
            let Some(st) = st else { return out };
            for x in &st.later {
                let days = x.why.and(st.weeks.get(x.week as usize).copied()).into_iter().chain(x.begun).collect();
                out.push(([x.home as usize, x.away as usize], days, x.on));
            }
            if let Some((d, h, a)) = w.hs_playoff_next(t) {
                let its = |x: &&(u8, super::storms::Storm)| st.rounds.get(x.0 as usize) == Some(&d);
                out.push(([h, a], st.moved.iter().filter(its).map(|x| x.1.from).collect(), Some(d)));
            }
        }
        _ => {}
    }
    // A storm that only sent it under a roof left it its day.
    for x in out.iter_mut() {
        x.1.retain(|&d| x.2 != Some(d));
    }
    out.retain(|x| (x.0[0] == t || x.0[1] == t) && !x.1.is_empty() && x.2.is_none_or(|d| d >= w.today));
    out
}
