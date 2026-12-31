//! Your desk's commands: the inbox list and letters (10a-10i), your notes
//! on anything (10g), "my players" (S5) and saved searches (watches).

use afm_engine::calendar::Date;
use afm_engine::calendar::date_text;
use afm_engine::world::desk::{DeskNote, Head, Listed, Mail, Recap, Reveal};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::links;
use super::mail::{self, KEYWORDS};
use super::textfind::has_ci;
use crate::reads;
use crate::views;

fn head_name(h: Head) -> &'static str {
    match h {
        Head::School => "school",
        Head::Conference => "conference",
        Head::League => "league",
        Head::Club => "club",
        Head::Agency => "agency",
        Head::Paper => "paper",
        Head::Email => "email",
        Head::Memo => "memo",
    }
}

fn keys_of(k: u16) -> Vec<&'static str> {
    KEYWORDS.iter().enumerate().filter(|(i, _)| k & (1 << i) != 0).map(|(_, n)| *n).collect()
}

/// A day's heading in the list: Today, Yesterday, or the date.
fn day_heading(today: Date, d: Date) -> String {
    match d.days_to(today) {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        n if n < 0 => views::date_text(d),
        _ => views::date_text(d),
    }
}

use afm_engine::calendar::clock;

fn preview(m: &Mail) -> String {
    let first = m.body.iter().find(|l| l.len() > 30 && !l.ends_with(',')).or(m.body.first());
    let s = first.map(|l| links::strip(l)).unwrap_or_default();
    if s.chars().count() > 140 { format!("{}…", s.chars().take(138).collect::<String>()) } else { s }
}

fn matches(m: &Mail, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    matches_lc(m, &q.to_lowercase())
}

/// `matches` with the search already lower case. A line with no link in it
/// is searched where it stands, with no copy.
fn matches_lc(m: &Mail, q: &str) -> bool {
    let hay = |s: &str| if s.contains("[[") { has_ci(&links::strip(s), q) } else { has_ci(s, q) };
    hay(&m.subject)
        || hay(&m.from)
        || hay(&m.org)
        || hay(&m.role)
        || m.body.iter().any(|l| hay(l))
        || m.table.iter().flatten().any(|c| hay(c))
        || m.attach.iter().any(|a| hay(a))
}

fn clears_in(today: Date, m: &Mail) -> Option<i32> {
    if m.saved {
        return None;
    }
    let left = mail::KEEP + 1 - m.date.days_to(today);
    (left <= 10).then_some(left.max(0))
}

/// A letter's stamp: letters are written on your local clock (the six-part
/// day: the hour comes from your day and the sender's).
fn stamp(_w: &World, m: &Mail) -> (Date, String) {
    (m.date, clock(m.minute))
}

/// Whether a mail waits on you: the engine's open-decisions list decides
/// (`world::decisions::mail_open`), so the inbox, the pinned row, Home and
/// holiday mode read one rule.
fn needs_you(w: &World, m: &Mail) -> bool {
    afm_engine::world::decisions::mail_open(w, m)
}

/// How the list draws a mail: one that needs you, a plain message, or
/// background (the morning clips, the practice schedule).
fn kind_of(w: &World, m: &Mail) -> &'static str {
    if needs_you(w, m) {
        "need"
    } else if m.loud == 0 {
        "back"
    } else {
        "news"
    }
}

/// How many entries a message holds, for the badge in the list (0: one).
fn count_of(m: &Mail) -> u32 {
    if m.count > 1 {
        return m.count;
    }
    let rows = m.table.iter().skip(1).filter(|r| !(r.len() == 1 && r[0].starts_with("## "))).count();
    if rows > 1 { rows as u32 } else { 0 }
}

fn row(w: &World, m: &Mail) -> Value {
    let (day, time) = stamp(w, m);
    json!({
        "id": m.id.to_string(),
        "day": day_heading(w.today, day),
        "time": time,
        "head": head_name(m.head),
        "job": m.job.map(|t| t.name(w)),
        "from": m.from,
        "org": m.org,
        "subject": m.subject,
        "preview": preview(m),
        "unread": !m.read,
        "saved": m.saved,
        "answers": m.answers.len(),
        "answered": m.answered,
        "answer_by": m.answer_by.filter(|_| m.answered.is_none() && !m.answers.is_empty()).map(views::date_text),
        "clears_in": clears_in(w.today, m),
        "keys": keys_of(m.keys),
        "loud": m.loud,
        "kind": kind_of(w, m),
        "count": count_of(m),
    })
}

/// The inbox list (10b, 10d, 10e, 10f): newest first under day headings. The
/// mail of the jobs you left keeps to a list of its own (`past`); a search
/// and your saved mails look through both.
pub fn list(w: &World, args: &Value) -> Value {
    let Some(c) = &w.career else { return json!({ "rows": [], "unread": 0 }) };
    let show = args.get("show").and_then(Value::as_str).unwrap_or("all");
    let key = args.get("key").and_then(Value::as_str).unwrap_or("");
    let bit = KEYWORDS.iter().position(|k| *k == key).map(|i| 1u16 << i);
    let q = args.get("q").and_then(Value::as_str).unwrap_or("").trim();
    let saved = args.get("saved").and_then(Value::as_bool).unwrap_or(false);
    // Mail arrives at its stamp (the six-part day): nothing shows before
    // its hour.
    let past = args.get("past").and_then(Value::as_bool).unwrap_or(false);
    let both = saved || !q.is_empty();
    let all: Vec<&Mail> = c.desk.mails.iter().filter(|m| shown(w, m)).collect();
    let mails: Vec<&Mail> = all.iter().copied().filter(|m| m.job.is_some() == past).collect();
    let mut counts = vec![0u32; KEYWORDS.len()];
    for m in &mails {
        for (i, n) in counts.iter_mut().enumerate() {
            if m.keys & (1 << i) != 0 {
                *n += 1;
            }
        }
    }
    let rows: Vec<Value> = if both { &all } else { &mails }
        .iter()
        .rev()
        .filter(|m| match show {
            "read" => m.read,
            "unread" => !m.read,
            "need" => needs_you(w, m),
            _ => true,
        })
        .filter(|m| bit.is_none_or(|b| m.keys & b != 0))
        .filter(|m| !saved || m.saved)
        // A letter behind a staff note keeps to it, unless you look for it.
        .filter(|m| both || bit.is_some() || own_row(w, m))
        .filter(|m| matches(m, q))
        .map(|m| row(w, m))
        .collect();
    // "Needs you" holds everything on the open-decisions list: the letters
    // that wait on you, and above them what has no letter of its own (a
    // meeting, a calendar call, a story, the NIL payday).
    let beside = if show == "need" && bit.is_none() && !saved && q.is_empty() {
        super::needs::beside_mail(w)
    } else {
        Vec::new()
    };
    json!({
        "rows": rows,
        "decisions": beside,
        "total": mails.iter().filter(|m| own_row(w, m)).count(),
        "tucked": mails.iter().filter(|m| !own_row(w, m)).count(),
        "unread": unread(w),
        "quiet": quiet(w),
        "need": super::needs::count(w),
        "saved": all.iter().filter(|m| m.saved).count(),
        "past": all.iter().filter(|m| m.job.is_some()).count(),
        "keywords": KEYWORDS.iter().zip(counts).map(|(k, n)| json!({ "name": k, "count": n })).collect::<Vec<_>>(),
        "notes": notes_count(w),
        "asking": super::asking::count(w),
    })
}

/// The first `limit` letters, newest first, whose words hold `q` (the ⌘K
/// bar). Only those are written out: the inbox list builds a row for every
/// letter it keeps, which a bar showing five never needs.
pub fn find(w: &World, q: &str, limit: usize) -> Vec<Value> {
    let Some(c) = &w.career else { return Vec::new() };
    let q = q.trim().to_lowercase();
    c.desk.mails.iter().rev().filter(|m| shown(w, m) && matches_lc(m, &q)).take(limit).map(|m| row(w, m)).collect()
}

fn about_name(w: &World, about: Option<(u8, u32)>) -> Option<Value> {
    let (kind, id) = about?;
    Some(match kind {
        mail::ABOUT_PLAYER => {
            let k = views::person_index(w, id)?;
            json!({ "kind": "player", "id": id, "name": w.people[k].name })
        }
        mail::ABOUT_COACH => json!({ "kind": "coach", "id": id, "name": w.coaches.get(id as usize)?.name }),
        mail::ABOUT_TEAM => {
            let t = mail::team_from(id);
            json!({ "kind": "team", "ref": views::team_brief(w, t)["ref"], "name": views::team_name(w, t) })
        }
        mail::ABOUT_GAME => json!({ "kind": "game", "index": id, "name": "The game page" }),
        // While it lies there.
        mail::ABOUT_DEAL => {
            use afm_engine::world::front_office::your_deal::{Which, table};
            table(w, Which::Home).map(|_| json!({ "kind": "deal", "name": "the new deal" }))?
        }
        _ => return None,
    })
}

/// One letter, whole (10a, 10c); opening it marks it read.
pub fn open(w: &mut World, id: u64) -> Result<Value, String> {
    let today = w.today;
    let c = w.career.as_mut().ok_or("No career.")?;
    let m = c.desk.mails.iter_mut().find(|m| m.id == id).ok_or("That mail has cleared.")?;
    m.read = true;
    let m = m.clone();
    let colors = m.org_team.map(|t| views::team_colors(w, mail::team_from(t)));
    let notes: Vec<Value> = w
        .career
        .as_ref()
        .map(|c| {
            c.desk
                .notes
                .iter()
                .filter(|n| n.page.ends_with(&m.subject))
                .map(|n| json!({ "date": views::date_text(n.date), "text": n.text }))
                .collect()
        })
        .unwrap_or_default();
    Ok(json!({
        "id": m.id.to_string(),
        "date": views::date_text(stamp(w, &m).0),
        "pretty": date_text(stamp(w, &m).0),
        "time": stamp(w, &m).1,
        "head": head_name(m.head),
        "org": m.org,
        "org_line": m.org_line,
        "job": m.job.map(|t| t.name(w)),
        "colors": colors,
        "from": m.from,
        "role": m.role,
        "to": m.to,
        "subject": m.subject,
        "body": m.body,
        "why": m.why,
        "table": m.table,
        "attach": m.attach,
        "sign": m.sign,
        "keys": keys_of(m.keys),
        "about": about_name(w, m.about),
        "answers": m.answers.iter().map(|a| json!({ "label": a.label, "does": a.does })).collect::<Vec<_>>(),
        "kind": kind_of(w, &m),
        "count": count_of(&m),
        // The letters behind the day's staff note (the calm first month).
        "behind": super::staff_note::behind(w, m.id),
        "needs": super::staff_note::needs(w, &m),
        // The staff note this one is behind: the way back to it.
        "note": w.career.as_ref().and_then(|c| c.desk.behind(m.id)).map(|n| n.to_string()),
        "answered": m.answered,
        "answer_by": m.answer_by.map(views::date_text),
        "saved": m.saved,
        "clears_in": clears_in(today, &m),
        "notes": notes,
        "unread": unread(w),
        "quiet": quiet(w),
        "need": super::needs::count(w),
    }))
}

/// Read, unread, saved or deleted (10b, 10f).
pub fn set(w: &mut World, args: &Value) -> Result<Value, String> {
    let today = w.today;
    let here: Vec<u64> =
        w.career.as_ref().map_or(Vec::new(), |c| c.desk.mails.iter().filter(|m| shown(w, m)).map(|m| m.id).collect());
    let c = w.career.as_mut().ok_or("No career.")?;
    let ids: Vec<u64> = match args.get("ids").and_then(Value::as_array) {
        Some(a) => a.iter().filter_map(|v| v.as_str().and_then(|s| s.parse().ok())).collect(),
        None => args.get("id").and_then(Value::as_str).and_then(|s| s.parse().ok()).into_iter().collect(),
    };
    let all = args.get("all").and_then(Value::as_bool).unwrap_or(false);
    for m in c.desk.mails.iter_mut().filter(|m| (all && here.contains(&m.id)) || ids.contains(&m.id)) {
        if let Some(r) = args.get("read").and_then(Value::as_bool) {
            m.read = r;
        }
        if let Some(s) = args.get("saved").and_then(Value::as_bool) {
            m.saved = s;
        }
    }
    if args.get("delete").and_then(Value::as_bool).unwrap_or(false) {
        let gone: Vec<(u64, Date)> =
            c.desk.mails.iter().filter(|m| ids.contains(&m.id)).map(|m| (m.id, m.date)).collect();
        c.desk.mails.retain(|m| !ids.contains(&m.id));
        c.desk.gone.extend(gone);
    }
    c.desk.clear_old(today);
    Ok(json!({ "unread": unread(w), "quiet": quiet(w), "need": super::needs::count(w) }))
}

// ---- Notes (10g) ----

fn notes_count(w: &World) -> usize {
    w.career.as_ref().map_or(0, |c| c.desk.notes.len() + c.notes.iter().map(|(_, l)| l.len()).sum::<usize>())
}

/// Every note you wrote, newest first, with the page it was written on.
pub fn notes(w: &World) -> Value {
    let Some(c) = &w.career else { return json!({ "notes": [] }) };
    let mut all: Vec<(Date, Value)> = Vec::new();
    for (pid, list) in &c.notes {
        let name =
            views::person_index(w, *pid).map(|k| w.people[k].name.clone()).unwrap_or_else(|| "A former player".into());
        for (k, n) in list.iter().enumerate() {
            let page = if n.page.is_empty() { format!("Player page · {name}") } else { n.page.clone() };
            all.push((
                n.date,
                json!({ "src": "player", "id": pid, "k": k, "date": views::date_text(n.date), "text": n.text, "page": page,
                        "about": { "kind": "player", "id": pid, "name": name } }),
            ));
        }
    }
    for (k, n) in c.desk.notes.iter().enumerate() {
        all.push((
            n.date,
            json!({ "src": "desk", "k": k, "date": views::date_text(n.date), "text": n.text, "page": n.page,
                    "about": about_name(w, n.about).or_else(|| (!n.about_name.is_empty()).then(|| json!({ "name": n.about_name }))) }),
        ));
    }
    all.sort_by_key(|x| std::cmp::Reverse(x.0));
    json!({ "notes": all.into_iter().map(|x| x.1).collect::<Vec<_>>() })
}

fn about_arg(args: &Value) -> Option<(u8, u32)> {
    let a = args.get("about")?;
    let id = a.get("id").and_then(Value::as_u64)? as u32;
    let kind = match a.get("kind").and_then(Value::as_str)? {
        "player" => mail::ABOUT_PLAYER,
        "coach" => mail::ABOUT_COACH,
        "team" => mail::ABOUT_TEAM,
        "game" => mail::ABOUT_GAME,
        _ => return None,
    };
    Some((kind, id))
}

/// A note on anything; a note about one player goes on his page too.
pub fn note_write(w: &mut World, args: &Value) -> Result<Value, String> {
    let text = args.get("text").and_then(Value::as_str).ok_or("Missing text.")?.trim().to_string();
    if text.is_empty() {
        return Err("The note is empty.".into());
    }
    let page = args.get("page").and_then(Value::as_str).unwrap_or("").to_string();
    let about = about_arg(args);
    match about {
        Some((mail::ABOUT_PLAYER, id)) => w.add_note_from(id, text, page),
        _ => {
            let date = w.today;
            let about_name = args.get("about_name").and_then(Value::as_str).unwrap_or("").to_string();
            let c = w.career.as_mut().ok_or("No career.")?;
            c.desk.notes.push(DeskNote { date, text, page, about, about_name });
        }
    }
    Ok(notes(w))
}

pub fn note_edit(w: &mut World, args: &Value) -> Result<Value, String> {
    let k = args.get("k").and_then(Value::as_u64).ok_or("Missing k.")? as usize;
    let text = args.get("text").and_then(Value::as_str);
    let delete = args.get("delete").and_then(Value::as_bool).unwrap_or(false);
    let c = w.career.as_mut().ok_or("No career.")?;
    if args.get("src").and_then(Value::as_str) == Some("player") {
        let pid = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
        let list = c.notes.iter_mut().find(|(id, _)| *id == pid).map(|x| &mut x.1).ok_or("No such note.")?;
        if delete {
            if k < list.len() {
                list.remove(k);
            }
        } else if let (Some(n), Some(t)) = (list.get_mut(k), text) {
            n.text = t.trim().to_string();
        }
        c.notes.retain(|(_, l)| !l.is_empty());
    } else if delete {
        if k < c.desk.notes.len() {
            c.desk.notes.remove(k);
        }
    } else if let (Some(n), Some(t)) = (c.desk.notes.get_mut(k), text) {
        n.text = t.trim().to_string();
    }
    Ok(notes(w))
}

// ---- My players (S5) ----

/// Puts a player on "my players" with your staff's read and his stars that
/// day (`how`: 0 you, 1 a watch, 2 an answer).
pub fn list_add(w: &mut World, id: u32, how: u8) {
    let Some(k) = views::person_index(w, id) else { return };
    let p = &w.people[k];
    let read = match reads::overall(w, k) {
        reads::Read::Range(lo, hi) => (lo, hi),
        reads::Read::NotSeen => (0, 0),
    };
    let stars = p.stars;
    let since = w.today;
    let Some(c) = w.career.as_mut() else { return };
    c.desk.unlisted.retain(|&u| u != id);
    if !c.desk.is_listed(id) {
        c.desk.listed.push(Listed { id, since, read, stars, how });
    }
}

pub fn list_remove(w: &mut World, id: u32) {
    let Some(c) = w.career.as_mut() else { return };
    c.desk.listed.retain(|l| l.id != id);
    if !c.desk.unlisted.contains(&id) {
        c.desk.unlisted.push(id);
    }
}

pub fn is_listed(w: &World, id: u32) -> bool {
    w.career.as_ref().is_some_and(|c| c.desk.is_listed(id) || c.notes.iter().any(|(p, l)| *p == id && !l.is_empty()))
}

pub fn has_note(w: &World, id: u32) -> bool {
    w.career.as_ref().is_some_and(|c| c.notes.iter().any(|(p, l)| *p == id && !l.is_empty()))
}

/// The "my players" list: everyone you put on it, and everyone you wrote a
/// note on (scouting topic 18), with where he is now against where he was.
pub fn my_players(w: &World) -> Value {
    let Some(c) = &w.career else { return json!({ "rows": [] }) };
    let mut ids: Vec<(u32, Option<&Listed>)> = c.desk.listed.iter().map(|l| (l.id, Some(l))).collect();
    for (id, l) in &c.notes {
        if !l.is_empty() && !ids.iter().any(|x| x.0 == *id) && !c.desk.unlisted.contains(id) {
            ids.push((*id, None));
        }
    }
    let rows: Vec<Value> = ids
        .into_iter()
        .filter_map(|(id, l)| {
            let k = views::person_index(w, id)?;
            let p = &w.people[k];
            let team = views::team_of(w, p);
            let now = reads::overall(w, k);
            let level = match p.stage {
                Stage::HighSchool | Stage::PrepSchool => "High school",
                Stage::College => "College",
                Stage::Declared => "Draft pool",
                Stage::Pro => "NFL",
                Stage::Done => "Out of football",
                Stage::Away => "Away from football",
                Stage::CflPool => "CFL draft pool",
            };
            Some(json!({
                "id": id,
                "name": p.name,
                "pos": p.player.position.name(),
                "age": p.age_on(w.today),
                "level": level,
                "class": views::class_text(w, p),
                "team": team.map(|t| views::team_brief(w, t)),
                "where": views::where_now(w, p),
                "stars": p.stars,
                "read": now.json(),
                "then": l.map(|l| json!({ "date": views::date_text(l.since), "read": if l.read.1 > 0 { json!([l.read.0, l.read.1]) } else { Value::Null }, "stars": l.stars, "how": l.how })),
                "note": w.notes_on(id).last().map(|n| n.text.clone()),
                "notes": w.notes_on(id).len(),
                "my_stars": w.my_stars(id),
                "status": views::status_text(w, p),
            }))
        })
        .collect();
    json!({ "rows": rows, "watches": watches(w) })
}

// ---- Watches: saved searches that tell you about new matches ----

/// The player finder's watches (the find pages' saved searches are listed
/// on their own pages, `lane_find::saved`), each with its place in the
/// desk's list.
pub fn watches(w: &World) -> Value {
    let Some(c) = &w.career else { return json!([]) };
    json!(
        c.desk
            .watches
            .iter()
            .enumerate()
            .filter_map(|(k, x)| {
                let query = serde_json::from_str::<Value>(&x.query).unwrap_or(Value::Null);
                if query.get("find").is_some() {
                    return None;
                }
                Some(json!({ "k": k, "name": x.name, "query": query, "since": views::date_text(x.since), "seen": x.seen.len() }))
            })
            .collect::<Vec<_>>()
    )
}

pub fn watch_set(w: &mut World, args: &Value) -> Result<Value, String> {
    let today = w.today;
    if let Some(k) = args.get("remove").and_then(Value::as_u64) {
        let c = w.career.as_mut().ok_or("No career.")?;
        if (k as usize) < c.desk.watches.len() {
            c.desk.watches.remove(k as usize);
        }
        return Ok(watches(w));
    }
    let name = args.get("name").and_then(Value::as_str).unwrap_or("My search").to_string();
    let query = args.get("query").cloned().unwrap_or(Value::Null);
    // What it finds today is already known: it tells you about new ones.
    let seen: Vec<u32> = super::tables::finder_ids(w, &query, 2000);
    let c = w.career.as_mut().ok_or("No career.")?;
    c.desk.watches.push(afm_engine::world::desk::Watch {
        name,
        query: query.to_string(),
        since: today,
        seen,
        fresh: Vec::new(),
    });
    Ok(watches(w))
}

/// Monday: each watch's new matches, as one mail from your personnel office.
pub fn watch_mail(w: &mut World) {
    let Some(me) = views::mine(w) else { return };
    let Some(c) = &w.career else { return };
    if c.desk.watches.is_empty() {
        return;
    }
    let today = w.today;
    let mut found: Vec<(usize, Vec<u32>)> = Vec::new();
    for (k, x) in c.desk.watches.iter().enumerate() {
        let q: Value = serde_json::from_str(&x.query).unwrap_or(Value::Null);
        // The find pages' saved searches tell you on their own days
        // (`lane_find::after_days`).
        if q.get("find").is_some() {
            continue;
        }
        let new: Vec<u32> =
            super::tables::finder_ids(w, &q, 2000).into_iter().filter(|id| !x.seen.contains(id)).take(25).collect();
        if !new.is_empty() {
            found.push((k, new));
        }
    }
    let dear = w
        .career
        .as_ref()
        .map(|c| format!("Coach {}", afm_engine::world::names::surname_of(&c.you.name)))
        .unwrap_or_default();
    for (k, new) in found {
        let name = w.career.as_ref().map(|c| c.desk.watches[k].name.clone()).unwrap_or_default();
        let mut m = mail::letter(
            &format!("watch|{k}|{name}"),
            today,
            7 * 60 + 45,
            Head::Memo,
            views::team_name(w, me),
            "Football office".into(),
            super::people::staff_name(w, me, super::people::Job::Personnel),
            super::people::Job::Personnel.title(me).into(),
            w.career.as_ref().map(|c| format!("{}, head coach", c.you.name)).unwrap_or_default(),
            format!("Your search \"{name}\": {} new", new.len()),
        );
        m.org_team = Some(mail::team_code(me));
        m.body = vec![format!("{dear}, your saved search turned up players it hadn't before:")];
        m.table = vec![vec!["Player".into(), "Pos".into(), "Team".into(), "Class".into()]];
        for &id in &new {
            if let Some(i) = views::person_index(w, id) {
                let p = &w.people[i];
                m.table.push(vec![
                    links::player(id, &p.name),
                    p.player.position.name().into(),
                    views::team_of(w, p).map(|t| links::team(w, t)).unwrap_or_else(|| views::where_now(w, p)),
                    views::class_text(w, p),
                ]);
            }
        }
        m.ids = new.clone();
        m.keys = mail::RECRUITING;
        m.answers = vec![
            mail::answer(
                "Add them all to my players",
                "Every player in the table goes on your \"my players\" list.",
                mail::act::LIST_ALL,
                0,
            ),
            mail::answer("Not now", "Nothing changes; the search keeps watching.", mail::act::ACK, 0),
        ];
        mail::send(w, m);
        if let Some(c) = w.career.as_mut() {
            c.desk.watches[k].seen.extend(new);
        }
    }
}

/// The page a reveal opens, as the screens link it.
fn about_json(w: &World, about: Option<(u8, u32)>) -> Value {
    about.map_or(Value::Null, |(k, id)| {
        json!({ "kind": match k { 0 => "player", 1 => "coach", 2 => "team", _ => "game" }, "id": id,
            "ref": if k == 2 { views::team_brief(w, mail::team_from(id))["ref"].clone() } else { Value::Null } })
    })
}

/// One reveal as the screens draw it.
fn reveal_json(w: &World, r: &Reveal) -> Value {
    json!({
        "kind": r.kind, "kicker": r.kicker, "number": r.number, "name": r.name, "sub": r.sub,
        "verdict": r.verdict, "colors": r.colors, "date": views::date_text(r.date),
        "token": r.token, "quiet": r.quiet,
        "facts": r.facts, "cards": r.cards,
        "hats": r.hats.iter().map(|(n, c)| json!({ "name": n, "short": views::short_name(n, false), "colors": c })).collect::<Vec<_>>(),
        "chosen": r.chosen, "room": r.room, "bars": r.bars, "steps": r.steps,
        "also": r.also.as_ref().map(|(label, kind, id)| json!({ "label": label, "kind": kind, "id": id })),
        "about": about_json(w, r.about),
        // A pill and its reason beside the verdict (lane J17).
        "flag": r.flag,
    })
}

/// The most reveals kept for playing again.
const KEEP_SHOWN: usize = 80;

/// You stand at a stop (every clock move ends at one, `lane_core::after_days`):
/// the big moments the clock ran past go into one recap (sanity check T4,
/// `Desk::stand`), and the desk notes this stop and the one Continue would
/// make after it.
pub fn stand(w: &mut World) {
    use afm_engine::calendar::{Moment, Zone, zone};
    if w.career.is_none() {
        return;
    }
    let now = w.now();
    let (d, m) = w.next_stop();
    let next = zone::moment(d, m);
    // The section this stop closes: the one its last minute played was in
    // (a stop at 10 PM closes 7 PM to 10 PM; the night's runs to 5 AM).
    let z = w.seat_zone();
    let last = z.local(now.add_minutes(-1));
    let date = if last.minute < 5 * 60 { last.date.add(-1) } else { last.date };
    let section = z.to_eastern(Moment::at(date, zone::SECTION_HOURS[Zone::section_of(last.minute)], 0));
    if let Some(c) = w.career.as_mut() {
        c.desk.stand(now, next, section, &c.yours.news);
    }
}

/// The recap's moment groups (T4) and their headings: `recap_json` sets
/// them among the news (a title with your games, your job's with your job),
/// the recruits who chose you and elsewhere then the books after, in this
/// order. A kind not named here comes after them, under its own kicker.
const RECAP_GROUPS: [(&str, &str); 9] = [
    ("fired", "Your job ended"),
    ("hire", "A new job"),
    ("title", "Titles won"),
    ("commit", "Committed to you"),
    ("signing", "Signed with a college"),
    ("miss", "Chose another school"),
    ("record", "Records"),
    ("hall", "Hall of Fame"),
    ("first", "First NFL starts"),
];

/// "Tue 1 Dec to Thu 31 Dec", or "Tue 1 Dec, 8 AM to 7 PM" inside one day:
/// a stretch on your local clock (the night belongs to the day before).
fn span_text(w: &World, from: afm_engine::calendar::Moment, to: afm_engine::calendar::Moment) -> String {
    use afm_engine::calendar::{clock, day_text};
    let (a, b) = (w.local(from), w.local(to));
    let day = |l: afm_engine::calendar::Moment| if l.minute < 5 * 60 { l.date.add(-1) } else { l.date };
    if day(a) == day(b) {
        format!("{}, {} to {}", day_text(day(a)), clock(a.minute), clock(b.minute))
    } else {
        format!("{} to {}", day_text(day(a)), day_text(day(b)))
    }
}

/// A recap as the screens draw it: its stretch, and its rows grouped. The
/// order (screen gaps of 2026-12-22, gap 6): your job when it stopped the
/// clock, your games and record and a
/// title, who was hurt, left and joined, your job (its moments, then its
/// news), your staff's changes and what your staff decided, then the
/// recruits and the books, then what lapsed and other teams' big days. A
/// moment's row has its page and its place in the recap (`k`), so it can be
/// played on its own; a line of news or a staff line has its words.
fn recap_json(w: &World, r: &Recap) -> Value {
    use afm_engine::world::yours::Group;
    let mut kinds: Vec<&str> = RECAP_GROUPS.iter().map(|g| g.0).collect();
    for x in &r.reveals {
        if !kinds.contains(&x.kind.as_str()) {
            kinds.push(&x.kind);
        }
    }
    let moments = |kind: &str| -> Option<Value> {
        let mut rows: Vec<(usize, &Reveal)> = r.reveals.iter().enumerate().filter(|(_, x)| x.kind == kind).collect();
        let first = rows.first()?.1;
        let title = RECAP_GROUPS.iter().find(|g| g.0 == kind).map_or_else(|| first.kicker.clone(), |g| g.1.to_string());
        rows.sort_by_key(|(k, x)| (x.date, *k));
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|(k, x)| {
                json!({
                    "k": k, "kind": x.kind, "name": x.name, "kicker": x.kicker, "number": x.number,
                    "token": x.token, "sub": x.sub, "verdict": x.verdict, "quiet": x.quiet,
                    "flag": x.flag,
                    "date": afm_engine::calendar::short_text_from(x.date, w.today),
                    "about": about_json(w, x.about),
                })
            })
            .collect();
        Some(json!({ "kind": kind, "title": title, "rows": rows }))
    };
    let news = |g: Group| -> Option<Value> {
        let rows = news_rows(w, r, g);
        (!rows.is_empty()).then(|| json!({ "kind": g.key(), "title": g.title(), "rows": rows }))
    };
    // Lines that are no moment (T3): what your staff did with what you left,
    // what lapsed, and other teams' big days. No play button; its words are
    // already its row.
    let also = |kind: &str, title: &str| -> Option<Value> {
        let rows: Vec<Value> = r
            .also
            .iter()
            .filter(|x| x.kind == kind)
            .map(|x| {
                json!({
                    "k": null, "kind": x.kind, "x": views::rich_line(w, &x.text, &x.refs, x.program, x.nfl_team),
                    "note": x.note, "date": afm_engine::calendar::short_text_from(x.at.date, w.today),
                })
            })
            .collect();
        (!rows.is_empty()).then(|| json!({ "kind": kind, "title": title, "rows": rows }))
    };
    let also_title = |kind: &str| ALSO_GROUPS.iter().find(|g| g.0 == kind).map_or("", |g| g.1);
    // Your job comes first when something happened to it that stopped the
    // clock (you were let go, an offer waits, a new boss): nothing else in
    // the stretch matters as much to you.
    let job = [moments("fired"), moments("hire"), news(Group::Job)];
    let first = r.news.iter().any(|n| n.group == Group::Job && n.weight == afm_engine::world::yours::Weight::Stop);
    let field = [news(Group::Results), moments("title"), news(Group::Hurt), news(Group::Lost), news(Group::Gained)];
    let mut groups: Vec<Option<Value>> = Vec::new();
    if first {
        groups.extend(job);
        groups.extend(field);
    } else {
        groups.extend(field);
        groups.extend(job);
    }
    groups.push(news(Group::Staff));
    groups.push(also("staff", also_title("staff")));
    groups.push(news(Group::Missed));
    groups.extend(kinds.iter().filter(|k| !matches!(**k, "title" | "fired" | "hire")).map(|k| moments(k)));
    groups.extend([also("lapsed", also_title("lapsed")), also("elsewhere", also_title("elsewhere"))]);
    let groups: Vec<Value> = groups.into_iter().flatten().collect();
    json!({ "span": span_text(w, r.from, r.to), "count": r.reveals.len() + r.also.len() + r.news.len(), "groups": groups })
}

/// A news group longer than this folds its lesser rows (`News::rank` 1)
/// into one: "And 18 more: ...".
const FOLD_PAST: usize = 6;

/// The most names a folded row lists before "and the rest".
const FOLD_NAMES: usize = 12;

/// A news group's rows, oldest first (`world::yours`): each named row, and
/// the lesser ones folded into one when the group runs long.
fn news_rows(w: &World, r: &Recap, g: afm_engine::world::yours::Group) -> Vec<Value> {
    use afm_engine::world::yours::Group;
    // A target's moment in this recap ("Chose another school") says it with
    // why and a page to play: his line here would be the same news twice.
    let played = |n: &afm_engine::world::yours::News| {
        n.group == Group::Missed
            && r.reveals.iter().any(|x| x.kind == "miss" && x.about.is_some() && x.about == n.about)
    };
    let mut list: Vec<&afm_engine::world::yours::News> = r.news.iter().filter(|n| n.group == g && !played(n)).collect();
    list.sort_by_key(|n| n.at);
    let fold = list.len() > FOLD_PAST && list.iter().filter(|n| n.rank > 0).count() > 1;
    let row = |n: &afm_engine::world::yours::News| {
        json!({
            "k": null, "kind": g.key(), "tok": g.token(), "x": n.text, "note": n.note,
            "date": afm_engine::calendar::short_text_from(n.at.date, w.today),
        })
    };
    let mut rows: Vec<Value> = list.iter().filter(|n| !fold || n.rank == 0).map(|n| row(n)).collect();
    if fold {
        let rest: Vec<&&afm_engine::world::yours::News> = list.iter().filter(|n| n.rank > 0).collect();
        let mut names: Vec<String> = rest
            .iter()
            .take(FOLD_NAMES)
            .map(|n| if n.short.is_empty() { n.text.clone() } else { n.short.clone() })
            .collect();
        if rest.len() > FOLD_NAMES {
            names.push(format!("and {} others", rest.len() - FOLD_NAMES));
        }
        let (a, b) = (rest[0].at.date, rest[rest.len() - 1].at.date);
        let date = if a == b {
            afm_engine::calendar::short_text_from(a, w.today)
        } else {
            format!(
                "{} to {}",
                afm_engine::calendar::short_text_from(a, w.today),
                afm_engine::calendar::short_text_from(b, w.today)
            )
        };
        let more = if rows.is_empty() { "" } else { " more" };
        rows.push(json!({
            "k": null, "kind": g.key(), "tok": g.token(),
            "x": format!("{}{more}: {}", rest.len(), names.join(", ")),
            "note": "", "date": date,
        }));
    }
    rows
}

/// The recap's other groups (T3), after the moments: what your staff did
/// with what you left, what lapsed, and big days that are not yours.
const ALSO_GROUPS: [(&str, &str); 3] =
    [("staff", "Your staff took these"), ("lapsed", "Ended while you were away"), ("elsewhere", "Big days elsewhere")];

/// The big moments waiting to be shown, taken off the desk as they are
/// handed over: the ones of the stop you stand on, each to play
/// full-screen (and kept, so each can be played again), and the recap of
/// what happened while you were away when there is a new one (T4).
pub fn take_reveals(w: &mut World) -> Value {
    let Some(c) = w.career.as_mut() else { return json!({ "moments": [], "recap": null }) };
    let list = std::mem::take(&mut c.desk.reveals);
    c.desk.shown.extend(list.iter().cloned());
    let over = c.desk.shown.len().saturating_sub(KEEP_SHOWN);
    c.desk.shown.drain(..over);
    let fresh = c.desk.recap.as_mut().filter(|r| !r.seen).map(|r| r.seen = true).is_some();
    let w = &*w;
    let recap = w.career.as_ref().and_then(|c| c.desk.recap.as_ref()).filter(|_| fresh).map(|r| recap_json(w, r));
    json!({ "moments": list.iter().map(|r| reveal_json(w, r)).collect::<Vec<_>>(), "recap": recap })
}

/// The last recap of what happened while you were away (Your career's Big
/// moments keeps it until the next one), or null.
pub fn recap(w: &World) -> Value {
    w.career.as_ref().and_then(|c| c.desk.recap.as_ref()).map_or(Value::Null, |r| recap_json(w, r))
}

/// The reveals already shown, newest first, with their place in the list.
pub fn reveal_list(w: &World) -> Value {
    let Some(c) = &w.career else { return json!([]) };
    json!(c.desk.shown.iter().enumerate().rev().map(|(i, r)| json!({
        "n": i, "kind": r.kind, "name": r.name, "kicker": r.kicker, "date": views::date_text(r.date),
        "about": r.about.map(|(k, id)| json!({ "kind": match k { 0 => "player", 1 => "coach", 2 => "team", _ => "game" }, "id": id })),
    })).collect::<Vec<_>>())
}

/// One shown reveal, to play again (`n`, its place in the list), or one
/// of the last recap's (`recap`, its place there).
pub fn reveal_again(w: &World, n: Option<usize>, recap: Option<usize>) -> Value {
    let Some(c) = w.career.as_ref() else { return json!([]) };
    let r = match (n, recap) {
        (_, Some(k)) => c.desk.recap.as_ref().and_then(|x| x.reveals.get(k)),
        (Some(n), None) => c.desk.shown.get(n),
        (None, None) => None,
    };
    r.map_or_else(|| json!([]), |r| json!([reveal_json(w, r)]))
}

/// Pinned under Continue (S10): mails waiting on an answer by a date.
pub fn unread(w: &World) -> usize {
    w.career.as_ref().map_or(0, |c| c.desk.mails.iter().filter(|m| !m.read && shown(w, m) && own_row(w, m)).count())
}

/// The unread mail that doesn't need you (sanity check T6): the inbox's
/// badge counts what needs you (the open-decisions list, `needs::count`)
/// and this counts quietly beside it.
pub fn quiet(w: &World) -> usize {
    w.career.as_ref().map_or(0, |c| {
        c.desk.mails.iter().filter(|m| !m.read && shown(w, m) && own_row(w, m) && !needs_you(w, m)).count()
    })
}

/// Whether a letter has a row of its own in the inbox: one behind the
/// day's staff note doesn't, unless it waits on you after all.
fn own_row(w: &World, m: &Mail) -> bool {
    w.career.as_ref().is_none_or(|c| c.desk.behind(m.id).is_none()) || needs_you(w, m)
}

/// Whether a letter's stamp has come on the clock (the six-part day: mail
/// arrives at its stamp; `world::desk::arrived`).
pub fn shown(w: &World, m: &Mail) -> bool {
    afm_engine::world::desk::arrived(w, m)
}

#[cfg(test)]
mod recap_tests {
    use super::*;
    use afm_engine::calendar::Moment;
    use afm_engine::world::WorldOptions;
    use afm_engine::world::desk::Also;
    use afm_engine::world::yours::{Group, News};

    /// The recap leads with your games, then who was hurt, left and
    /// joined, then your staff's lines (gap 6), and a long group folds its
    /// lesser rows into one.
    #[test]
    fn the_recap_leads_with_your_games_and_folds_long_groups() {
        let w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let at = |k: u16| Moment { date: w.today, minute: 600 + k };
        let n = |key: String, g: Group, rank: u8, k: u16| News { at: at(k), rank, ..News::new(&w, key, g, "line") };
        let mut news = vec![n("game:0".into(), Group::Results, 0, 0), n("star".into(), Group::Lost, 0, 1)];
        news.extend((0..9).map(|k| n(format!("out:{k}"), Group::Lost, 1, 2 + k)));
        let r = Recap {
            from: at(0),
            to: at(100),
            reveals: Vec::new(),
            seen: false,
            also: vec![Also {
                kind: "staff".into(),
                at: at(50),
                text: "A meeting".into(),
                refs: Vec::new(),
                program: None,
                nfl_team: None,
                note: String::new(),
            }],
            news,
        };
        let v = recap_json(&w, &r);
        let kinds: Vec<&str> = v["groups"].as_array().unwrap().iter().map(|g| g["kind"].as_str().unwrap()).collect();
        assert_eq!(kinds, ["games", "left", "staff"], "{v}");
        let left = v["groups"][1]["rows"].as_array().unwrap();
        assert_eq!(left.len(), 2, "the starter on his own row, nine others in one: {left:?}");
        assert!(left[1]["x"].as_str().unwrap().starts_with("9 more:"), "{left:?}");
        assert_eq!(left[0]["tok"], "Out");
        assert_eq!(v["count"], 12);
    }
}
