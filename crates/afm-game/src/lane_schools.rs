//! A day at a college (NFL Ground, lane NF3, `docs/design/nfl-ground.md`,
//! section 5). The rules are the engine's (`scouting::schools`); here are the
//! commands the school screens call. A school goes by its number (`school`),
//! a day by its number (`day`, as every date here carries it), a stop by its
//! `key` and a man by his `id`:
//!
//! - `schools`: every school with a man on your lists for the coming draft:
//!   your standing there and what it rests on, how many you would come for,
//!   the ones you put on a list yourself first, and the days you could go;
//! - `school` `{school, day?}`: one school: who you can see and what is open
//!   about each, the day's stops with what each costs and tells and whether
//!   it is open to you, the clubs that have been and haven't, your days
//!   there and the names you came away with;
//! - `school_plan` `{school, day, stops?}` books a day or changes the one you
//!   had (no stops: the usual day); `school_cancel` `{day}`;
//! - `school_day`: the day you are on, or the next one planned: the stops
//!   made with what you heard, what is left of the day, and who asks what you
//!   skip;
//! - `school_stop` `{stop}`, `school_who` (who else signed in this morning),
//!   `school_leave`;
//! - `school_leads`: the men who jumped out at you or whom a coach brought
//!   up; `school_lead` `{id, do: "file" | "pool" | "drop", pool?}`.
//!
//! How it works: `docs/reference/how-it-works/scouting.md`, "A day at a
//! school".

use afm_engine::same::Same;
use std::collections::HashMap;

use afm_engine::calendar::{Date, date_text};
use afm_engine::world::folk::talks;
use afm_engine::world::scouting::film::words;
use afm_engine::world::scouting::readers::{self, Staff};
use afm_engine::world::scouting::schools::{self, Act, Day, Lead, Made, Standing, State, Stop};
use afm_engine::world::scouting::{self as sc, board, public};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use crate::lane_scouting::{brief_read, row};
use crate::views::{TeamRef, team_brief, team_line};
use crate::{Game, Reply};

/// How far ahead you can book, in days, and how many open days a screen
/// offers.
const AHEAD: i32 = 240;
const OFFERED: usize = 40;

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !matches!(
        cmd,
        "schools"
            | "school"
            | "school_plan"
            | "school_cancel"
            | "school_day"
            | "school_stop"
            | "school_who"
            | "school_leave"
            | "school_leads"
            | "school_lead"
    ) {
        return None;
    }
    let Some(w) = game.world.as_mut() else { return Some(Err("No world is loaded.".into())) };
    Some(match cmd {
        "schools" => list(w),
        "school" => num(args, "school").and_then(|s| one(w, s as usize, day_of(args))),
        "school_day" => the_day(w),
        "school_who" => who(w),
        "school_leads" => leads(w),
        _ => act(w, cmd, args),
    })
}

/// A number the command needs, sent as a number or as text.
fn num(args: &Value, key: &str) -> Result<u32, String> {
    let v = args.get(key).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    v.map(|x| x as u32).ok_or_else(|| format!("Missing {key}."))
}

fn day_of(args: &Value) -> Option<Date> {
    num(args, "day").ok().map(|d| Date(d as i32))
}

fn act(w: &mut World, cmd: &str, args: &Value) -> Reply {
    let day = || day_of(args).ok_or("Missing day.");
    let text = match cmd {
        "school_plan" => {
            let (s, d) = (num(args, "school")? as usize, day()?);
            let stops = match args.get("stops").and_then(Value::as_array) {
                Some(v) => v
                    .iter()
                    .map(|x| x.as_str().and_then(Stop::from_key).ok_or("Unknown stop."))
                    .collect::<Result<Vec<_>, _>>()?,
                None => Vec::new(),
            };
            schools::plan(w, s, d, &stops)?;
            format!("You're at {} on {}.", w.program_name(s), date_text(d))
        }
        "school_cancel" => {
            let d = day()?;
            schools::cancel(w, d)?;
            format!("You stay home on {}.", date_text(d))
        }
        "school_stop" => {
            let s = args.get("stop").and_then(Value::as_str).and_then(Stop::from_key).ok_or("Unknown stop.")?;
            let made = schools::stop(w, s)?;
            return Ok(json!({ "made": made_json(w, &made), "day": the_day(w)? }));
        }
        "school_leave" => {
            let name = schools::today(w).map(|d| w.program_name(d.school as usize).to_string());
            schools::leave(w)?;
            format!("You leave {}.", name.unwrap_or_default())
        }
        _ => {
            let id = num(args, "id")?;
            let what = match args.get("do").and_then(Value::as_str) {
                Some("file") => Act::File,
                Some("pool") => Act::Pool,
                Some("drop") => Act::LetGo,
                _ => return Err("Missing do.".into()),
            };
            let pool = args.get("pool").filter(|v| !v.is_null()).map(|_| num(args, "pool")).transpose()?;
            schools::answer(w, id, what, pool)?
        }
    };
    Ok(json!({ "text": text }))
}

/// Where a school is, for the map: its campus, state and city, and its line.
fn place_json(w: &World, s: usize) -> Value {
    let (lat, lon) = afm_engine::world::ground::areas::campus(w, s);
    let p = &w.programs[s];
    json!({ "at": [lat, lon], "st": w.states[p.state].code, "city": p.city, "line": team_line(w, TeamRef::College(s)) })
}

fn date_json(d: Date) -> Value {
    json!({ "day": d.0, "date": date_text(d), "weekday": d.weekday().name() })
}

fn standing_json(s: &Standing) -> Value {
    json!({ "level": s.level.name(), "points": s.points.round(), "why": s.why })
}

/// The days you could go, the soonest first, and why today isn't one.
fn when(w: &World) -> (Vec<Date>, Option<String>) {
    let days = (0..AHEAD).map(|k| w.today.add(k)).filter(|&d| schools::free_on(w, d).is_ok()).take(OFFERED).collect();
    (days, schools::free_on(w, w.today).err())
}

fn list(w: &World) -> Reply {
    let t = schools::club(w)?;
    let ranks = board::published_ranks(w);
    let mut rows: Vec<(usize, usize, f32, Value)> = schools::targets(w, t)
        .into_iter()
        .map(|(s, men)| {
            let at = schools::standing(w, t, s);
            let id = |i: usize| w.people[i].player.id;
            let yours = men.iter().filter(|&&i| w.scouting.pools.has(id(i))).count();
            let ranked = men.iter().filter(|&&i| ranks.contains_key(&id(i))).count();
            let top: Vec<Value> = men
                .iter()
                .take(3)
                .map(|&i| {
                    let p = &w.people[i];
                    json!({ "id": id(i), "name": p.name, "pos": p.player.position.name(), "public": ranks.get(&id(i)).map(|r| r + 1) })
                })
                .collect();
            let points = at.points;
            let v = json!({
                "school": s, "team": team_brief(w, TeamRef::College(s)), "standing": standing_json(&at),
                "place": place_json(w, s), "men": men.len(), "ranked": ranked, "in_pools": yours, "top": top,
            });
            (yours, ranked, points, v)
        })
        .collect();
    rows.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)).then(b.2.same_cmp(&a.2)));
    let (days, why) = when(w);
    let booked: Vec<Value> =
        w.scouting.schools.days.iter().filter(|d| d.state == State::Planned).map(|d| brief(w, d)).collect();
    Ok(json!({
        "team": team_brief(w, TeamRef::Nfl(t)), "year": public::draft_year(w),
        "rows": rows.into_iter().map(|r| r.3).collect::<Vec<_>>(),
        "days": days.into_iter().map(date_json).collect::<Vec<_>>(), "why_not_today": why, "booked": booked,
        "hours": { "left": talks::hours_left(w), "week": talks::week_budget(w) },
    }))
}

fn brief(w: &World, d: &Day) -> Value {
    let state = match d.state {
        State::Planned => "planned",
        State::There => "there",
        State::Over => "over",
        State::Off => "off",
    };
    json!({
        "school": d.school, "team": team_brief(w, TeamRef::College(d.school as usize)), "when": date_json(d.date),
        "state": state, "why": d.why, "plan": d.plan.iter().map(|s| s.key()).collect::<Vec<_>>(),
        // The day's length in your week: the stops planned, or the usual day.
        "minutes": if d.plan.is_empty() { schools::DAY } else { d.plan.iter().map(|s| s.minutes()).sum() },
    })
}

fn stop_json(s: Stop) -> Value {
    json!({ "stop": s.key(), "name": s.name(), "minutes": s.minutes(), "tells": s.tells() })
}

/// The question your staff knows least about for his job, in its words.
fn question(w: &World, t: usize, i: usize) -> &'static str {
    let p = &w.people[i];
    let asks = words::asks(p.player.position);
    let Some((_, _, f)) = readers::read(w, Staff::Club(t), p.player.id) else {
        return asks.first().map_or("", |a| a.text);
    };
    let wide =
        |a: &words::Ask| a.attrs.iter().map(|x| f.attrs[x.index()].sd).sum::<f64>() / a.attrs.len().max(1) as f64;
    let mut best: Option<(f64, &'static str)> = None;
    for a in asks {
        let sd = wide(a);
        if best.is_none_or(|b| sd > b.0 + 1e-9) {
            best = Some((sd, a.text));
        }
    }
    best.map_or("", |b| b.1)
}

fn one(w: &World, s: usize, day: Option<Date>) -> Reply {
    let t = schools::club(w)?;
    if s >= w.programs.len() {
        return Err("No such school.".into());
    }
    let ranks = board::published_ranks(w);
    let men: Vec<Value> = schools::targets(w, t)
        .remove(&s)
        .unwrap_or_default()
        .into_iter()
        .map(|i| {
            let id = w.people[i].player.id;
            let mut r = row(w, i);
            r["read"] = brief_read(w, Staff::Club(t), id);
            r["public"] = json!(ranks.get(&id).map(|x| x + 1));
            r["question"] = json!(question(w, t, i));
            r["declared"] = json!(w.people[i].stage == Stage::Declared);
            r["tape_only"] = json!(!public::may_speak(w, i));
            r["pools"] = json!(w.scouting.pools.with(id).map(|p| p.name.clone()).collect::<Vec<_>>());
            r
        })
        .collect();
    let at = schools::standing(w, t, s);
    let (days, why) = when(w);
    let day = day.or(days.first().copied()).unwrap_or(w.today);
    let stops: Vec<Value> = schools::stops(w, t, s)
        .into_iter()
        .map(|x| {
            let mut v = stop_json(x);
            v["closed"] = json!(schools::opens(w, s, x, day, at.level).err());
            v
        })
        .collect();
    let from = Date::ymd(public::draft_year(w) - 1, 8, 1);
    let been = schools::signed_in(w, s, from, w.today);
    let not: Vec<Value> = (0..w.clubs.len())
        .filter(|&c| c != t && afm_engine::world::franchise::active(c, w.year) && !been.contains_key(&c))
        .map(|c| team_brief(w, TeamRef::Nfl(c)))
        .collect();
    let past: Vec<Value> = w
        .scouting
        .schools
        .days
        .iter()
        .filter(|d| d.school as usize == s)
        .map(|d| {
            let mut v = brief(w, d);
            v["made"] = json!(d.made.iter().map(|m| made_json(w, m)).collect::<Vec<_>>());
            v
        })
        .collect();
    let leads: Vec<Value> =
        w.scouting.schools.leads.iter().filter(|l| l.school as usize == s).map(|l| lead_json(w, l)).collect();
    Ok(json!({
        "school": s, "team": team_brief(w, TeamRef::College(s)), "standing": standing_json(&at),
        "place": place_json(w, s), "men": men,
        "on": date_json(day), "stops": stops, "minutes": schools::DAY,
        "days": days.into_iter().map(date_json).collect::<Vec<_>>(), "why_not_today": why,
        "been": been.keys().map(|&c| team_brief(w, TeamRef::Nfl(c))).collect::<Vec<_>>(), "not_been": not,
        "yours": past, "leads": leads,
    }))
}

fn made_json(w: &World, m: &Made) -> Value {
    let mut v = stop_json(m.stop);
    v["notes"] = json!(
        m.notes
            .iter()
            .map(|n| {
                let i = n.id.and_then(|id| sc::place(w, id));
                json!({
                    "id": n.id, "name": i.map(|i| &w.people[i].name),
                    "pos": i.map(|i| w.people[i].player.position.name()), "text": n.text, "warn": n.warn,
                })
            })
            .collect::<Vec<_>>()
    );
    v
}

/// The day you're on, or the next one planned, or the last one you had.
fn the_day(w: &World) -> Reply {
    let t = schools::club(w)?;
    let days = &w.scouting.schools.days;
    let d = schools::today(w)
        .or_else(|| days.iter().find(|d| d.state == State::Planned))
        .or_else(|| days.iter().rfind(|d| d.state == State::Over));
    let Some(d) = d else { return Ok(json!({ "none": true })) };
    let s = d.school as usize;
    let at = schools::standing(w, t, s);
    let left = schools::left(d);
    let made = |x: Stop| d.made.iter().any(|m| m.stop == x);
    let live = d.date == w.today && matches!(d.state, State::Planned | State::There);
    let stops: Vec<Value> = schools::stops(w, t, s)
        .into_iter()
        .filter(|&x| !made(x))
        .map(|x| {
            let mut v = stop_json(x);
            let closed = schools::opens(w, s, x, d.date, at.level).err();
            let closed =
                closed.or_else(|| (x.minutes() > left).then(|| "There isn't that much of the day left.".into()));
            v["closed"] = json!(closed);
            v["planned"] = json!(d.plan.contains(&x));
            v
        })
        .collect();
    let mut v = brief(w, d);
    v["live"] = json!(live);
    v["left"] = json!(left);
    v["hours"] = json!(afm_engine::world::folk::talks::hours_left(w));
    v["standing"] = standing_json(&at);
    v["made"] = json!(d.made.iter().map(|m| made_json(w, m)).collect::<Vec<_>>());
    v["stops"] = json!(stops);
    v["seen_by_press"] = json!(
        d.seen
            .iter()
            .filter_map(|&id| sc::place(w, id).map(|i| json!({ "id": id, "name": w.people[i].name })))
            .collect::<Vec<_>>()
    );
    v["skipped"] = schools::follows(w, d)
        .map_or(Value::Null, |(who, on, done)| json!({ "who": who, "when": date_json(on), "done": done }));
    let here: Vec<Value> = w
        .scouting
        .schools
        .leads
        .iter()
        .filter(|l| l.school == d.school && l.date == d.date)
        .map(|l| lead_json(w, l))
        .collect();
    v["leads"] = json!(here);
    Ok(v)
}

/// Who else signed in at the desk this morning.
fn who(w: &World) -> Reply {
    schools::club(w)?;
    let d = schools::today(w).ok_or("You're not at a school today.")?;
    let rows: Vec<Value> = schools::signed_in(w, d.school as usize, w.today, w.today)
        .into_iter()
        .map(|(t, men)| {
            let names: HashMap<u8, String> =
                men.iter().filter_map(|&k| w.clubs[t].scout(k).map(|s| (k, s.name.clone()))).collect();
            let names: Vec<&String> = men.iter().filter_map(|k| names.get(k)).collect();
            json!({ "team": team_brief(w, TeamRef::Nfl(t)), "scouts": names })
        })
        .collect();
    let text = match rows.len() {
        0 => "You're the only club here today.".to_string(),
        1 => "One other club signed in this morning. They saw your name too.".to_string(),
        n => format!("{n} other clubs signed in this morning. They saw your name too."),
    };
    Ok(json!({ "clubs": rows, "text": text }))
}

fn lead_json(w: &World, l: &Lead) -> Value {
    let i = sc::place(w, l.id);
    let mut v = i.map_or(json!({ "id": l.id, "name": "Out of football" }), |i| row(w, i));
    v["school_id"] = json!(l.school);
    v["when"] = date_json(l.date);
    v["by"] = match l.group {
        Some(g) => json!({ "name": l.by, "role": g.coach_title() }),
        None => Value::Null,
    };
    v["reason"] = json!(l.reason);
    v["done"] = json!(l.done.map(|a| match a {
        Act::File => "file",
        Act::Pool => "pool",
        Act::LetGo => "drop",
    }));
    v
}

fn leads(w: &World) -> Reply {
    schools::club(w)?;
    let rows: Vec<Value> = w.scouting.schools.leads.iter().rev().map(|l| lead_json(w, l)).collect();
    Ok(json!({ "rows": rows }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::calendar::Weekday;
    use afm_engine::world::DraftRead;
    use afm_engine::world::WorldOptions;
    use afm_engine::world::data::Division;
    use afm_engine::world::seat::{Job, You};

    fn you() -> You {
        let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
        serde_json::from_value(json!({
            "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
            "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
            "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
            "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
        }))
        .unwrap()
    }

    /// You at an NFL club on a Wednesday in late May, with six seniors of
    /// next spring's draft at one school, three of them in a pool of yours.
    fn club() -> (Game, usize, Vec<u32>) {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        w.start_career(&you(), Job::Nfl(0), 7);
        w.today = Date::ymd(w.year, 5, 20).on_or_after(Weekday::Wed);
        w.scouting.nfl_year.draft = w.year + 1;
        let school = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
        let mine = w.clubs[0].roster.clone();
        let men: Vec<usize> =
            (0..w.people.len()).filter(|i| w.people[*i].stage == Stage::Pro && !mine.contains(i)).take(6).collect();
        for &i in &men {
            let class_of = w.year + 1 - 4;
            let p = &mut w.people[i];
            p.stage = Stage::College;
            p.pro = None;
            p.class_of = class_of;
            p.college = Some(school);
            p.cal.draft_read = Some(DraftRead { grade: 65.0, score: 65.0, round: 3 });
        }
        let ids: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
        for c in &mut w.clubs {
            c.files.clear();
        }
        sc::pools::put(&mut w, None, &ids[..3]).unwrap();
        let home = std::env::temp_dir().join(format!("afm-schools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let mut g = Game::new(home);
        g.world = Some(w);
        (g, school, ids)
    }

    fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
        g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
    }

    #[test]
    fn a_day_goes_from_the_list_of_schools_to_what_you_heard() {
        let (mut g, school, ids) = club();
        let v = ok(&mut g, "schools", json!({}));
        let row = &v["rows"][0];
        assert_eq!((&row["school"], &row["men"], &row["in_pools"]), (&json!(school), &json!(3), &json!(3)));
        assert!(row["standing"]["level"].is_string() && !row["standing"]["why"].as_array().unwrap().is_empty());
        let today = g.world.as_ref().unwrap().today;
        assert_eq!(v["days"][0]["day"], json!(today.0), "a free Wednesday in May: {}", v["why_not_today"]);

        let v = ok(&mut g, "school", json!({ "school": school }));
        let men = v["men"].as_array().unwrap();
        assert_eq!(men.len(), 3);
        assert!(men.iter().all(|m| m["question"].as_str().is_some_and(|q| q.ends_with('?'))), "{men:?}");
        let stops = v["stops"].as_array().unwrap();
        let of = |k: &str| stops.iter().find(|s| s["stop"] == json!(k)).unwrap();
        assert_eq!((&of("film")["minutes"], &of("film")["closed"]), (&json!(180), &Value::Null));
        assert!(of("practice")["closed"].as_str().unwrap().contains("isn't practicing"));
        assert!(!v["not_been"].as_array().unwrap().is_empty(), "no club has been");

        let plan = json!({ "school": school, "day": today.0, "stops": ["film", "strength"] });
        assert!(ok(&mut g, "school_plan", plan)["text"].as_str().unwrap().starts_with("You're at"));
        let v = ok(&mut g, "school_day", json!({}));
        assert_eq!((&v["live"], &v["left"]), (&json!(true), &json!(360)));
        assert!(g.call("school_stop", &json!({ "stop": "practice" })).is_err());
        let v = ok(&mut g, "school_stop", json!({ "stop": "film" }));
        assert_eq!(v["made"]["notes"].as_array().unwrap().len(), 3);
        assert_eq!(v["day"]["left"], json!(180));
        assert_eq!(ok(&mut g, "school_who", json!({}))["clubs"], json!([]));
        ok(&mut g, "school_stop", json!({ "stop": "strength" }));
        assert!(ok(&mut g, "school_leave", json!({}))["text"].as_str().unwrap().starts_with("You leave"));
        let v = ok(&mut g, "school_day", json!({}));
        assert_eq!((&v["state"], &v["live"]), (&json!("over"), &json!(false)));
        assert_eq!(v["made"].as_array().unwrap().len(), 2);

        // A name you came away with, and what you do about him.
        let lead = Lead {
            id: ids[4],
            school: school as u16,
            date: today,
            by: String::new(),
            group: None,
            reason: "Plays fast.".into(),
            done: None,
        };
        g.world.as_mut().unwrap().scouting.schools.leads.push(lead);
        let v = ok(&mut g, "school_leads", json!({}));
        assert_eq!((&v["rows"][0]["id"], &v["rows"][0]["done"]), (&json!(ids[4]), &Value::Null));
        ok(&mut g, "school_lead", json!({ "id": ids[4], "do": "pool" }));
        assert!(g.world.as_ref().unwrap().scouting.pools.has(ids[4]));
        assert_eq!(ok(&mut g, "school_leads", json!({}))["rows"][0]["done"], json!("pool"));

        // A day you give up is gone.
        let next = today.add(1);
        ok(&mut g, "school_plan", json!({ "school": school, "day": next.0 }));
        ok(&mut g, "school_cancel", json!({ "day": next.0 }));
        assert!(g.call("school_cancel", &json!({ "day": next.0 })).is_err());
    }
}
