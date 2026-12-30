//! Coach development: your ten attributes and your archetype's two
//! abilities on screen (`docs/design/coach-system-visualization-decisions.md`),
//! and what the setup page needs to pick an archetype. The numbers and the
//! rules are the engine's (`world::ten`); this only words them.

use afm_engine::same::Same;
use afm_engine::calendar::{date_words_year, short_text};
use afm_engine::world::World;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::ten::archetype::{self, Archetype, Gift};
use afm_engine::world::ten::growth::{self, Learning};
use afm_engine::world::ten::{Ability, Attr, headhunter, sizes, words};
use serde_json::{Value, json};

use crate::{Game, Reply};

/// The ten, in the order every page shows them, with what each does.
pub(crate) fn attributes() -> Vec<Value> {
    Attr::ALL
        .iter()
        .map(|&a| json!({ "key": a.key(), "name": a.name(), "builds": a.builds(), "situation": a.effect().situation }))
        .collect()
}

/// What ten starting values come to, each in its effect's own number.
pub(crate) fn says(start: &Ability) -> Vec<String> {
    Attr::ALL.iter().map(|&a| a.says(start.get(a))).collect()
}

fn gift(g: &Gift) -> Value {
    json!({
        "key": g.key, "name": g.name, "line": g.line,
        "steps": g.steps.iter().map(|s| json!({
            "college": s.college, "nfl": s.nfl, "earn_college": s.earn_college, "earn_nfl": s.earn_nfl,
        })).collect::<Vec<_>>(),
    })
}

/// The archetypes a career can start as.
pub(crate) fn archetypes() -> Vec<Value> {
    Archetype::ALL
        .iter()
        .map(|a| {
            let k = a.kind();
            json!({
                "key": k.key, "name": k.name, "line": k.line, "strong": k.strong, "price": k.price, "like": k.like,
                "start": k.start, "says": says(&a.start()), "gifts": k.gifts.iter().map(|g| gift(g)).collect::<Vec<_>>(),
            })
        })
        .collect()
}

// ---- Coach development ---------------------------------------------------------

pub fn call(g: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !matches!(cmd, "coach_dev" | "coach_archetype" | "coach_spot") {
        return None;
    }
    let Some(w) = g.world.as_mut() else { return Some(Err("No world is loaded.".into())) };
    Some(match cmd {
        "coach_dev" => Ok(page(w)),
        "coach_archetype" => pick(w, args),
        _ => spot(w, args),
    })
}

/// A career without an archetype picks one, once.
fn pick(w: &mut World, args: &Value) -> Reply {
    let key = args.get("key").and_then(Value::as_str).ok_or("Missing key.")?;
    let a = Archetype::by_key(key).ok_or("There is no such archetype.")?;
    archetype::choose(w, a)?;
    Ok(json!({ "text": format!("You are a {} now. Both abilities are yours from today.", a.kind().name) }))
}

/// Not Signed Yet's yes on the spot.
fn spot(w: &mut World, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    headhunter::on_the_spot(w, id).map(|text| json!({ "text": text }))
}

/// What your archetype does with this man today, for his file: the lines,
/// and whether he can say yes on the spot. Null when it does nothing.
pub(crate) fn on_him(w: &World, i: usize) -> Value {
    let lines = headhunter::words(w, i);
    let spot = headhunter::spot_open(w, w.people[i].player.id).is_ok();
    if lines.is_empty() && !spot {
        return Value::Null;
    }
    json!({ "name": w.your_archetype().map(|a| a.kind().name), "lines": lines, "spot": spot })
}

/// The seat you work from, for the words and the links.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    College,
    Nfl,
    High,
    Out,
}

fn at(w: &World, c: usize) -> At {
    match w.coaches[c].job.map(|j| j.employer) {
        Some(Employer::College(_)) => At::College,
        Some(Employer::Nfl(_)) => At::Nfl,
        Some(Employer::HighSchool(_)) => At::High,
        _ => At::Out,
    }
}

/// The screen where the work is done, and what the button says. A head
/// coach's desks open for a head coach only.
fn go(a: Attr, at: At, head: bool) -> Option<(&'static str, &'static str)> {
    if at == At::Out {
        return None;
    }
    Some(match a {
        Attr::Evaluation => ("film", "Watch film on players"),
        Attr::Relationships => ("people", "Sit down with your people"),
        Attr::Negotiation => match at {
            At::Nfl if head => ("fo_market", "Make an offer yourself"),
            At::College if head => ("nil_desk", "Set your NIL offers"),
            _ if head => ("people_staff", "Talk terms with your staff"),
            _ => return None,
        },
        Attr::Development => ("training", "Plan this week's practice"),
        Attr::Leadership => ("people", "Meet with your team"),
        Attr::Scheme => ("plans", "Install a play"),
        Attr::Preparation => ("gameday", "Study your next opponent"),
        Attr::Adjustments => ("gameday", "Get ready to call your next game"),
        Attr::GameManagement => ("gameday", "Get ready for your next game"),
        Attr::Discipline => ("compliance", "Look at your rules"),
    })
}

/// Why an attribute doesn't show yet in your job, or None when it does.
fn waits(w: &World, c: usize, a: Attr) -> Option<&'static str> {
    let Some(job) = w.coaches[c].job else {
        return Some("You have no team, so nobody plays under it. It counts again the day you take a job.");
    };
    if job.role == Role::HeadCoach {
        return None;
    }
    let calls = matches!(job.role, Role::OffensiveCoordinator | Role::DefensiveCoordinator);
    match a {
        Attr::Leadership | Attr::Discipline => {
            Some("Your team hears this from its head coach. It counts for you the day you are one.")
        }
        Attr::GameManagement => Some("Your head coach makes these calls. It counts for you the day you are one."),
        Attr::Scheme | Attr::Preparation | Attr::Adjustments if !calls => {
            Some("Your coordinator runs this. It counts for you the day you run a side.")
        }
        _ => None,
    }
}

/// How long the forecast looks ahead, in weeks.
const AHEAD: [(u32, &str); 4] = [(1, "1 week"), (4, "4 weeks"), (17, "A season"), (52, "A year")];

fn two(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// What you did, most first, as "Film sessions on players, 3 times".
fn did_words<'a>(did: impl Iterator<Item = &'a (Attr, String, u16)>, a: Attr) -> Vec<Value> {
    let mut sums: Vec<(&str, u32)> = Vec::new();
    for (_, what, n) in did.filter(|x| x.0 == a) {
        match sums.iter_mut().find(|x| x.0 == what) {
            Some(x) => x.1 += u32::from(*n),
            None => sums.push((what, u32::from(*n))),
        }
    }
    sums.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(y.0)));
    sums.into_iter().map(|(t, n)| json!({ "text": t, "times": n })).collect()
}

/// The Coach development page. Null without a career.
pub fn page(w: &World) -> Value {
    let Some(c) = &w.career else { return Value::Null };
    let Some(now) = w.your_ability().copied() else { return Value::Null };
    let co = &w.coaches[c.coach];
    let path = &c.you.path;
    let l = &path.learning;
    let day_one = c.you.at_setup().ability;
    let season = l.season.map_or(day_one, |s| s.1);
    let head = co.job.is_some_and(|j| j.role == Role::HeadCoach);
    let seat = at(w, c.coach);
    let month = growth::back_on(l, &now, w.today.add(-28));
    let recent: Vec<&growth::Week> = l.weeks.iter().filter(|x| x.to > w.today.add(-28)).collect();
    let ten: Vec<Value> = Attr::ALL
        .iter()
        .map(|&a| attribute(w, c.coach, a, [&day_one, &season, &now, &month], &recent, l, (seat, head)))
        .collect();
    let photo = c.you.profile.photo.as_deref().filter(|p| crate::setup::photo_ok(p));
    json!({
        "name": co.name,
        "initials": crate::lane_faces::initials_of(&co.name),
        "photo": photo,
        "title": crate::lane_frontoffice::setup::title_line(w),
        "level": match seat { At::College => "college", At::Nfl => "nfl", At::High => "hs", At::Out => "out" },
        "days": {
            "start": date_words_year(c.started),
            "season": l.season.map(|s| s.0),
            "today": date_words_year(w.today),
        },
        "ten": ten,
        "last_week": last_week(l),
        "this_week": l.did.iter().map(|x| json!({ "key": x.0.key(), "name": x.0.name(), "text": x.1, "times": x.2 }))
            .collect::<Vec<_>>(),
        "archetype": path.archetype.map(|a| yours(w, a, seat)),
        "choices": if path.archetype.is_none() { archetypes() } else { Vec::new() },
    })
}

fn attribute(
    w: &World,
    c: usize,
    a: Attr,
    [day_one, season, now, month]: [&Ability; 4],
    recent: &[&growth::Week],
    l: &Learning,
    (seat, head): (At, bool),
) -> Value {
    let e = a.effect();
    let v = now.get(a);
    let ahead: Vec<Value> = AHEAD
        .iter()
        .map(|&(weeks, name)| {
            let to = growth::after(v, weeks, sizes::FORECAST_ON, sizes::FORECAST_REST);
            json!({ "name": name, "to": two(to), "says": a.says(to), "step": a.step(v, to) })
        })
        .collect();
    let open = go(a, seat, head);
    let did = recent.iter().flat_map(|x| x.did.iter());
    json!({
        "key": a.key(), "name": a.name(), "builds": a.builds(),
        "start": two(day_one.get(a)), "season": two(season.get(a)), "now": two(v),
        "mastery": words::mastery(v),
        "situation": e.situation, "why": e.why, "same": e.same, "work": e.work,
        "less": a.less_is_better(),
        "says": a.says(v), "says_start": a.says(day_one.get(a)), "since": a.step(day_one.get(a), v),
        "ahead": ahead,
        "learned": {
            "from": two(month.get(a)), "says_from": a.says(month.get(a)), "step": a.step(month.get(a), v),
            "did": did_words(did, a), "now": did_words(l.did.iter(), a),
        },
        "go": open.map(|x| json!({ "screen": x.0, "text": x.1 })),
        "waits": waits(w, c, a),
    })
}

/// What last week taught you, most first. Null before your first Monday.
fn last_week(l: &Learning) -> Value {
    let Some(x) = l.weeks.last() else { return Value::Null };
    let mut most: Vec<(Attr, f32)> = Attr::ALL.into_iter().zip(x.gains).collect();
    most.sort_by(|a, b| b.1.same_cmp(&a.1).then(a.0.cmp(&b.0)));
    json!({
        "to": short_text(x.to),
        "most": most.iter().take(3).map(|(a, g)| json!({ "key": a.key(), "name": a.name(), "gain": two(f64::from(*g)) }))
            .collect::<Vec<_>>(),
    })
}

/// Your archetype and its two abilities as they stand.
fn yours(w: &World, a: Archetype, seat: At) -> Value {
    let k = a.kind();
    let h = &w.career.as_ref().expect("a career").you.path.hunter;
    let up = [h.first(), h.second()];
    let next = h.next();
    let gifts: Vec<Value> = k
        .gifts
        .iter()
        .enumerate()
        .map(|(n, g)| {
            let mut v = gift(g);
            v["up"] = json!(up[n]);
            v["next"] = json!(next[n].map(|(have, of)| json!({ "have": have, "of": of })));
            v["men"] = json!(men(w, n));
            v
        })
        .collect();
    json!({
        "key": k.key, "name": k.name, "line": k.line, "price": k.price, "gifts": gifts,
        "waits": match seat {
            At::High => Some("A high school signs nobody, so both abilities wait until you coach in college or the NFL."),
            At::Out => Some("Both abilities wait until you have a job in college or the NFL."),
            _ => None,
        },
        "spot": h.spot.filter(|s| s.0 == w.year).and_then(|s| man(w, s.1)),
    })
}

/// The men an ability won you, newest first.
fn men(w: &World, n: usize) -> Vec<Value> {
    let h = &w.career.as_ref().expect("a career").you.path.hunter;
    let ids: Vec<(u32, bool)> =
        if n == 0 { h.came.iter().map(|c| (c.id, c.made)).collect() } else { h.won.clone() };
    ids.iter()
        .rev()
        .take(12)
        .filter_map(|&(id, star)| {
            let mut v = man(w, id)?;
            v["star"] = json!(star);
            Some(v)
        })
        .collect()
}

fn man(w: &World, id: u32) -> Option<Value> {
    let i = afm_engine::world::front_office::index_of(w, id)?;
    let p = &w.people[i];
    Some(json!({ "id": id, "name": p.name, "pos": p.player.position.name() }))
}
