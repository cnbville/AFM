//! One staff note a day in your calm first month (`folk::calm`): what your
//! people took off your desk since the last one, in a few lines, with the
//! letters that ask nothing of you behind it. A letter that waits on you,
//! one from your boss and the month's huge moments keep their own row.
//! With the switch on Full, and after the month, every letter does.

use afm_engine::calendar::date_text;
use afm_engine::world::World;
use afm_engine::world::desk::{Head, Mail};
use afm_engine::world::folk::{Team, boss, calm};
use serde_json::{Value, json};

use super::mail::{fnv, letter, team_code};
use crate::views;

/// How many of the day's lines the note writes out (proposed, not
/// confirmed); the rest are in your people log.
const LINES: usize = 6;

/// How many of the things that wait on you stand over them.
const NEEDS: usize = 3;

/// A letter this loud keeps its own row.
const ALOUD: u8 = 3;

fn note_id(w: &World) -> u64 {
    fnv(&format!("staff note|{}", w.today.0))
}

/// Folds what arrived since the last stop behind today's note, and writes
/// or grows the note. The desk calls it after it files the mail.
pub(super) fn fold(w: &mut World) {
    if !calm::month(w) {
        return;
    }
    let Some(me) = views::mine(w) else { return };
    let id = note_id(w);
    let theirs = Team::seat(w).map(|t| boss::boss(w, t).name).unwrap_or_default();
    let Some(c) = w.career.as_ref() else { return };
    let tuck: Vec<u64> = c
        .desk
        .mails
        .iter()
        .filter(|m| {
            !m.read
                && !m.saved
                && m.loud < ALOUD
                && m.from != theirs
                && !is_note(m)
                && c.desk.behind(m.id).is_none()
                && !afm_engine::world::decisions::mail_open(w, m)
                && !crate::lane_handbook::task_letter(w, m)
                && w.folk.scenes.iter().all(|s| s.done || !letter_of(m, s.id))
        })
        .map(|m| m.id)
        .collect();
    let today = w.today;
    let fresh = w.folk.calm.settled.iter().any(|x| x.told.is_none());
    if tuck.is_empty() && !fresh {
        return;
    }
    for x in w.folk.calm.settled.iter_mut().filter(|x| x.told.is_none()) {
        x.told = Some(today);
    }
    let lines: Vec<String> =
        w.folk.calm.settled.iter().filter(|x| x.told == Some(today)).map(|x| x.line.clone()).collect();
    let (from, role) = calm::writer(w);
    let at = w.local_now();
    let you = w.career.as_ref().map(|c| c.you.name.clone()).unwrap_or_default();
    let mut m = letter(
        "staff note",
        today,
        at.minute,
        Head::Memo,
        views::team_name(w, me),
        "Department of Athletics".into(),
        from.clone(),
        role,
        format!("{you}, Head Coach"),
        format!("Staff note, {}", date_text(today)),
    );
    m.date = at.date;
    m.id = id;
    m.sign = from;
    m.org_team = Some(team_code(me));
    m.body = body(&lines);
    m.ids = super::mail::ids_in(&m.body.join(" "));
    let Some(c) = w.career.as_mut() else { return };
    let desk = &mut c.desk;
    // Thrown away today, it doesn't come back; its letters keep their rows.
    if desk.gone.iter().any(|g| g.0 == id) {
        return;
    }
    desk.tucked.extend(tuck.into_iter().map(|x| (x, id)));
    match desk.mails.iter_mut().find(|x| x.id == id) {
        Some(old) => {
            (old.body, old.ids) = (m.body, m.ids);
            (old.date, old.minute, old.read) = (m.date, m.minute, false);
        }
        None => desk.mails.push(m),
    }
    desk.mails.sort_by_key(|m| (m.date, m.minute));
}

fn body(lines: &[String]) -> Vec<String> {
    if lines.is_empty() {
        return vec!["Coach, the letters below came in. None of them needs an answer from you.".into()];
    }
    let mut v = vec!["Coach, this is what we took off your desk. None of it needs an answer from you.".to_string()];
    v.extend(lines.iter().take(LINES).cloned());
    let more = lines.len().saturating_sub(LINES);
    if more > 0 {
        let what = if more == 1 { "One more is".to_string() } else { format!("{more} more are") };
        v.push(format!("{what} in [[s:people?tab=Log|your people log]]."));
    }
    v
}

fn letter_of(m: &Mail, scene: u32) -> bool {
    m.id ^ afm_engine::world::folk::letters::SCENE_LETTER == u64::from(scene)
}

fn is_note(m: &Mail) -> bool {
    m.subject.starts_with("Staff note, ") && m.id == fnv(&format!("staff note|{}", m.date.0))
}

/// What waits on you as the day's note is read, the most pressing first.
/// None for any other letter, and for a note of a day gone by.
pub(super) fn needs(w: &World, m: &Mail) -> Option<Vec<Value>> {
    let day = w.today.days_to(m.date);
    (is_note(m) && (-1..=1).contains(&day)).then(|| super::needs::rows(w).into_iter().take(NEEDS).collect())
}

/// The letters behind a note, newest first, as the letter's page lists
/// them. None for any other letter.
pub(super) fn behind(w: &World, id: u64) -> Option<Vec<Value>> {
    let desk = &w.career.as_ref()?.desk;
    let v: Vec<Value> = desk
        .mails
        .iter()
        .rev()
        .filter(|m| desk.behind(m.id) == Some(id))
        .map(|m| json!({ "id": m.id.to_string(), "from": m.from, "subject": m.subject }))
        .collect();
    (!v.is_empty()).then_some(v)
}
