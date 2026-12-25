//! A recruit's race (update 2, lane 7, board 8): each school's standing
//! with him week by week as your office followed it, your school against
//! the leader (a high school coach sees the leader's margin), the moments
//! that moved him, and the tug of war of his reasons against any school
//! after him.
//!
//! The standings come from the race log your office keeps
//! (`front_office::race`), which holds your staff's read of each week, never
//! his true interest; today's point is read the same way. His reasons are
//! the parts of what each school means to him
//! (`front_office::college::reasons`); how much each counts with whoever
//! decides for him is shown as a range on 1 to 5 read from his file, what
//! your talks showed of what pulls him (talk facts lane L7): the whole
//! range until something speaks to it. His ties are only the ones
//! anyone can see, and when he decides is a window your staff has heard,
//! never his own plan.

use afm_engine::calendar::Date;
use afm_engine::calendar::month_text;
use afm_engine::calendar::short_text;
use afm_engine::world::background::Decider;
use afm_engine::world::front_office::college::{self as desk, VisitKind, VisitState};
use afm_engine::world::front_office::{dollars, race};
use afm_engine::world::program::GradeCat;
use afm_engine::world::scouting::{dept, services};
use afm_engine::world::{Stage, Visit, World, eligibility, geo, key_normal, ncaa};
use serde_json::{Value, json};

use crate::Reply;
use crate::views::{self, TeamRef};

/// The reasons, in `front_office::college::reasons`' order.
const REASONS: [&str; 7] = [
    "Close to home",
    "Playing time",
    "NIL money",
    "Coaching and development",
    "Winning and the name",
    "Academics",
    "His ties and feel",
];

/// A school's name short enough for a button: its short name, the one
/// on its cap and crest ("BSU", "LOU").
fn short_name(name: &str) -> String {
    views::short_name(name, false)
}

/// Short names for the schools on one page, none shared: the usual
/// initials ("ASU"), then the first word's first four letters where two
/// schools would share them (Arizona State "ARIZ", Arkansas State "ARKA"),
/// then the full name.
fn unique_shorts(w: &World, ids: &[usize]) -> Vec<(usize, String)> {
    let mut left = ids.to_vec();
    left.sort_unstable();
    left.dedup();
    let four = |n: &str| {
        n.split_whitespace()
            .next()
            .unwrap_or(n)
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(4)
            .collect::<String>()
            .to_uppercase()
    };
    let mut done: Vec<(usize, String)> = Vec::new();
    for tier in 0..3 {
        let cand: Vec<String> = left
            .iter()
            .map(|&j| {
                let n = w.program_name(j);
                match tier {
                    0 => short_name(n),
                    1 => four(n),
                    _ => n.to_string(),
                }
            })
            .collect();
        let mut next = Vec::new();
        for (x, &j) in left.iter().enumerate() {
            let clash =
                cand.iter().enumerate().any(|(y, c)| y != x && *c == cand[x]) || done.iter().any(|d| d.1 == cand[x]);
            if clash && tier < 2 {
                next.push(j);
            } else {
                done.push((j, cand[x].clone()));
            }
        }
        left = next;
    }
    done
}

/// How much a reason counts with him: a high school coach knows his own
/// player (a range on 1 to 5 around the truth); a college staff reads it
/// from his file, what your talks showed of what pulls him (talk facts
/// lane L7, `lane_frontoffice::pulls::race_weights`).
fn weight_read(w: &World, i: usize, own: bool) -> Vec<[u8; 2]> {
    if !own {
        return crate::lane_frontoffice::pulls::race_weights(w, i);
    }
    let p = &w.people[i];
    // The six wants, and his ties and feel at his average want (the model
    // gives them no want of their own).
    let six = desk::reason_weights(w, i);
    let wts: Vec<f64> = six.iter().copied().chain([six.iter().sum::<f64>() / six.len() as f64]).collect();
    let top = wts.iter().copied().fold(0.01, f64::max);
    let half = 0.5;
    wts.iter()
        .enumerate()
        .map(|(k, &x)| {
            let truth = 1.0 + 4.0 * (x / top).clamp(0.0, 1.0);
            let centre = truth + 0.6 * half * key_normal(0x7A6E ^ k as u64, p.player.id as u64).clamp(-1.5, 1.5);
            let lo = (centre - half).round().clamp(1.0, 5.0) as u8;
            let hi = (centre + half).round().clamp(1.0, 5.0) as u8;
            [lo, hi.max(lo)]
        })
        .collect()
}

/// Players at his position on a program now with a season left after this
/// one: who would be ahead of him.
fn ahead_at(w: &World, progs: &[usize], i: usize) -> Vec<usize> {
    let pos = w.people[i].player.position;
    let mut n = vec![0usize; progs.len()];
    for p in &w.people {
        if p.stage != Stage::College || p.player.position != pos || p.college_seasons >= 4 {
            continue;
        }
        if let Some(k) = p.college.and_then(|c| progs.iter().position(|&x| x == c)) {
            n[k] += 1;
        }
    }
    n
}

/// His race: the page.
pub fn page(w: &World, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Which recruit?")? as u32;
    let i = views::person_index(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    let me = match views::mine(w) {
        Some(TeamRef::College(j)) => Some(j),
        _ => None,
    };
    // A high school coach's page; he reads closely only his own player.
    let seat_hs = matches!(views::mine(w), Some(TeamRef::HighSchool(_)));
    let rd = race::reader(w, i);
    let own = rd.own_player;
    // Who decides for him and how he feels about a school's ties: known to
    // his own coach, or once your staff has been in touch (as on Find
    // recruits' "Who decides").
    let known = own || super::staff::contacted(w, id);
    let log = race::of(w, id);
    let today = w.today;
    // Every school in his weeks, with its line (None where it wasn't in his top).
    let weeks: Vec<&race::RaceWeek> = log.map(|l| l.weeks.iter().collect()).unwrap_or_default();
    let mut progs: Vec<usize> = Vec::new();
    for wk in &weeks {
        for &(j, _) in &wk.schools {
            if !progs.contains(&(j as usize)) {
                progs.push(j as usize);
            }
        }
    }
    // Today's race too, so a school just in it shows.
    let now_race = desk::race_at(w, i);
    for &(j, _) in now_race.iter().take(race::SCHOOLS) {
        if !progs.contains(&j) {
            progs.push(j);
        }
    }
    if let Some(j) = me
        && now_race.iter().any(|r| r.0 == j)
        && !progs.contains(&j)
    {
        progs.push(j);
    }
    let base = log.map(|l| l.base).unwrap_or_else(|| now_race.first().map_or(0.0, |r| (r.1 - 0.10) as f32));
    // The log holds your staff's reads; today's is read the same way.
    let now_of = |j: usize| {
        now_race.iter().find(|r| r.0 == j).map(|r| race::read(rd, id, j, today, race::interest(base, r.1)) as i64)
    };
    let first = weeks.first().map_or(today, |x| x.date);
    let span = first.days_to(today).max(1);
    let mut schools: Vec<Value> = progs
        .iter()
        .map(|&j| {
            let mut pts: Vec<[i64; 2]> = weeks
                .iter()
                .filter_map(|wk| {
                    wk.schools.iter().find(|s| s.0 as usize == j).map(|s| [first.days_to(wk.date) as i64, s.1 as i64])
                })
                .collect();
            if let Some(v) = now_of(j)
                && weeks.last().is_none_or(|x| x.date < today)
            {
                pts.push([span as i64, v]);
            }
            let name = w.program_name(j).to_string();
            json!({
                "id": j, "team": views::team_brief(w, TeamRef::College(j)), "name": name, "short": short_name(&name),
                "me": Some(j) == me, "pts": pts, "now": now_of(j),
                "committed": p.cal.commit.is_some_and(|c| c.0 == j), "signed": p.cal.signed.is_some_and(|s| s.program == j),
            })
        })
        .collect();
    // Month marks from the first week to today.
    let mut months: Vec<Value> = Vec::new();
    let (y0, m0, _) = first.parts();
    let (mut y, mut m) = (y0, m0);
    loop {
        let d = Date::ymd(y, m, 1);
        if d > today {
            break;
        }
        if d >= first {
            months.push(json!({ "t": first.days_to(d), "label": short_text(d) }));
        }
        m += 1;
        if m > 12 {
            m = 1;
            y += 1;
        }
    }
    // The moments: dated steps in his recruitment since your office began
    // following him, each with what it did to that school's line.
    // A school's line just before a day, and the first week from it on.
    let before = |j: usize, d: Date| -> Option<i64> {
        weeks
            .iter()
            .rev()
            .filter(|wk| wk.date < d)
            .find_map(|wk| wk.schools.iter().find(|s| s.0 as usize == j))
            .map(|s| s.1 as i64)
    };
    let after = |j: usize, d: Date| -> Option<i64> {
        weeks
            .iter()
            .filter(|wk| wk.date >= d)
            .find_map(|wk| wk.schools.iter().find(|s| s.0 as usize == j))
            .map(|s| s.1 as i64)
            .or_else(|| if d <= today { now_of(j) } else { None })
    };
    let mut moments: Vec<(Date, String, Option<usize>, bool)> = Vec::new();
    let name = |j: usize| w.program_name(j).to_string();
    for v in &p.cal.visits {
        let what = match v.2 {
            Visit::Official => "Official visit to",
            Visit::Unofficial => "Unofficial visit to",
            Visit::Home => "Home visit from",
            Visit::DropIn => "A coach from",
        };
        let tail = if v.2 == Visit::DropIn { " watched him at school" } else { "" };
        moments.push((v.1, format!("{what} {}{tail}", name(v.0)), Some(v.0), v.1 > today));
    }
    for &(j, d) in &p.cal.early_offers {
        moments.push((d, format!("{} offers", name(j)), Some(j), false));
    }
    if let Some(c) = p.cal.commit {
        moments.push((c.1, format!("Commits to {}", name(c.0)), Some(c.0), false));
    }
    if let Some(s) = p.cal.signed {
        moments.push((s.date, format!("Signs with {}", name(s.program)), Some(s.program), false));
    }
    if let Some(j) = me {
        for t in w.front_office.college.talks.iter().filter(|t| t.id == id) {
            moments.push((t.date, format!("Your call: {}", t.answer), Some(j), false));
        }
        for v in
            w.front_office.college.visits.iter().filter(|v| v.id == id && v.state == VisitState::Set && v.date > today)
        {
            let what = match v.kind {
                VisitKind::Official => "His official visit to you",
                VisitKind::Unofficial => "His unofficial visit to you",
                VisitKind::Home => "Your home visit",
                VisitKind::DropIn => "Your drop-in at his school",
            };
            moments.push((v.date, what.to_string(), Some(j), true));
        }
    }
    moments.retain(|m| m.0 >= first.add(-7) || m.3);
    moments.sort_by_key(|m| m.0);
    moments.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    let mut moments: Vec<Value> = moments
        .iter()
        .rev()
        .take(8)
        .rev()
        .map(|(d, t, j, planned)| {
            let delta = match (j, planned) {
                (Some(j), false) => match (before(*j, *d), after(*j, d.add(1))) {
                    (Some(a), Some(b)) => Some(b - a),
                    _ => None,
                },
                _ => None,
            };
            json!({
                "t": first.days_to(*d), "date": views::date_text(*d), "text": t, "planned": planned,
                "school": j.map(|j| json!({ "id": j, "short": short_name(&name(j)), "me": Some(j) == me })), "delta": delta,
            })
        })
        .collect();
    // His reasons against each school in his race now (yours too, when
    // you're in it).
    let reads = weight_read(w, i, own);
    let mut cmp: Vec<usize> = now_race.iter().take(race::SCHOOLS).map(|r| r.0).collect();
    if let Some(j) = me
        && !cmp.contains(&j)
        && (progs.contains(&j) || now_race.iter().any(|r| r.0 == j))
    {
        cmp.push(j);
    }
    let parts: Vec<[(f64, f64); 7]> = cmp.iter().map(|&j| desk::reasons(w, i, j)).collect();
    let ahead = ahead_at(w, &cmp, i);
    let you_mi = |j: usize| {
        let pr = &w.programs[j];
        let home = match w.high_schools.get(p.hs) {
            Some(h) => geo::place(h.state, &h.town),
            None => geo::place(p.home_state, ""),
        };
        geo::miles_between(home, geo::campus(pr.state, &pr.city)).round()
    };
    // Your promise as he weighs it (with the collective's own deal in two
    // pots, B18; none but the scholarship without one while the board is
    // yours), else each school's usual offer.
    let nil_of = |j: usize| -> f64 { desk::weighed_offer(w, j, id) };
    let grade = |j: usize, g: GradeCat| w.programs[j].grades[g as usize];
    let reasons: Vec<Value> = REASONS
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let by: Vec<Value> = cmp
                .iter()
                .enumerate()
                .map(|(s, &j)| {
                    let fact = match k {
                        0 => home_words(w, i, j, known, you_mi(j)),
                        1 => format!("{} {}{} with a year left", ahead[s], p.player.position.name(), if ahead[s] == 1 { "" } else { "s" }),
                        2 if ncaa::nil_era(w.year) => format!("{} a year", dollars(nil_of(j))),
                        2 => "no NIL before 2021".to_string(),
                        3 => format!(
                            "pro pipeline {:.0}, coaches {:.0}",
                            grade(j, GradeCat::ProPipeline),
                            grade(j, GradeCat::CoachPrestige)
                        ),
                        4 => format!("{} name, title chances {:.0}", w.programs[j].division.name(), grade(j, GradeCat::TitleChances)),
                        5 => format!("academics {:.0}", grade(j, GradeCat::Academics)),
                        _ => ties_words(w, i, j),
                    };
                    // His ties and home score only the ones anyone can see
                    // (never his own feel for a school, nor the size of his
                    // stay-home lean).
                    let score = match k {
                        0 => home_score(w, i, j, known, parts[s][0].1),
                        6 => ties_score(w, i, j),
                        _ => parts[s][k].1,
                    };
                    json!({ "id": j, "score": (score * 100.0).round(), "fact": fact })
                })
                .collect();
            json!({ "k": k, "name": n, "weight": reads.get(k), "by": by, "move": move_words(k, seat_hs), "source": source_words(w, i, k, me, known) })
        })
        .collect();
    // Where it stands.
    // His decision: done (signed or committed), planned, or overdue.
    let decides = if let Some(s) = p.cal.signed {
        // A walk-on signs no letter: he takes a roster place.
        let when = match (s.walk_on, s.date.month()) {
            (true, _) => "a preferred walk-on place",
            (_, 12) => "in the early period",
            (_, 1..=4) => "in the regular period",
            _ => "after the signing periods",
        };
        let label = if s.walk_on { "He chose" } else { "He signed" };
        Some(
            json!({ "label": label, "date": views::date_text(s.date), "what": when, "t": first.days_to(s.date), "past": true }),
        )
    } else if let Some((_, d, _)) = p.cal.commit {
        Some(
            json!({ "label": "He committed", "date": views::date_text(d), "what": "not signed yet", "t": first.days_to(d), "past": true }),
        )
    } else {
        decides_read(w, i, own, known).map(|r| {
            if r.overdue {
                let late = format!("was expected by {}", r.when);
                return json!({ "label": "He decides", "date": "Still open", "what": late, "t": first.days_to(today), "past": true });
            }
            // A junior college man with a season left there can turn every
            // school down and go back for it.
            let back = p.college.filter(|_| p.stage == Stage::College && eligibility::juco_open(p));
            let what = match back {
                Some(c) => format!("{}, or back to {}", r.what, w.program_name(c)),
                None => r.what.to_string(),
            };
            json!({ "label": "He decides", "date": r.when, "what": what, "t": first.days_to(r.until), "past": false, "window": !r.exact })
        })
    };
    let next_visit = me
        .and_then(|j| {
            w.front_office
                .college
                .visits
                .iter()
                .filter(|v| v.id == id && v.state == VisitState::Set && v.date > today)
                .min_by_key(|v| v.date)
                .map(|v| (v.date, w.program_name(j).to_string()))
        })
        .or_else(|| {
            p.cal
                .visits
                .iter()
                .filter(|v| v.1 > today)
                .min_by_key(|v| v.1)
                .map(|v| (v.1, w.program_name(v.0).to_string()))
        });
    // Who decides: what he or his family told you, else as your staff knows
    // it once in touch (his own coach always knows).
    let told = if own { Some(desk::family_read(w, i).decider) } else { crate::lane_frontoffice::pulls::decider(w, i) };
    let decider = match told {
        None => "Not known yet",
        Some(Decider::Himself) => "Himself",
        Some(Decider::Parent) => "His parents",
        Some(Decider::Grandparent) => "His grandparents",
        Some(Decider::Handler) => "A trainer close to the family",
    };
    let reader = me.and_then(|j| dept::area_coach(w, j, p.home_state.min(50) as u8)).map(
        |c| json!({ "id": c, "name": w.coaches[c].name, "state": w.states.get(p.home_state).map(|s| s.code.clone()) }),
    );
    let stars = super::fields::rstars(p);
    // No two schools on the page under one short name.
    let ids: Vec<usize> = schools
        .iter()
        .chain(moments.iter().map(|m| &m["school"]))
        .filter_map(|v| v.get("id").and_then(Value::as_u64))
        .map(|j| j as usize)
        .collect();
    let shorts = unique_shorts(w, &ids);
    for v in schools.iter_mut().chain(moments.iter_mut().map(|m| &mut m["school"])) {
        if let Some(j) = v.get("id").and_then(Value::as_u64)
            && let Some(s) = shorts.iter().find(|s| s.0 == j as usize)
        {
            v["short"] = json!(s.1);
        }
    }
    Ok(json!({
        "id": id, "name": p.name, "pos": p.player.position.name(), "stars": stars, "class_of": p.class_of,
        "town": views::hometown(w, p), "seat": if seat_hs { "hs" } else { "college" },
        "me": me, "team": views::mine(w).map(|t| views::team_brief(w, t)),
        "followed": !weeks.is_empty(), "since": short_text(first), "span": span,
        "months": months, "schools": schools, "moments": moments, "reasons": reasons, "compare": cmp,
        "decides": decides, "listens": decider,
        // What pulls him, as his file reads it (talk facts lane L13): the
        // tracker under his reasons. A high school coach knows his own
        // player and has no file to read.
        "pulls": if me.is_some() && !own { crate::lane_frontoffice::pulls::section(w, i) } else { Value::Null },
        "next_visit": next_visit.map(|(d, n)| json!({ "date": views::date_text(d), "where": n })),
        "reader": reader,
        "committed": p.cal.commit.map(|c| w.program_name(c.0).to_string()),
        "signed": p.cal.signed.map(|s| w.program_name(s.program).to_string()),
        "walk_on": p.cal.signed.map_or(p.cal.commit.is_some_and(|c| c.2), |s| s.walk_on),
        "on_board": me.is_some() && w.front_office.college.board.iter().any(|t| t.id == id),
    }))
}

/// How much each of home's three pulls counts in the reason "Close to
/// home" (recruit weights lane RW6): the miles at the typical decider's home
/// want (0.152, `recruiting::TYPICAL_HOME_WANT`), his state at the typical
/// stay-home lean of a kid who has one (0.14) and the team he grew up with
/// at its lean (0.18), as shares of their sum. The real sizes are his own
/// and hidden (the lean is drawn per boy), so the screen reads the typical
/// size and his state and team only as facts; his home want already sits in
/// the reason's weight, which lane RW3 made scale all three. Proposed, not
/// confirmed.
const HOME_MILES: f64 = 0.32;
const HOME_STATE: f64 = 0.30;
const HOME_FAN: f64 = 0.38;

/// Whether the school is in his state, and whether he grew up a fan of it
/// (known only once your staff has talked with him).
fn home_ties(w: &World, i: usize, j: usize, known: bool) -> (bool, bool) {
    let p = &w.people[i];
    (w.programs[j].state == p.home_state, known && p.childhood_team.map(usize::from) == Some(j))
}

/// All of home at a school as a score from 0 to 1: how close it is (the
/// engine's `close`) and the two ties anyone can read, his state and, once
/// known, the team he grew up with.
fn home_score(w: &World, i: usize, j: usize, known: bool, close: f64) -> f64 {
    let (state, fan) = home_ties(w, i, j, known);
    HOME_MILES * close + if state { HOME_STATE } else { 0.0 } + if fan { HOME_FAN } else { 0.0 }
}

/// All of home at a school in one short line: the miles, then his state and
/// the team he grew up with where they hold.
fn home_words(w: &World, i: usize, j: usize, known: bool, miles: f64) -> String {
    let (state, fan) = home_ties(w, i, j, known);
    let mut s = format!("{miles:.0} {} from home", if miles.round_ties_even() == 1.0 { "mile" } else { "miles" });
    if state {
        s.push_str(", in his state");
    }
    if fan {
        s.push_str(", grew up a fan");
    }
    s
}

/// His ties to a school, in words: the ones anyone can see. Home's own
/// (his state, the team he grew up a fan of) read under "Close to home"
/// ([`home_words`]), so they are not counted twice.
fn ties_words(w: &World, i: usize, j: usize) -> String {
    let p = &w.people[i];
    let mut v: Vec<String> = Vec::new();
    if p.cal.signed.is_some_and(|s| s.program == j) {
        v.push("signed".into());
    } else if p.cal.commit.is_some_and(|c| c.0 == j) {
        v.push("committed".into());
    }
    if p.cal.visits.iter().any(|x| x.0 == j && x.2 == Visit::Official && x.1 <= w.today) {
        v.push("official visit".into());
    }
    if p.family().older_brother_at == Some(j) {
        v.push("his brother played there".into());
    }
    if w.programs[j].hs_pipeline.contains_key(&p.hs) {
        v.push("his school's pipeline".into());
    }
    if v.is_empty() { "nothing beyond the offer".into() } else { v.join(", ") }
}

/// His ties to a school as a score from 0 to 1, built only from what
/// `ties_words` names (proposed, not confirmed: 0.1 to start; signed is
/// 1; committed 0.35, an official visit taken 0.15, each unofficial 0.05 up
/// to two, a brother 0.15, his school's pipeline 0.1; his state and the team
/// he grew up with moved to [`home_score`]).
fn ties_score(w: &World, i: usize, j: usize) -> f64 {
    let p = &w.people[i];
    if p.cal.signed.is_some_and(|s| s.program == j) {
        return 1.0;
    }
    let past = |k: Visit| p.cal.visits.iter().filter(|x| x.0 == j && x.2 == k && x.1 <= w.today).count();
    let mut x = 0.1;
    if p.cal.commit.is_some_and(|c| c.0 == j) {
        x += 0.35;
    }
    if past(Visit::Official) > 0 {
        x += 0.15;
    }
    x += 0.05 * past(Visit::Unofficial).min(2) as f64;
    if p.family().older_brother_at == Some(j) {
        x += 0.15;
    }
    if w.programs[j].hs_pipeline.contains_key(&p.hs) {
        x += 0.1;
    }
    x.clamp(0.0, 1.0)
}

/// When he decides, as your staff has heard it.
struct DecidesRead {
    /// "Dec 2026", or the day itself once it's close and out.
    when: String,
    what: &'static str,
    /// The window's last day (the day itself when exact).
    until: Date,
    exact: bool,
    overdue: bool,
}

/// When he decides, as a read (R38): nothing until there's a signal (his
/// own coach, an announced top list, or your staff in touch with him);
/// then the period or the month his plan falls in; the day itself only
/// once his list is out (or he's your own player) and it's within 30 days.
/// Proposed, not confirmed.
fn decides_read(w: &World, i: usize, own: bool, known: bool) -> Option<DecidesRead> {
    let p = &w.people[i];
    let listed = w.scouting.rankings.tops.iter().any(|t| t.id == p.player.id);
    if !(own || listed || known) {
        return None;
    }
    let d = services::decision_day(w, i)?;
    let today = w.today;
    let (y, m, _) = d.parts();
    let month_end = if m == 12 { Date::ymd(y + 1, 1, 1).add(-1) } else { Date::ymd(y, m + 1, 1).add(-1) };
    use afm_engine::calendar::anchors::{early_signing, signing_day};
    let season = services::signing_season(w, p);
    let february = signing_day(season);
    let (what, until) = if early_signing(season) == Some(d) {
        // The early period runs three days from its Wednesday.
        ("the early signing period", d.add(2))
    } else if d == february {
        ("signing day", month_end)
    } else if d > february {
        ("a late signing day", month_end)
    } else {
        ("a commitment", month_end)
    };
    let exact = (own || listed) && (0..=30).contains(&today.days_to(d));
    let when = if exact { views::date_text(d) } else { month_text(d) };
    Some(DecidesRead { when, what, until: if exact { d } else { until }, exact, overdue: until < today })
}

/// What could move a reason, in your staff's words.
fn move_words(k: usize, seat_hs: bool) -> &'static str {
    if seat_hs {
        return match k {
            0 => "Nothing: where he is from stays",
            1 => "Each staff's depth chart at his position",
            2 => "The collectives' numbers",
            3 => "Who coaches his position there",
            4 => "Their seasons",
            5 => "His grades and their programs",
            _ => "Visits, and who he trusts",
        };
    }
    match k {
        0 => "A home visit; where he is from stays",
        1 => "Show him your depth chart on a visit",
        2 => "Your NIL promise on his file",
        3 => "Your position coach's calls",
        4 => "Win your next big games",
        5 => "Your academic staff on an official visit",
        _ => "An official visit, and your calls",
    }
}

/// Where your staff learned it.
fn source_words(w: &World, i: usize, k: usize, me: Option<usize>, known: bool) -> Vec<String> {
    let p = &w.people[i];
    let mut v: Vec<String> = Vec::new();
    // The newest thing his file has on it (talk facts lane L7), else your
    // last call.
    if let Some(x) = me.and_then(|_| crate::lane_frontoffice::pulls::race_source(w, i, k)) {
        v.push(x);
    } else if let Some(t) = w.front_office.college.talks.iter().filter(|t| t.id == p.player.id).max_by_key(|t| t.date)
        && me.is_some()
    {
        v.push(format!("Your call, {}", views::date_text(t.date)));
    }
    match k {
        0 => v.push("His hometown".into()),
        2 if ncaa::nil_era(w.year) => v.push("The deal trackers".into()),
        5 => v.push("His transcript".into()),
        _ => {}
    }
    // Who he listens to is a source only once your staff knows it.
    let told = if known {
        crate::lane_frontoffice::pulls::decider(w, i).or(Some(desk::family_read(w, i).decider))
    } else {
        None
    };
    match told {
        Some(Decider::Parent) => v.push("His parents".into()),
        Some(Decider::Grandparent) => v.push("His grandparents".into()),
        Some(Decider::Handler) => v.push("His trainer".into()),
        _ => v.push("His high school coach".into()),
    }
    v.truncate(3);
    v
}
