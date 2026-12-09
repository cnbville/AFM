//! Ground's offseason campaign (lane G6): the commands the ground report
//! (board 8b, lane S8) and the campaign's own screens read
//! (`afm_engine::world::ground::campaign`). Words only: every rating is
//! your staff's read, chances are said in words, potential stays hidden.
//!
//! - `ground_campaign`: this spring's goals by slot (each with its reading,
//!   its verdict on the scale so far, how likely it looked when you picked
//!   it, bold, who knows), your AD's wishes, the guide (his three schools,
//!   the tools open), the spring's dates and whether today is a Monday
//!   meeting or media days.
//! - `ground_goals`: the list of 63 by group, each with who raises it, its
//!   classes and how likely it looks for your class today.
//! - `ground_goal_pick` {goal (number or key), n, of}: your own goal (the
//!   hunt is goal 44); `ground_goal_drop` {slot: yours, hunt};
//!   `ground_hunt` {on}; `ground_goal_tell` {slot} (your AD);
//!   `ground_goal_name` {slot} (media days).
//! - `ground_guide_go`, `ground_guide_off`.
//! - `ground_report` {year}: the verdict's report (the newest by default).

use afm_engine::world::World;
use afm_engine::world::ground::campaign::{self, Held, Slot, Stage, goals};
use afm_engine::world::ground::standing;
use serde_json::{Value, json};

use crate::views::{self, date_text};
use crate::{Game, Reply};
use afm_engine::calendar::{iso, when_words};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    Some(match cmd {
        "ground_campaign" => game.w().and_then(view),
        "ground_goals" => game.w().and_then(catalogue),
        "ground_goal_pick" => game.wm().and_then(|w| {
            let g = goal_arg(args.get("goal")).ok_or("Missing the goal.")?;
            let d = goals::def(g);
            let n = args.get("n").and_then(Value::as_u64).map_or(d.n, |x| x as u32);
            let of = args.get("of").and_then(Value::as_u64).map_or(0, |x| x as u32);
            let class = w.ground.campaign.class;
            let said = campaign::pick(w, goals::Aim { goal: g, n, of, class })?;
            said_view(w, said)
        }),
        "ground_goal_drop" => game.wm().and_then(|w| {
            let slot = slot_arg(args.get("slot")).ok_or("Missing the slot.")?;
            let said = campaign::drop(w, slot)?;
            said_view(w, said)
        }),
        "ground_hunt" => game.wm().and_then(|w| {
            let on = args.get("on").and_then(Value::as_bool).unwrap_or(true);
            let said = campaign::hunt(w, on)?;
            said_view(w, said)
        }),
        "ground_goal_tell" => game.wm().and_then(|w| {
            let slot = slot_arg(args.get("slot")).ok_or("Missing the slot.")?;
            let said = campaign::tell_ad(w, slot)?;
            said_view(w, said)
        }),
        "ground_goal_name" => game.wm().and_then(|w| {
            let slot = slot_arg(args.get("slot")).ok_or("Missing the slot.")?;
            let said = campaign::name_at_media_days(w, slot)?;
            said_view(w, said)
        }),
        "ground_guide_go" => game.wm().and_then(|w| {
            let said = campaign::guide_go(w)?;
            said_view(w, said)
        }),
        "ground_guide_off" => game.wm().and_then(|w| {
            let said = campaign::guide_off(w)?;
            said_view(w, said)
        }),
        "ground_report" => game.w().and_then(|w| {
            let year = args.get("year").and_then(Value::as_i64).map(|x| x as i32);
            report(w, year)
        }),
        _ => return None,
    })
}

fn goal_arg(v: Option<&Value>) -> Option<u8> {
    let v = v?;
    if let Some(n) = v.as_u64() {
        return (1..=63).contains(&n).then_some(n as u8);
    }
    let s = v.as_str()?;
    s.parse::<u8>().ok().filter(|n| (1..=63).contains(n)).or_else(|| goals::by_key(s).map(|d| d.id))
}

fn slot_arg(v: Option<&Value>) -> Option<Slot> {
    match v?.as_str()? {
        "needs" => Some(Slot::Needs),
        "ad" => Some(Slot::Ad),
        "yours" => Some(Slot::Yours),
        "hunt" => Some(Slot::Hunt),
        _ => None,
    }
}

fn said_view(w: &World, said: String) -> Reply {
    let mut v = view(w)?;
    v["said"] = json!(said);
    Ok(v)
}

fn held_row(w: &World, prog: usize, h: &Held, class: i32) -> Value {
    let r = goals::read(w, prog, &h.aim, class);
    let d = h.aim.def();
    let parts: Vec<f32> = h.parts.iter().filter_map(|p| p.result.or(p.pace)).collect();
    let share = if h.dropped.is_some() {
        0.0
    } else if d.classes > 1 {
        goals::share_over(&parts, d.classes).max(r.share / d.classes as f32)
    } else {
        r.share
    };
    json!({
        "slot": h.slot.key(),
        "slot_words": h.slot.words(),
        "goal": d.id,
        "key": d.key,
        "group": d.group.words(),
        "words": goals::words(w, &h.aim),
        "judged": d.judged,
        "reading": r.words,
        "waiting": r.waiting,
        "verdict": if r.waiting { "Waiting".to_string() } else { goals::Verdict::of(share).words().to_string() },
        "classes": d.classes,
        "later": d.later,
        "parts": h.parts.iter().map(|p| json!({
            "class": p.class,
            "pace": p.pace.map(|x| goals::Verdict::of(x).words()),
            "result": p.result.map(|x| goals::Verdict::of(x).words()),
            "words": p.words,
        })).collect::<Vec<_>>(),
        "likely": campaign::chance_words(h.likely),
        "bold": h.bold > 0.0,
        "by": h.by,
        "why": h.why,
        "told": { "staff": true, "ad": h.told.ad, "press": h.told.press },
        "set_on": date_text(h.set_on),
        "dropped": h.dropped.map(date_text),
        "settled": h.settled,
    })
}

fn view(w: &World) -> Reply {
    let prog = campaign::seat(w).ok_or("The campaign is for a college head coach.")?;
    let c = &w.ground.campaign;
    let y = w.today.year();
    let s = campaign::Spring::of(y);
    let verdict = campaign::verdict_day(w, prog, y);
    let class = c.class.max(campaign::class_now(w));
    let goals_now: Vec<Value> = c
        .goals
        .iter()
        .filter(|h| h.year == c.year || (h.open() && h.aim.classes().any(|x| x == class)))
        .map(|h| held_row(w, prog, h, if h.aim.classes().any(|x| x == class) { class } else { h.aim.class }))
        .collect();
    let past: Vec<Value> =
        c.goals.iter().filter(|h| h.year < c.year && !h.open()).map(|h| held_row(w, prog, h, h.aim.last())).collect();
    let wishes: Vec<Value> = c
        .wishes
        .iter()
        .map(|m| {
            json!({
                "words": goals::words(w, &m.aim),
                "why": m.why,
                "who": m.who,
                "reading": goals::read(w, prog, &m.aim, m.aim.class).words,
            })
        })
        .collect();
    let g = &c.guide;
    let schools: Vec<Value> =
        g.schools.iter().map(|&h| json!({ "id": h, "name": w.school_name(h as usize) })).collect();
    Ok(json!({
        "year": c.year,
        "class": class,
        "started": c.year == y,
        "goals": goals_now,
        "past": past,
        "wishes": wishes,
        "guide": {
            "on": g.on,
            "off": g.off,
            "door": g.door.map(date_text),
            "area": g.area.map(|a| afm_engine::world::ground::areas::area(a).name),
            "schools": schools,
            "went": g.went,
            "tools": campaign::TOOLS.iter().map(|t| json!({ "tool": t, "open": campaign::tool_open(w, t) })).collect::<Vec<_>>(),
        },
        "dates": {
            "signing_day": date_text(s.signing),
            "ad_talk": date_text(s.talk),
            "meeting": date_text(s.meeting),
            "media_days": [date_text(s.media.0), date_text(s.media.1)],
            "verdict": date_text(verdict),
        },
        "monday": w.today.weekday() == afm_engine::calendar::Weekday::Mon || w.today == s.meeting,
        "media_days": w.today >= s.media.0 && w.today <= s.media.1,
        "reports": c.reports.iter().map(|r| json!({ "year": r.year, "title": r.title })).collect::<Vec<_>>(),
    }))
}

fn catalogue(w: &World) -> Reply {
    campaign::seat(w).ok_or("The campaign is for a college head coach.")?;
    let rows: Vec<Value> = campaign::catalogue(w)
        .into_iter()
        .map(|(d, p)| {
            json!({
                "goal": d.id,
                "key": d.key,
                "group": d.group.words(),
                "name": d.name.replace("{n}", "N"),
                "n": d.n,
                "classes": d.classes,
                "later": d.later,
                "judged": d.judged,
                "raised_by": d.raised.iter().map(|r| r.words()).collect::<Vec<_>>(),
                "about": format!("{:?}", d.subj).to_lowercase(),
                "single": d.single,
                "likely": if p > 0.0 { Some(campaign::chance_words(p)) } else { None },
            })
        })
        .collect();
    Ok(json!({ "goals": rows }))
}

/// The page before your first report: the spring by name and where it
/// stands today (before the February meeting, running, or begun before you
/// were the head coach here).
fn waiting(w: &World, prog: usize) -> (String, String) {
    let today = w.today;
    let y = today.year();
    match campaign::stage(w) {
        Stage::Ahead => (
            format!("{} · starts at the February meeting", campaign::report::spring_title(w, prog, y)),
            format!(
                "Your goals are set at the February meeting, {}. The report comes at the verdict, the week before your first game.",
                when_words(campaign::Spring::of(y).meeting, today)
            ),
        ),
        Stage::Going => (
            format!("{} · still going", campaign::report::spring_title(w, prog, y)),
            format!("The report comes at the verdict, {}.", when_words(campaign::verdict_day(w, prog, y), today)),
        ),
        Stage::Missed => (
            "No spring of yours this year".to_string(),
            format!(
                "This year's spring began at the February meeting, before you were the head coach here, so it holds no goals of yours and gets no report. {} starts at the next one, {}.",
                campaign::report::spring_title(w, prog, y + 1),
                when_words(campaign::Spring::of(y + 1).meeting, today)
            ),
        ),
    }
}

fn report(w: &World, year: Option<i32>) -> Reply {
    // Not a college head coach: an answer (`none`), not a failure.
    let Some(prog) = campaign::seat(w) else {
        return Ok(json!({ "none": "The campaign is for a college head coach." }));
    };
    let c = &w.ground.campaign;
    // A page of events: it opens on its newest report.
    let y = views::newest_year(year, c.reports.iter().map(|r| r.year), w.today.year());
    let r = c.reports.iter().find(|r| r.year == y);
    let years: Vec<Value> = c.reports.iter().rev().map(|r| json!({ "year": r.year, "title": r.title })).collect();
    let Some(r) = r else {
        let (head, line) = waiting(w, prog);
        return Ok(json!({ "ready": false, "head": head, "line": line, "years": years }));
    };
    let mut v = serde_json::to_value(r).map_err(|e| e.to_string())?;
    v["ready"] = json!(true);
    v["date"] = json!(iso(r.date));
    v["years"] = json!(years);
    v["from"] = json!(iso(campaign::Spring::of(r.year).meeting));
    if let Some(gs) = v["goals"].as_array_mut() {
        for (g, line) in gs.iter_mut().zip(r.goals.iter()) {
            g["verdict"] = json!(line.verdict.words());
            g["slot"] = json!(line.slot.key());
            g["slot_words"] = json!(line.slot.words());
        }
    }
    // Your standing marks on the screen's 0 to 100 line: the points kept
    // with the report, or the level's floor for one saved before they were.
    if let Some(rows) = v["areas"].as_array_mut() {
        for (row, a) in rows.iter_mut().zip(r.areas.iter()) {
            if a.feb_pts == 0.0 && a.pts == 0.0 {
                let floor =
                    |name: &str| standing::Level::ALL.iter().find(|l| l.name() == name).map_or(0.0, |l| l.floor());
                row["feb_pts"] = json!(floor(&a.feb));
                row["pts"] = json!(floor(&a.aug));
            }
        }
    }
    // Each rival as a name and a count, each man of yours as a record.
    if let Some(rows) = v["outworked"].as_array_mut() {
        for (row, o) in rows.iter_mut().zip(r.outworked.iter()) {
            row["rival"] = match &o.rival {
                Some((name, n)) => json!({ "name": name, "n": n }),
                None => Value::Null,
            };
        }
    }
    v["men"] = json!(
        r.men
            .iter()
            .map(|(id, name, finds, blooms, big)| json!({ "id": id, "name": name, "finds": finds, "blooms": blooms, "big": big }))
            .collect::<Vec<_>>()
    );
    // The words the screen sets apart: the AD's line, the paper's, the miss
    // and the setback each split into who says it and what.
    v["ad_parts"] = split_quote(&r.ad);
    v["paper_parts"] = split_quote(r.paper.strip_prefix("The paper: ").unwrap_or(&r.paper));
    v["miss_parts"] = r.miss.as_deref().map_or(Value::Null, split_colon);
    v["setback_parts"] = r.setback.as_deref().map_or(Value::Null, split_colon);
    Ok(v)
}

/// `Name: "the line" and what follows` as who, the line and the rest.
fn split_quote(s: &str) -> Value {
    let (who, rest) = match s.split_once(": ") {
        Some((who, rest)) if !who.contains('"') => (who, rest),
        _ => ("", s),
    };
    let rest = rest.trim();
    if let Some(body) = rest.strip_prefix('"')
        && let Some(end) = body.rfind('"')
    {
        return json!({ "who": who, "line": &body[..end], "after": body[end + 1..].trim() });
    }
    json!({ "who": who, "line": rest, "after": "" })
}

/// `Head: what happened` as the head and the body.
fn split_colon(s: &str) -> Value {
    match s.split_once(": ") {
        Some((a, b)) => json!({ "head": a, "body": b }),
        None => json!({ "head": s, "body": "" }),
    }
}

#[cfg(test)]
mod tests {
    use afm_engine::calendar::date_text;
    use serde_json::json;

    use crate::Game;

    /// A small world's college head coach from his first January to the
    /// verdict: the AD's talk, the February meeting, a Monday pick, and a
    /// report that reads whole.
    #[test]
    fn a_first_spring_runs_from_the_meeting_to_the_report() {
        let dir = std::env::temp_dir().join(format!("afm-campaign-{}", std::process::id()));
        let mut g = Game::new(dir.clone());
        g.call("build_world", &json!({ "seed": 191, "history_years": 1, "scale": 0.03, "engine_from": 2026 })).unwrap();
        let job = g.call("jobs", &json!({ "level": "college" })).unwrap()["jobs"][0]["ref"].clone();
        g.call(
            "start_career",
            &json!({ "name": "Test Coach", "age": 46, "background": "college_assistant", "job": job, "seed": 9 }),
        )
        .unwrap();
        let w = g.wm().unwrap();
        if afm_engine::world::ground::campaign::seat(w).is_none() {
            println!("the first job isn't a head coach's: nothing to check");
            return;
        }
        let year = w.today.year();
        let s = afm_engine::world::ground::campaign::Spring::of(year);
        println!("start {}, door {}, meeting {}", date_text(w.today), date_text(s.door), date_text(s.meeting));
        // Before the meeting the page names the spring to come, not one
        // still going (sanity check, small bugs).
        if w.today < s.meeting {
            let r = g.call("ground_report", &json!({})).unwrap();
            assert_eq!(r["ready"], json!(false));
            assert_eq!(r["head"], json!("Your first spring · starts at the February meeting"), "{r}");
        }
        let w = g.wm().unwrap();
        // Through the meeting's day, then to the next Monday's meeting.
        while w.today <= s.meeting || w.today.weekday() != afm_engine::calendar::Weekday::Mon {
            w.advance_day();
        }
        println!("guide door {:?}", w.ground.campaign.guide.door.map(date_text));
        let r = g.call("ground_report", &json!({})).unwrap();
        assert_eq!(r["head"], json!("Your first spring · still going"), "{r}");
        assert!(r["line"].as_str().is_some_and(|l| l.starts_with("The report comes at the verdict, on ")), "{r}");
        let v = g.call("ground_campaign", &json!({})).unwrap();
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
        assert_eq!(v["year"], json!(year));
        let slots: Vec<&str> = v["goals"].as_array().unwrap().iter().filter_map(|h| h["slot"].as_str()).collect();
        assert!(slots.contains(&"needs") && slots.contains(&"ad") && slots.contains(&"yours"), "{slots:?}");
        let list = g.call("ground_goals", &json!({})).unwrap();
        assert_eq!(list["goals"].as_array().unwrap().len(), 63);
        // A Monday pick: five blue-chips is goal 5.
        let p = g.call("ground_goal_pick", &json!({ "goal": 5, "n": 2 })).unwrap();
        assert!(p["said"].as_str().unwrap().contains("blue"), "{}", p["said"]);
        g.call("ground_hunt", &json!({ "on": true })).unwrap();
        assert!(g.call("ground_goal_drop", &json!({ "slot": "ad" })).is_err());
        g.call("ground_goal_tell", &json!({ "slot": "yours" })).unwrap();
        let w = g.wm().unwrap();
        let prog = afm_engine::world::ground::campaign::seat(w).unwrap();
        let verdict = afm_engine::world::ground::campaign::verdict_day(w, prog, year);
        while w.today <= verdict {
            w.advance_day();
        }
        let r = g.call("ground_report", &json!({})).unwrap();
        let text = r.to_string();
        println!("{}", serde_json::to_string_pretty(&r).unwrap());
        assert_eq!(r["ready"], json!(true), "{text}");
        assert!(!text.contains("NaN") && !text.contains("{}"), "{text}");
        assert!(!r["goals"].as_array().unwrap().is_empty());
        // What the report screen draws (lane S8): the spring's years, the
        // dates, the marks on the 0 to 100 line, rivals and men as objects.
        assert_eq!(r["years"][0]["year"], json!(year));
        assert!(r["from"].is_string() && r["date"].is_string());
        for g in r["goals"].as_array().unwrap() {
            assert!(g["slot_words"].is_string() && g["verdict"].is_string());
        }
        for a in r["areas"].as_array().unwrap() {
            let (f, p) = (a["feb_pts"].as_f64().unwrap(), a["pts"].as_f64().unwrap());
            assert!((0.0..=100.0).contains(&f) && (0.0..=100.0).contains(&p), "{a}");
        }
        for o in r["outworked"].as_array().unwrap() {
            assert!(o["rival"].is_null() || o["rival"]["n"].is_u64(), "{o}");
        }
        assert!(r["men"].is_array());
        assert!(r["ad_parts"]["line"].as_str().is_some_and(|l| !l.is_empty()), "{}", r["ad_parts"]);
        assert!(r["paper_parts"].is_object());
        // A spring that began before you were the head coach here (a job
        // taken after March) holds nothing of yours: the page says so and
        // when yours starts, never "still going" in September.
        let w = g.wm().unwrap();
        w.ground.campaign = Default::default();
        let r = g.call("ground_report", &json!({})).unwrap();
        assert_eq!(r["head"], json!("No spring of yours this year"), "{r}");
        assert!(r["line"].as_str().is_some_and(|l| l.contains("Your first spring starts at the next one, on ")), "{r}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_reports_words_split_into_who_and_what() {
        let v = super::split_quote("Dana Hill: \"That's what I asked for.\" He trusts you a little more.");
        assert_eq!(v["who"], json!("Dana Hill"));
        assert_eq!(v["line"], json!("That's what I asked for."));
        assert_eq!(v["after"], json!("He trusts you a little more."));
        let p = super::split_quote("\"A class running 3rd in the conference.\"");
        assert_eq!(p["line"], json!("A class running 3rd in the conference."));
        let m = super::split_colon("Ty Reed (LB, Madison County) at Georgia Southern: signed. Nobody went.");
        assert_eq!(m["head"], json!("Ty Reed (LB, Madison County) at Georgia Southern"));
        assert_eq!(m["body"], json!("signed. Nobody went."));
    }
}
