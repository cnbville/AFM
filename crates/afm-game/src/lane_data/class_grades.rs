//! The desks' draft grades and the look-backs (lane DL10), for the Data
//! section's Draft and Recruiting pages:
//! - `draft_grades` (`year`): a draft's classes as each analyst desk graded
//!   them the day after, and, three years on, the re-grade on what the men
//!   became, with each club's best pick by the redraft and the steals; the
//!   desks' records (how often a weekend letter held);
//! - `class_regrade` (`year`, `division`): a recruiting class four years
//!   on, re-ranked by the services by what it became, against its place on
//!   signing day.
//!
//! Public facts only (`world::scouting::grades`).

use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::scouting::grades::{self, DraftGrades, SignedClass};
use afm_engine::world::scouting::public::DeskKind;
use serde_json::{Value, json};

use crate::views::{self, TeamRef};

fn person(w: &World, id: u32) -> Value {
    let name = afm_engine::world::marks::name_of(w, id).unwrap_or_else(|| "a former player".into());
    json!({ "id": id, "name": name, "linked": views::person_index(w, id).is_some() })
}

fn club(w: &World, t: u16) -> Value {
    if (t as usize) < w.nfl.len() { views::team_brief(w, TeamRef::Nfl(t as usize)) } else { Value::Null }
}

fn college(w: &World, p: u16) -> Value {
    if (p as usize) < w.programs.len() { views::team_brief(w, TeamRef::College(p as usize)) } else { Value::Null }
}

/// The year asked for among `years`, else the newest.
fn pick_year(args: &Value, years: &[i32], none: i32) -> i32 {
    views::newest_year(args.get("year").and_then(Value::as_i64).map(|y| y as i32), years.iter().copied(), none)
}

/// One draft's grades: the weekend's letters, and three years on the
/// re-grade.
pub fn draft_grades(w: &World, args: &Value) -> Value {
    let g = &w.scouting.grades;
    let mut years: Vec<i32> = g.drafts.iter().map(|d| d.year).collect();
    years.sort_unstable();
    let desks: Vec<Value> = w
        .scouting
        .desks
        .iter()
        .enumerate()
        .filter(|(_, d)| d.kind == DeskKind::Analyst && (d.active(w.year) || d.grade_record.0 > 0))
        .map(|(k, d)| {
            json!({ "k": k, "name": d.outlet, "graded": d.grade_record.0, "held": d.grade_record.1, "active": d.active(w.year) })
        })
        .collect();
    let regraded: Vec<Value> = g
        .drafts
        .iter()
        .rev()
        .filter(|d| d.regraded)
        .filter_map(|d| {
            let best = d.clubs.iter().find(|c| c.later_rank == Some(1))?;
            let worst_then =
                d.clubs.iter().filter_map(|c| c.weekend.map(|l| (l, c))).max_by_key(|x| (x.0, x.1.club))?;
            Some(json!({
                "year": d.year,
                "best": club(w, best.club),
                "best_then": best.weekend.map(grades::letter),
                "best_now": best.later.map(grades::letter),
                "lowest_then": club(w, worst_then.1.club),
                "lowest_then_letter": grades::letter(worst_then.0),
                "lowest_then_now": worst_then.1.later.map(grades::letter),
                "lowest_then_rank": worst_then.1.later_rank,
            }))
        })
        .collect();
    let Some(d) = (!years.is_empty())
        .then(|| pick_year(args, &years, w.year))
        .and_then(|y| g.drafts.iter().find(|d| d.year == y))
    else {
        return json!({
            "empty": "No draft has been graded yet: the desks grade every club's class the day after the draft.",
            "years": years, "desks": desks, "regraded": regraded,
        });
    };
    let mine = match views::mine(w) {
        Some(TeamRef::Nfl(t)) => Some(t as u16),
        _ => None,
    };
    json!({
        "year": d.year,
        "years": years,
        "regraded_year": d.regraded,
        "due": d.year + 3,
        "desk_names": desk_columns(w, d),
        "clubs": club_rows(w, d, mine),
        "steals": steals(w, d),
        "desks": desks,
        "regraded": regraded,
        "mine": mine.map(|t| club(w, t)),
    })
}

/// The desks that graded this draft, in their column order.
fn desk_columns(w: &World, d: &DraftGrades) -> Vec<Value> {
    let mut ks: Vec<u8> = d.clubs.iter().flat_map(|c| c.desks.iter().map(|x| x.0)).collect();
    ks.sort_unstable();
    ks.dedup();
    ks.iter().filter_map(|&k| w.scouting.desks.get(k as usize).map(|x| json!({ "k": k, "name": x.outlet }))).collect()
}

fn club_rows(w: &World, d: &DraftGrades, mine: Option<u16>) -> Vec<Value> {
    let mut rows: Vec<&grades::ClubGrade> = d.clubs.iter().collect();
    rows.sort_by_key(|c| (c.later_rank.or(c.weekend_rank).unwrap_or(u16::MAX), c.club));
    rows.iter()
        .map(|c| {
            let men: Vec<&grades::Man> = d.men.iter().filter(|m| m.club == c.club).collect();
            // His best pick by the redraft: the furthest up from his pick.
            let best = men
                .iter()
                .filter_map(|m| m.redraft.map(|r| (m.pick as i32 - r as i32, *m)))
                .max_by_key(|x| (x.0, -(x.1.pick as i32)))
                .map(|(_, m)| json!({ "player": person(w, m.id), "pick": m.pick, "redraft": m.redraft }));
            let first = men.first().map(|m| json!({ "player": person(w, m.id), "pick": m.pick }));
            json!({
                "club": club(w, c.club),
                "yours": Some(c.club) == mine,
                "picks": men.len(),
                "first": first,
                "desks": c.desks.iter().map(|&(k, l)| json!({ "k": k, "letter": grades::letter(l) })).collect::<Vec<_>>(),
                "weekend": c.weekend.map(grades::letter),
                "weekend_rank": c.weekend_rank,
                "later": c.later.map(grades::letter),
                "later_rank": c.later_rank,
                "best": best,
            })
        })
        .collect()
}

/// The redraft's steals: the men it moves furthest up from their pick.
fn steals(w: &World, d: &DraftGrades) -> Vec<Value> {
    let mut v: Vec<(i32, &grades::Man)> =
        d.men.iter().filter_map(|m| m.redraft.map(|r| (m.pick as i32 - r as i32, m))).filter(|x| x.0 > 0).collect();
    v.sort_by_key(|x| (-x.0, x.1.pick));
    v.iter()
        .take(10)
        .map(|(up, m)| {
            json!({ "player": person(w, m.id), "pick": m.pick, "redraft": m.redraft, "up": up, "club": club(w, m.club) })
        })
        .collect()
}

/// A recruiting class four years on.
pub fn class_regrade(w: &World, args: &Value) -> Value {
    let g = &w.scouting.grades;
    let mut years: Vec<i32> = g.classes.iter().filter(|c| c.reranked).map(|c| c.year).collect();
    years.sort_unstable();
    let open: Vec<i32> = g.classes.iter().filter(|c| !c.reranked).map(|c| c.year).collect();
    let Some(c) = (!years.is_empty())
        .then(|| pick_year(args, &years, w.year))
        .and_then(|y| g.classes.iter().find(|c| c.year == y))
    else {
        let next = open.iter().min().map(|y| y + 4);
        return json!({
            "empty": match next {
                Some(y) => format!("No class has been re-ranked yet: the services look back at a class four years on, the first after the {y} draft."),
                None => "No class has been re-ranked yet: the services look back at a class four years on.".to_string(),
            },
            "years": years,
        });
    };
    let mine = match views::mine(w) {
        Some(TeamRef::College(p)) => Some(p as u16),
        _ => None,
    };
    json!({ "year": c.year, "years": years, "programs": program_rows(w, c, mine), "finds": finds(w, c) })
}

fn program_rows(w: &World, c: &SignedClass, mine: Option<u16>) -> Vec<Value> {
    let mut rows: Vec<&grades::ProgramClass> = c.programs.iter().collect();
    rows.sort_by_key(|p| (p.later.unwrap_or(u16::MAX), p.program));
    rows.iter()
        .map(|p| {
            let best = p.men.iter().max_by(|a, b| a.worth.same_cmp(&b.worth).then(b.id.cmp(&a.id)));
            let stars = |n: u8| p.men.iter().filter(|s| s.stars == n).count();
            json!({
                "team": college(w, p.program),
                "yours": Some(p.program) == mine,
                "signees": p.men.len(),
                "blue": stars(5) + stars(4),
                "then": p.rank,
                "now": p.later,
                "move": p.later.map(|n| p.rank as i32 - n as i32),
                "best": best.filter(|s| s.worth > 0.0).map(|s| json!({ "player": person(w, s.id), "stars": s.stars })),
            })
        })
        .collect()
}

/// The class's finds: three stars or fewer, by what they became.
fn finds(w: &World, c: &SignedClass) -> Vec<Value> {
    let mut v: Vec<(f32, u16, &grades::Signee)> = c
        .programs
        .iter()
        .flat_map(|p| p.men.iter().filter(|s| s.stars <= 3 && s.worth > 0.0).map(move |s| (s.worth, p.program, s)))
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.2.id.cmp(&b.2.id)));
    v.iter()
        .take(10)
        .map(|(worth, j, s)| {
            json!({ "player": person(w, s.id), "stars": s.stars, "team": college(w, *j), "worth": (*worth * 10.0).round() / 10.0 })
        })
        .collect()
}
