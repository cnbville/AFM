//! Your first week at a job as a path on Home (the seed 402 sanity check,
//! H2): the meetings set for your first seven days at their hours, what
//! waits on your call (the open-decisions list, `world::decisions`) and,
//! with Help on Full, your No. 2's task for each day (`lane_handbook`), in
//! the order they come, each with its button.
//!
//! Before it, day one at a new job showed the hero, a "Needs you" panel
//! that holds a meeting only once its day has come, and the guided week
//! only with Help on Full, which setup offers only on your first career on
//! a computer. So a coach on his second career saw no first week at all,
//! only 62 doors (the sanity check: "no first-week path"). And "People to
//! know first", the first week's frame under the hero, never left Home.
//!
//! It is read, never stored: each row comes from the store that owns it (a
//! meeting, a decision, a task), so it ticks the moment that store does.

use afm_engine::calendar::{Date, clock, day_text};
use afm_engine::world::World;
use afm_engine::world::decisions::{self, Decision, Source};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{self, Team, job};
use serde_json::{Value, json};

use super::needs;
use crate::views;

/// How many days the path covers: your first week at the job.
pub const DAYS: i32 = 7;

/// The first day of the job you hold, while you are in its first week.
/// None out of work or from the job's eighth day.
pub fn first_day(w: &World) -> Option<Date> {
    views::mine(w)?;
    let c = w.career.as_ref()?;
    // The day the people side changed hands (`folk::job`), else the day
    // the market gave you the job, else the career's first day.
    let since = w.folk.mine.since.or(c.market.job_since).unwrap_or(c.started);
    (since <= w.today && w.today < since.add(DAYS)).then_some(since)
}

/// A meeting's hour on your local clock: the one it was set for, else the
/// hour its place names ("the team room, 7:30 PM"). None: it opens at the
/// day's first section.
fn hour(s: &Scene) -> Option<u16> {
    s.minute.or_else(|| scene::hour_in(&s.place))
}

/// The meetings of your first week at your team (and your own, wherever
/// you work): held, handed on, waiting or still ahead, by day and hour.
fn meetings(w: &World, from: Date) -> Vec<&Scene> {
    let seat = Team::seat(w);
    let to = from.add(DAYS);
    let mut v: Vec<&Scene> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.date >= from && s.date < to && decisions::is_meeting(s))
        .filter(|s| s.team.is_none() || s.team == seat || job::yours(s.kind))
        // The men who may leave are one page on Calm.
        .filter(|s| !(s.with_staff && afm_engine::world::portal_day::is_asked(s)))
        .collect();
    v.sort_by_key(|s| (s.date, hour(s).unwrap_or(0), s.id));
    v
}

/// The hour column: the meeting's hour, or "First thing" for a meeting set
/// with none, which waits for you from your first section of its day
/// (`scene::rings`). A call to rule on with no hour shows none.
fn at_text(s: &Scene, at: Option<u16>) -> Option<String> {
    match at {
        Some(m) => Some(clock(m)),
        None if s.stops => Some("First thing".to_string()),
        None => None,
    }
}

/// A place line without the hour the row already shows at its left.
fn place_line(s: &Scene, at: Option<u16>) -> String {
    let p = s.place.trim();
    match at.map(clock) {
        Some(h) => p.strip_suffix(&h).map_or(p, |r| r.trim_end().trim_end_matches(',')).to_string(),
        None => p.to_string(),
    }
}

/// One meeting on the path: what it is, where and when, how it stands and
/// its button. `open` is its entry on the open-decisions list while it
/// waits on you.
fn meeting_row(w: &World, s: &Scene, open: Option<&Decision>) -> Value {
    let at = hour(s);
    let (state, word) = match (&s.handed, s.done) {
        (Some(who), true) if who == "nobody" => ("handed", "Not held".to_string()),
        (Some(who), true) => match who.strip_prefix("nobody: ") {
            Some(why) => ("handed", format!("Not held: {why}")),
            None => ("handed", format!("Handed to {who}")),
        },
        (None, true) => ("held", "Held".to_string()),
        _ if s.with_staff => ("ahead", "Your staff has it".to_string()),
        _ if open.is_some_and(|d| d.holds) => ("waits", "Waiting now".to_string()),
        _ if s.date <= w.today => ("open", open.map_or("Today", |d| d.kind).to_string()),
        _ => ("ahead", if s.kind == Kind::Story { "A story you decide" } else { "A meeting" }.to_string()),
    };
    // A rule broken or a second opinion is a call to rule on; anything
    // else waiting today (a meeting before its hour, the postgame press
    // conference) opens its page.
    let ruling = matches!(s.kind, Kind::Discipline | Kind::SecondOpinion);
    let button = match state {
        "waits" => "Hold it",
        "open" if ruling => "Rule on it",
        "open" => "Open it",
        "ahead" => "On the calendar",
        _ => "How it went",
    };
    json!({
        "type": "meeting",
        "id": s.id,
        "go": "people_scene",
        "text": folk::plain(&s.title),
        "at": at_text(s, at),
        "place": place_line(s, at),
        "state": state,
        "word": word,
        // What happens if you leave it, while it waits on you.
        "if_not": open.map(|d| d.if_not.clone()),
        "button": button,
        "done": s.done,
    })
}

/// What waits on your call besides the week's meetings, as a row: the
/// open-decisions list's own row with its button.
fn decision_row(w: &World, d: &Decision) -> Value {
    let mut v = needs::row(w, d);
    v["type"] = json!("decision");
    v["button"] = json!(match d.source {
        Source::Mail(_) => "Read it",
        Source::Meeting(_) => "Open it",
        Source::Posted(..) => "Open it",
        Source::Story(_) => "The story",
        Source::NilPayday => "The NIL desk",
        Source::ClassPlace(_) => "His file",
        Source::ClassOver => "Your board",
        Source::RosterOver => "The roster count",
        Source::YourDeal | Source::JobOffer(_) => "Talk terms",
        Source::Errand(_) => "Answer him",
    });
    v
}

/// Today, tomorrow, yesterday, or nothing: the day's own date says it.
fn relative(today: Date, d: Date) -> &'static str {
    match today.days_to(d) {
        0 => "Today",
        1 => "Tomorrow",
        -1 => "Yesterday",
        _ => "",
    }
}

/// Your first week as a path, or None outside it (or when nothing at all
/// is set for it, at a job with no welcome meetings and nothing waiting).
pub fn path(w: &World) -> Option<Value> {
    let since = first_day(w)?;
    let me = views::mine(w)?;
    let today = w.today;
    let open = decisions::open(w);
    let slot = |d: Date| since.days_to(d).clamp(0, DAYS - 1) as usize;
    let mut days: Vec<Vec<Value>> = vec![Vec::new(); DAYS as usize];
    let (mut done, mut total) = (0, 0);

    // The meetings, each on its day at its hour.
    let mut on_path = Vec::new();
    for s in meetings(w, since) {
        let entry = open.iter().find(|d| d.source == Source::Meeting(s.id));
        days[slot(s.date)].push(meeting_row(w, s, entry));
        on_path.push(s.id);
        total += 1;
        done += usize::from(s.done);
    }
    // Everything else that waits on you is yours now: under today.
    for d in open.iter().filter(|d| !matches!(d.source, Source::Meeting(id) if on_path.contains(&id))) {
        days[slot(today)].push(decision_row(w, d));
    }
    // With Help on Full, your No. 2's task for each day.
    let guided = crate::lane_handbook::path_tasks(w);
    if let Some(g) = &guided {
        for (day, mut v) in g.tasks.iter().cloned() {
            v["type"] = json!("task");
            done += usize::from(v["done"].as_bool() == Some(true));
            total += 1;
            days[slot(day)].push(v);
        }
    }
    if days.iter().all(Vec::is_empty) {
        return None;
    }

    let days: Vec<Value> = days
        .into_iter()
        .enumerate()
        .filter_map(|(k, rows)| {
            let d = since.add(k as i32);
            // A day with nothing on it drops out, except today: the path
            // always shows where you stand.
            if rows.is_empty() && d != today {
                return None;
            }
            let ticks = rows.iter().filter(|r| r["type"] != "decision").count();
            let ticked = rows.iter().filter(|r| r["done"].as_bool() == Some(true)).count();
            Some(json!({
                "date": day_text(d),
                "rel": relative(today, d),
                "today": d == today,
                "past": d < today,
                "done": ticked,
                "of": ticks,
                "open": rows.iter().filter(|r| r["done"].as_bool() != Some(true)).count(),
                "rows": rows,
            }))
        })
        .collect();
    let (from, help) = guided.map_or((None, None), |g| (Some(g.from), Some(g.help)));
    Some(json!({
        "title": format!("Your first week at {}", views::team_name(w, me)),
        "day": since.days_to(today) + 1,
        "of": DAYS,
        "done": done,
        "total": total,
        "open": open.len(),
        "from": from,
        "help": help,
        "days": days,
    }))
}

/// Whether a calendar line is one of the first week's meetings, which the
/// path shows: "The next seven days" leaves those to it.
pub fn on_path(w: &World, d: Date, rule: &str) -> bool {
    rule == scene::CAL_RULE && first_day(w).is_some_and(|s| d >= s && d < s.add(DAYS))
}
