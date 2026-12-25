//! The Compliance screen's Progress rate tab: where your program stands on
//! the NCAA's Academic Progress Rate (`afm_engine::world::apr`), who cost
//! it points and what the next ruling would bring. Every number here is one
//! the school's own office has.

use afm_engine::calendar::short_text_year;
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::apr::{self, Kept, Lost, Notice, Relief, Year};
use serde_json::{Value, json};

use crate::lane_core::links;

fn year(y: &Year) -> Value {
    json!({
        "year": apr::academic(i32::from(y.season)),
        "rate": y.rate(),
        "grades": [y.grades.0, y.grades.1],
        "back": [y.back.0, y.back.1],
        "lost": y.possible() - y.earned(),
    })
}

fn person(w: &World, l: &Lost) -> Value {
    let who = match (l.name.is_empty(), afm_engine::world::folk::person(w, l.id)) {
        (_, Some(i)) => links::player(l.id, &w.people[i].name),
        (false, None) => l.name.clone(),
        _ => "A former player".into(),
    };
    json!({
        "who": who,
        "when": format!("{} {}", upper_first(l.kind.name()), apr::academic(i32::from(l.season))),
        "sort": i32::from(l.season) * 2 + i32::from(l.kind == afm_engine::world::grades::TermKind::Spring),
        "why": l.why(),
        "points": l.points(),
    })
}

/// A ruling in words: what it takes, and why it takes no more.
fn ruling(n: &Notice) -> Value {
    json!({
        "season": n.season,
        "rate": n.rate,
        "two": n.two,
        "level": n.level,
        "ban": n.ban,
        "costs": apr::costs_words(n),
        "relief": (n.relief != Relief::None).then(|| n.relief.words()),
    })
}

/// Where your newest public rate stands in your conference.
fn standing(w: &World, j: usize) -> Value {
    let Some(mine) = apr::public_rate(w, j) else { return Value::Null };
    let me = &w.programs[j];
    let rates: Vec<u32> = (0..w.programs.len())
        .filter(|&k| w.programs[k].division == me.division && w.programs[k].conference == me.conference)
        .filter_map(|k| apr::public_rate(w, k))
        .collect();
    if rates.len() < 4 {
        return Value::Null;
    }
    let of = rates.len();
    json!({
        "rank": 1 + rates.iter().filter(|&&r| r > mine).count(),
        "tied": rates.iter().filter(|&&r| r == mine).count() > 1,
        "of": of,
        "average": rates.iter().sum::<u32>() / of as u32,
        "conference": w.conference_name(&me.conference),
    })
}

/// The penalties in force now or next, for "What holds you today".
pub(super) fn limits(w: &World, j: usize) -> Vec<Value> {
    w.programs[j]
        .era
        .apr
        .iter()
        .filter(|r| r.season >= w.year)
        .filter_map(|r| apr::notice(w, j, r.season))
        .flat_map(|n| {
            let until = format!("the {} season", n.season);
            apr::costs_words(n).into_iter().map(move |what| {
                json!({ "what": what, "until": until, "why": "For the players' grades: the Academic Progress Rate." })
            })
        })
        .collect()
}

pub(super) fn view(w: &World, j: usize) -> Value {
    if !apr::counts(w.programs[j].division) {
        return Value::Null;
    }
    let team = w.apr.teams.get(j);
    let running = apr::running(w, j);
    let mut lost: Vec<Value> =
        team.map(|t| t.lost.iter().rev().map(|l| person(w, l)).collect()).unwrap_or_default();
    // The terms still open: failed grades known before the term closes.
    for (y, rows) in &running {
        for (r, kind) in rows {
            let l = Lost {
                id: r.id,
                name: String::new(),
                season: y.season,
                kind: *kind,
                grades: r.eligible == Some(false) && r.kept != Kept::Graduated,
                kept: r.kept,
            };
            if !team.is_some_and(|t| t.lost.iter().any(|x| (x.id, x.season, x.kind) == (l.id, l.season, l.kind))) {
                lost.insert(0, person(w, &l));
            }
        }
    }
    let next = w.today.year() + i32::from(w.today >= apr::notice_day(w.today.year()));
    let last = team.and_then(|t| t.notices.last());
    json!({
        "line": apr::LINE,
        "last": last.map(ruling),
        "standing": standing(w, j),
        "next": apr::forecast(w, j).map(|(n, r)| json!({
            "four": n.four, "two": n.two, "years": n.years, "judged": n.judged, "ruling": ruling(&r),
        })),
        "ruled_on": short_text_year(apr::notice_day(next)),
        "served": next,
        "first": apr::first_ruling(w, j),
        "years": team.map(|t| t.years.iter().rev().map(year).collect::<Vec<_>>()).unwrap_or_default(),
        "running": running.iter().rev().map(|x| year(&x.0)).collect::<Vec<_>>(),
        "lost": lost,
        "past": team.map(|t| t.notices.iter().rev().filter(|n| !apr::costs_words(n).is_empty()).map(ruling).collect::<Vec<_>>()).unwrap_or_default(),
    })
}
