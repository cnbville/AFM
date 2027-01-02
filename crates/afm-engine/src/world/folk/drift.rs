//! Early warnings (delegation step 3, `docs/design/delegation.md`): in
//! October each of your position coaches tells you how his room stands, and
//! who in it is drifting toward leaving. A coach who reads people well and
//! is close to his men names the ones who will ask to leave in January. A
//! weak one says everyone is fine, until the man asks to see you.
//!
//! What he reads is the man's real lean toward leaving as it would be read
//! today (`stay_read::lean_if`: his role, his mood, his trust, his money).
//! How much of it he sees is the coach's own eye: his Relationships, how
//! close the two are ([`eye`]) and how open the man is
//! (`stay_seen::knows`). What he doesn't see he takes for fine, which is
//! why a weak coach finds nothing wrong; the same steady misread your desk's read of the man carries
//! (`stay_seen::misread`) is on top, so now and then he names a man who
//! was never going anywhere.
//!
//! The rooms report the day after the season's ninth week (`rooms`), and
//! every Monday after it a coach who sees a new name says so, to the end
//! of December (`monday`). A man your staff warned you about counts as one
//! who may leave, so what he comes with reaches you (`calm`). Nothing here
//! moves the man himself. Every size is proposed, not confirmed.

use crate::calendar::{Date, date_text};
use crate::same::Same;
use crate::world::coach::Group;
use crate::world::stay_read::{self, Ctx, What};
use crate::world::stay_seen::{self, Seer};
use crate::world::{Stage, World};
use rayon::prelude::*;

use super::{calm, talks};

/// A coach warns you about a man whose lean he reads at this much or more
/// (about half of the men named this way enter the portal by February,
/// against a quarter of everyone; `first_days_check drift`).
pub const WARN: f64 = 0.10;
/// A lean smaller than this is read as this: nobody is surer to stay.
const LEAST: f64 = 0.01;
/// The lean a man shows a coach who sees nothing of it: he is fine.
const FINE: f64 = 0.03;
/// The names a coach gives you at most in one report, the surest first.
const NAMES: usize = 3;
/// The days the fall's word counts: into March, past the winter portal.
const HEARD_DAYS: i32 = 140;

/// A man a coach of yours told you is drifting.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Warned {
    pub on: Date,
    pub id: u32,
    pub coach: u32,
}

/// What your coaches have told you this fall.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Drift {
    /// The day the rooms reported.
    pub rooms: Option<Date>,
    /// The coaches who reported on a room that day.
    pub heard: Vec<u32>,
    /// The men they named, that day and on the Mondays after.
    pub warned: Vec<Warned>,
}

/// One man as his room's coach reads him.
#[derive(Clone, Debug)]
pub struct Read {
    /// His place in `World.people`, and his coach's in `World.coaches`.
    pub i: usize,
    pub coach: usize,
    /// His lean toward leaving today, which nobody on your staff sees.
    pub lean: f64,
    /// The coach's Relationships, how close the two are, and how clearly
    /// he reads him, 0 to 1.
    pub people: f64,
    pub close: f64,
    pub clarity: f64,
    /// His lean as the coach reads it.
    pub seen: f64,
}

/// How good a coach's own eye on a man is, 0.05 to 1: what a talk between
/// the two is worth (`talk_worth::by_rating`), by his Relationships and how
/// close they are. Yours has no part in it (your desk's read,
/// `talks::staff_eye`, has).
fn eye(people: f64, close: f64) -> f64 {
    (super::talk_worth::by_rating(people, close) as f64).clamp(0.05, 1.0)
}

/// Every man of program `j` who could enter the portal, as the coach over
/// his room reads him today. None read for a room with nobody over it.
fn survey_in(w: &World, ctx: &Ctx, j: usize) -> Vec<Read> {
    let you = w.career.as_ref().map(|c| c.coach);
    let men: Vec<usize> = w.programs[j]
        .roster
        .iter()
        .copied()
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College && p.college == Some(j) && p.cal.portal.is_none() && p.cal.lean > 0.0
        })
        .collect();
    let leans: Vec<f64> =
        men.par_iter().map(|&i| stay_read::lean_if(w, ctx, i, &What::NOW).clamp(LEAST, 1.0)).collect();
    men.into_iter()
        .zip(leans)
        .filter_map(|(i, lean)| {
            let c = talks::coach_over(w, j, i).filter(|&c| Some(c) != you && Some(c) != w.programs[j].head_coach)?;
            let id = w.people[i].player.id;
            let people = w.coaches[c].measured().relationships;
            let close = super::bonds::close(w, id, Some(c)) as f64;
            let clarity = stay_seen::knows(w, i, eye(people, close));
            let fine = FINE.same_ln();
            let seen = fine + clarity * (lean.same_ln() - fine) + stay_seen::misread(w, id, clarity);
            Some(Read { i, coach: c, lean, people, close, clarity, seen: seen.same_exp() })
        })
        .collect()
}

/// [`survey_in`] for one program.
pub fn survey(w: &World, j: usize) -> Vec<Read> {
    let ctx = Ctx::of_division(w, crate::world::staff::cycle_year(w), w.programs[j].division);
    survey_in(w, &ctx, j)
}

/// [`survey`] for every program of a division (a check's tool).
pub fn survey_division(w: &World, div: crate::world::data::Division) -> Vec<(usize, Vec<Read>)> {
    let ctx = Ctx::of_division(w, crate::world::staff::cycle_year(w), div);
    (0..w.programs.len()).filter(|&j| w.programs[j].division == div).map(|j| (j, survey_in(w, &ctx, j))).collect()
}

/// The men each coach names: the ones he reads at [`WARN`] or more, the
/// surest first, [`NAMES`] at most. In the order of the rooms.
fn named(w: &World, reads: &[Read]) -> Vec<(usize, Group, Vec<usize>)> {
    let mut out: Vec<(usize, Group, Vec<usize>)> = Vec::new();
    for g in Group::ALL {
        let mut room: Vec<&Read> = reads.iter().filter(|r| Group::of(w.people[r.i].player.position) == g).collect();
        let Some(c) = room.first().map(|r| r.coach) else { continue };
        room.retain(|r| r.seen >= WARN);
        room.sort_by(|a, b| b.seen.same_cmp(&a.seen).then(a.i.cmp(&b.i)));
        out.push((c, g, room.into_iter().take(NAMES).map(|r| r.i).collect()));
    }
    out
}

/// The day the rooms reported, while what they said still counts
/// ([`HEARD_DAYS`]).
fn reported(w: &World) -> Option<Date> {
    w.folk.calm.drift.rooms.filter(|on| (0..=HEARD_DAYS).contains(&on.days_to(w.today)))
}

/// Whether a coach of yours told you this winter that he is drifting.
pub fn warned(w: &World, id: u32) -> Option<&Warned> {
    reported(w)?;
    w.folk.calm.drift.warned.iter().find(|x| x.id == id)
}

/// What his coach had told you about him by the time he asked to leave, in
/// a sentence: that he was drifting, or that he was fine. None before the
/// rooms reported, or when the man over his room wasn't heard then.
pub fn told(w: &World, id: u32) -> Option<String> {
    let on = reported(w)?;
    if let Some(x) = warned(w, id) {
        let c = w.coaches.get(x.coach as usize)?;
        return Some(format!("{} warned you on {}.", c.name, date_text(x.on)));
    }
    let i = super::person(w, id)?;
    let c = talks::position_coach_now(w, i).filter(|&c| w.folk.calm.drift.heard.contains(&(c as u32)))?;
    Some(format!("{} told you on {} that he was fine.", w.coaches[c].name, date_text(on)))
}

/// Why he is drifting, as his coach hears it, for a sentence.
fn why(w: &World, seer: &Seer, i: usize) -> Option<String> {
    let st = seer.read(w, i)?;
    let v: Vec<String> = st.pushes.iter().take(2).map(|x| crate::text::lower_first(x)).collect();
    (!v.is_empty()).then(|| v.join(", "))
}

fn room_name(g: Group) -> &'static str {
    match g {
        Group::QB => "Quarterbacks",
        Group::RB => "Running backs",
        Group::Receivers => "Receivers and tight ends",
        Group::OL => "Offensive line",
        Group::DL => "Defensive line",
        Group::LB => "Linebackers",
        Group::DB => "Defensive backs",
        Group::Specialists => "Specialists",
    }
}

/// The day after the ninth week of the season: every position coach of a
/// college head coach's staff tells you how his room stands.
pub(crate) fn rooms(w: &mut World) {
    let Some(j) = crate::world::front_office::program(w) else { return };
    let today = w.today;
    let list = named(w, &survey(w, j));
    w.folk.calm.drift = Drift { rooms: Some(today), heard: list.iter().map(|x| x.0 as u32).collect(), warned: vec![] };
    if list.is_empty() {
        return;
    }
    let seer = Seer::new(w);
    let mut table: Vec<Vec<String>> =
        vec![["Room", "Coach", "With people", "What he tells you"].iter().map(|x| x.to_string()).collect()];
    let mut ids = Vec::new();
    for (c, g, men) in &list {
        let says = if men.is_empty() {
            "Everyone is fine.".to_string()
        } else {
            let each = men.iter().map(|&i| {
                ids.push(w.people[i].player.id);
                let link = super::player_link(w, i);
                why(w, &seer, i).map_or_else(|| link.clone(), |x| format!("{link} ({x})"))
            });
            format!("Drifting: {}.", each.collect::<Vec<_>>().join("; "))
        };
        let people = crate::world::staff_read::coach_read(w, *c, "relationships").map_or_else(
            || "\u{2013}".to_string(),
            |(a, b)| if a == b { a.to_string() } else { format!("{a} to {b}") },
        );
        table.push(vec![room_name(*g).to_string(), super::coach_link(w, *c), people, says]);
    }
    for (c, _, men) in &list {
        for &i in men {
            let id = w.people[i].player.id;
            w.folk.calm.drift.warned.push(Warned { on: today, id, coach: *c as u32 });
        }
    }
    let n = ids.len();
    let first = match n {
        0 => "Coach, every position coach says his room is fine.".to_string(),
        1 => "Coach, your position coaches went through their rooms. One man is drifting, as they see it.".to_string(),
        n => format!("Coach, your position coaches went through their rooms. {n} men are drifting, as they see it."),
    };
    let body = vec![
        first,
        "Each coach sees what he sees: one who is good with people and close to his men catches most of it, one who isn't can miss a man who is halfway out the door.".into(),
        "A talk now counts for more than one in January. Open a man's page to sit down with him, or ask his coach to.".into(),
    ];
    super::letters::memo(w, 0xD21F, "How your rooms stand", body, table, ids, 3);
}

/// Each Monday after the rooms reported, to the end of December: a coach
/// who sees a new name tells you.
pub(crate) fn monday(w: &mut World, d: Date) {
    let Some(on) = reported(w) else { return };
    if on.days_to(d) < 7 || d.year() != on.year() {
        return;
    }
    let Some(j) = crate::world::front_office::program(w) else { return };
    let list = named(w, &survey(w, j));
    let seer = Seer::new(w);
    let mut lines: Vec<(u32, u32, String)> = Vec::new();
    for (c, _, men) in &list {
        for &i in men {
            let id = w.people[i].player.id;
            if w.folk.calm.drift.warned.iter().any(|x| x.id == id) || talks::asked_to_leave(w, id) {
                continue;
            }
            let because = why(w, &seer, i).map(|x| format!(": {x}")).unwrap_or_default();
            lines.push((
                id,
                *c as u32,
                format!("{} says {} is drifting{because}.", super::coach_link(w, *c), super::player_link(w, i)),
            ));
        }
    }
    if lines.is_empty() {
        return;
    }
    for (id, coach, line) in &lines {
        w.folk.calm.drift.warned.push(Warned { on: d, id: *id, coach: *coach });
        if calm::on(w) {
            calm::settled(w, d, 0, line.clone());
        }
    }
    if !calm::on(w) {
        let n = lines.len();
        let subject =
            if n == 1 { "One more man is drifting".to_string() } else { format!("{n} more men are drifting") };
        let ids = lines.iter().map(|x| x.0).collect();
        let body = lines.into_iter().map(|x| x.2).collect();
        super::letters::memo(w, 0xD220, &subject, body, Vec::new(), ids, 1);
    }
}
