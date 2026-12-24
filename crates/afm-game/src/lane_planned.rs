//! Planned moves (summer start, lane SS4): the cuts and releases you file
//! today for a day of their own, their list, and the switches on it. The
//! rules are the engine's (`front_office::planned`); this is the list, the
//! words each move menu offers, and the commands:
//!
//! - `planned`: the list, players and coaches;
//! - `plan_menu` `{id | coach}`: the days he can be planned for, and the
//!   plan he has;
//! - `plan_cut` `{id, when, date?, myself?}` and `plan_release` `{coach,
//!   when, date?}`: file one, or move the day of one he has (`when` is
//!   "regular", "season", "contract" or "date", with `date` as
//!   "2026-11-30");
//! - `plan_switch` `{id | coach, on}`: off, or on again;
//! - `plan_teller` `{id, myself}`: who tells the player;
//! - `plan_take_off` `{id | coach}`: off the list for good.
//!
//! How it works: `docs/reference/how-it-works/recruiting.md`, "Planned
//! cuts", and `staff-and-coaches.md`, "Planned releases".

use afm_engine::calendar::{Date, date_text};
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::counts;
use afm_engine::world::folk::{self, Team, facts};
use afm_engine::world::front_office::index_of;
use afm_engine::world::front_office::planned::{self, Plan, When, Who};
use serde_json::{Value, json};

use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    if !matches!(
        cmd,
        "planned" | "plan_menu" | "plan_cut" | "plan_release" | "plan_switch" | "plan_teller" | "plan_take_off"
    ) {
        return None;
    }
    let Some(w) = game.world.as_mut() else { return Some(Err("No world is loaded.".into())) };
    if cmd == "planned" {
        return Some(view(w));
    }
    if cmd == "plan_menu" {
        let none = || "Nothing can be planned for him.".to_string();
        return Some(who(args).and_then(|x| menu(w, x)).ok_or_else(none));
    }
    Some(act(w, cmd, args).map(|text| json!({ "text": text })))
}

fn act(w: &mut World, cmd: &str, args: &Value) -> Result<String, String> {
    let who = who(args).ok_or("Missing id or coach.")?;
    let flag = |k: &str| args.get(k).and_then(Value::as_bool);
    match cmd {
        "plan_cut" | "plan_release" => {
            if (cmd == "plan_cut") != matches!(who, Who::Player(_)) {
                return Err("Missing id or coach.".into());
            }
            planned::file(w, who, when(args)?, flag("myself"))
        }
        "plan_switch" => planned::set_on(w, who, flag("on").ok_or("Missing on.")?),
        "plan_teller" => match who {
            Who::Player(id) => planned::set_myself(w, id, flag("myself").ok_or("Missing myself.")?),
            Who::Coach(_) => Err("You let a coach go yourself.".into()),
        },
        _ => planned::take_off(w, who),
    }
}

/// Who a command is about: a player's `id` or a `coach`.
pub(crate) fn who(args: &Value) -> Option<Who> {
    let num = |k: &str| args.get(k).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    num("id").map(|x| Who::Player(x as u32)).or_else(|| num("coach").map(|x| Who::Coach(x as usize)))
}

/// The day a command picks.
pub(crate) fn when(args: &Value) -> Result<When, String> {
    let text = |k: &str| args.get(k).and_then(Value::as_str);
    match text("when") {
        Some("regular") => Ok(When::Regular),
        Some("season") => Ok(When::Season),
        Some("contract") => Ok(When::Contract),
        Some("date") => text("date").and_then(date).map(When::On).ok_or_else(|| "Pick a day.".into()),
        _ => Err("Pick when it lands.".into()),
    }
}

/// "2026-11-30" as a day the calendar has.
fn date(s: &str) -> Option<Date> {
    let mut it = s.trim().splitn(3, '-').map(|x| x.parse::<u32>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || y > 9999 {
        return None;
    }
    let x = Date::ymd(y as i32, m, d);
    // The 31st of a 30-day month would roll over into the next one.
    (x.to_string() == format!("{y:04}-{m:02}-{d:02}")).then_some(x)
}

fn when_key(x: When) -> &'static str {
    match x {
        When::Regular => "regular",
        When::Season => "season",
        When::Contract => "contract",
        When::On(_) => "date",
    }
}

/// The line's words on his move list: "Plan his cut", or "His planned cut"
/// once there is one; and why he can't be planned for today, if he can't.
pub(crate) fn line(w: &World, who: Who) -> (&'static str, Result<(), String>) {
    let has = planned::of(w, who).is_some();
    let words = match (who, has) {
        (Who::Player(_), false) => "Plan his cut",
        (Who::Player(_), true) => "His planned cut",
        (Who::Coach(_), false) => "Plan his release",
        (Who::Coach(_), true) => "His planned release",
    };
    (words, if has { Ok(()) } else { planned::preview(w, who, When::On(w.today.add(1))).map(|_| ()) })
}

/// What his move menu offers: the days he can be planned for, each with its
/// words, the span a date can be picked in, and the plan he has. None when
/// nothing can be planned for him.
pub(crate) fn menu(w: &World, who: Who) -> Option<Value> {
    let has = planned::of(w, who);
    let choices = planned::choices(w, who);
    let soon = w.today.add(1);
    if has.is_none() && choices.is_empty() && planned::preview(w, who, When::On(soon)).is_err() {
        return None;
    }
    let coach = matches!(who, Who::Coach(_));
    let opts: Vec<Value> = choices
        .into_iter()
        .map(|x| {
            let t = match x {
                When::Regular => "After our last regular-season game",
                When::Season if coach => "After our last game",
                When::Season => "After the season",
                When::Contract => "When his contract ends (nothing owed)",
                When::On(_) => "On a date",
            };
            json!({ "when": when_key(x), "t": t })
        })
        .collect();
    Some(json!({
        "choices": opts,
        "from": soon.to_string(),
        "to": w.today.add(planned::FARTHEST).to_string(),
        "plan": has.map(|p| row(w, p)),
    }))
}

/// One plan as a row, and as the note on his own page.
pub(crate) fn row(w: &World, p: &Plan) -> Value {
    let day = planned::day_of(w, p);
    let mut v = json!({
        "name": planned::name(w, p.who),
        "when": when_key(p.when),
        "when_words": planned::when_words(p),
        "day": day.date.map(date_text),
        "date": day.date.map(|d| d.to_string()),
        "in": day.date.map(|d| w.today.days_to(d)),
        "sure": day.sure,
        "words": planned::day_words(w, p),
        "on": p.on,
        "filed": date_text(p.filed),
        // The morning it lands: made at 5 PM.
        "today": p.today == Some(w.today),
    });
    match p.who {
        Who::Player(id) => {
            v["kind"] = json!("player");
            v["id"] = json!(id);
            v["myself"] = json!(p.myself);
            if let Some(i) = index_of(w, id) {
                v["pos"] = json!(w.people[i].player.position.name());
                v["cls"] = json!(crate::views::class_text(w, &w.people[i]));
                v["teller"] = json!(planned::teller(w, id));
            }
        }
        Who::Coach(c) => {
            v["kind"] = json!("coach");
            v["coach"] = json!(c);
            v["link"] = json!(folk::coach_link(w, c));
            // A graduate assistant or an analyst has a post, not a job.
            let role = match w.coaches.get(c).and_then(|x| x.junior_now()) {
                Some(j) => j.post.name().to_string(),
                None => facts::coach_role(w, c),
            };
            v["role"] = json!(upper_first(&role));
            let owed = planned::owed_then(w, p, c);
            v["owed"] = json!(if owed > 0.0 { afm_engine::numbers::money_said(owed) } else { "Nothing".to_string() });
        }
    }
    v["breaks"] = json!(planned::breaks(w, p.who));
    v
}

/// Your planned cuts by the player's id, for the status: every list of your
/// own players marks them.
pub(crate) fn cut_marks(w: &World) -> Value {
    let marks = planned::list(w).iter().filter_map(|p| match p.who {
        Who::Player(id) => Some((id.to_string(), json!({ "on": p.on, "words": planned::day_words(w, p) }))),
        Who::Coach(_) => None,
    });
    Value::Object(marks.collect())
}

/// Your program's places under the limit once its planned cuts land: "96
/// after 3 planned cuts, 9 open". None with no cut planned.
pub(crate) fn places(w: &World, j: usize) -> Option<String> {
    counts::places_used(w, j, w.college_year().unwrap_or(w.year)).after_planned()
}

fn view(w: &World) -> Reply {
    let team = Team::seat(w).ok_or("You need a team first.")?;
    let (mut players, mut coaches) = (Vec::new(), Vec::new());
    for p in planned::list(w) {
        match p.who {
            Who::Player(_) => players.push(row(w, p)),
            Who::Coach(_) => coaches.push(row(w, p)),
        }
    }
    // The places under the limit once the planned cuts land.
    let places = match team {
        Team::College(j) => places(w, j),
        _ => None,
    };
    Ok(json!({
        "level": match team {
            Team::Nfl(_) => "nfl",
            Team::College(_) => "college",
            Team::High(_) => "hs",
            Team::Other(_) => "other",
        },
        "players": players,
        "coaches": coaches,
        "places": places,
    }))
}
