//! The portal in your inbox (the inbox lane, Cain 2026-11-12): what used
//! to be one small line on the Continue card and one in the morning clips
//! comes as messages with the names matched.
//!
//! - "Portal day": everyone who entered elsewhere that day, as one message:
//!   the few who fit what the needs map calls thin or a hole, then the
//!   starters and 4 or 5 stars, and a count for the rest.
//! - "Portal: N of ours entered last week": your men who asked to see you
//!   first and went, once a week (you had your talk; a man who goes without
//!   one is a letter of his own day).
//! - "Portal targets": the players you chased who decided.
//! - "Portal landings": where the day's best landed, and where your own
//!   former players ended up.
//!
//! The portal day and the landings come every day while a transfer window
//! is open; outside one they are one message a week, on Monday (`letter_day`).
//! - the window's close, with the totals.
//!
//! Nothing here raises a world event: every message reads what the world
//! already holds (the entrants' portal dates, the calendar's lines, your
//! board, the needs map), so the Continue card and the clips leave out the
//! lines these messages carry (`covered`).

use afm_engine::calendar::date_text;
use afm_engine::calendar::{Date, Event, Kind, Link, Weekday};
use afm_engine::player::PlayingTime;
use afm_engine::world::{Stage, World};

use super::super::links;
use super::super::people::Job;
use super::{ABOUT_PLAYER, PLAYERS, PORTAL, Pen, RECRUITING, act, answer};
use crate::reads::{self, Read};
use crate::views::{self, TeamRef};

/// Names that fit in each group of the portal-day message.
const GROUP: usize = 10;

/// Lines these messages carry in full: the Continue card and the morning
/// clips leave them out for a college seat.
pub fn covered(e: &Event) -> bool {
    let t = e.text.as_str();
    match e.kind {
        // Anyone's starter or 4-5 star entering, or landing: the portal
        // day's and the landings' messages.
        Kind::Transfer => t.ends_with("enters the transfer portal.") || t.contains(" transfers from "),
        // Your desk's own lines: your players entering, your targets deciding.
        Kind::News | Kind::Deadline if e.rule == "Your front office" => own_entry(t) || target_line(t),
        // The press on one of yours entering: his own line or letter has it.
        Kind::News => t.ends_with("enters the transfer portal."),
        _ => false,
    }
}

/// Your player entering after he asked to see you first: his line stays on
/// the card on its day, and Monday's letter lists the week's
/// (`own_week`).
pub(super) fn asked_entry(e: &Event) -> bool {
    e.kind == Kind::Slot && e.rule == "people: portal" && e.text.ends_with("entered the transfer portal.")
}

/// The Monday a week's portal letter for day `d` is dated, as the
/// recruiting digest's.
fn week_of(d: Date) -> Date {
    d.add(1).on_or_after(Weekday::Mon)
}

/// The letter that carries day `d`'s portal news elsewhere, and whether it
/// is the week's: the day's own while a transfer window is open that day,
/// else the Monday after's.
fn letter_day(w: &World, d: Date) -> (Date, bool) {
    let open = afm_engine::world::front_office::college::windows(w)
        .iter()
        .any(|&(a, b, name)| name != "Graduate transfers" && a <= d && d <= b);
    if open { (d, false) } else { (week_of(d), true) }
}

/// Whether a letter collects its days until its Monday, so the days it
/// reads aren't done before (`mail::after_days`).
pub(super) fn weekly(subject: &str) -> bool {
    subject.starts_with("Portal week:")
        || subject.starts_with("Portal landings last week:")
        || (subject.starts_with("Portal:") && subject.ends_with("last week"))
}

/// "X entered the transfer portal." or "N of your players entered ...".
fn own_entry(t: &str) -> bool {
    t.ends_with("entered the transfer portal.") || t.contains(" of your players entered the transfer portal")
}

/// A portal target deciding: lands with you, chooses elsewhere, says yes.
pub fn target_line(t: &str) -> bool {
    t.contains(" transfers to you from ") || t.contains(" over your offer.") || t.contains("He signs tonight")
}

/// A staff read as "74–80" ("–" while nobody has seen him).
fn range(r: Read) -> String {
    match r {
        // A word joiner after the dash keeps a range on one line.
        Read::Range(lo, hi) => format!("{lo}\u{2013}\u{2060}{hi}"),
        Read::NotSeen => "\u{2013}".into(),
    }
}

fn starter(w: &World, k: usize) -> bool {
    w.people[k].last_role == Some(PlayingTime::Starter)
}

/// How the desk sorts entrants: stars first, a starter ahead of a backup.
fn rank(w: &World, k: usize) -> i32 {
    w.people[k].stars as i32 * 10 + if starter(w, k) { 30 } else { 0 }
}

fn school(w: &World, k: usize) -> String {
    w.people[k].college.map_or_else(String::new, |c| links::team(w, TeamRef::College(c)))
}

/// The men of yours in Monday's letter (`own_week`), each with the day he
/// entered.
pub(super) fn asked_ids(w: &World, from: Date, to: Date) -> Vec<(Date, u32)> {
    let days = w.calendar.events.range(from..=to);
    days.flat_map(|(&d, evs)| {
        evs.iter().filter(|e| asked_entry(e)).flat_map(move |e| {
            e.refs.iter().filter_map(move |r| match r.to {
                Link::Person(id) => Some((d, id)),
                _ => None,
            })
        })
    })
    .collect()
}

/// Your men who asked to see you first and entered, one letter for the
/// week (`from` to `to`, by the calendar's lines): you had your talk with
/// each, so it needs nothing from you.
pub(super) fn own_week(pen: &mut Pen, pi: usize, from: Date, to: Date) {
    let w = pen.w;
    let mut weeks: std::collections::BTreeMap<Date, Vec<(Date, usize)>> = Default::default();
    for (d, id) in asked_ids(w, from, to) {
        if let Some(k) = views::person_index(w, id) {
            weeks.entry(week_of(d)).or_default().push((d, k));
        }
    }
    for (day, men) in weeks {
        let mut m = pen.memo(
            &format!("portalown|{}", day.0),
            day,
            8 * 60 + 5,
            Job::Personnel,
            if let [(_, k)] = men[..] {
                format!("Portal: {} entered last week", w.people[k].name)
            } else {
                format!("Portal: {} of ours entered last week", men.len())
            },
        );
        m.body = vec![
            format!(
                "{}, these are the men who went into the transfer portal last week after their talks with you.",
                pen.dear
            ),
            "Their scholarships are ours to fill.".into(),
        ];
        m.table = vec![vec![
            "Player".into(),
            "Pos".into(),
            "Class".into(),
            "Entered".into(),
            "What might have kept him".into(),
            "Now".into(),
        ]];
        for &(d, k) in &men {
            let p = &w.people[k];
            let now = match p.college {
                _ if p.cal.portal.is_some() => "Still looking".to_string(),
                Some(j) if j == pi => "Back with us".into(),
                Some(j) if p.stage == Stage::College => format!("At {}", links::team(w, TeamRef::College(j))),
                _ => "Out of football".into(),
            };
            m.table.push(vec![
                links::player(p.player.id, &p.name),
                p.player.position.name().into(),
                views::class_text(w, p),
                afm_engine::calendar::short_text(d),
                crate::lane_help::left_of(w, k, pi, d).map(|l| l.kept()).unwrap_or_default(),
                now,
            ]);
        }
        m.ids = men.iter().map(|&(_, k)| w.people[k].player.id).collect();
        m.count = men.len() as u32;
        m.keys = PORTAL | PLAYERS;
        m.loud = 1;
        pen.out.push(m);
    }
}

/// One day's entrants at other schools, as one message (`days` holds
/// each entry day with the people who entered on it), or one for the week
/// outside a transfer window (`letter_day`).
///
/// Who fits is your staff's portal board (lane J11,
/// `scouting::portal_tape`): the entrants at the positions the needs map
/// calls thin or a hole, with a season to play for us, that your staff
/// watched and reads at least halfway from an average backup to an
/// average starter there; the same board your staff's portal duty goes
/// after. The message says how many of the day's men at those positions
/// it watched.
pub(super) fn day_messages(pen: &mut Pen, pi: usize, days: Vec<(Date, Vec<usize>)>) {
    use afm_engine::world::needs::{HOLE, SPOTS};
    if days.is_empty() {
        return;
    }
    let w = pen.w;
    let me = TeamRef::College(pi);
    let map = crate::lane_squadboards::needs::draw(w, me);
    let staff_read = |k: usize| match reads::overall(w, k) {
        Read::Range(lo, hi) => Some((lo, hi)),
        Read::NotSeen => None,
    };
    let board = afm_engine::world::scouting::portal_tape::board_on(w, &map, &staff_read);
    let mut letters: std::collections::BTreeMap<(Date, bool), Vec<usize>> = Default::default();
    for (d, ks) in days {
        letters.entry(letter_day(w, d)).or_default().extend(ks);
    }
    for ((d, week), mut ks) in letters {
        let n = ks.len();
        ks.sort_by_key(|&k| (std::cmp::Reverse(rank(w, k)), w.people[k].player.id));
        let mut fits: Vec<(usize, Read, String)> = Vec::new();
        let mut watched_line: Option<String> = None;
        if let Some(b) = &board {
            for e in b.fits().into_iter().filter(|e| ks.contains(&e.i)) {
                let p = &w.people[e.i];
                let Some((spot, verdict)) = b.needs.iter().find(|x| x.0 == e.pos).map(|x| (x.1, x.2)) else {
                    continue;
                };
                let spot = afm_engine::text::lower(SPOTS[spot].2);
                let state = if verdict == HOLE { "has a hole" } else { "is thin" };
                let role = p.last_role.map(|r| afm_engine::text::lower(views::role_words(r)));
                let why = match role {
                    Some(r) => format!("Need: our {spot} {state}. He was a {r}."),
                    None => format!("Need: our {spot} {state}."),
                };
                fits.push((e.i, reads::overall(w, e.i), why));
            }
            watched_line = watched_words(&b.tally(|e| ks.contains(&e.i)), week);
        }
        let stars: Vec<usize> = ks.iter().copied().filter(|&k| w.people[k].stars >= 4 || starter(w, k)).collect();
        if fits.is_empty() && stars.is_empty() {
            continue;
        }
        let fit_n = fits.len();
        fits.truncate(GROUP);
        let fit_ids: Vec<usize> = fits.iter().map(|f| f.0).collect();
        let shown_stars: Vec<usize> = stars.iter().copied().filter(|k| !fit_ids.contains(k)).take(GROUP).collect();
        let what = if week { "Portal week" } else { "Portal day" };
        let subject = if fit_n > 0 {
            format!("{what}: {n} entered, {fit_n} fit what we need")
        } else {
            format!("{what}: {n} entered, {} starters or 4-5 stars", stars.len())
        };
        let (key, minute, when) =
            if week { ("portalweek", 8 * 60 + 5, "last week") } else { ("portalday", 19 * 60 + 5, "today") };
        let mut m = pen.memo(&format!("{key}|{}", d.0), d, minute, Job::Personnel, subject);
        m.body = vec![format!(
            "{}, {n} {} entered the transfer portal {when}. Your staff sorted out the ones that matter, with its read of each. Every name opens his page.",
            pen.dear,
            if n == 1 { "player" } else { "players" }
        )];
        m.body.extend(watched_line);
        m.table = vec![vec![
            "Player".into(),
            "Pos".into(),
            "Class".into(),
            "From".into(),
            "Stars".into(),
            "Our read".into(),
            "Why".into(),
        ]];
        let row = |k: usize, read: Read, why: String| {
            let p = &w.people[k];
            vec![
                links::player(p.player.id, &p.name),
                p.player.position.name().into(),
                views::class_text(w, p),
                school(w, k),
                if p.stars > 0 { format!("{}\u{2605}", p.stars) } else { "\u{2013}".into() },
                range(read),
                why,
            ]
        };
        if !fits.is_empty() {
            m.table.push(vec![format!(
                "## Fits what we need \u{b7} {} of {fit_n} who would help, best first",
                fits.len()
            )]);
            for (k, read, why) in fits {
                m.table.push(row(k, read, why));
            }
        }
        if !shown_stars.is_empty() {
            m.table.push(vec![format!(
                "## Starters and 4 or 5 stars elsewhere \u{b7} {} of {}",
                shown_stars.len(),
                stars.iter().filter(|k| !fit_ids.contains(k)).count()
            )]);
            for &k in &shown_stars {
                let p = &w.people[k];
                let why = match (p.stars, starter(w, k)) {
                    (s, true) if s >= 4 => format!("{s}\u{2605} starter"),
                    (_, true) => "Starter".into(),
                    (s, false) => format!("{s}\u{2605}, off the bench"),
                };
                m.table.push(row(k, reads::overall(w, k), why));
            }
        }
        let named = fit_ids.len() + shown_stars.len();
        m.body.push(format!(
            "{} more {} entered. [[s:portal_desk|Open the portal desk]] for all of them, with your staff's reads.",
            n.saturating_sub(named),
            if n.saturating_sub(named) == 1 { "player" } else { "players" }
        ));
        m.ids = fit_ids.iter().chain(shown_stars.iter()).map(|&k| w.people[k].player.id).collect();
        m.count = n as u32;
        m.keys = PORTAL;
        m.answers = Vec::new();
        if !fit_ids.is_empty() {
            m.answers.push(answer(
                &format!("Add the {} who fit to my players", fit_ids.len()),
                "They go on your list, so you see where they land.",
                act::LIST_FIRST,
                fit_ids.len() as u32,
            ));
        }
        if m.ids.len() > fit_ids.len() {
            m.answers.push(answer(
                &format!("Add all {} named to my players", m.ids.len()),
                "Every name in the table goes on your list.",
                act::LIST_ALL,
                0,
            ));
        }
        m.answers.push(answer("Nothing for now", "Nothing changes; the portal desk has them all.", act::ACK, 0));
        m.loud = 1;
        pen.out.push(m);
    }
}

/// How much of the day's tape at our needs your staff got through, by
/// position: "At our needs your staff watched 10 of the 13 who entered
/// today and could play for us: offensive tackles 9 of 12, kicker 1 of 1.
/// It passed over 1 the public's read puts well below a backup there, and
/// 2 wait for tomorrow's tape." None when nobody entered at a position of
/// need.
fn watched_words(tally: &[afm_engine::world::scouting::portal_tape::Need], week: bool) -> Option<String> {
    let (when, wait) = if week { ("last week", "the next tape") } else { ("today", "tomorrow's tape") };
    let here: Vec<_> = tally.iter().filter(|t| t.entrants > 0).collect();
    let all: usize = here.iter().map(|t| t.entrants).sum();
    if all == 0 {
        return None;
    }
    let watched: usize = here.iter().map(|t| t.watched).sum();
    let passed: usize = here.iter().map(|t| t.passed).sum();
    let waiting = all.saturating_sub(watched + passed);
    let parts: Vec<String> = here
        .iter()
        .map(|t| {
            let (one, many) = crate::lane_ratings::pos_words(t.pos);
            format!("{} {} of {}", if t.entrants == 1 { one } else { many }, t.watched, t.entrants)
        })
        .collect();
    let how_many = match (watched, all) {
        (1, 1) => "the one".to_string(),
        (0, a) => format!("none of the {a}"),
        (w, a) if w == a => format!("all {a}"),
        (w, a) => format!("{w} of the {a}"),
    };
    let mut line = format!(
        "At our needs your staff watched {how_many} who entered {when} and could play for us: {}.",
        parts.join(", ")
    );
    match (passed, waiting) {
        (0, 0) => {}
        (p, 0) => line.push_str(&format!(
            " It passed over {p}: the public's read puts {} well below a backup there.",
            if p == 1 { "him" } else { "them" }
        )),
        (0, k) => line.push_str(&format!(" {k} {} for {wait}.", if k == 1 { "waits" } else { "wait" })),
        (p, k) => line.push_str(&format!(
            " It passed over {p} the public's read puts well below a backup there, and {k} {} for {wait}.",
            if k == 1 { "waits" } else { "wait" }
        )),
    }
    Some(line)
}

/// The players you chased who decided that day (`lines` are the front
/// office's own lines, `names` the players your board and portal list hold).
pub(super) fn target_message(pen: &mut Pen, d: Date, lines: &[String], names: &[(u32, String)]) {
    // A target who chose another school gets his own message, with why
    // (Cain 2026-11-14); the rest share one.
    let mut rest: Vec<String> = Vec::new();
    for l in lines {
        if !(l.ends_with(" over your offer.") && lost_message(pen, d, l, names)) {
            rest.push(l.clone());
        }
    }
    let lines = &rest[..];
    if lines.is_empty() {
        return;
    }
    let mut m = pen.memo(
        &format!("portaltargets|{}", d.0),
        d,
        21 * 60 + 30,
        Job::Personnel,
        if lines.len() == 1 {
            "Portal target decided".to_string()
        } else {
            format!("Portal targets: {} decided", lines.len())
        },
    );
    m.body = vec![format!("{}, the portal players we chased decided:", pen.dear)];
    for l in lines {
        let mut text = l.clone();
        for (id, name) in names {
            if text.contains(name.as_str()) && !text.contains("[[p:") {
                text = text.replacen(name.as_str(), &links::player(*id, name), 1);
                m.ids.push(*id);
            }
        }
        m.body.push(text);
    }
    m.count = lines.len() as u32;
    m.keys = PORTAL | RECRUITING;
    m.loud = 2;
    pen.out.push(m);
}

/// "He chose X over your offer" as its own message: where you stood, his
/// own word and why, as your staff has it (`lane_frontoffice::stand`).
/// False when there is no kept read of his race to tell it from.
fn lost_message(pen: &mut Pen, d: Date, line: &str, names: &[(u32, String)]) -> bool {
    let w = pen.w;
    let Some(TeamRef::College(pi)) = views::mine(w) else { return false };
    let Some((id, name)) =
        names.iter().filter(|(_, n)| line.starts_with(n.as_str())).max_by_key(|(_, n)| n.len()).cloned()
    else {
        return false;
    };
    let Some(k) = views::person_index(w, id) else { return false };
    let Some(t) = w.front_office.college.portal.iter().find(|t| t.id == id) else { return false };
    let Some(to) = line
        .rsplit_once(" chose ")
        .and_then(|(_, r)| r.strip_suffix(" over your offer."))
        .and_then(|n| w.people[k].college.filter(|&c| w.program_name(c) == n))
    else {
        return false;
    };
    let Some((body, why)) = crate::lane_frontoffice::stand::lost(w, pi, k, t, to) else { return false };
    let p = &w.people[k];
    let from = w.program_name(t.from).to_string();
    let mut m = pen.memo(
        &format!("plost|{id}"),
        d,
        21 * 60 + 30,
        Job::Personnel,
        format!("{name} chose {} over your offer", w.program_name(to)),
    );
    let mut lines = body.into_iter();
    let head = lines.next().unwrap_or_default();
    m.body = vec![format!("{}, {} ({}, {from}) {head}", pen.dear, links::player(id, &name), p.player.position)];
    m.body.extend(lines);
    m.why = why;
    m.ids = vec![id];
    m.keys = PORTAL | RECRUITING;
    m.about = Some((ABOUT_PLAYER, id));
    m.loud = 2;
    pen.out.push(m);
    true
}

/// The landings' letters for the stretch (`days`: each day with its lines):
/// one a day while a transfer window is open, else one a week
/// (`letter_day`). The word on your own men is read from where they are
/// now, so one letter tells it: today's, or the last Monday's of the
/// stretch when it hasn't been filed yet.
pub(super) fn landings(pen: &mut Pen, pi: usize, from: Date, to: Date, days: Vec<(Date, Vec<String>)>) {
    let mut letters: std::collections::BTreeMap<(Date, bool), Vec<String>> = Default::default();
    for (d, lines) in days {
        letters.entry(letter_day(pen.w, d)).or_default().extend(lines);
    }
    let own = match letter_day(pen.w, to) {
        (_, false) => Some((to, false)),
        // The Monday on or before today.
        (next, true) => Some((next.add(-7), true)).filter(|x| x.0 >= from),
    };
    if let Some(k) = own {
        letters.entry(k).or_default();
    }
    let mut seen: Vec<u32> = Vec::new();
    for ((d, week), lines) in letters {
        landings_message(pen, pi, d, week, own == Some((d, week)), lines, &mut seen);
    }
}

/// Where your own former portal players ended up (a landing, a return,
/// or the end of his football), the first time it can be read; and where
/// the day's other starters and 4-5 stars landed (`lines`, linked).
fn landings_message(
    pen: &mut Pen,
    pi: usize,
    d: Date,
    week: bool,
    own: bool,
    mut lines: Vec<String>,
    seen: &mut Vec<u32>,
) {
    let w = pen.w;
    let Some(c) = &w.career else { return };
    // `left` starts over each football year, so only a telling of the last
    // 250 days counts: a man who enters again next winter is told again.
    let told = |id: u32| c.desk.landed.iter().any(|&(i, on)| i == id && on < d && d.0 - on.0 <= 250);
    let mut mine: Vec<(usize, String)> = Vec::new();
    // Today's word on your own: they are read from where they are now, so
    // only the stretch's last letter can tell it (`own`). A day written again at a
    // later stop (its letter was filed before the day was over) keeps the
    // men it already told: the rewrite replaces the letter's body, so
    // leaving them out dropped their line once the day's other landings
    // grew it.
    let left = &w.front_office.college.left;
    let mut msg = pen.memo(
        &format!("{}|{}", if week { "landweek" } else { "portallandings" }, d.0),
        d,
        if week { 8 * 60 + 10 } else { 20 * 60 },
        Job::Personnel,
        String::new(),
    );
    let ids: Vec<u32> = if own && !(week && c.desk.has(msg.id)) {
        left.clone()
    } else {
        c.desk.landed.iter().filter(|&&(i, on)| on == d && left.contains(&i)).map(|&(i, _)| i).collect()
    };
    for &id in &ids {
        // `seen`: told on an earlier day of this same stretch (not filed yet).
        if told(id) || seen.contains(&id) {
            continue;
        }
        let Some(k) = views::person_index(w, id) else { continue };
        let p = &w.people[k];
        if p.cal.portal.is_some() {
            continue;
        }
        let name = links::player(id, &p.name);
        let line = match (p.stage, p.college) {
            (Stage::Done, _) => format!("{name} ({}) found no school and has left football.", p.player.position),
            (Stage::College, Some(j)) if j == pi => {
                format!("{name} ({}) is back with us: no school took him.", p.player.position)
            }
            (Stage::College, Some(j)) => {
                format!("{name} ({}) lands at {}.", p.player.position, links::team(w, TeamRef::College(j)))
            }
            _ => continue,
        };
        mine.push((k, line));
    }
    // A man of ours who is also a starter or a star has a line of his own in
    // the day's events: he is told once, as ours.
    let ours: Vec<u32> = mine.iter().map(|&(k, _)| w.people[k].player.id).collect();
    lines.retain(|l| !linked_ids(l).iter().any(|i| ours.contains(i)));
    if mine.is_empty() && lines.is_empty() {
        return;
    }
    let what = if week { "Portal landings last week" } else { "Portal landings" };
    msg.subject = match (mine.len(), lines.len()) {
        (0, n) => format!("{what}: {n} starters and stars found a school"),
        (m, 0) => format!("{what}: {m} of our former players"),
        (m, n) => format!("{what}: {m} of ours and {n} others"),
    };
    // The word on my own men is read from where they are now, so it can only
    // be told at the stop that reads it: stamped at the clock, not the evening,
    // or a stretch that keeps ending before 8 PM would hold it for ever.
    if !week && own && !mine.is_empty() {
        let now = w.local_now();
        if now.date == d {
            msg.minute = now.minute.min(20 * 60);
        }
    }
    msg.body = vec![format!("{}, the portal's decisions {}.", pen.dear, if week { "last week" } else { "today" })];
    if !mine.is_empty() {
        msg.body.push("Our former players:".into());
        msg.body.extend(mine.iter().map(|(_, l)| l.clone()));
    }
    if !lines.is_empty() {
        msg.body.push("Starters and 4 or 5 stars elsewhere:".into());
        let more = lines.len().saturating_sub(25);
        msg.body.extend(lines.iter().take(25).cloned());
        if more > 0 {
            msg.body.push(format!("{more} more landed. [[s:portal_desk|The portal desk]] has them all."));
        }
    }
    // The men the lines name count as told too, so a later stop that reads
    // them as ours (they left us) does not tell it again.
    msg.ids = ours.iter().copied().chain(lines.iter().flat_map(|l| linked_ids(l))).collect();
    seen.extend(msg.ids.iter().copied());
    msg.count = (mine.len() + lines.len()) as u32;
    msg.keys = PORTAL | PLAYERS;
    msg.about = ours.first().map(|&id| (ABOUT_PLAYER, id)).filter(|_| msg.ids.len() == 1);
    msg.loud = 1;
    pen.out.push(msg);
}

/// The players a linked line names (`[[p:id|Name]]`).
fn linked_ids(line: &str) -> Vec<u32> {
    line.split("[[p:").skip(1).filter_map(|rest| rest.split('|').next().and_then(|n| n.parse::<u32>().ok())).collect()
}

/// The closing day of a transfer window, with the totals.
pub(super) fn window_close(pen: &mut Pen, from: Date, to: Date) {
    let w = pen.w;
    for (open, close, name) in afm_engine::world::front_office::college::windows(w) {
        if close < from || close > to {
            continue;
        }
        let entered: u32 = w.log.portal_by_day.iter().filter(|x| x.0 >= open && x.0 <= close).map(|x| x.1).sum();
        let ours = w.front_office.college.left.len();
        let open_targets = w.front_office.college.portal.iter().filter(|t| !t.settled).count();
        let lower = afm_engine::text::lower(name);
        let mut m = pen.notice(&format!("portalclose|{}", close.0), close, format!("Notice: the {lower} closes today"));
        m.minute = 18 * 60;
        let mut body = vec![format!(
            "{}, the {lower} ({} to {}) closes today. {entered} players entered it{}.",
            pen.dear,
            date_text(open),
            date_text(close),
            if ours > 0 { format!(", {ours} of ours among the year's entrants") } else { String::new() }
        )];
        body.push(if open_targets > 0 {
            format!(
                "{open_targets} of your portal targets {} still to decide. They decide on their own days: [[s:portal_desk|the portal desk]] has where each stands.",
                if open_targets == 1 { "is" } else { "are" }
            )
        } else {
            "None of your portal targets is still waiting on a decision.".to_string()
        });
        m.body = body;
        m.keys |= PORTAL;
        m.loud = 1;
        pen.out.push(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::calendar::{Level, Loudness};

    fn line(kind: Kind, rule: &'static str, text: &str) -> Event {
        let mut e = Event::new(Date::ymd(2027, 1, 5), Level::College, kind, Loudness::Small, text);
        e.rule = rule;
        e
    }

    #[test]
    fn the_lines_the_portal_messages_carry_leave_the_card_and_the_clips() {
        // Anyone's starter or blue-chip entering or landing.
        assert!(covered(&line(Kind::Transfer, "", "Jalen Okafor (EDGE, Riverbend) enters the transfer portal.")));
        assert!(covered(&line(Kind::Transfer, "", "Jalen Okafor transfers from Riverbend to Harlan Tech.")));
        // Your own player entering after his talk stays on the card: Monday's
        // letter lists the week's.
        let asked = line(Kind::Slot, "people: portal", "Marcus Webb entered the transfer portal.");
        assert!(!covered(&asked) && asked_entry(&asked));
        assert!(covered(&line(Kind::News, "storylines", "Marcus Webb enters the transfer portal.")));
        // One who never asked is a letter of his day.
        assert!(covered(&line(
            Kind::News,
            "Your front office",
            "Marcus Webb (WR, playing time) entered the transfer portal."
        )));
        assert!(covered(&line(
            Kind::News,
            "Your front office",
            "3 of your players entered the transfer portal: A (WR, x), B (CB, y), C (QB, z)."
        )));
        // Your targets deciding.
        assert!(covered(&line(Kind::News, "Your front office", "Mateo Reyes (OT) transfers to you from Harlan Tech.")));
        assert!(covered(&line(Kind::News, "Your front office", "Mateo Reyes (OT) chose Riverbend over your offer.")));
        assert!(covered(&line(
            Kind::News,
            "Your front office",
            "Mateo Reyes (OT) commits to you: your offer gave him what he needed, and he's done shopping. He signs tonight."
        )));
        // What stays on the card: a talk he asked for, a visit, a decision, another school's news.
        assert!(!covered(&line(Kind::Slot, "people: portal", "Marcus Webb asks to see you before he decides.")));
        assert!(!covered(&line(Kind::News, "Your front office", "You sat with Mateo Reyes at home.")));
        assert!(!covered(&line(
            Kind::Deadline,
            "Your front office",
            "Your NIL deals pay on 1 July: 3 players have nothing set."
        )));
        assert!(!covered(&line(Kind::Transfer, "", "Riverbend adds a transfer coach.")));
        assert!(!covered(&line(Kind::News, "", "Marcus Webb entered the transfer portal.")));
        assert!(target_line("Mateo Reyes (OT) chose Riverbend over your offer."));
        assert!(!target_line("Marcus Webb entered the transfer portal."));
    }

    #[test]
    fn the_day_says_how_much_of_its_tape_the_staff_got_through() {
        use afm_engine::positions::Position;
        use afm_engine::world::scouting::portal_tape::Need;
        let need = |pos, entrants, watched, passed| Need { pos, spot: 0, verdict: "Hole", entrants, watched, passed };
        assert_eq!(watched_words(&[need(Position::OT, 0, 0, 0)], false), None, "nobody entered at a need");
        assert_eq!(
            watched_words(
                &[need(Position::OT, 12, 9, 1), need(Position::K, 1, 1, 0), need(Position::CB, 0, 0, 0)],
                false
            )
            .unwrap(),
            "At our needs your staff watched 10 of the 13 who entered today and could play for us: offensive \
             tackles 9 of 12, kicker 1 of 1. It passed over 1 the public's read puts well below a backup there, \
             and 2 wait for tomorrow's tape."
        );
        assert_eq!(
            watched_words(&[need(Position::K, 3, 3, 0)], false).unwrap(),
            "At our needs your staff watched all 3 who entered today and could play for us: kickers 3 of 3."
        );
        assert_eq!(
            watched_words(&[need(Position::S, 2, 0, 0)], false).unwrap(),
            "At our needs your staff watched none of the 2 who entered today and could play for us: safeties 0 of 2. \
             2 wait for tomorrow's tape."
        );
    }

    #[test]
    fn a_linked_line_names_its_players() {
        assert_eq!(
            linked_ids("[[p:123|Jalen Okafor]] (EDGE) transfers from [[t:c4|Riverbend]] to [[t:c9|Harlan Tech]]."),
            [123]
        );
        assert_eq!(linked_ids("[[p:7|A]] and [[p:88|B]] land."), [7, 88]);
        assert!(linked_ids("No names here, [[s:portal_desk|the desk]].").is_empty());
    }
}
