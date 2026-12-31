//! The Compliance screen (infractions lane IS1, `docs/design/infractions.md`
//! IN14, IN4): your college's compliance office, what it watches, what it
//! has reported, the recruiting calendar's periods, the risks you carry and
//! your era's rules in plain words. At a high school and an NFL club it is
//! what its association or the league office holds you to (`seats.rs`), and
//! at every seat your own suspension comes first (`sits.rs`).
//!
//! - `compliance`: the view. It reads only what you would know: your own
//!   part in a break, what your office brought you, what the school
//!   reported and the cases out in the open. A break nobody has told you of
//!   stays in the engine, and so does the director's rating: the office
//!   reads in people, words and shares.
//! - `compliance_back {backing}` (`lean`, `standard`, `full`): how much you
//!   back the office. A head coach's choice, asked first (`big`): people
//!   are hired or let go the same day.
//! - `compliance_case`: one of your cases on its own page (`case_page.rs`).
//! - `infractions_world`: every public case in the world, for the Data
//!   section (`world_cases.rs`).

use afm_engine::calendar::infractions::{self as book, Body, Pending, RuleId as R, Weight};
use afm_engine::calendar::{Date, Period, has_calendar, iso, short_text_from, short_text_year};
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::scene::Kind as Meet;
use afm_engine::world::ground::{staff as ground_staff, week};
use afm_engine::world::infractions::case::{self, Stage};
use afm_engine::world::infractions::office::{self, Backing, Plan};
use afm_engine::world::infractions::{
    self as inf, Case, Channel, Lead, Org, Party, Penalty, Verdict, knowers, suspension, yours,
};
use afm_engine::world::people::{Staffer, Who};
use serde_json::{Value, json};

use crate::lane_core::links;
use crate::{Game, Reply};

pub(crate) mod case_page;
mod progress;
mod seats;
pub(crate) mod sits;
mod world_cases;

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    Some(match cmd {
        "compliance" => game.w().map(view),
        "compliance_case" => game.w().and_then(|w| case_page::view(w, args)),
        "infractions_world" => game.w().map(|w| world_cases::view(w, args)),
        "compliance_back" => game.wm().and_then(|w| {
            let b = backing_of(args).ok_or("Lean, standard or full.")?;
            back(w, b)?;
            Ok(view(w))
        }),
        _ => return None,
    })
}

pub(crate) fn key(b: Backing) -> &'static str {
    match b {
        Backing::Lean => "lean",
        Backing::Standard => "standard",
        Backing::Full => "full",
    }
}

pub(crate) fn backing_of(args: &Value) -> Option<Backing> {
    let k = args.get("backing")?.as_str()?;
    Backing::ALL.into_iter().find(|&b| key(b) == k)
}

fn back(w: &mut World, b: Backing) -> Result<(), String> {
    if week::seat_program(w).is_none() {
        return Err("Only a college has a compliance office to back.".into());
    }
    if !ground_staff::you_are_head(w) {
        return Err("How much the office gets is the head coach's call.".into());
    }
    office::back(w, b);
    Ok(())
}

pub(crate) fn noun(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

// --- The office -------------------------------------------------------------

/// An office's strength in words, around a typical Group of 5 one.
fn strength(score: f64) -> &'static str {
    match score {
        s if s >= 0.9 => "Strong",
        s if s >= 0.3 => "Good",
        s if s >= -0.3 => "Average",
        s if s >= -0.9 => "Thin",
        _ => "Very thin",
    }
}

fn person(w: &World, s: &Staffer) -> Value {
    json!({ "name": s.name, "age": (s.born > 0).then(|| w.year - s.born), "since": s.since })
}

/// Where your office's size stands in your conference (its division, for an
/// independent).
fn standing(w: &World, j: usize) -> Value {
    let me = &w.programs[j];
    let size = |k: usize| office::of(w, Who::Prog(k)).people();
    let same = |k: &usize| {
        let p = &w.programs[*k];
        p.division == me.division && p.conference == me.conference
    };
    let mates: Vec<usize> = (0..w.programs.len()).filter(same).collect();
    if mates.len() < 4 {
        return Value::Null;
    }
    let mine = size(j);
    let ahead = mates.iter().filter(|&&k| size(k) > mine).count();
    let level = mates.iter().filter(|&&k| k != j && size(k) == mine).count();
    json!({ "rank": ahead + 1, "tied": level > 0, "of": mates.len(), "conference": w.conference_name(&me.conference) })
}

fn plan_json(p: &Plan, now: Backing) -> Value {
    json!({
        "key": key(p.backing),
        "people": p.people,
        "extra": p.extra.round(),
        "strength": strength(p.score),
        "slips": (office::finds(p.score, None) * 100.0).round(),
        "now": p.backing == now,
    })
}

fn office_json(w: &World, j: usize) -> Value {
    let who = Who::Prog(j);
    let o = office::of(w, who);
    let now = office::backing(w, who);
    json!({
        "director": person(w, &o.director),
        "half": o.time < 1.0,
        "staff": o.staff.iter().map(|s| person(w, s)).collect::<Vec<_>>(),
        "people": 1 + o.staff.len(),
        "strength": strength(office::score(w, who)),
        "standing": standing(w, j),
        "backing": key(now),
        "plans": office::plans(w).map(|v| v.iter().map(|p| plan_json(p, now)).collect::<Vec<_>>()),
    })
}

/// How often in words: the share of a kind of break the office finds inside
/// a year.
fn often(p: f64) -> String {
    match p {
        p if p >= 0.8 => "Nearly all".into(),
        p if p >= 0.6 => "Most".into(),
        p if p >= 0.42 => "About half".into(),
        p if p >= 0.04 => format!("About 1 in {}", (1.0 / p).round()),
        _ => "Seldom".into(),
    }
}

/// What the office watches: the kind of break, what it reads to find one,
/// and the rule whose rate it goes by (none: the staff's mistakes).
const WATCHED: [(&str, &str, Option<R>); 8] = [
    ("Your staff's own mistakes", "Call logs, visit forms and people who own up", None),
    ("Playing a man who isn't certified", "Transcripts and certification before he plays", Some(R::IneligiblePlayer)),
    ("Practice past the hours", "The week's practice logs", Some(R::CountableHours)),
    ("Calls and visits out of bounds", "Call logs and visit lists", Some(R::ImpermissibleContact)),
    ("A deal NIL Go didn't clear", "The deals players report", Some(R::UnclearedDeal)),
    ("Money or gifts to players", "Cars, housing and what people mention", Some(R::ExtraBenefit)),
    ("Betting", "The apps' reports and what people mention", Some(R::Betting)),
    ("Cash to recruits, tampering, agents", "Nothing is on paper: only a person who talks", Some(R::RecruitInducement)),
];

fn watch(w: &World, j: usize) -> Vec<Value> {
    let score = office::score(w, Who::Prog(j));
    WATCHED
        .iter()
        .filter(|x| x.2.is_none_or(|r| book::rule(r).enforced(w.today)))
        .map(|&(what, how, r)| {
            let p = office::finds(score, r);
            json!({ "what": what, "how": how, "often": often(p), "share": (p * 100.0).round() })
        })
        .collect()
}

// --- What it reported -------------------------------------------------------

/// The act's words without the man in front, whose name has its own place.
pub(crate) fn doing(w: &World, a: &inf::Act) -> String {
    let all = yours::act_words(w, a);
    let who = yours::party_words(w, a.by);
    let s = all.strip_prefix(&who).and_then(|s| s.strip_prefix(": ")).unwrap_or(&all);
    upper_first(s)
}

/// Someone in an act, linked where he has a page.
pub(crate) fn party(w: &World, p: Party) -> String {
    let name = yours::party_words(w, p);
    match p {
        Party::Coach(c) if w.coaches.get(c).is_some() => links::coach(c, &name),
        Party::Player(id) if afm_engine::world::folk::person(w, id).is_some() => links::player(id, &name),
        _ => name,
    }
}

/// What came of a report, from its case.
fn outcome(w: &World, a: &inf::Act) -> (bool, String) {
    let Some(c) = a.case.and_then(|c| w.infractions.cases.get(c as usize)) else {
        return (true, "Sent. No answer yet".into());
    };
    let stage = c.steps.as_ref().map(|s| s.stage);
    match stage {
        Some(Stage::Letter) => (true, "Waiting on the letter".into()),
        Some(Stage::Investigation | Stage::Allegations | Stage::Resolution) => (true, "Became a case".into()),
        Some(Stage::Closed) => (false, "Closed, no penalty".into()),
        Some(Stage::Decided) | None if c.ruled => {
            let v = seats::penalty_words(w, c);
            (false, if v.is_empty() { "A letter, no penalty".into() } else { upper_first(&v.join(", ")) })
        }
        _ => (true, "Sent. No answer yet".into()),
    }
}

/// Every break the school's office reported itself, newest first: the small
/// slips and the bigger ones a head coach had it send.
fn reports(w: &World, at: Org) -> Vec<Value> {
    let you = makeup::your_coach(w);
    let mut v: Vec<&Lead> = w
        .infractions
        .leads
        .iter()
        .filter(|l| l.channel == Channel::Office && l.office == Some(Verdict::Reported))
        .filter(|l| w.infractions.acts[l.act as usize].at == at)
        .collect();
    v.sort_by_key(|l| (std::cmp::Reverse(l.day), std::cmp::Reverse(l.act)));
    v.into_iter()
        .map(|l| {
            let a = &w.infractions.acts[l.act as usize];
            let r = book::rule(a.rule);
            let small = office::level_three(a);
            let grade = if small { book::grade(r.body, Weight::Minor, l.day) } else { r.grade(l.day) };
            let (open, out) = outcome(w, a);
            json!({
                "day": iso(l.day),
                "when": short_text_from(l.day, w.today),
                "grade": upper_first(grade.name()),
                "small": small,
                "rule": r.name,
                "who": party(w, a.by),
                "what": doing(w, a),
                "found": match l.teller {
                    Some(p) if p == a.by => "They told the office themselves".into(),
                    Some(p @ (Party::Coach(_) | Party::Player(_) | Party::Donor(_) | Party::Agent(_))) => {
                        format!("{} told the office", party(w, p))
                    }
                    Some(p) => format!("{} told the office", yours::party_words(w, p)),
                    None => "The office found it".into(),
                },
                "outcome": out,
                "open": open,
                "case": a.case,
                "yours": a.head.is_some() && a.head == you,
                "under": a.head.filter(|&h| Some(h) != you).and_then(|h| w.coaches.get(h).map(|c| links::coach(h, &c.name))),
            })
        })
        .collect()
}

// --- The risks you carry ----------------------------------------------------

/// How many compliance matters wait for you today (the sidebar's badge).
pub fn waiting_count(w: &World) -> usize {
    waiting(w).iter().filter(|x| x["due"] == true).count()
}

/// Compliance matters waiting for you: the meetings still open.
fn waiting(w: &World) -> Vec<Value> {
    w.folk
        .scenes
        .iter()
        .filter(|s| s.kind == Meet::Compliance && !s.done && s.handed.is_none())
        .map(|s| {
            json!({
                "scene": s.id,
                "title": s.title,
                "when": short_text_from(s.date, w.today),
                "due": s.date <= w.today,
            })
        })
        .collect()
}

pub(crate) fn forum(c: &Case) -> &'static str {
    match c.forum {
        inf::Forum::Rules(b) => b.name(),
        _ => "The courts",
    }
}

/// A case still running that you would know of: everything at your own
/// program as its head coach; as an assistant, once it is public (the
/// notice of allegations is news).
fn open_cases(w: &World, j: usize, head: bool) -> Vec<Value> {
    inf::cases_at(w, Org::Program(j))
        .filter_map(|(k, c)| {
            let s = c.steps.as_ref()?;
            // The Commission's finding stays private until the ruling or the
            // arbiter.
            let commission = c.forum == inf::Forum::Rules(book::Body::Commission);
            let stands = match s.stage {
                Stage::Allegations if commission && !head => return None,
                Stage::Allegations if commission => "Its finding is in. The school answers it.".to_string(),
                Stage::Resolution if commission && !head && !case_page::public(c) => return None,
                Stage::Investigation if head => "They are interviewing people and asking for records.".to_string(),
                Stage::Allegations => "The notice of allegations is out. The school settles on its path.".to_string(),
                Stage::Resolution => match s.path {
                    Some(p) => format!("On its way to a decision through {}.", p.words()),
                    None => "On its way to a decision.".into(),
                },
                _ => return None,
            };
            Some(json!({
                "id": k,
                "forum": forum(c),
                "into": upper_first(&yours::case_words(w, k)),
                "opened": c.opened.map(short_text_year),
                "stands": stands,
            }))
        })
        .collect()
}

/// A place's decided cases of the last ten years, whoever coached:
/// they are public, and they weigh on the next one.
fn past(w: &World, at: Org) -> Vec<Value> {
    let mut v: Vec<(Date, Value)> = inf::cases_at(w, at)
        .filter(|(_, c)| c.ruled)
        .filter(|(_, c)| {
            c.steps.as_ref().is_none_or(|s| {
                s.stage == Stage::Decided && !matches!(s.grade, Some(book::Grade::LevelIII | book::Grade::Secondary))
            })
        })
        .map(|(k, c)| {
            let day = c.decided.unwrap_or_else(|| Date::ymd(c.year, 12, 1));
            (
                day,
                json!({
                    "id": k,
                    "when": short_text_year(day),
                    "forum": case_page::body_name(w, c),
                    "into": upper_first(&yours::case_words(w, k)),
                    "ruling": c.ruling,
                }),
            )
        })
        .filter(|(d, _)| d.days_to(w.today) <= 10 * 365)
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().map(|x| x.1).collect()
}

/// Breaks you did or know of that no body has heard of: who else knows, and
/// how long one can be charged, wherever you coached then. Never one nobody
/// told you of.
fn known(w: &World) -> Vec<Value> {
    let reported = |k: u32| w.infractions.leads.iter().any(|l| l.act == k && office::to_body(l));
    let mut v: Vec<(Date, Value)> = w
        .infractions
        .acts
        .numbered()
        .filter(|(k, a)| {
            a.case.is_none()
                && yours::you_knew(a)
                && match a.at {
                    Org::Program(_) => case::in_time(a, w.today),
                    _ => seats::until(w, a).is_some(),
                }
                && !reported(*k)
        })
        .map(|(_, a)| {
            let r = book::rule(a.rule);
            let day = knowers::when(a);
            let until = if let Some(t) = seats::until(w, a) {
                t
            } else if a.willful || a.goes_on {
                "It can be charged however old it gets: it was meant.".to_string()
            } else {
                let last = a.through.unwrap_or(day).year();
                format!("It can be charged through {}.", last + book::process(w.today).limit_years as i32)
            };
            (
                day,
                json!({
                    "when": short_text_year(day),
                    "at": case_page::place_name(w, a.at),
                    "rule": r.name,
                    "grade": upper_first(r.grade(w.today).name()),
                    "yours": a.by == Party::You,
                    "who": party(w, a.by),
                    "what": doing(w, a),
                    "knows": upper_first(&yours::knowers_words(w, a)),
                    "until": until,
                    "costs": r.costs,
                }),
            )
        })
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().map(|x| x.1).collect()
}

/// What earlier cases hold the program, you and your staff to today.
fn limits(w: &World, j: usize) -> Vec<Value> {
    let today = w.today;
    let mut v: Vec<Value> = Vec::new();
    let mut add = |what: String, until: String, why: &str| v.push(json!({ "what": what, "until": until, "why": why }));
    if let Some(d) = case::on_probation(w, j) {
        add("Probation".into(), short_text_year(d), "A new case inside it counts as a repeat.");
    }
    for (_, c) in inf::cases_at(w, Org::Program(j)) {
        for p in &c.penalties {
            match *p {
                Penalty::Postseason { until, .. } if until >= w.year => {
                    add("No postseason".into(), format!("the {until} season"), "No bowl, playoff or title game.");
                }
                Penalty::Scholarships { a_season, until, .. } if until >= w.year => {
                    add(
                        format!("{a_season} fewer scholarships a season"),
                        format!("the {until} season"),
                        "Off your roster's room.",
                    );
                }
                Penalty::Calls { from, until } if from <= today && today < until => {
                    add(
                        "No recruiting calls".into(),
                        short_text_year(until),
                        "No one on the staff may call a recruit.",
                    );
                }
                // The man's own: shown while he is the head coach here.
                Penalty::Suspension { season, games, served, by, coach, .. }
                    if suspension::holds(w, c, p) && coach.is_none_or(|c| w.programs[j].head_coach == Some(c)) =>
                {
                    let what = match games {
                        suspension::UNTIL_HE_ANSWERS => "The head coach sits until he answers".to_string(),
                        _ => format!("The head coach sits {}", noun(games as usize, "game", "games")),
                    };
                    let whose = match by {
                        suspension::By::Ruling => "",
                        suspension::By::School => "The school's own call. ",
                        suspension::By::Conference => "The conference's call. ",
                    };
                    let sat = if served > 0 { format!("{served} served so far. ") } else { String::new() };
                    add(
                        what,
                        format!("the {season} season"),
                        &format!("{whose}{sat}An acting head coach runs the sideline."),
                    );
                }
                _ => {}
            }
        }
    }
    v.extend(progress::limits(w, j));
    let mut add = |what: String, until: String, why: &str| v.push(json!({ "what": what, "until": until, "why": why }));
    if let Some(n) = case::visits_left_at(w, j, today) {
        let until = inf::cases_at(w, Org::Program(j))
            .flat_map(|(_, c)| &c.penalties)
            .filter_map(|p| match *p {
                Penalty::Visits { from, until, .. } if from <= today && today < until => Some(until),
                _ => None,
            })
            .max();
        add(
            format!("{} left", noun(n as usize, "official visit", "official visits")),
            until.map_or_else(String::new, short_text_year),
            "A case cut how many you may host.",
        );
    }
    let you = makeup::your_coach(w);
    let p = &w.programs[j];
    for c in [p.head_coach, p.oc, p.dc].into_iter().chain(p.position_coaches.iter().copied()).flatten() {
        if let Some(y) = w.coaches[c].show_cause.filter(|&y| y >= w.year) {
            let who = if Some(c) == you { "You".to_string() } else { links::coach(c, &w.coaches[c].name) };
            add(
                format!("{who}: show-cause order"),
                y.to_string(),
                "Any college that hires a coach under one takes on the limits.",
            );
        }
    }
    v
}

/// What the school's own record would bring to a case that opened today.
fn record(w: &World, j: usize, head: bool) -> Value {
    let r = case::record(w, j);
    let (against, held): (Vec<_>, Vec<_>) = r.factors.iter().partition(|f| f.aggravating());
    let words = |v: Vec<&case::Factor>| {
        v.into_iter()
            .map(|f| match f {
                case::Factor::Cooperation => "An office that can help an investigation in full".to_string(),
                f => upper_first(f.words()),
            })
            .collect::<Vec<_>>()
    };
    let missing: Vec<String> = [
        (case::Factor::Cooperation, "An office strong enough to run the school's side of a case"),
        (case::Factor::Monitoring, "A stronger office: a working compliance system counts for you"),
        (case::Factor::LevelThreeHistory, "Two of its own Level III reports in four years show a school that reports"),
    ]
    .into_iter()
    .filter(|(f, _)| !r.factors.contains(f))
    .map(|(_, t)| t.to_string())
    .collect();
    json!({
        "for": words(held),
        "against": words(against),
        "missing": missing,
        "reports": r.reports,
        // A head coach is presumed responsible for his staff's breaks (from
        // August 2013) unless he shows he taught and watched.
        "answers": (head && book::process(w.today).levels).then_some(match r.answers {
            a if a >= 0.8 => "You would almost surely answer for it too",
            a if a >= 0.6 => "You would probably answer for it too",
            a if a >= 0.4 => "It could go either way for you",
            _ => "You could probably show you taught and watched",
        }),
    })
}

// --- The calendar -----------------------------------------------------------

fn period_words(p: Period) -> (&'static str, &'static str, &'static str) {
    match p {
        Period::Contact => ("contact", "Contact", "Meet recruits and their families anywhere, on campus or at home"),
        Period::Evaluation => ("eval", "Evaluation", "Watch them play and visit their schools, no meetings off campus"),
        Period::Quiet => ("quiet", "Quiet", "Meet them on your campus only"),
        Period::Dead => ("dead", "Dead", "No meetings anywhere and no visits, only calls and messages"),
    }
}

/// How far ahead the page reads the calendar, and how far back for the
/// start of the period running today.
const AHEAD: i32 = 365;
const BEHIND: i32 = 200;

/// Your division's recruiting calendar from the period running today to a
/// year out; empty where it keeps none.
fn periods(w: &World) -> Vec<Value> {
    if !has_calendar(w.calendar_division()) {
        return Vec::new();
    }
    let on = |d: Date| w.your_period(d);
    let now = on(w.today);
    let back = (1..=BEHIND).take_while(|&k| on(w.today.add(-k)) == now).count() as i32;
    let mut runs: Vec<(Period, Date, Date)> = vec![(now, w.today.add(-back), w.today)];
    for k in 1..=AHEAD {
        let d = w.today.add(k);
        let p = on(d);
        match runs.last_mut() {
            Some(r) if r.0 == p => r.2 = d,
            _ => runs.push((p, d, d)),
        }
    }
    // The last one is cut off by the read's end, so its last day isn't true.
    runs.pop();
    runs.iter()
        .map(|&(p, a, b)| {
            let (key, name, means) = period_words(p);
            json!({
                "key": key,
                "name": name,
                "means": means,
                "from": links::day(a, &short_text_from(a, w.today)),
                "to": links::day(b, &short_text_from(b, w.today)),
                "days": a.days_to(b) + 1,
                "now": a <= w.today && w.today <= b,
                "left": (a <= w.today && w.today <= b).then(|| w.today.days_to(b)),
            })
        })
        .collect()
}

// --- The rules --------------------------------------------------------------

/// A rule counts as new for this many days after it came in.
const NEW: i32 = 2 * 365;

fn rules(w: &World, bodies: &[Body]) -> Vec<Value> {
    let d = w.today;
    let mut v: Vec<&book::Rule> = bodies.iter().flat_map(|&b| book::in_force(b, d)).collect();
    v.sort_by_key(|r| (r.body == Body::Commission, std::cmp::Reverse(r.weight)));
    v.into_iter()
        .map(|r| {
            let from = book::day(r.from);
            json!({
                "name": r.name,
                "cite": r.cite,
                "group": match r.body {
                    Body::Commission => "The College Sports Commission".to_string(),
                    Body::Association | Body::League => String::new(),
                    _ => upper_first(r.grade(d).name()),
                },
                "what": r.what,
                "costs": r.costs,
                "binds": r.bound().join(", "),
                "new": (r.from != book::ALWAYS && from.days_to(d) <= NEW).then(|| short_text_year(from)),
                "idle": (!r.enforced(d)).then(|| r.unenforced_from.map(|u| short_text_year(book::day(u)))),
            })
        })
        .collect()
}

/// The college sports law's rules, once it is signed (`world::sports_act`):
/// rows beside the NCAA's.
fn law(w: &World) -> Vec<Value> {
    afm_engine::world::sports_act::rules(w)
        .into_iter()
        .map(|r| {
            json!({
                "name": r.name,
                "cite": "Protect College Sports Act",
                "group": "The college sports law",
                "what": r.what,
                "costs": r.costs,
                "binds": r.binds,
                "new": null,
                "idle": null,
            })
        })
        .collect()
}

/// How a case runs at the NCAA today, a line a step.
fn how_it_runs(w: &World) -> Vec<String> {
    let p = book::process(w.today);
    let mut v = Vec::new();
    v.push(if p.levels {
        "A Level III slip goes in on paper and comes back as a letter in weeks. Level I and II breaks are investigated."
            .to_string()
    } else {
        "A secondary slip goes in on paper and comes back as a letter in weeks. Major breaks are investigated.".into()
    });
    v.push(format!(
        "A break can be charged for {} years. One that was meant, or that went on, has no limit.",
        p.limit_years
    ));
    v.push(if p.negotiated {
        "Most cases end in an agreement on the facts and penalties. The rest go to the Committee on Infractions."
            .to_string()
    } else {
        "The Committee on Infractions decides, on facts both sides agree to or after a hearing.".into()
    });
    if p.classes {
        v.push("The committee weighs what counts for and against the school, then sets penalties by the level and that balance.".into());
    }
    if p.show_cause_follows {
        v.push("A show-cause order follows a coach: the next school takes on his limits.".into());
    }
    if p.cooperation_lifts_ban {
        v.push("A school that helps the investigation in full usually keeps its postseason.".into());
    }
    if p.house_conversions {
        v.push("Scholarship cuts and postseason bans can be paid as fines, sized to what they would have cost.".into());
    }
    if p.commission {
        v.push(if inf::passed(w, Pending::CommissionAgreement, w.today) {
            "The College Sports Commission rules on the revenue cap and outside deals, and its rulings bind the schools.".to_string()
        } else {
            "The College Sports Commission rules on the revenue cap and outside deals. It can warn a school or send it to the NCAA.".into()
        });
    }
    v
}

/// The changes on the table that haven't passed: real proposals from 2026.
fn coming(w: &World) -> Vec<Value> {
    if w.today < Date::ymd(2026, 8, 1) {
        return Vec::new();
    }
    Pending::ALL
        .iter()
        .map(|&p| {
            json!({
                "name": p.name(),
                "passed": inf::passed(w, p, w.today),
                "what": match p {
                    Pending::CommissionAgreement => "The Commission's rulings would bind every power school, up to a lost postseason.",
                    Pending::EngagementPeriod => "Talks with players who may enter the portal would be legal in a set window before it opens.",
                    Pending::ReasonablePerson => "Tampering could be charged on what a reasonable person would conclude, without proof of the talk.",
                },
            })
        })
        .collect()
}

// --- The page ---------------------------------------------------------------

fn view(w: &World) -> Value {
    // Not your seat's page: an answer, not a failure (the screen draws it as
    // an empty place and keeps its error part for a call that failed).
    if let Some(at @ (Org::School(_) | Org::Club(_))) = inf::your_org(w) {
        return seats::view(w, at);
    }
    let Some(j) = week::seat_program(w) else {
        return json!({ "none": "Compliance is a team's: its rules, its cases and what holds you. You don't coach one of the levels that keeps it." });
    };
    let at = Org::Program(j);
    let head = ground_staff::you_are_head(w);
    let book_rules = [law(w), rules(w, &[Body::Ncaa, Body::Commission])].concat();
    json!({
        "level": "college",
        "suspension": sits::view(w),
        "program": w.program_name(j),
        "today": iso(w.today),
        "head": head,
        "office": office_json(w, j),
        "watch": watch(w, j),
        "reports": reports(w, at),
        "waiting": waiting(w),
        "open": open_cases(w, j, head),
        "known": known(w),
        "limits": limits(w, j),
        "past": past(w, at),
        "record": record(w, j, head),
        "periods": periods(w),
        "rules": book_rules,
        "runs": how_it_runs(w),
        "coming": coming(w),
        "progress": progress::view(w, j),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w_name(g: &Game, c: usize) -> String {
        g.w().unwrap().coaches[c].name.clone()
    }

    fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
        match g.call(cmd, &args) {
            Ok(v) => v,
            Err(e) => panic!("{cmd}: {e}"),
        }
    }

    #[test]
    fn how_often_reads_in_words() {
        assert_eq!(often(0.9), "Nearly all");
        assert_eq!(often(0.65), "Most");
        assert_eq!(often(0.5), "About half");
        assert_eq!(often(0.3), "About 1 in 3");
        assert_eq!(often(0.1), "About 1 in 10");
        assert_eq!(often(0.02), "Seldom");
    }

    /// The Compliance page on a small world: your office and its three
    /// backings (a change asks first), a slip your office reported, a break
    /// you did under your risks, and a hidden one nobody told you of
    /// nowhere on the page.
    #[test]
    fn the_compliance_page_shows_what_you_know_and_nothing_you_do_not() {
        let dir = std::env::temp_dir().join(format!("afm-compliance-screen-{}", std::process::id()));
        let mut g = Game::new(dir.clone());
        ok(&mut g, "build_world", json!({ "seed": 23, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
        let fresh = ok(&mut g, "save", json!({ "name": "fresh" }))["saved"].as_str().unwrap().to_string();
        let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
        let job = jobs["jobs"][0]["ref"].clone();
        ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
        let v = ok(&mut g, "compliance", json!({}));
        assert_eq!(v["head"], true);
        assert_eq!(
            v["office"]["people"].as_u64().unwrap() as usize,
            1 + v["office"]["staff"].as_array().unwrap().len()
        );
        assert_eq!(v["office"]["plans"].as_array().unwrap().len(), 3);
        assert_eq!(v["office"]["backing"], "standard");
        // Today's period is the first, each starts the day after the last
        // one ends, and the dead ones are there.
        let p = v["periods"].as_array().unwrap();
        assert_eq!(p[0]["now"], true, "{p:?}");
        assert!(p.windows(2).all(|x| x[0]["key"] != x[1]["key"]), "{p:?}");
        assert!(p.iter().any(|x| x["key"] == "dead") && p.iter().any(|x| x["key"] == "quiet"), "{p:?}");
        // The rules of the day: the ghost transfer's from February 2026.
        let names: Vec<&str> = v["rules"].as_array().unwrap().iter().filter_map(|r| r["name"].as_str()).collect();
        assert!(names.contains(&"Tampering") && names.contains(&"Evading the cap"), "{names:?}");

        // The progress rate: three bad years, the NCAA's ruling, and what it
        // costs, on its own tab and among what holds you.
        {
            use afm_engine::world::apr::{Notice, Team, Year};
            let w = g.wm().unwrap();
            let j = week::seat_program(w).unwrap();
            let y = w.today.year();
            let kept = w.apr.clone();
            w.apr.teams.resize_with(w.programs.len(), Team::default);
            w.apr.teams[j].years = (y - 5..y - 1)
                .map(|s| Year { season: s as i16, grades: (150, 170), back: (152, 168), ..Default::default() })
                .collect();
            w.apr.teams[j].notices = vec![Notice {
                season: y as i16,
                rate: 893,
                two: 893,
                years: 4,
                level: 1,
                ban: true,
                ..Default::default()
            }];
            w.programs[j].era.apr = vec![afm_engine::world::apr::Ruling { season: y, level: 1, ban: true, cut: 0 }];
            let v = ok(&mut g, "compliance", json!({}));
            let p = &v["progress"];
            assert_eq!((&p["line"], &p["last"]["rate"], &p["last"]["ban"]), (&json!(930), &json!(893), &json!(true)));
            assert_eq!(p["years"][0]["rate"], 893, "{p}");
            assert!(p["last"]["costs"].as_array().unwrap().len() == 2, "{p}");
            assert!(
                v["limits"].as_array().unwrap().iter().any(|l| l["what"].as_str().unwrap().contains("No postseason"))
            );
            let w = g.wm().unwrap();
            w.apr = kept;
            w.programs[j].era.apr.clear();
        }

        // Backing the office asks first, then changes it.
        assert!(g.call("compliance_back", &json!({ "backing": "full" })).is_err(), "it hires people: it asks");
        let v = ok(&mut g, "compliance_back", json!({ "backing": "full", "confirmed": true }));
        assert_eq!(v["office"]["backing"], "full");
        assert_eq!(v["office"]["people"], v["office"]["plans"][2]["people"]);

        {
            let w = g.wm().unwrap();
            let j = week::seat_program(w).unwrap();
            let at = Org::Program(j);
            w.infractions = Default::default();
            // A slip the office found and reported.
            let mut slip =
                inf::Act::new(w, R::ImpermissibleContact, at, Party::Coach(w.programs[j].head_coach.unwrap()));
            slip.willful = false;
            slip.what = vec!["called a recruit a day early".into()];
            let k = inf::act(w, slip);
            w.infractions.leads.push(Lead {
                act: k,
                day: w.today,
                channel: Channel::Office,
                teller: None,
                part: None,
                office: Some(Verdict::Reported),
            });
            // One you did, and one a man on your staff keeps to himself.
            let mut mine = inf::Act::new(w, R::Tampering, at, Party::You);
            mine.what = vec!["called a quarterback who isn't in the portal".into()];
            inf::act(w, mine);
            let mut quiet = inf::Act::new(w, R::RecruitInducement, at, Party::Booster(j));
            quiet.what = vec!["paid a kid nobody here knows about".into()];
            let q = inf::act(w, quiet) as usize;
            w.infractions.acts[q].knew.clear();
        }
        let v = ok(&mut g, "compliance", json!({}));
        assert_eq!(v["reports"].as_array().unwrap().len(), 1, "{}", v["reports"]);
        assert_eq!(v["reports"][0]["what"], "Called a recruit a day early");
        assert_eq!(v["reports"][0]["open"], true);
        assert_eq!(v["known"].as_array().unwrap().len(), 1, "{}", v["known"]);
        assert_eq!(v["known"][0]["yours"], true);
        assert!(!v.to_string().contains("nobody here knows about"), "a break nobody told you of stays off the page");

        // The case page (lane IS2): an NCAA case at the notice of
        // allegations over a coach's tampering a former player told of, and
        // one decided with its penalties.
        let (open_id, decided_id, coach) = {
            let w = g.wm().unwrap();
            let j = week::seat_program(w).unwrap();
            let at = Org::Program(j);
            let coach = w.programs[j].position_coaches.iter().flatten().copied().next().unwrap();
            let mut t = inf::Act::new(w, R::Tampering, at, Party::Coach(coach));
            t.what = vec!["called a corner at another school".into()];
            let a = inf::act(w, t);
            w.infractions.leads.push(Lead {
                act: a,
                day: w.today,
                channel: Channel::Knower,
                teller: None,
                part: None,
                office: None,
            });
            let mut c = Case::new(w, inf::Forum::Rules(Body::Ncaa), at, Channel::Knower);
            c.yours = true;
            c.steps = Some(Box::new(case::Steps {
                stage: Stage::Allegations,
                next: w.today.add(90),
                notice: Some(w.today),
                path: None,
                grade: None,
                class: None,
                factors: Vec::new(),
                charges: Vec::new(),
                probation: None,
                yours: None,
                appeal: None,
            }));
            let open_id = inf::open(w, c, &[a]);
            let mut b = inf::Act::new(w, R::ExtraBenefit, at, Party::Booster(j));
            b.what = vec!["paid a lineman's rent".into()];
            let b = inf::act(w, b);
            let mut d = Case::new(w, inf::Forum::Rules(Body::Ncaa), at, Channel::Press);
            d.how = "a story ran".into();
            d.ruling = "Two years of probation and a fine.".into();
            let until = w.today.add(730);
            let from = w.today.add(-10);
            let d = d.ruled(
                w,
                vec![
                    Penalty::Probation { until },
                    Penalty::Fine { dollars: 50_000.0, who: None },
                    Penalty::Calls { from, until: w.today.add(60) },
                    Penalty::ShowCause { coach, years: 2, until: w.year + 2, head: false },
                ],
            );
            let decided_id = inf::open(w, d, &[b]);
            (open_id, decided_id, coach)
        };
        let list = ok(&mut g, "compliance_case", json!({}));
        let rows = list["cases"].as_array().unwrap();
        assert_eq!(rows.len(), 2, "{list}");
        assert_eq!(rows[0]["id"], open_id, "open cases first");
        assert_eq!(rows[0]["state"], "open");
        let x = ok(&mut g, "compliance_case", json!({ "id": open_id }));
        assert_eq!(x["record"], true, "the notice opens the record");
        let al = x["allegations"]["rows"].as_array().unwrap();
        assert_eq!(al.len(), 1, "{x}");
        assert_eq!(al[0]["what"], "Called a corner at another school");
        assert!(al[0]["firm"]["word"].is_string(), "counsel's read before the path: {x}");
        let tl = x["timeline"].to_string();
        assert!(tl.contains("The notice of allegations") && tl.contains("It came out"), "{tl}");
        assert!(x["people"]["involved"].to_string().contains(&w_name(&g, coach)), "{}", x["people"]);
        assert_eq!(x["penalties"].as_array().unwrap().len(), 0);
        let y = ok(&mut g, "compliance_case", json!({ "id": decided_id }));
        assert_eq!(y["state"], "decided");
        let pens = y["penalties"].as_array().unwrap();
        assert_eq!(pens.len(), 4, "{y}");
        assert_eq!(pens[0]["state"], "now", "probation runs");
        assert!(pens.iter().all(|p| p["lands"].as_str().is_some_and(|t| !t.is_empty())), "each says where it lands");
        assert!(y["allegations"]["rows"][0]["firm"].is_null(), "a decided case has findings, not a read");
        // The Compliance page links to both.
        let v = ok(&mut g, "compliance", json!({}));
        assert_eq!(v["open"][0]["id"], open_id, "{}", v["open"]);
        // A case you would not know of is refused.
        assert!(g.call("compliance_case", &json!({ "id": 99_999 })).is_err());
        // The world's cases (lane IS3): the program's two and one at another
        // school, with one still in its investigation and a Level III letter
        // nowhere on the page.
        let (rival, mine) = {
            let w = g.wm().unwrap();
            let j = week::seat_program(w).unwrap();
            let r =
                (0..w.programs.len()).find(|&i| i != j && w.programs[i].division != w.programs[j].division).unwrap();
            let brief = |w: &World, p| crate::views::team_brief(w, crate::views::TeamRef::College(p));
            let at = Org::Program(r);
            let mut a = inf::Act::new(w, R::RecruitInducement, at, Party::Booster(r));
            a.what = vec!["paid a recruit's family".into()];
            let a = inf::act(w, a);
            let c = Case::new(w, inf::Forum::Rules(Body::Ncaa), at, Channel::Press)
                .ruled(w, vec![Penalty::Postseason { years: 1, until: w.dates.season }]);
            inf::open(w, c, &[a]);
            for (stage, what) in [(Stage::Investigation, "still being looked into"), (Stage::Decided, "a letter only")]
            {
                let mut a = inf::Act::new(w, R::ImpermissibleContact, at, Party::Booster(r));
                a.what = vec![what.into()];
                let a = inf::act(w, a);
                let mut c = Case::new(w, inf::Forum::Rules(Body::Ncaa), at, Channel::Office);
                c.steps = Some(Box::new(case::Steps {
                    stage,
                    next: w.today.add(30),
                    notice: None,
                    path: None,
                    grade: (stage == Stage::Decided).then_some(book::Grade::LevelIII),
                    class: None,
                    factors: Vec::new(),
                    charges: Vec::new(),
                    probation: None,
                    yours: None,
                    appeal: None,
                }));
                let c = if stage == Stage::Decided { c.ruled(w, Vec::new()) } else { c };
                inf::open(w, c, &[a]);
            }
            (brief(w, r), brief(w, j))
        };
        let x = ok(&mut g, "infractions_world", json!({ "level": "college", "division": "all" }));
        assert_eq!(x["total"], 2, "{x}");
        assert_eq!(x["open"].as_array().unwrap().len(), 1, "{}", x["open"]);
        assert!(x["open"][0]["how"].is_null() && x["open"][0]["page"] == true && x["open"][0]["mine"] == true, "{x}");
        let out = x.to_string();
        assert!(!out.contains("still being looked into") && !out.contains("a letter only"), "private: {out}");
        let of = |x: &Value, id: u32| x["rows"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap().clone();
        let own = of(&x, decided_id);
        assert!(own["mine"] == true && own["page"] == true && own["on"] == true, "{own}");
        assert_eq!(own["penalties"].as_array().unwrap().len(), 4, "{own}");
        assert!(own["penalties"].to_string().contains(&w_name(&g, coach)), "the coach by name: {own}");
        let other = x["rows"].as_array().unwrap().iter().find(|r| r["id"] != decided_id).unwrap();
        assert!(other["mine"] == false && other["page"] == false, "{other}");
        assert!(other["team"] == rival && other["team"] != mine, "{other}");
        // The years count every case, and each filter narrows them.
        let n: u64 = x["years"].as_array().unwrap().iter().map(|y| y["n"].as_u64().unwrap()).sum();
        assert_eq!(n, 2);
        let of_kind = ok(&mut g, "infractions_world", json!({ "division": "all", "penalty": "postseason" }));
        assert_eq!(of_kind["total"], 1, "{of_kind}");
        assert_eq!(of_kind["rows"][0]["mine"], false);
        let of_rule = ok(
            &mut g,
            "infractions_world",
            json!({ "division": "all", "rule": book::rule(R::RecruitInducement).name }),
        );
        assert_eq!(of_rule["total"], 1, "{of_rule}");
        let none = ok(&mut g, "infractions_world", json!({ "division": "all", "year": 1901 }));
        assert!(none["total"] == 0 && none["years"].as_array().unwrap().iter().any(|y| y["n"] != 0), "{none}");
        // Your own division is what the page opens on.
        let home = ok(&mut g, "infractions_world", json!({}));
        assert_eq!(home["total"], 1, "{home}");
        for level in ["nfl", "hs"] {
            let v = ok(&mut g, "infractions_world", json!({ "level": level }));
            assert!(v["level"] == level && v["open"].as_array().unwrap().is_empty(), "{v}");
        }
        let v = ok(&mut g, "compliance", json!({}));
        assert!(v["level"] == "college" && v["suspension"].as_array().unwrap().is_empty(), "{v}");

        // A compliance meeting opens its case, once you know of one.
        {
            let w = g.wm().unwrap();
            let mut s =
                afm_engine::world::folk::scene::Scene::new(Meet::Compliance, w.today, "The notice of allegations");
            (s.a, s.b) = (u64::from(open_id), yours::ALLEGATIONS);
            assert_eq!(case_page::of_scene(w, &s), Some(open_id));
            s.a = 99_999;
            assert_eq!(case_page::of_scene(w, &s), None);
            s.kind = Meet::OneOnOne;
            assert_eq!(case_page::of_scene(w, &s), None);
        }

        // A College Sports Commission matter: the deal from the day it asks,
        // who told and how firm it is with its finding, and out in the open
        // only before the arbiter.
        let id = {
            let w = g.wm().unwrap();
            let j = week::seat_program(w).unwrap();
            let at = Org::Program(j);
            let mut a = inf::Act::new(w, R::UnclearedDeal, at, Party::Collective(j));
            a.what = vec!["paid a guard on a deal NIL Go never cleared".into()];
            let a = inf::act(w, a);
            w.infractions.leads.push(Lead {
                act: a,
                day: w.today,
                channel: Channel::Knower,
                teller: Some(Party::Booster(j)),
                part: None,
                office: None,
            });
            let mut c = Case::new(w, inf::Forum::Rules(Body::Commission), at, Channel::Knower);
            c.yours = true;
            c.steps = w.infractions.cases[open_id as usize].steps.clone();
            inf::open(w, c, &[a])
        };
        let mut read = |stage: Stage, path: Option<case::Path>| {
            {
                let w = g.wm().unwrap();
                let s = w.infractions.cases[id as usize].steps.as_mut().unwrap();
                (s.stage, s.path) = (stage, path);
            }
            let x = ok(&mut g, "compliance_case", json!({ "id": id }));
            let world = ok(&mut g, "infractions_world", json!({ "level": "college", "division": "all" }));
            let out = world["open"].as_array().unwrap().iter().any(|o| o["id"] == id);
            (x, out)
        };
        let (x, out) = read(Stage::Investigation, None);
        let row = &x["allegations"]["rows"][0];
        assert_eq!(row["what"], "Paid a guard on a deal NIL Go never cleared", "{x}");
        assert!(row["firm"].is_null() && row["came"] == "Someone who knew told the Commission" && !out, "{x}");
        let (x, out) = read(Stage::Allegations, None);
        assert!(x["stands"] == "The Commission's finding is in" && !out, "{x}");
        assert!(x["allegations"]["rows"][0]["firm"]["note"].as_str().unwrap().contains("arbiter"), "{x}");
        assert!(!x.to_string().contains("notice of allegations"), "{x}");
        let (x, out) = read(Stage::Resolution, Some(case::Path::Arbiter));
        assert!(x["stands"] == "Before the neutral arbiter" && out, "{x}");
        // A high school seat and an NFL one, on the same world.
        for (level, job) in [("hs", json!({ "level": "hs" })), ("nfl", json!({ "level": "nfl" }))] {
            ok(&mut g, "load", json!({ "path": fresh }));
            let job = ok(&mut g, "jobs", job)["jobs"][0]["ref"].clone();
            let start = json!({ "name": "Test Coach", "age": 35, "background": "hs_coach", "job": job, "seed": 5 });
            ok(&mut g, "start_career", start);
            ok(&mut g, "holiday", json!({ "days": 3 }));
            suspended_at(&mut g, level);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The page at a high school or a club: the rules of its own body, a
    /// break you did, a hidden one nowhere, your suspension with the man who
    /// has your games, its case page, and Game day in his hands.
    fn suspended_at(g: &mut Game, level: &str) {
        let nfl = level == "nfl";
        let (case, back) = {
            let w = g.wm().unwrap();
            let at = inf::your_org(w).unwrap();
            assert!(matches!(at, Org::Club(_)) == nfl);
            w.infractions = Default::default();
            let (tampering, slip) =
                if nfl { (R::NflTampering, R::CapAndContracts) } else { (R::UndueInfluence, R::HsIneligiblePlayer) };
            let mut mine = inf::Act::new(w, tampering, at, Party::You);
            mine.what = vec!["talked to a man he shouldn't have".into()];
            inf::act(w, mine);
            let mut quiet = inf::Act::new(w, slip, at, Party::Gm(0));
            quiet.what = vec!["did what nobody here knows about".into()];
            let q = inf::act(w, quiet) as usize;
            w.infractions.acts[q].knew.clear();
            let mut a = inf::Act::new(w, tampering, at, Party::You);
            a.what = vec!["called him in the spring".into()];
            let a = inf::act(w, a);
            let body = if nfl { Body::League } else { Body::Association };
            let (from, until) = (w.today.add(-7), w.today.add(28));
            let x = Case::new(w, inf::Forum::Rules(body), at, Channel::Rival).ruled(
                w,
                vec![
                    Penalty::CoachOut { coach: Party::You, games: 4, until },
                    Penalty::Fine { dollars: 25_000.0, who: Some(Party::You) },
                ],
            );
            let case = inf::open(w, x, &[a]);
            let coach = makeup::your_coach(w).unwrap();
            w.infractions.held.coaches.push(inf::association::Out { coach, from, until, games: 4, case });
            (case, until)
        };
        let v = ok(g, "compliance", json!({}));
        assert_eq!(v["level"], level);
        let sit = &v["suspension"][0];
        assert!(sit["state"] == "now" && sit["case"] == case, "{sit}");
        assert_eq!(sit["what"], "You are suspended for 4 games");
        assert_eq!(sit["back"], short_text_year(back), "{sit}");
        assert!(sit["who"].as_str().is_some_and(|x| !x.is_empty() && !x.contains("Test Coach")), "{sit}");
        assert_eq!(v["known"].as_array().unwrap().len(), 1, "{}", v["known"]);
        assert!(!v.to_string().contains("nobody here knows about"), "a break nobody told you of stays off the page");
        assert!(!v.to_string().contains("NCAA"), "none of the college's words: {v}");
        assert!(v["rules"].as_array().unwrap().len() >= 3 && v["runs"].as_array().unwrap().len() >= 5, "{v}");
        assert!(v["office"].is_object() == nfl && v["penalties"].is_array() != nfl, "{v}");
        assert_eq!(v["past"][0]["id"], case, "{}", v["past"]);
        let x = ok(g, "compliance_case", json!({ "id": case }));
        assert_eq!(x["level"], level);
        assert_eq!(x["penalties"][0]["what"], "You are suspended 4 games");
        assert_eq!(x["penalties"][1]["lands"], "You pay it.");
        assert!(!x.to_string().contains("NCAA"), "{x}");
        let w = g.w().unwrap();
        assert!(sits::on_game(w, w.today).is_some() && sits::on_game(w, back).is_none());
    }
}
