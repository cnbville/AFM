//! Your own side's plan (the coordinator's desk, lane DK1): the days it goes
//! in on and what stands ready for each, what your head coach wants in it with
//! what he weighs, your answers to him, and where you stand with him. The
//! rules are the engine's (`world/side_plan.rs`); this only words them.
//!
//! The card is a coordinator's: a head coach has nobody over his plan, and a
//! position coach coaches his room to it. While another man leads the team it
//! says who, and keeps the days.

use afm_engine::calendar::{Date, day_text};
use afm_engine::game::sheet;
use afm_engine::game::week::Part;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::folk::{Team, boss};
use afm_engine::world::plans::{self, Draft, Next, WET};
use afm_engine::world::side_plan::{self, About, Answer, Asked, End, Weigh, Wish};
use serde_json::{Value, json};

use super::{SIDES, coach_link, team_link};
use crate::views::date_text;

/// The last things he said that the card keeps in sight.
const SAID: usize = 3;

pub(crate) fn view(w: &World) -> Value {
    let side = match w.plan_sides() {
        [true, false] => 0,
        [false, true] => 1,
        _ => return Value::Null,
    };
    let Some(n) = plans::next_game(w) else { return Value::Null };
    // Your head coach and his last name, while he leads the team.
    let hc = side_plan::yours(w).map(|(_, c)| (c, last_name(w, c)));
    let draft = w.plans.draft.as_ref().filter(|d| d.game == n.date && d.opp == n.opp);
    let asked = side_plan::this_week(w);
    // Left to your staff: for the season, for this week, or not.
    let marks = &w.plans.levers;
    let handed = match () {
        () if marks.is_off(plans::PLAN_LEVER, w.season_now()) => Some("season"),
        () if marks.is_handed(plans::PLAN_LEVER, n.date) => Some("week"),
        () => None,
    };
    json!({
        "side": SIDES[side],
        "opp": team_link(w, n.level, n.opp),
        "opp_name": plans::team_name(w, n.level, n.opp),
        "game": date_text(n.date),
        "handed": handed,
        "days": days(w, &n, side, draft, asked, hc.as_ref().map(|h| h.1.as_str())),
        "coach": hc.as_ref().map(|(c, last)| coach(w, *c, last)),
        "leads": hc.is_none().then(|| leads(w, side)),
        // He has read the draft and said what he wants, if anything.
        "asked": asked.is_some(),
        "wishes": hc.as_ref().map_or_else(Vec::new, |h| wishes(w, &n, side, h.0)),
        "behind": hc.as_ref().zip(asked).map(|(h, a)| behind(a, &h.1, n.date)),
    })
}

/// Who leads the team while your head coach doesn't, and what that means for
/// your plan.
fn leads(w: &World, side: usize) -> String {
    let why = match w.your_boss() {
        Some(c) => format!("while {} is out", coach_link(w, c)),
        None => "as interim head coach".to_string(),
    };
    let mine = SIDES[side];
    match side_plan::stand_in(w) {
        Some(c) if w.coaches[c].is_yours() => {
            format!("You lead the team {why}. The {mine}'s plan is still yours, and nobody signs it off.")
        }
        Some(c) => {
            format!(
                "{} leads the team {why}. He leaves the {mine} to you, and nobody signs your plan off.",
                coach_link(w, c)
            )
        }
        None => format!("Nobody leads your team today. The {mine}'s plan is yours, and nobody signs it off."),
    }
}

fn last_name(w: &World, c: usize) -> String {
    afm_engine::world::names::surname_of(&w.coaches[c].name).to_string()
}

/// Your three mornings and the one your head coach (`last`) reads the whole
/// sheet on: what each is for, how many calls stand in it, and whether it is
/// ready.
fn days(w: &World, n: &Next, side: usize, d: Option<&Draft>, asked: Option<&Asked>, last: Option<&str>) -> Vec<Value> {
    let at = side_plan::days(w, n);
    let when = |day: Date| match day.0 - w.today.0 {
        0 => "today",
        x if x > 0 => "ahead",
        _ => "past",
    };
    let mut out: Vec<Value> = side_plan::WORK
        .iter()
        .zip(at.work)
        .map(|(&(name, parts), day)| {
            let calls = d.map(|d| {
                let list = if side == 0 { &d.off } else { &d.def };
                let on = |k: u8| parts.contains(&plans::part_of(k));
                let dry: Vec<u8> = list.iter().filter(|e| e.marks & WET == 0 && on(e.k)).map(|e| e.k).collect();
                (dry.len(), dry.iter().filter(|&&k| sheet::split(k).0 == sheet::SCRIPT).count())
            });
            // Ready as Next for you counts it: no part of it waits for you.
            let waits = d.and_then(|d| parts.iter().find(|&&p| d.status[side][p] == 0));
            let ready = d.is_some() && waits.is_none();
            json!({
                "day": day.weekday().name(),
                "date": date_text(day),
                "name": if side == 1 { name.replace("shots", "pressures") } else { name.to_string() },
                // The part of the sheet it opens on: the first that waits.
                "part": d.map(|_| waits.unwrap_or(&parts[0])),
                "calls": calls.map(|c| c.0),
                "script": calls.map(|c| c.1),
                "state": if ready { "ready" } else { when(day) },
            })
        })
        .collect();
    let Some(last) = last else { return out };
    // A plan you came to late never had its sign-off.
    let sign = match when(at.sign) {
        _ if asked.is_some_and(|a| a.signed.is_some()) => "signed",
        "past" => "none",
        x => x,
    };
    out.push(json!({
        "day": at.sign.weekday().name(),
        "date": date_text(at.sign),
        "name": format!("{last} signs off"),
        "line": "He reads the whole plan.",
        "state": sign,
    }));
    out
}

/// Your head coach: where you stand with him and the last things he said.
fn coach(w: &World, hc: usize, last: &str) -> Value {
    let said: Vec<Value> = side_plan::last_said(w)
        .into_iter()
        .take(SAID)
        .map(|(d, text)| json!({ "date": day_text(d), "text": text }))
        .collect();
    json!({
        "name": last,
        "link": coach_link(w, hc),
        "words": Team::seat(w).map(|t| boss::over_you(w, t).words),
        "said": said,
    })
}

/// What he will find on game day: the parts you moved after he signed.
fn behind(a: &Asked, last: &str, game: Date) -> Option<String> {
    let parts = side_plan::behind(a);
    let what = match parts.as_slice() {
        [] => return None,
        [a] => (*a).to_string(),
        [rest @ .., b] => format!("{} and {b}", rest.join(", ")),
    };
    let it = if parts.len() == 1 { "it" } else { "them" };
    Some(format!(
        "You changed {what} after {last} signed the plan off. He finds out about {it} on {}.",
        game.weekday().name()
    ))
}

/// Each thing he wants this week, with everything your answer rests on.
fn wishes(w: &World, n: &Next, side: usize, hc: usize) -> Vec<Value> {
    let Some(a) = side_plan::this_week(w).filter(|a| !a.wishes.is_empty()) else { return Vec::new() };
    let Some(team) = plans::our_team(w) else { return Vec::new() };
    let plan = plans::week_plan(w, &team, n);
    a.wishes
        .iter()
        .map(|x| {
            let now = plan.level(x.part);
            let settled = matches!(x.answer, Some((Answer::Yes, _)));
            // Something to answer: the plan isn't what he asks for yet.
            let open = x.open() && !x.met(now) && !settled;
            let heard = x.answer.is_some();
            let weigh = (open && !heard).then(|| side_plan::weigh(w, &team, n, side, hc, x));
            json!({
                "part": x.part as usize,
                "title": side_plan::title(w, a, x),
                "plan": side_plan::plan_words(x, now),
                "why": x.why,
                "late": x.late,
                "numbers": side_plan::numbers(x.part, &side_plan::split(w, x.part)),
                "state": state(w, a, x, now),
                "waits": open && !x.kept,
                "said": x.answer.as_ref().map(|s| &s.1),
                "ended": x.end.as_ref().map(|e| &e.1).filter(|s| !s.is_empty()),
                "weigh": weigh.as_ref().map(weigh_json),
                "his": open.then(|| side_plan::his_way_does(x)),
                "case": weigh.as_ref().map(|_| "Once, and his answer comes on the spot."),
                "keep": (open && heard && !x.kept).then(|| side_plan::keep_does(w, a, x)),
            })
        })
        .collect()
}

/// What he weighs in your case, each with which way it speaks, and how likely
/// he looks to say yes.
fn weigh_json(r: &Weigh) -> Value {
    let points: Vec<Value> = r
        .points
        .iter()
        .map(|p| {
            let about = match p.about {
                About::Men => "Your men",
                About::LastSeason => "Last season",
                About::Trust => "His trust",
                About::Himself => "His way",
                About::Size => "The change",
            };
            let way = if p.by.abs() < SPEAKS { 0 } else { p.by.same_signum() as i8 };
            json!({ "about": about, "text": p.text, "way": way })
        })
        .collect();
    json!({ "odds": side_plan::odds_words(r.chance), "points": points })
}

/// A point this small (log odds) speaks for nobody.
const SPEAKS: f64 = 0.15;

/// Where a wish stands, in one line.
fn state(w: &World, a: &Asked, x: &Wish, now: i8) -> String {
    let last = last_name(w, a.by);
    let due = x.due.weekday().name();
    match (x.end.as_ref().map(|e| e.0), x.answer.as_ref().map(|s| s.0)) {
        (Some(End::His), Some(Answer::Half)) => "You met halfway, and it is in the plan.".into(),
        (Some(End::His), _) => "It is in the plan his way.".into(),
        (Some(End::Yours), _) => "The plan is yours, with his yes.".into(),
        (Some(End::Stands), _) => format!("You kept your own, and {last} let it stand."),
        (Some(End::Overruled), _) => format!("You kept your own, and {last} put his back in."),
        (None, Some(Answer::Yes)) => "He said yes. The plan stays yours.".into(),
        (None, Some(Answer::Half)) if x.met(now) => "You met halfway, and it is in the plan.".into(),
        _ if x.met(now) => "It is in the plan his way.".into(),
        _ if x.kept => format!("You're keeping your own. {last} reads the plan on {due}."),
        _ => format!("Leave it, and your position coaches put it in his way by {due}."),
    }
}

/// Your answer to a wish.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Say {
    HisWay,
    Case,
    Keep,
}

/// Your answer to one of his wishes from the plan's card (`part`, `say`:
/// "his", "case" or "keep"), and what comes back.
pub(super) fn wish(w: &mut World, a: &Value) -> Result<String, String> {
    let k = a.get("part").and_then(Value::as_u64).ok_or("Missing part.")?;
    let say = match a.get("say").and_then(Value::as_str) {
        Some("his") => Say::HisWay,
        Some("case") => Say::Case,
        Some("keep") => Say::Keep,
        _ => return Err("No such answer.".into()),
    };
    answer(w, k as u32, say)
}

/// The same from his letter (`desk::act`): the engine files the answer on the
/// letter wherever you gave it.
pub(crate) fn answer(w: &mut World, part: u32, say: Say) -> Result<String, String> {
    let part = Part::ALL.get(part as usize).copied().ok_or("No such part of the plan.")?;
    match say {
        Say::HisWay => side_plan::his_way(w, part).map(|()| "The plan goes his way.".into()),
        Say::Keep => side_plan::keep(w, part).map(|()| "The plan stays as you have it.".into()),
        Say::Case => {
            side_plan::case(w, part)?;
            let said = side_plan::this_week(w)
                .and_then(|a| a.wishes.iter().find(|x| x.part == part))
                .and_then(|x| x.answer.as_ref())
                .map_or(String::new(), |s| s.1.clone());
            Ok(said)
        }
    }
}
