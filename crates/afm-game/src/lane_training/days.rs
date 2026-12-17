//! What each practice gave back (training topic 8, "read its summary";
//! the hands-on sanity check's 3.5): the week's charted team snaps by the
//! day they were practised (`training::practice::day_logs`), each day shown
//! once its practice is over: the offense against the defense, the
//! scrimmage, who stood out, the one-on-ones, the coaches' notes and who
//! was hurt.

use afm_engine::calendar::{Date, Moment, Weekday};
use afm_engine::training::days::seat_practice_end;
use afm_engine::training::seat::{DayLine, DayLog, WeekLog};
use afm_engine::world::World;
use serde_json::{Value, json};

use super::{grade_words, link_player};
use crate::views::{TeamRef, date_text, mine, person_index};

/// The day a report is for.
fn date_of(l: &WeekLog, d: &DayLog) -> Date {
    l.monday.add(d.day as i32)
}

/// When that practice ended, Eastern.
fn end_of(w: &World, l: &WeekLog, d: &DayLog) -> Moment {
    seat_practice_end(w, date_of(l, d))
}

/// The days of a week whose practice is over, in order.
pub(super) fn shown<'a>(w: &'a World, l: &'a WeekLog) -> impl Iterator<Item = &'a DayLog> + 'a {
    let now = w.now();
    l.days.iter().filter(move |d| end_of(w, l, d) <= now)
}

/// Whether the week's last practice is over, so its grades and battles are
/// all in (a week logged before the day reports counts as over).
pub(super) fn week_over(w: &World, l: &WeekLog) -> bool {
    l.days.last().is_none_or(|d| end_of(w, l, d) <= w.now()) || l.monday.add(7) <= w.today
}

/// Who won the day, from the offense's snaps on schedule (proposed, not
/// confirmed: over half the offense's, two in five or fewer the defense's).
fn verdict(x: &DayLine) -> &'static str {
    if x.snaps == 0 {
        return "no team snaps";
    }
    let r = x.won as f64 / x.snaps as f64;
    if r > 0.5 {
        "the offense won the day"
    } else if r <= 0.4 {
        "the defense won the day"
    } else {
        "an even day"
    }
}

fn line_json(x: &DayLine) -> Value {
    json!({
        "snaps": x.snaps,
        "won": x.won,
        "pct": if x.snaps == 0 { 0 } else { (100.0 * x.won as f64 / x.snaps as f64).round() as u32 },
        "touchdowns": x.touchdowns,
        "big": x.big,
        "takeaways": x.takeaways,
        "sacks": x.sacks,
        "verdict": verdict(x),
    })
}

/// A position coach's word on a man after the day, through his eye (the
/// grade the staff see). None when you coach his room yourself.
fn coach_note(w: &World, t: Option<TeamRef>, id: u32, grade: u8) -> Option<String> {
    let i = person_index(w, id)?;
    let c = super::teacher(w, t?, i);
    if c["you"].as_bool().unwrap_or(false) {
        return None;
    }
    let name = c["name"].as_str()?;
    let title = c["title"].as_str().unwrap_or("coach");
    Some(format!(
        "{} {name}: {} was {} today.",
        afm_engine::text::upper_first(title),
        link_player(w, id),
        grade_words(grade)
    ))
}

/// One practice's report.
pub(super) fn day_json(w: &World, l: &WeekLog, d: &DayLog) -> Value {
    let date = date_of(l, d);
    let t = mine(w);
    let day = l.week.days.get(d.day as usize);
    let periods: Vec<Value> = day
        .map(|x| {
            x.periods
                .iter()
                .filter(|p| p.kind.on_field())
                .map(|p| json!({ "label": p.kind.label(), "min": p.min, "contact": p.contact.label() }))
                .collect()
        })
        .unwrap_or_default();
    let named = |v: &[(u32, u8)]| {
        v.iter().map(|&(id, g)| json!({ "link": link_player(w, id), "grade": g })).collect::<Vec<_>>()
    };
    let mut notes: Vec<String> = Vec::new();
    notes.extend(d.best.first().and_then(|&(id, g)| coach_note(w, t, id, g)));
    notes.extend(d.worst.first().and_then(|&(id, g)| coach_note(w, t, id, g)));
    let hurt: Vec<Value> = w
        .training
        .hurt
        .iter()
        .filter(|h| h.how == "practice" && h.from == date)
        .map(|h| json!({ "link": link_player(w, h.id), "what": h.kind.map_or(h.how.clone(), |k| k.name().to_string()), "until": date_text(h.until) }))
        .collect();
    json!({
        "date": date_text(date),
        "weekday": Weekday::ALL[(d.day as usize).min(6)].name(),
        "today": date == w.today,
        "minutes": day.map_or(0, |x| x.field()),
        "periods": periods,
        "team": line_json(&d.team),
        "scrimmage": d.scrimmage.as_ref().map(line_json),
        "best": named(&d.best),
        "worst": named(&d.worst),
        "battles": d.battles.iter().map(|&(a, b, x, y)| json!({ "a": link_player(w, a), "b": link_player(w, b), "aw": x, "bw": y })).collect::<Vec<_>>(),
        "notes": notes,
        "hurt": hurt,
    })
}

/// This week's practices that are over, newest first.
pub(super) fn this_week(w: &World, monday: Date) -> Vec<Value> {
    let Some(l) = w.training.log.iter().rev().find(|l| l.monday == monday) else { return Vec::new() };
    let mut v: Vec<Value> = shown(w, l).map(|d| day_json(w, l, d)).collect();
    v.reverse();
    v
}

/// The practices that ended in (`from`, `now`], each as one line for the
/// stop card, with its moment: the day's verdict, its scrimmage, the man
/// who stood out, the one-on-one with the most reps and who was hurt.
pub(crate) fn stop_rows(w: &World, from: Moment, now: Moment) -> Vec<(Moment, String)> {
    let mut out = Vec::new();
    for l in w.training.log.iter().rev().take(2) {
        for d in &l.days {
            let at = end_of(w, l, d);
            if at <= from || at > now {
                continue;
            }
            let date = date_of(l, d);
            let mut s = format!(
                "Practice over: {} charted team snaps, {} ({}% on schedule).",
                d.team.snaps,
                verdict(&d.team),
                if d.team.snaps == 0 { 0 } else { (100.0 * d.team.won as f64 / d.team.snaps as f64).round() as u32 }
            );
            if let Some(x) = &d.scrimmage {
                s.push_str(&format!(
                    " In the scrimmage the offense scored {} {} on {} snaps; the defense took the ball away {} {} and had {} {}.",
                    x.touchdowns,
                    if x.touchdowns == 1 { "touchdown" } else { "touchdowns" },
                    x.snaps,
                    x.takeaways,
                    if x.takeaways == 1 { "time" } else { "times" },
                    x.sacks,
                    if x.sacks == 1 { "sack" } else { "sacks" },
                ));
            }
            if let Some(&(id, g)) = d.best.first() {
                s.push_str(&format!(" {} stood out ({g}).", link_player(w, id)));
            }
            if let Some(&(a, b, x, y)) = d.battles.first() {
                s.push_str(&format!(" {} beat {} {x}-{y} in their one-on-ones.", link_player(w, a), link_player(w, b)));
            }
            let hurt = w.training.hurt.iter().filter(|h| h.how == "practice" && h.from == date).count();
            if hurt > 0 {
                s.push_str(&format!(" {hurt} hurt."));
            }
            out.push((at, s));
        }
    }
    out
}
