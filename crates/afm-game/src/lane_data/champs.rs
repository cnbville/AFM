//! History's new tabs (items 23-25): every winner of one award, the honor
//! teams by season, conference champions by year, and state champions by
//! state and class.

use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::data::Division;
use afm_engine::world::honor_teams as ht;
use afm_engine::world::hs_playoffs;
use serde_json::{Value, json};

use super::{division_arg, state_arg};
use crate::lane_core::prizes;
use crate::views::{self, TeamRef};

pub fn more(w: &World, args: &Value) -> Value {
    match args.get("tab").and_then(Value::as_str).unwrap_or("conferences") {
        "states" => states(w, args),
        "award" => award(w, args),
        "teams" => honor_teams(w, args),
        _ => conferences(w, args),
    }
}

fn coach(w: &World, c: Option<usize>) -> Value {
    c.and_then(|c| w.coaches.get(c).map(|x| json!({ "id": c, "name": x.name }))).unwrap_or(Value::Null)
}

/// Conference champions by year in a division (item 24). A title is filed
/// by that season's division and conference (programs move); a season
/// from an older file reads the program's now.
fn conferences(w: &World, args: &Value) -> Value {
    let d = division_arg(w, args);
    let mut rows: Vec<Value> = Vec::new();
    for p in &w.programs {
        for s in p.seasons.iter().filter(|s| s.conference_title && s.division.unwrap_or(p.division) == d) {
            let conf =
                s.conference_won.clone().or_else(|| s.conference.clone()).unwrap_or_else(|| p.conference.clone());
            rows.push(json!({
                "year": s.year,
                "conference": conf,
                "team": views::team_brief(w, TeamRef::College(p.id)),
                "record": format!("{}-{}", s.wins, s.losses),
                "national": s.national_title,
                "coach": coach(w, s.coach),
            }));
        }
    }
    rows.sort_by(|a, b| {
        b["year"].as_i64().cmp(&a["year"].as_i64()).then(a["conference"].as_str().cmp(&b["conference"].as_str()))
    });
    let mut confs: Vec<&str> = rows.iter().filter_map(|r| r["conference"].as_str()).collect();
    confs.sort_unstable();
    confs.dedup();
    let confs: Vec<String> = confs.into_iter().map(str::to_string).collect();
    json!({
        "tab": "conferences",
        "division": d.name(),
        "divisions": afm_engine::world::data::Division::ALL.iter().map(|d| d.name()).collect::<Vec<_>>(),
        "conferences": confs,
        "rows": rows,
    })
}

/// A state's champions by year and class (item 25). A title from before
/// lane L20 names the school's class now.
fn states(w: &World, args: &Value) -> Value {
    let s = state_arg(w, args);
    let code = w.states.get(s).map_or("", |x| x.code.as_str());
    let f = hs_playoffs::format(code);
    let mut rows: Vec<Value> = Vec::new();
    for h in w.high_schools.iter().filter(|h| h.state == s) {
        for x in h.seasons.iter().filter(|x| x.state_title) {
            let class =
                x.title.clone().or_else(|| f.class_label(h.classification).map(str::to_string)).unwrap_or_default();
            rows.push(json!({
                "year": x.year,
                "class": class,
                "team": views::team_brief(w, TeamRef::HighSchool(h.id)),
                "record": format!("{}-{}", x.wins, x.losses),
                "coach": coach(w, x.coach),
            }));
        }
    }
    rows.sort_by(|a, b| {
        b["year"].as_i64().cmp(&a["year"].as_i64()).then(a["class"].as_str().cmp(&b["class"].as_str()))
    });
    let mut classes: Vec<String> = rows.iter().filter_map(|r| r["class"].as_str().map(str::to_string)).collect();
    classes.sort();
    classes.dedup();
    json!({
        "tab": "states",
        "state": code,
        "states": w.states.iter().map(|x| x.code.as_str()).collect::<Vec<_>>(),
        "classes": classes,
        "rows": rows,
    })
}

/// One season's honor teams (final college pass, piece 27): a division's
/// All-America teams or a league's, first team first. A season from before
/// the teams were kept shows the first All-America team alone.
fn honor_teams(w: &World, args: &Value) -> Value {
    // Every team by season and vote: (division, not the nation's, league).
    type Vote = (Division, bool, String);
    struct Row {
        year: i32,
        vote: Vote,
        team: u8,
        spot: (usize, String),
        id: u32,
        name: String,
        program: Option<usize>,
    }
    let mut all: Vec<Row> = Vec::new();
    for (&id, h) in &w.stats.honors {
        for n in &h.named {
            let year = n.year as i32;
            let league = if n.nation {
                String::new()
            } else {
                ht::league_of(w, n.program as usize, year).unwrap_or("Conference").to_string()
            };
            all.push(Row {
                year,
                vote: (n.division, !n.nation, league),
                team: n.team,
                spot: if n.returner { (99, "Returner".into()) } else { (n.pos.index(), n.pos.name().into()) },
                id,
                name: h.name.clone(),
                program: Some(n.program as usize),
            });
        }
        for &(year, d) in h.all_america.iter().filter(|x| !h.named.iter().any(|n| n.nation && n.year as i32 == x.0)) {
            let line = w.stats.career(id).iter().rev().find(|r| r.year as i32 == year).map(|r| (r.pos, r.program));
            let pos = line.map(|l| l.0).or(h.pos);
            all.push(Row {
                year,
                vote: (d, false, String::new()),
                team: 1,
                spot: pos.map_or((98, String::new()), |p| (p.index(), p.name().into())),
                id,
                name: h.name.clone(),
                program: line.map(|l| l.1 as usize),
            });
        }
    }
    let mut years: Vec<i32> = all.iter().map(|r| r.year).collect();
    years.sort_unstable_by(|a, b| b.cmp(a));
    years.dedup();
    let asked = args.get("year").and_then(|y| y.as_i64().or_else(|| y.as_str()?.parse().ok()));
    let year = asked.map(|y| y as i32).filter(|y| years.contains(y)).or(years.first().copied()).unwrap_or(w.year);
    all.retain(|r| r.year == year);
    let mut votes: Vec<Vote> = all.iter().map(|r| r.vote.clone()).collect();
    votes.sort();
    votes.dedup();
    let key = |v: &Vote| format!("{}|{}", v.0.name(), v.2);
    let picked = args.get("vote").and_then(Value::as_str);
    let vote = votes.iter().find(|v| Some(key(v).as_str()) == picked).or(votes.first()).cloned();
    all.retain(|r| Some(&r.vote) == vote.as_ref());
    all.sort_by(|a, b| (a.team, &a.spot, &a.name, a.id).cmp(&(b.team, &b.spot, &b.name, b.id)));
    let rows: Vec<Value> = all
        .iter()
        .map(|r| {
            json!({
                "team_no": r.team, "side": upper_first(&format!("{} team", ht::team_word(r.team))), "pos": r.spot.1,
                "id": r.id, "name": r.name, "linked": views::person_index(w, r.id).is_some(),
                "team": r.program.map(|p| views::team_brief(w, TeamRef::College(p))),
            })
        })
        .collect();
    json!({
        "tab": "teams",
        "year": year,
        "years": years,
        "vote": vote.as_ref().map(key),
        "votes": votes.iter().map(|v| {
            let name = if v.1 { ht::league_team(&v.2) } else { "All-America".into() };
            json!({ "key": key(v), "name": format!("{} · {name}", v.0.name()) })
        }).collect::<Vec<_>>(),
        "rows": rows,
    })
}

/// Every winner of one award (item 23): college, high school and the NFL,
/// players and coaches. A league's or a state's award is one entry with the
/// league or state picked beside it.
fn award(w: &World, args: &Value) -> Value {
    let mut names: std::collections::BTreeSet<(&str, String)> = Default::default();
    for h in w.stats.honors.values() {
        names.extend(h.awards.iter().map(|(_, a)| ("College", a.to_string())));
    }
    names.extend(w.prizes.won.iter().map(|x| (prizes::level(x), prizes::kind(w, x))));
    names.extend(w.nfl_book.awards.iter().map(|a| ("NFL", a.1.to_string())));
    names.extend(w.nfl_book.coach_awards.iter().map(|a| ("NFL", a.1.clone())));
    let pick = args.get("award").and_then(Value::as_str);
    let level = args.get("award_level").and_then(Value::as_str);
    let (lv, name) = names
        .iter()
        .find(|(l, n)| Some(n.as_str()) == pick && level.is_none_or(|x| x == *l))
        .or(names.first())
        .cloned()
        .unwrap_or(("College", String::new()));
    let mut rows: Vec<Value> = Vec::new();
    if lv == "College" {
        for (id, h) in &w.stats.honors {
            for (y, _) in h.awards.iter().filter(|(_, a)| *a == name) {
                // His program that season, from the stat book.
                let team = w
                    .stats
                    .career(*id)
                    .iter()
                    .rev()
                    .find(|r| r.year as i32 == *y)
                    .map(|r| views::team_brief(w, TeamRef::College(r.program as usize)));
                rows.push(json!({
                    "year": y, "id": id, "name": h.name, "pos": h.pos.map(|p| p.name()),
                    "linked": views::person_index(w, *id).is_some(), "team": team,
                }));
            }
        }
    }
    // The leagues or states of this award, and the one picked: your own
    // first.
    let of: Vec<_> = w.prizes.won.iter().filter(|x| prizes::level(x) == lv && prizes::kind(w, x) == name).collect();
    let fields: std::collections::BTreeSet<String> = of.iter().filter_map(|x| prizes::field(w, x)).collect();
    let asked = args.get("field").and_then(Value::as_str);
    let mine = of.iter().rev().find(|x| !x.prize.national() && prizes::near(w, x)).and_then(|x| prizes::field(w, x));
    let field = fields.iter().find(|f| Some(f.as_str()) == asked).cloned().or(mine).or(fields.first().cloned());
    rows.extend(of.iter().filter(|x| prizes::field(w, x) == field).map(|x| prizes::row(w, x)));
    if lv == "NFL" {
        for a in w.nfl_book.awards.iter().filter(|a| a.1 == name) {
            rows.push(json!({
                "year": a.0, "id": a.2, "name": a.3,
                "pos": views::person_index(w, a.2).map(|k| w.people[k].player.position.name()),
                "linked": views::person_index(w, a.2).is_some(),
                "team": views::team_brief(w, TeamRef::Nfl(a.4)),
            }));
        }
        for a in w.nfl_book.coach_awards.iter().filter(|a| a.1 == name) {
            rows.push(json!({
                "year": a.0, "coach": true, "coachId": a.2, "name": a.3,
                "team": views::team_brief(w, TeamRef::Nfl(a.4)),
            }));
        }
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r["year"].as_i64().unwrap_or(0)));
    json!({
        "tab": "award",
        "award": name,
        "award_level": lv,
        "awards": names.iter().map(|(l, n)| json!({ "level": l, "name": n })).collect::<Vec<_>>(),
        "fields": fields,
        "field": field,
        "rows": rows,
    })
}
