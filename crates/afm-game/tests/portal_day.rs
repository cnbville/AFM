//! The portal's opening day (sanity check J8): the office hour of a window's
//! first day stops the clock at a board; your men who asked to see you are
//! on it best first with your staff's read, six hours hold their talks, and
//! the three choices (see him today, hand it, let him go) move them; the
//! evening closes the day. Holiday mode passes it as it passes any moment
//! that isn't huge.

mod common;

use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World, ncaa, portal_day};
use afm_game::Game;
use afm_game::views::{self, TeamRef};
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// A college career on the seed-12 world with `n` of your players wanting
/// out, the takeover's meetings handed on and the clock on the day before
/// the window opens, with the ids of those `n`. On `pace` Full every man has
/// his own talk; on Calm they are one page (`folk::calm`).
///
/// The program is a middling FBS one with a full roster. A program still in
/// the playoff on the window's first day has its men held until its run ends
/// (T3, `recruiting::portal_open`): none of them asks to see you that day.
/// On this world the best known program, the job list's first, plays a
/// semifinal ten days after the window opens. Never a service academy:
/// nobody caps its roster, so it is the fullest of all, and a cadet in his
/// third year owes his service and can't leave (`ncaa::service_owed`).
fn career(tag: &str, n: usize, pace: &str) -> (Game, std::path::PathBuf, Vec<u32>) {
    let dir = std::env::temp_dir().join(format!("afm-portal-day-{tag}-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    // The middle third of FBS by name, the fullest roster there.
    let pick = {
        let w = world(&g);
        let mut fbs: Vec<usize> = (0..w.programs.len())
            .filter(|&j| w.programs[j].division == Division::FBS && w.programs[j].plays(w.year))
            .collect();
        fbs.sort_by(|&a, &b| w.programs[b].prestige.same_cmp(&w.programs[a].prestige).then(a.cmp(&b)));
        let third = fbs.len() / 3;
        fbs[third..2 * third]
            .iter()
            .copied()
            .filter(|&j| !ncaa::service_academy(&w.programs[j]))
            .max_by_key(|&j| (w.programs[j].roster.len(), std::cmp::Reverse(j)))
            .unwrap()
    };
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let all = jobs["jobs"].as_array().unwrap();
    let job =
        all.iter().find(|j| j["ref"]["id"] == json!(pick)).unwrap_or_else(|| panic!("no job at {pick}"))["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3, "pace": pace }));
    ok(&mut g, "continue", json!({ "staff": true }));
    let open = world(&g).dates.portal_open;
    let mut men = Vec::new();
    holiday_to(&mut g, open.add(-1));
    {
        let w = g.world.as_mut().unwrap();
        w.kept = Default::default();
        let today = w.today;
        let Some(TeamRef::College(pi)) = views::mine(w) else { panic!("a college seat") };
        // Out of the playoff by the window, or its men would be held.
        let left = w.college_fixtures(Some(pi)).into_iter().filter(|f| f.score.is_none() && !f.cancelled).count();
        assert_eq!(left, 0, "{} still plays: its men are held until its run ends", w.program_name(pi));
        for p in w.people.iter_mut() {
            let k = men.len();
            // Underclassmen: a man with no season left never asks to leave.
            if k < n
                && p.stage == Stage::College
                && p.college == Some(pi)
                && p.cal.portal.is_none()
                && p.college_seasons <= 2
                && p.cal.declare_plan != Some(true)
            {
                // Different men: a spread of stars and places so the board has an order.
                p.stars = (k % 5) as u8;
                // His lean is read from its dated factors every night: give him
                // one, so the day's sweep keeps him leaning.
                p.cal.lean_events.push((today, "wants more playing time", 3.0));
                p.cal.lean = 3.0;
                men.push(p.player.id);
            }
        }
        assert_eq!(men.len(), n, "enough players of yours");
    }
    (g, dir, men)
}

/// The draft live from your chair: your staff picks through the night, then
/// the rush on the last.
fn draft_through(g: &mut Game) {
    for _ in 0..400 {
        let room = ok(g, "draft_live", json!({}));
        if !room["live"].as_bool().unwrap_or(false) || room["waiting"] == json!(true) {
            return;
        }
        if room["rush"].as_bool().unwrap_or(false) {
            ok(g, "draft_rush", json!({ "confirmed": true }));
            return;
        }
        let cmd = if room["on_clock"].as_bool().unwrap_or(false) { "draft_auto" } else { "draft_go" };
        ok(g, cmd, json!({ "until": "yours", "confirmed": true }));
    }
    panic!("the draft didn't finish");
}

/// On holiday to the morning of `d`: a holiday comes back early for a huge
/// moment, so it goes again from there.
fn holiday_to(g: &mut Game, d: afm_engine::calendar::Date) {
    for _ in 0..200 {
        let today = g.world.as_ref().unwrap().today;
        if today >= d {
            return;
        }
        ok(g, "holiday", json!({ "days": today.days_to(d) }));
        draft_through(g);
    }
    panic!("the holiday never reached the day before the window");
}

/// Plays on with your staff holding whatever meeting rings, to the next stop
/// whose live moment is `what`; returns that stop.
fn play_to(g: &mut Game, what: &str) -> Value {
    let mut seen = Vec::new();
    for _ in 0..120 {
        let r = ok(g, "continue", json!({ "staff": true }));
        if r["card"]["live"] == json!(what) {
            return r;
        }
        let w = g.world.as_ref().unwrap();
        seen.push(format!("{} {} {}", w.today.0, r["card"]["stop"], r["card"]["live"]));
        assert!(w.today <= w.dates.portal_open.add(2), "the day passed without {what}: {seen:?}");
    }
    panic!("never stopped at {what}: {seen:?}");
}

fn world(g: &Game) -> &World {
    g.world.as_ref().unwrap()
}

#[test]
fn the_portal_opens_into_a_board_and_the_choices_move_the_talks() {
    let (mut g, dir, men) = career("board", 12, "full");
    // Not today: the board says when the next window opens.
    let b = ok(&mut g, "portal_day_board", json!({}));
    assert_eq!(b["day"], json!(false));
    assert!(b["next"]["name"].is_string(), "{b}");

    let r = play_to(&mut g, portal_day::OPENS);
    assert_eq!(r["studio"]["screen"], json!("portalday"), "the stop opens its board");
    assert_eq!(world(&g).today, world(&g).dates.portal_open);

    let b = ok(&mut g, "portal_day_board", json!({}));
    common::nothing_hidden("portal_day_board", &b, "");
    assert_eq!(b["day"], json!(true));
    assert_eq!(b["stage"], json!("day"));
    let asked = b["asked"].as_array().unwrap().clone();
    let twelve = asked.iter().filter(|r| men.iter().any(|id| r["id"] == json!(id))).count();
    assert!(twelve >= 7, "most of the twelve asked to see you: {twelve} of {} who asked", asked.len());
    // Ranked best first and numbered.
    for (k, r) in asked.iter().enumerate() {
        assert_eq!(r["rank"], json!(k + 1));
        assert!(r["stay"].is_object(), "your staff's read of {}: {r}", r["name"]);
    }
    // Six hours, all held; the first man has the first.
    let hours = b["hours"].as_array().unwrap();
    assert_eq!(hours.len(), 6);
    assert!(hours.iter().all(|h| h["who"].is_object()), "{hours:?}");
    assert_eq!(hours[0]["who"]["id"], asked[0]["id"]);
    assert_eq!(b["hours_left"], json!(0));
    assert!(b["pool"]["needs"].is_array() && b["targets"].is_array());

    // See the seventh today: all six hours are held, so the game asks first.
    let seventh = asked[6]["id"].clone();
    let e = g.call("portal_day_see", &json!({ "id": seventh })).unwrap_err();
    assert!(e.contains("\"confirm\""), "{e}");
    let said = ok(&mut g, "portal_day_see", json!({ "id": seventh, "confirmed": true }));
    assert!(said["say"].as_str().unwrap().contains("today's list"), "{said}");
    let b = ok(&mut g, "portal_day_board", json!({}));
    let hours = b["hours"].as_array().unwrap();
    assert!(hours.iter().any(|h| h["who"]["id"] == seventh), "he holds an hour now");

    // Let the first go: the game asks first, then he has no talk.
    let first = asked[0]["id"].clone();
    assert!(g.call("portal_day_go", &json!({ "id": first })).unwrap_err().contains("\"confirm\""));
    ok(&mut g, "portal_day_go", json!({ "id": first, "confirmed": true }));
    // Hand the second to his position coach.
    let scene = ok(&mut g, "portal_day_board", json!({}))["asked"].as_array().unwrap()[1]["talk"]["scene"].clone();
    ok(&mut g, "people_hand", json!({ "id": scene }));
    let b = ok(&mut g, "portal_day_board", json!({}));
    let by_id = |id: &Value| b["asked"].as_array().unwrap().iter().find(|r| r["id"] == *id).cloned().unwrap();
    assert!(by_id(&first)["talk"].is_null(), "no talk for the man you let go");
    assert!(by_id(&asked[1]["id"])["talk"].is_null(), "his position coach has it");

    // The evening closes the day: every talk is held, handed or let go.
    let r = play_to(&mut g, portal_day::EVENING);
    assert_eq!(r["studio"]["screen"], json!("portalday"));
    let b = ok(&mut g, "portal_day_board", json!({}));
    assert_eq!(b["stage"], json!("evening"));
    let t = &b["tonight"];
    let n = |k: &str| t[k].as_array().unwrap().len();
    assert_eq!(n("let_go"), 1, "{t}");
    assert!(n("handed") >= 1, "{t}");
    assert!(t["waiting"].as_u64().unwrap() >= 1, "the rest wait for tomorrow: {t}");

    // The next morning the window is still open, and the page says so.
    let open = world(&g).today;
    g.world.as_mut().unwrap().today = open.add(1);
    let b = ok(&mut g, "portal_day_board", json!({}));
    assert_eq!(b["day"], json!(false));
    assert_eq!(b["running"]["name"], json!("winter window"), "{b}");
    assert!(b["next"]["date"].is_string(), "next winter's window: {b}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn holiday_mode_passes_the_opening_day() {
    let (mut g, dir, _) = career("holiday", 8, "calm");
    let open = world(&g).dates.portal_open;
    // It never comes back for the board. It can come back for a huge
    // moment of yours on the way (a starter's arrest, J19), and goes again
    // from there, as you would.
    for k in 0.. {
        let r = ok(&mut g, "holiday", json!({ "days": 4 }));
        assert!(r["studio"].is_null() || r["studio"]["screen"] != json!("portalday"), "{r}");
        if world(&g).today > open {
            break;
        }
        assert!(k < 3, "the holiday played through the opening day: {r}");
        // Back early only for a huge moment or a letter of yours coming due
        // (nobody can answer it for you), never for a talk it should have
        // handed on.
        let why = r["why"][0]["text"].as_str().unwrap_or("");
        if why.contains("If you don't") {
            let letter = r["status"]["pinned"].as_array().is_some_and(|v| {
                v.iter().any(|p| p["mail"].is_string() && p["text"].as_str().is_some_and(|t| why.starts_with(t)))
            });
            assert!(letter, "back early for a decision: {r}");
        }
    }
    let w = world(&g);
    // The talks it passed were handed to the position coaches at their
    // hours.
    let asked: Vec<_> = w.folk.scenes.iter().filter(|s| portal_day::is_asked(s)).collect();
    assert!(!asked.is_empty(), "your men asked to see you");
    assert!(asked.iter().filter(|s| s.date <= open).all(|s| s.done && s.handed.is_some()), "handed on");
    let _ = std::fs::remove_dir_all(dir);
}

/// On Calm the men who ask are one page, which comes before the day's board:
/// the men you pick there hold your hours on the board, every other man has
/// his position coach, and the page leads on to the board.
#[test]
fn on_calm_the_page_leads_to_the_board() {
    use afm_engine::world::folk::{calm, scene};
    let (mut g, dir, men) = career("calm", 12, "calm");
    let open = world(&g).dates.portal_open;
    let mut page = None;
    for _ in 0..120 {
        let w = world(&g);
        assert!(w.today <= open, "the day passed without the page");
        let waiting: Vec<(u32, bool)> = scene::waiting(w).iter().map(|s| (s.id, calm::is_page(s))).collect();
        page = waiting.iter().find(|x| x.1).map(|x| x.0).filter(|_| w.today == open);
        if page.is_some() {
            break;
        }
        for (id, _) in waiting {
            ok(&mut g, "people_hand", json!({ "id": id }));
        }
        ok(&mut g, "continue", json!({}));
    }
    let page = page.expect("the page of the men who may leave");
    let s = ok(&mut g, "people_scene", json!({ "id": page }));
    let list = s["leavers"]["men"].as_array().unwrap();
    let twelve = list.iter().filter(|m| men.iter().any(|id| m["id"] == json!(id))).count();
    assert!(twelve >= 7, "most of the twelve are on it: {twelve} of {}", list.len());

    // Nobody has an hour of yours before you pick.
    let hours = |b: &Value| b["hours"].as_array().unwrap().iter().filter(|h| h["who"].is_object()).count();
    let b = ok(&mut g, "portal_day_board", json!({}));
    assert_eq!((hours(&b), &b["hours_left"]), (0, &json!(6)), "{}", b["hours"]);
    let today: Vec<Value> = b["asked"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["talk"]["today"] == json!(true))
        .take(2)
        .map(|r| r["id"].clone())
        .collect();
    assert_eq!(today.len(), 2);

    let r = ok(&mut g, "calm_leavers", json!({ "scene": page, "see": today, "go": [] }));
    assert_eq!(r["next"], json!("portalday"), "the board is next: {r}");
    let b = ok(&mut g, "portal_day_board", json!({}));
    assert_eq!((hours(&b), &b["hours_left"]), (2, &json!(4)), "{}", b["hours"]);
    for r in b["asked"].as_array().unwrap() {
        let yours = today.contains(&r["id"]);
        assert_eq!(r["talk"]["coach"], json!(!yours), "who has him: {r}");
        assert_eq!(r["can_hand"], json!(yours), "{r}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
