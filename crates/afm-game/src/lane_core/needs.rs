//! What needs you on screen (the seed 402 sanity check, lane T1): the
//! engine's one open-decisions list (`world::decisions`) as rows for the
//! pinned row under Continue, the inbox's "Needs you", Home and the
//! Continue that a meeting holds. Every reader takes its rows from here, so
//! the four of them can't disagree on what waits on you.

use afm_engine::calendar::{Date, zone};
use afm_engine::world::World;
use afm_engine::world::decisions::{self, Decision, Source};
use afm_engine::world::folk::Team;
use serde_json::{Value, json};

use crate::views;

/// Where a decision opens: its room, its letter, its desk.
fn link(w: &World, d: &Decision, v: &mut Value) {
    match d.source {
        Source::Meeting(id) => {
            v["go"] = json!("people_scene");
            v["id"] = json!(id);
        }
        Source::Mail(id) => v["mail"] = json!(id.to_string()),
        Source::Posted(day, k) => {
            let e = w.calendar.events.get(&day).and_then(|evs| evs.get(k as usize));
            if let Some((go, args)) = e.and_then(views::decision_go) {
                v["go"] = json!(go);
                v["args"] = args;
            }
        }
        Source::Story(_) => v["go"] = json!("storylines"),
        Source::NilPayday => v["go"] = json!("nil_desk"),
        Source::ClassPlace(id) => {
            v["go"] = json!("recruit_file");
            v["args"] = json!({ "id": id });
        }
        Source::ClassOver => v["go"] = json!("recruit_board"),
        Source::RosterOver => v["go"] = json!("rostercount"),
        Source::YourDeal => v["go"] = json!("yourdeal"),
        // The text itself opens over the page.
        Source::Errand(_) => v["go"] = json!("errands"),
        Source::JobOffer(team) => {
            v["go"] = json!("yourdeal");
            let at = w.career.as_ref().and_then(|c| {
                c.market.offers.iter().find(|o| Team::from_employer(o.employer).key() == team).map(|o| o.employer)
            });
            v["args"] = json!({ "team": at.map(|e| views::employer_brief(w, e)["ref"].clone()) });
        }
    }
}

/// A row's source as one word the screens send back to dismiss it
/// (`dismiss`).
pub fn key(s: Source) -> String {
    match s {
        Source::Meeting(id) => format!("meeting:{id}"),
        Source::Mail(id) => format!("mail:{id}"),
        Source::Posted(day, k) => format!("posted:{}:{k}", day.0),
        Source::Story(id) => format!("story:{id}"),
        Source::NilPayday => "nil".into(),
        Source::ClassPlace(id) => format!("place:{id}"),
        Source::ClassOver => "over".into(),
        Source::RosterOver => "roster".into(),
        Source::YourDeal => "deal".into(),
        Source::Errand(id) => format!("errand:{id}"),
        Source::JobOffer(team) => format!("job:{team}"),
    }
}

fn source(k: &str) -> Option<Source> {
    let mut p = k.split(':');
    let kind = p.next()?;
    let mut n = || p.next().and_then(|x| x.parse::<i64>().ok());
    Some(match kind {
        "meeting" => Source::Meeting(n()? as u32),
        "mail" => Source::Mail(n()? as u64),
        "posted" => {
            let day = afm_engine::calendar::Date(n()? as i32);
            Source::Posted(day, n()? as u16)
        }
        "story" => Source::Story(n()? as u32),
        "nil" => Source::NilPayday,
        "place" => Source::ClassPlace(n()? as u32),
        "over" => Source::ClassOver,
        "roster" => Source::RosterOver,
        "deal" => Source::YourDeal,
        "errand" => Source::Errand(n()? as u32),
        "job" => Source::JobOffer(n()? as u64),
        _ => return None,
    })
}

/// `needs_dismiss {key}`: takes one row off what needs you
/// (`decisions::dismiss`: a meeting is handed on, the rest leave the list
/// and lapse as their rows say), then the list as it stands.
pub fn dismiss(w: &mut World, args: &Value) -> Result<Value, String> {
    let k = args.get("key").and_then(Value::as_str).ok_or("Missing key.")?;
    let s = source(k).ok_or("No such entry.")?;
    let text = decisions::dismiss(w, s)?;
    Ok(json!({ "text": text, "rows": rows(w) }))
}

/// A decision's day and hour on your local clock (4:00 PM), and how many
/// days off it is. One open to a day's last minute lapses with the day, so
/// it has no hour.
fn due(w: &World, d: &Decision) -> Option<(Date, Option<String>, i32)> {
    let b = d.by?;
    let last = b.date.add(-1);
    if b == zone::moment(last, zone::DAY - 1) {
        return Some((last, None, w.today.days_to(last)));
    }
    let local = w.local(b);
    // Before 5 AM the night belongs to the day before.
    let day = if local.minute < 5 * 60 { local.date.add(-1) } else { local.date };
    Some((day, Some(zone::clock(local.minute)), w.today.days_to(local.date)))
}

/// One decision as a row: what, its kind, by when, what happens if you
/// don't and what that costs, whether it holds Continue, and where it
/// opens.
pub fn row(w: &World, d: &Decision) -> Value {
    let due = due(w, d);
    let mut v = json!({
        "text": d.what,
        "kind": d.kind,
        "since": views::date_text(d.since),
        "by": due.as_ref().map(|x| views::date_text(x.0)),
        "at": due.as_ref().and_then(|x| x.1.clone()),
        "in": due.as_ref().map(|x| x.2),
        "if_not": d.if_not,
        "cost": d.cost,
        "holds": d.holds,
        "costs": d.costs,
    });
    link(w, d, &mut v);
    v["key"] = json!(key(d.source));
    // A meeting your staff takes as a matter of course (Continue's
    // "Hand today's routine meetings to my staff").
    // Its own hour on your local clock, when it has one.
    if let Source::Meeting(id) = d.source
        && let Some(s) = w.folk.scenes.iter().find(|s| s.id == id)
    {
        v["routine"] = json!(s.kind.routine());
        v["hour"] = json!(s.minute.map(zone::clock));
    }
    v
}

/// Every open decision as rows, the ones that hold Continue first, then by
/// when each lapses.
pub fn rows(w: &World) -> Vec<Value> {
    decisions::open(w).iter().map(|d| row(w, d)).collect()
}

/// The pinned row under Continue (topic 1): what holds the clock, what has
/// a day, and the calendar's calls; a letter with no day to answer by
/// stays in the inbox's "Needs you" only. Each row carries what happens
/// if you leave it (the small line) and its day.
pub fn pinned(w: &World) -> Vec<Value> {
    decisions::open(w)
        .iter()
        .filter(|d| d.holds || d.by.is_some() || matches!(d.source, Source::Posted(..)))
        .map(|d| {
            let mut v = row(w, d);
            v["rule"] = json!(if d.cost.is_empty() { d.if_not.clone() } else { format!("{} {}", d.if_not, d.cost) });
            v["date"] = json!(views::date_text(d.since));
            v
        })
        .collect()
}

/// How many open decisions wait on you (the inbox's "need you" count).
pub fn count(w: &World) -> usize {
    decisions::open(w).len()
}

/// The open decisions that are not a letter on your desk: the inbox's
/// "Needs you" shows them above its letters (a meeting with no letter of
/// its own, a calendar call, a story, the NIL payday), so its count and
/// its rows hold everything that waits on you.
pub fn beside_mail(w: &World) -> Vec<Value> {
    let has_letter = |id: u32| {
        w.career.as_ref().is_some_and(|c| {
            let m = afm_engine::world::folk::letters::SCENE_LETTER ^ id as u64;
            c.desk.mails.iter().any(|x| x.id == m && afm_engine::world::desk::arrived(w, x))
        })
    };
    decisions::open(w)
        .iter()
        .filter(|d| match d.source {
            Source::Mail(_) => false,
            Source::Meeting(id) => !has_letter(id),
            _ => true,
        })
        .map(|d| row(w, d))
        .collect()
}

/// The meetings that hold Continue, for its answer when it can't play:
/// each with what happens if you hand it on.
pub fn holding_rows(w: &World) -> Vec<Value> {
    decisions::open(w).iter().filter(|d| d.holds).map(|d| row(w, d)).collect()
}

/// Today's routine meetings as rows (`scene::routine_today`), each with
/// what the man who takes it will do and its hour, for Continue's "Hand
/// today's routine meetings to my staff" (the seed 402 sanity check, item
/// 26). The ones whose hour is still ahead today are on it too.
pub fn routine_rows(w: &World) -> Vec<Value> {
    let ids: Vec<u32> = afm_engine::world::folk::scene::routine_today(w).iter().map(|s| s.id).collect();
    decisions::open(w)
        .iter()
        .filter(|d| matches!(d.source, Source::Meeting(id) if ids.contains(&id)))
        .map(|d| row(w, d))
        .collect()
}
