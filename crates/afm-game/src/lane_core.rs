//! Lane commands: core (docs/final-build/plan.md). `call` answers the
//! commands this lane owns and returns None for any other.
//!
//! Lane 9 of the final build is the screens' core: the inbox and your desk
//! (10a-10i), Home (9a-9e), linking on every screen (L1-L8), the player
//! page (S1-S3), "my players" (S5), search across everything (S6), the big
//! tables (S8), news feeds, the coach and career pages, standings with
//! brackets, the history books and the big moments.
//!
//! `after_days` runs after the clock moves (Continue, a day, a holiday) to
//! file the morning's mail.

pub mod asking;
pub mod calm;
pub mod desk;
pub mod first_week;
pub mod for_you;
pub mod hero;
pub mod holiday;
pub mod journey;
pub mod levers;
pub mod life;
pub mod links;
pub mod mail;
pub mod moves;
pub mod needs;
pub mod pages;
pub mod people;
mod player_money;
pub(crate) mod prizes;
pub mod sky;
pub mod staff_note;
pub mod tables;
pub mod team_page;
pub mod team_page_hs;
pub mod textfind;

use afm_engine::calendar::Weekday;
use afm_engine::world::World;
use afm_engine::world::sandbox::Switch;
use serde_json::{Value, json};

use crate::{Game, Reply};

/// Files mail for the days the clock just ran, and on Mondays tells you
/// what your saved searches found. Every clock move ends here, at the stop
/// you then stand on (`desk::stand`).
pub fn after_days(w: &mut World) {
    file_days(w);
    // You stand here now: what the clock ran past goes in the recap (T4).
    desk::stand(w);
}

/// `after_days` at a stop you don't stand on: Next for you files each stop
/// it plays through as Continue would (a letter filed there can be a new
/// decision, lane T2), and you stand only where it stops, so the big
/// moments it ran past go into the recap (T4).
pub fn file_days(w: &mut World) {
    let before = w.career.as_ref().and_then(|c| c.desk.through);
    mail::after_days(w);
    crate::lane_stories::after_days(w);
    crate::lane_squadboards::after_days(w);
    crate::lane_handbook::after_days(w);
    if let Some(b) = before {
        let mut d = b.add(1);
        let mut monday = false;
        while d < w.today {
            monday |= d.weekday() == Weekday::Mon;
            d = d.add(1);
        }
        if monday {
            desk::watch_mail(w);
        }
        crate::lane_find::after_days(w, b);
    }
    // Your calm first month, once everyone has written: what asks nothing of
    // you is one note a day.
    staff_note::fold(w);
}

fn id_arg(args: &Value) -> Result<u64, String> {
    args.get("id")
        .and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
        .ok_or_else(|| "Missing id.".to_string())
}

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let home = game.home.clone();
    let Some(w) = game.world.as_mut() else {
        return matches!(
            cmd,
            "mail"
                | "talk_asking"
                | "letter"
                | "dashboard"
                | "profile"
                | "peek"
                | "find"
                | "leaders"
                | "finder"
                | "calendar_month"
        )
        .then(|| Err("No world is loaded.".to_string()));
    };
    let r: Reply = match cmd {
        // The inbox and the desk.
        "mail" => Ok(desk::list(w, args)),
        "talk_asking" => Ok(asking::page(w, args)),
        "talk_asking_hand" => asking::hand_small(w),
        "letter" => id_arg(args).and_then(|id| desk::open(w, id)),
        "mail_set" => desk::set(w, args),
        "mail_answer" => (|| {
            let id = id_arg(args)?;
            let k = args.get("pick").and_then(Value::as_u64).ok_or("Missing pick.")? as usize;
            mail::pick(w, id, k)?;
            desk::open(w, id)
        })(),
        "notes_all" => Ok(desk::notes(w)),
        "note_write" => desk::note_write(w, args),
        "note_edit" => desk::note_edit(w, args),
        "my_players" => Ok(desk::my_players(w)),
        "list_add" | "list_remove" => (|| {
            let id = id_arg(args)? as u32;
            if cmd == "list_add" {
                desk::list_add(w, id, 0);
            } else {
                desk::list_remove(w, id);
            }
            Ok(
                json!({ "listed": desk::is_listed(w, id), "count": w.career.as_ref().map_or(0, |c| c.desk.listed.len()) }),
            )
        })(),
        // Your own star rating of a player (Cain, 2026-12-13): half stars,
        // 1 to 20; a null clears it. Only you read it.
        "my_stars_set" => (|| {
            let id = id_arg(args)? as u32;
            crate::views::person_index(w, id).ok_or("That player is no longer in football.")?;
            let halves = match args.get("halves") {
                None | Some(Value::Null) => None,
                Some(v) => Some(
                    v.as_u64().and_then(|h| u8::try_from(h).ok()).ok_or("A rating is a whole number of half stars.")?,
                ),
            };
            w.set_my_stars(id, halves)?;
            Ok(json!({ "id": id, "my_stars": w.my_stars(id) }))
        })(),
        "watch_set" => desk::watch_set(w, args),
        // A player's one menu, the same on every page: his name and moves.
        "move_menu" => id_arg(args).map(|id| moves::menu(w, id as u32)),
        // The moves of a player, a coach or a team (minor bugs 62-64).
        "moves" => (|| {
            let kind = args.get("kind").and_then(Value::as_str).unwrap_or("player");
            Ok(json!(match kind {
                "coach" => moves::coach(w, id_arg(args)? as usize),
                "nfl" | "college" | "hs" | "other" | "team" =>
                    moves::team(w, crate::views::TeamRef::from_args(w, args)?),
                _ => moves::player(w, id_arg(args)? as u32),
            }))
        })(),
        // Injured reserve on your club (minor bug 73) and redshirts on your
        // college team (minor bug 77): your call.
        "ir_place" => id_arg(args)
            .and_then(|id| afm_engine::world::front_office::reserve::place(w, id as u32))
            .map(|t| json!({ "text": t })),
        "ir_back" => id_arg(args)
            .and_then(|id| afm_engine::world::front_office::reserve::activate(w, id as u32))
            .map(|t| json!({ "text": t })),
        "redshirt_set" => (|| {
            let on = args.get("on").and_then(Value::as_bool).unwrap_or(true);
            afm_engine::world::front_office::redshirt::set(w, id_arg(args)? as u32, on).map(|t| json!({ "text": t }))
        })(),
        "reveals" => Ok(desk::take_reveals(w)),
        "reveal_list" => Ok(desk::reveal_list(w)),
        "reveal_recap" => Ok(desk::recap(w)),
        "reveal_again" => {
            let at = |k: &str| args.get(k).and_then(Value::as_u64).map(|n| n as usize);
            Ok(desk::reveal_again(w, at("n"), at("recap")))
        }
        // The big tables.
        "leaders" => Ok(tables::leaders(w, args)),
        "finder" => Ok(tables::finder(w, args)),
        "table_csv" => tables::csv(w, &home, args),
        "export_text" => tables::export(
            &home,
            args.get("name").and_then(Value::as_str).unwrap_or("table"),
            args.get("text").and_then(Value::as_str).unwrap_or(""),
        ),
        // Pages.
        "dashboard" => {
            // One hold for the page's NIL and paid reads (the desks' own).
            let w: &World = w;
            let _kept = afm_engine::world::NilKept::screen(w);
            Ok(pages::dashboard(w))
        }
        // The date, your local hour and the weather over your town: the Rive scenes' feed.
        "sky" => Ok(sky::sky(w)),
        // The You page and Home's strip (coach life CS1): your readings,
        // your nights, your people; "go home tonight" is lane CL1's.
        "life_page" => Ok(life::page(w)),
        "home_tonight" => life::go_home(w),
        // What needs you: the whole open-decisions list.
        "needs" => Ok(json!({ "rows": needs::rows(w) })),
        // Takes one off it: a meeting handed on, the rest dismissed.
        "needs_dismiss" => needs::dismiss(w, args),
        // Where you are now (mentoring day lane CD3): the stop card's place,
        // who is around and the moments, drawn afresh when the date opens
        // the card again; `at` says which stop the clock stands at.
        "stop_here" => Ok(json!({
            "at": crate::views::stop_stamp(w),
            "here": crate::views::here_card(w),
            "caller": crate::lane_groundweek::on_line(w),
        })),
        // Yours this week (J23): hand a lever to your staff, or leave it.
        "lever_set" => levers::set(w, args),
        "profile" => id_arg(args).and_then(|id| pages::profile(w, id as u32)),
        "peek" => pages::peek(w, args),
        "find" => Ok(pages::find(w, args.get("q").and_then(Value::as_str).unwrap_or(""))),
        "compare" => Ok(pages::compare(w, args)),
        "history" => Ok(pages::history(w, args)),
        "brackets" => Ok(pages::brackets(w, args)),
        "calendar_month" => Ok(pages::calendar_month(w, args)),
        "feed" => Ok(pages::feed(w, args)),
        // Every trade of a season, a club's or the league's (Cain, 2027-01-02).
        "trade_history" => Ok(journey::history(w, args)),
        "coach_page" => id_arg(args).and_then(|id| pages::coach_page(w, id as usize)),
        "career_page" => Ok(pages::career_page(w)),
        "team_page" => crate::views::TeamRef::from_args(w, args).map(|t| pages::team_page(w, t)),
        "linked" => Ok(pages::linked(w, args)),
        // The no-fire override (Settings, a test switch; one of sandbox
        // mode's switches).
        "no_fire" => Ok(no_fire(w)),
        "no_fire_set" => {
            w.set_no_fire(args.get("on").and_then(Value::as_bool).unwrap_or(false));
            Ok(no_fire(w))
        }
        // Your first month in a college job (`folk::calm`): the switch in
        // Settings, and your answer to the page of the men who may leave.
        "calm" => Ok(calm::read(w)),
        "calm_set" => calm::set(w, args),
        "calm_leavers" => calm::leavers(w, args),
        // Sandbox mode (Settings, a test switch): on or off, one switch,
        // and the jump to a date.
        "sandbox" => Ok(sandbox(w)),
        "sandbox_set" => {
            if w.career.is_none() {
                Err("Start a career first.".into())
            } else {
                w.set_sandbox(args.get("on").and_then(Value::as_bool).unwrap_or(false));
                Ok(sandbox(w))
            }
        }
        "sandbox_switch" => {
            let key = args.get("key").and_then(Value::as_str).unwrap_or("");
            match Switch::from_key(key) {
                None => Err(format!("No sandbox switch called {key}.")),
                Some(_) if w.career.is_none() => Err("Start a career first.".into()),
                Some(s) => {
                    w.set_sandbox_switch(s, args.get("on").and_then(Value::as_bool).unwrap_or(false));
                    Ok(sandbox(w))
                }
            }
        }
        "sandbox_jump" => sandbox_jump(w, args),
        // The truth switch: the truth behind every read of the players a
        // screen shows (`truth.rs`), empty while it is down.
        "sandbox_truth" => Ok(crate::truth::many(w, args)),
        _ => return None,
    };
    Some(r)
}

/// Sandbox mode as Settings shows it: on or off, the day it first went on
/// (the career's mark), each switch by group with whether it is lifted,
/// and today's date for the jump.
fn sandbox(w: &World) -> Value {
    let b = w.career.as_ref().map(|k| &k.sandbox);
    let switches: Vec<Value> = Switch::ALL
        .iter()
        .map(|&s| {
            json!({
                "key": s.key(),
                "label": s.label(),
                "what": s.what(),
                "group": s.group(),
                "lifted": b.is_some_and(|b| b.picked(s)),
            })
        })
        .collect();
    json!({
        "career": b.is_some(),
        "on": b.is_some_and(|b| b.on),
        "since": b.and_then(|b| b.since).map(crate::views::date_text),
        "switches": switches,
        "truth_switch": w.truth_on(),
        "today": w.today.to_string(),
        "jump_max": JUMP_MAX,
    })
}

/// The longest jump, in days: two years.
const JUMP_MAX: i32 = 730;

/// Sandbox mode's jump to a date (`until`, "YYYY-MM-DD", or `days`): every
/// day plays as Continue plays it and your staff runs what you leave.
fn sandbox_jump(w: &mut World, args: &Value) -> Result<Value, String> {
    if !w.career.as_ref().is_some_and(|k| k.sandbox.on) {
        return Err("Turn sandbox mode on in Settings to jump ahead.".into());
    }
    let until = match (args.get("until").and_then(Value::as_str), args.get("days").and_then(Value::as_i64)) {
        (Some(s), _) => {
            let mut it = s.trim().splitn(3, '-').map(|x| x.parse::<u32>());
            match (it.next(), it.next(), it.next()) {
                (Some(Ok(y)), Some(Ok(m)), Some(Ok(d))) if (1..=12).contains(&m) && (1..=31).contains(&d) => {
                    afm_engine::calendar::Date::ymd(y as i32, m, d)
                }
                _ => return Err("Pick a day to jump to.".into()),
            }
        }
        (None, Some(n)) => w.today.add(n as i32),
        _ => return Err("Pick a day to jump to.".into()),
    };
    let days = until.0 - w.today.0;
    if days <= 0 {
        return Err("Pick a day after today.".into());
    }
    if days > JUMP_MAX {
        return Err(format!("Jump at most {} days (two years) at a time.", JUMP_MAX));
    }
    let (from, filed) = (w.now(), crate::views::desk_ids(w));
    w.jump_to(until);
    after_days(w);
    Ok(crate::views::stopped(w, from, &filed))
}

/// The no-fire override as Settings shows it: on or off, the day it was
/// first turned on (the career's mark) and each time it kept you in a job,
/// newest first.
fn no_fire(w: &World) -> Value {
    let k = w.career.as_ref();
    let spared: Vec<Value> = k.map_or(Vec::new(), |k| {
        k.spared
            .iter()
            .rev()
            .map(|(d, at, why)| {
                let why = afm_engine::world::pronoun::to_you(why);
                json!({ "date": crate::views::date_text(*d), "at": at, "why": why })
            })
            .collect()
    });
    json!({
        "career": k.is_some(),
        "on": k.is_some_and(|k| k.no_fire),
        "since": k.and_then(|k| k.no_fire_since).map(crate::views::date_text),
        "spared": spared,
    })
}
