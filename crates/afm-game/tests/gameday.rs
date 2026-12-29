//! Game day (section 9) on a small world: Continue stops the morning of
//! your game, the game day screen reads the opponent, your game is played
//! live with your calls and the day keeps the result you saw ("Finish the
//! day" names the postgame press conference it skips first); a game you
//! don't play live is the one the morning showed; a game saved mid-way
//! plays on after loading.

mod common;

use afm_engine::game::play_game;
use afm_engine::world::plans;
use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// A day at a time to the morning of your next game (each day's first
/// stop names what the day holds). This world is so small that a small
/// college on your schedule can have too few men to dress 30, and such a
/// game is played off the engine: the day plays it and the next one is
/// yours.
fn to_game_morning(g: &mut Game) {
    for _ in 0..400 {
        let r = ok(g, "day", json!({}));
        if r["morning"] == json!(true) && r["why"][0]["text"].as_str().is_some_and(|t| t.starts_with("Game day")) {
            let w = g.world.as_ref().unwrap();
            if w.seat_setup_today().is_some() {
                return;
            }
            let opp = plans::next_game(w).expect("today's game").opp;
            let men = w.programs[opp].roster.len();
            assert!(men < 40, "no game to play against {} and its {men} men", w.program_name(opp));
        }
    }
    panic!("never reached a game morning");
}

/// Continue to your kickoff (the six-part day: the sections before it are
/// game morning, and the game plays in its kickoff's section). Each press
/// stops at the day's next section or at a meeting that rings before it,
/// so how many presses it takes is the day's own; the kickoff must come
/// without the day playing on past your game.
fn to_kickoff(g: &mut Game) {
    let mut stops = Vec::new();
    for _ in 0..40 {
        let now = ok(g, "gameday_now", json!({}));
        if now["at_kick"] == json!(true) {
            return;
        }
        assert_eq!(now["today"], true, "the day played on past the kickoff: {stops:#?}");
        let c = ok(g, "continue", json!({ "staff": true }));
        stops.push(format!("{} | {} | {}", c["card"]["stop"], c["card"]["now"], c["card"]["here"]["place"]));
    }
    panic!("never reached the kickoff: {stops:#?}");
}

/// What the morning builds is what the day plays.
fn dry_score(g: &Game) -> ([i32; 2], usize) {
    let w = g.world.as_ref().unwrap();
    let s = w.seat_setup_today().expect("your game today");
    let r = play_game(&s.params.setup(&s.home, &s.away));
    (r.stats.score, r.stats.plays.len())
}

/// The morning after a game (sanity check J22): one page with what the
/// game left behind, the result as kept, who called it, each part in its
/// shape; Game day's first tab from the day after until the next kickoff.
fn check_morning_after(g: &mut Game, score: &[i64], ran: &str) -> Value {
    let hub = ok(g, "gameday", json!({}));
    assert!(hub["after"]["index"].is_u64(), "the morning after is up: {}", hub["after"]);
    let x = ok(g, "gameday_after", json!({}));
    assert_eq!(x["index"], hub["after"]["index"]);
    let page = ok(g, "game_page", json!({ "index": x["index"] }));
    let mine = page["mine"].as_u64().unwrap() as usize;
    let kept = [score[mine], score[1 - mine]];
    assert_eq!(x["score"], json!(kept), "the result as kept, yours first");
    let word = if kept[0] > kept[1] {
        "win"
    } else if kept[0] < kept[1] {
        "loss"
    } else {
        "tie"
    };
    assert_eq!(x["result"], word);
    // On a miss, the snaps not marked yours (kicks among them).
    let staff_snaps = || -> Vec<String> {
        page["snaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| {
                let y = s["yours"].as_u64().unwrap_or(0);
                let bit = if s["team"].as_u64() == Some(mine as u64) { 1 } else { 2 };
                y & bit == 0
            })
            .map(|s| format!("{} {} {} | {} | {} | {}", s["q"], s["clock"], s["dd"], s["text"], s["call"], s["why"]))
            .collect()
    };
    // A game you called snap by snap is yours, but for a fake punt or
    // field goal: the staff runs the kicking game (your plan leaves fakes
    // to it, `Game::fake_punt`'s rule 0), and the unit lined up against a
    // fake plays it with no call of yours. Every other snap of the
    // staff's is a miss.
    let ran = if ran == "you" {
        let fakes = page["snaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| {
                let bit = if s["team"].as_u64() == Some(mine as u64) { 1 } else { 2 };
                s["yours"].as_u64().unwrap_or(0) & bit == 0
            })
            .filter(|s| s["why"].as_str().is_some_and(|w| w.starts_with("a fake ")))
            .count() as u64;
        assert_eq!(x["calls"]["staff"]["snaps"].as_u64(), Some(fakes), "{}: {:#?}", x["calls"], staff_snaps());
        if fakes > 0 { "both" } else { "you" }
    } else {
        ran
    };
    assert_eq!(x["ran"], ran, "{}: {:#?}", x["calls"], staff_snaps());
    assert_eq!(x["calls"], page["calls"], "your calls as the game page counts them");
    assert_eq!(x["changes"], page["plan_back"], "your changes as the game page reads them");
    assert!(x["decided"].as_array().is_some_and(|d| !d.is_empty() && d.len() <= 4), "{}", x["decided"]);
    for key in ["keys", "talk", "trainers", "open", "next", "record"] {
        assert!(x.get(key).is_some(), "the page has {key}");
    }
    assert!(x["trainers"]["rows"].as_array().is_some_and(|r| r.len() <= 6));
    let hurt = x["trainers"]["rows"].as_array().unwrap().iter().filter(|r| r["game"] == true).count()
        + x["trainers"]["more"].as_array().unwrap().iter().filter(|r| r["game"] == true).count();
    assert_eq!(hurt as u64, x["trainers"]["from_game"].as_u64().unwrap());
    // Home's last game opens it.
    let home = ok(g, "dashboard", json!({}));
    if let Some(slide) = home["slides"].as_array().and_then(|s| s.iter().find(|s| s["kind"] == "result")) {
        assert_eq!(slide["go"]["screen"], "gameday", "{slide}");
        assert_eq!(slide["go"]["args"]["tab"], "The morning after", "{slide}");
    }
    x
}

/// From the dawn after a game (final list, piece 38): plain Continue opens
/// the morning after at 8 AM, and Next for you, watched as the screen
/// watches it, stops for the week's plan when it is in and again the day
/// before the game, each with its line on the card. Leaves you the day
/// before the game.
fn check_the_week_stops(g: &mut Game) {
    // Plain Continue on to 8 AM: only that stop opens the page.
    loop {
        let r = ok(g, "continue", json!({ "staff": true }));
        let w = g.world.as_ref().unwrap();
        if w.section() == 1 {
            assert_eq!(r["after"]["tab"], "The morning after", "8 AM opens it: {}", r["after"]);
            break;
        }
        assert!(r["after"].is_null(), "not before 8 AM: {}", r["after"]);
    }
    let game = plans::next_game(g.world.as_ref().unwrap()).expect("the next game").date;
    let (mut plan, mut stopped) = (Vec::new(), false);
    for _ in 0..80 {
        let mut r = ok(g, "continue", json!({ "until": "yours", "run": "start", "staff": true }));
        while r["going"] == json!(true) {
            assert!(r["clock"].is_string() && r["passed"].as_u64().unwrap() > 0, "{r}");
            // Once, end it where it is.
            let run = if stopped { "on" } else { "stop" };
            r = ok(g, "continue", json!({ "until": "yours", "run": run }));
            if !stopped {
                stopped = true;
                assert_eq!(r["card"]["gear"]["why"][0], "You stopped it here.", "{}", r["card"]["gear"]);
            }
        }
        // Nothing is left to play on once it stands.
        let end = ok(g, "continue", json!({ "until": "yours", "run": "on" }));
        assert_eq!(end["ended"], true, "{end}");
        let today = g.world.as_ref().unwrap().today;
        assert!(today < game, "Next for you ran past the plan to game day: {plan:?}");
        if let Some(t) = r["card"]["plan"]["text"].as_str() {
            assert!(r["card"]["gear"]["why"].as_array().unwrap().iter().any(|x| x == t), "{}", r["card"]["gear"]);
            plan.push(t.to_string());
        }
        if today == game.add(-1) && g.world.as_ref().unwrap().section() >= 1 {
            break;
        }
    }
    assert!(plan.first().is_some_and(|t| t.contains(" is in: 12 parts to check")), "{plan:?}");
    assert!(plan.last().is_some_and(|t| t.contains(" is tomorrow: 12 parts of the plan still to check")), "{plan:?}");
    assert_eq!(plan.len(), 2, "one stop when it is in, one the day before: {plan:?}");
    let hub = ok(g, "gameday", json!({}));
    assert_eq!(hub["unchecked"], 12, "the hand-over says so");
}

/// Play the live game to the end: your calls on every snap, the toss, a
/// timeout, halftime with the staff's first adjustment.
fn play_live(g: &mut Game) -> Value {
    let mut st = ok(g, "gameday_kickoff", json!({}));
    let mut n = 0;
    let mut timeout = false;
    while st["status"] == "live" {
        n += 1;
        assert!(n < 1500, "the game never ends");
        let p = &st["pending"];
        let ask = p["ask"].as_str().unwrap();
        let ball = &st["ball"];
        let input = match ask {
            // A man of yours who needs the ball has waited too long for one
            // (personality step 4): your choices, one of them the staff's.
            _ if ball.is_object() => {
                let ways = ball["choices"].as_array().unwrap();
                assert_eq!(
                    ways.iter().map(|c| c["how"].as_str().unwrap()).collect::<Vec<_>>(),
                    ["feed", "word", "keep"]
                );
                assert_eq!(ways.iter().filter(|c| c["staff"] == true).count(), 1, "{ball}");
                assert!(ball["wait"].as_str().is_some_and(|t| t.contains("passes") || t.contains("plays")), "{ball}");
                json!({ "kind": "ball", "id": ball["id"], "how": ways[n % 3]["how"] })
            }
            "toss" => json!({ "kind": "toss", "choice": "defer" }),
            "snap" if p["staff_fourth"].is_string() => json!({ "kind": "call", "fourth": p["staff_fourth"] }),
            "snap"
                if !timeout
                    && p["view"]["running"] == true
                    && p["view"]["timeouts"][st["mine"].as_u64().unwrap() as usize].as_u64() == Some(3) =>
            {
                timeout = true;
                json!({ "kind": "timeout" })
            }
            // Your own call on every snap: another than the staff's when
            // there is one, else the staff's own as yours.
            "snap" if p["offense"].as_array().is_some_and(|o| !o.is_empty()) => {
                json!({ "kind": "call", "option": (p["offense"].as_array().unwrap().len() > 1) as u64 })
            }
            "defense" if p["defense"].as_array().is_some_and(|o| !o.is_empty()) => {
                json!({ "kind": "defense", "option": (p["defense"].as_array().unwrap().len() > 1) as u64 })
            }
            // The try is kicked, so no try is the staff's snap.
            "pat" => json!({ "kind": "pat", "two": false }),
            "halftime" => {
                let a = &st["halftime"]["adjust"];
                let mut v = json!({ "kind": "halftime" });
                if let Some(c) = a.get(0).and_then(|x| x.get("change")) {
                    for (k, x) in c.as_object().unwrap() {
                        v[k] = x.clone();
                    }
                }
                v
            }
            _ => json!({ "kind": "staff" }),
        };
        st = ok(g, "live_answer", input);
    }
    assert_eq!(st["status"], "final");
    assert!(st["after"]["calls"]["yours"]["snaps"].as_u64().unwrap() > 40, "{}", st["after"]["calls"]);
    assert!(timeout, "a timeout was called");
    st
}

#[test]
fn game_day_from_the_morning_to_the_game_page() {
    let t = std::time::Instant::now();
    let dir = std::env::temp_dir().join(format!("afm-gameday-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 11, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(
        &mut g,
        "start_career",
        json!({ "name": "Test Coach", "age": 44, "background": "college_assistant", "job": job, "seed": 3, "calls": "both" }),
    );
    println!("career started in {:.0}s", t.elapsed().as_secs_f64());

    // Game 1: played live with your calls.
    to_game_morning(&mut g);
    let hub = ok(&mut g, "gameday", json!({}));
    assert_eq!(hub["has_game"], true, "{hub}");
    assert_eq!(hub["today"], true);
    assert_eq!(hub["can_kick_off"], false, "the game waits for its kickoff: {hub}");
    assert!(g.call("gameday_kickoff", &json!({})).is_err(), "no kickoff on game morning");
    to_kickoff(&mut g);
    let hub = ok(&mut g, "gameday", json!({}));
    assert_eq!(hub["can_kick_off"], true, "{hub}");
    assert!(hub["weather"]["text"].is_string());
    // Every snap stops, on the learning clock.
    ok(&mut g, "gameday_settings", json!({ "stop": "every", "clock": "learning" }));
    ok(&mut g, "gameday_rules", json!({ "fourth": "numbers", "two": "chart" }));
    let fin = play_live(&mut g);
    let score: Vec<i64> = fin["view"]["score"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
    // The rest of the day (lane T5 of the seed 402 sanity check): the
    // postgame press conference waits on the final's screen, and "Finish
    // the day" names it and what skipping it costs before it plays, then
    // the office reads a statement.
    let tonight = fin["after"]["tonight"].as_array().cloned().unwrap_or_default();
    assert!(tonight.iter().any(|x| x["kind"] == "A press conference"), "{}", fin["after"]["tonight"]);
    let ask = g.call("finish_day", &json!({})).expect_err("Finish the day asks first");
    let ask: Value = serde_json::from_str(&ask).expect("the confirm's words");
    assert_eq!(ask["confirm"]["kind"], "time", "{ask}");
    assert!(ask["confirm"]["what"].as_str().is_some_and(|t| t.contains("Postgame press conference")), "{ask}");
    assert!(ask["confirm"]["cost"].as_str().is_some_and(|t| t.contains("beat writer's trust drops")), "{ask}");
    let game_date = g.world.as_ref().unwrap().today;
    let day = ok(&mut g, "finish_day", json!({ "confirmed": true }));
    // "Finish the day" stops the next morning at 8 AM on your clock, on the
    // morning after (sanity check J22, pick 1).
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.today, game_date.add(1), "the morning after");
    assert_eq!(w.section(), 1, "8 AM on your clock: {}", w.clock_text());
    assert!(day["after"]["index"].is_u64(), "the stop opens the morning after: {}", day["after"]);
    let podium = w.folk.scenes.iter().filter(|s| s.title == "Postgame press conference");
    assert!(podium.clone().all(|s| s.done && s.handed.is_some()), "the night handed the podium on");
    // Its memo from the communications office comes with the final whistle,
    // a quarter hour before the podium, not with the morning's post twelve
    // hours before kickoff (sanity check seed 402).
    let mut memos = 0;
    for s in podium {
        let id = afm_engine::world::folk::letters::SCENE_LETTER ^ u64::from(s.id);
        let m = w.career.as_ref().and_then(|c| c.desk.mails.iter().find(|m| m.id == id)).expect("the podium's memo");
        let at = i64::from(s.date.days_to(m.date)) * 1440 + i64::from(m.minute);
        assert_eq!(
            at,
            i64::from(s.minute.expect("the podium has its hour")) - 15,
            "the memo comes at the final whistle"
        );
        memos += 1;
    }
    assert!(memos > 0, "the game day's podium wrote its memo");
    let k = day["game"]["index"].as_u64().expect("the day kept your game");
    let page = ok(&mut g, "game_page", json!({ "index": k }));
    let kept: Vec<i64> = page["sides"].as_array().unwrap().iter().map(|s| s["score"].as_i64().unwrap()).collect();
    assert_eq!(kept, score, "the result you played is the result kept");
    for key in ["key_plays", "drives", "snaps", "wp", "advanced", "officials", "stars"] {
        assert!(!page[key].is_null(), "the game page has {key}");
    }
    assert!(page["snaps"].as_array().unwrap().iter().filter(|s| s["yours"].as_u64().unwrap_or(0) > 0).count() > 40);
    // The drive chart covers the whole game: in order, both sides, from the
    // first quarter to the last. (A count bar of 16 failed on a real game
    // shape when live talks lane 8 changed the world: a P4 side grinding an
    // FCS one with 9- to 13-play drives played a full game in 15.)
    let drives = page["drives"].as_array().unwrap();
    let n = |d: &Value, k: &str| d[k].as_u64().unwrap();
    assert!(drives.iter().all(|d| n(d, "first") <= n(d, "last")), "{}", page["drives"]);
    assert!(drives.windows(2).all(|p| n(&p[0], "last") < n(&p[1], "first")), "{}", page["drives"]);
    assert!(drives.iter().any(|d| d["team"] == 0) && drives.iter().any(|d| d["team"] == 1), "{}", page["drives"]);
    assert_eq!(drives[0]["q"], "Q1", "{}", page["drives"]);
    let end = drives.last().unwrap()["q"].as_str().unwrap();
    assert!(!matches!(end, "Q1" | "Q2" | "Q3"), "{}", page["drives"]);
    let after = check_morning_after(&mut g, &score, "you");
    assert!(after["calls"]["yours"]["snaps"].as_u64().unwrap() > 40);
    println!("game 1 live in {:.0}s: {score:?}", t.elapsed().as_secs_f64());

    // Game 2: the morning's game is the day's when the staff coaches it.
    ok(&mut g, "gameday_rules", json!({ "fourth": "staff", "two": "staff" }));
    to_game_morning(&mut g);
    let (dry, plays) = dry_score(&g);
    let day = ok(&mut g, "day", json!({}));
    let k = day["game"]["index"].as_u64().expect("the day kept your game");
    let page = ok(&mut g, "game_page", json!({ "index": k }));
    let kept: Vec<i64> = page["sides"].as_array().unwrap().iter().map(|s| s["score"].as_i64().unwrap()).collect();
    assert_eq!(kept, vec![dry[0] as i64, dry[1] as i64], "the morning built the day's game");
    assert_eq!(page["plays"].as_array().unwrap().len(), plays);
    // A game your staff ran: its morning after says so.
    check_morning_after(&mut g, &kept, "staff");
    check_the_week_stops(&mut g);
    println!("game 2 identity in {:.0}s", t.elapsed().as_secs_f64());

    // Game 3: film study, a hint in the plan, saved mid-game and loaded.
    to_game_morning(&mut g);
    let hub = ok(&mut g, "gameday", json!({}));
    let tapes = hub["tapes"].as_array().unwrap().clone();
    assert!(!tapes.is_empty(), "the opponent's film is in the film room: {}", hub["tapes"]);
    assert!(!hub["report"]["sections"].as_array().unwrap().is_empty(), "{}", hub["report"]);
    // Study the tapes until one shows a hint the plan can act on ("for
    // your eyes" ones only inform; which kinds a tape shows depends on what
    // happened in that game).
    let mut seen = Vec::new();
    let mut pick = None;
    for tape in &tapes {
        let hub = ok(&mut g, "gameday_study", tape["key"].clone());
        let studied = hub["tapes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["key"] == tape["key"])
            .expect("the tape studied")
            .clone();
        assert_eq!(studied["studied"], true);
        let hints = studied["hints"].as_array().unwrap();
        assert!(!hints.is_empty() && hints.len() <= 3, "{hints:?}");
        if let Some(h) = hints.iter().find(|h| h["plan"] == true) {
            pick = Some((studied["key"].clone(), h["key"].clone()));
            break;
        }
        seen.extend(hints.iter().cloned());
    }
    let Some((tape, hint)) = pick else { panic!("no hint the plan answers on {} tapes: {seen:?}", tapes.len()) };
    let mut add = tape;
    add["key"] = hint;
    add["add"] = json!(true);
    let hub = ok(&mut g, "gameday_hint", add);
    assert!(hub["finds"].as_array().unwrap().iter().any(|f| f["added"] == true), "{}", hub["finds"]);
    ok(&mut g, "gameday_settings", json!({ "stop": "situations" }));
    to_kickoff(&mut g);
    let mut st = ok(&mut g, "gameday_kickoff", json!({}));
    for _ in 0..6 {
        if st["status"] != "live" {
            break;
        }
        st = ok(&mut g, "live_answer", json!({ "kind": "staff" }));
    }
    let at = st["view"]["plays"].clone();
    let saved = ok(&mut g, "save", json!({ "name": "mid game" }))["saved"].as_str().unwrap().to_string();
    ok(&mut g, "load", json!({ "path": saved }));
    let again = ok(&mut g, "live", json!({}));
    assert_eq!(again["view"]["plays"], at, "the loaded game resumes at the same snap");
    let fin = ok(&mut g, "live_staff", json!({}));
    assert_eq!(fin["status"], "final");
    let score = fin["view"]["score"].clone();
    let day = ok(&mut g, "day", json!({}));
    let k = day["game"]["index"].as_u64().unwrap();
    let page = ok(&mut g, "game_page", json!({ "index": k }));
    assert_eq!(json!([page["sides"][0]["score"], page["sides"][1]["score"]]), score);
    println!("game day test in {:.0}s", t.elapsed().as_secs_f64());
    let _ = std::fs::remove_dir_all(dir);
}

/// Opener film (first post-release update): the world keeps every NFL and
/// college team's last two tapes from its final history season, so a new
/// career's first opponent has last season's film before it plays, and the
/// film room keeps only your coming opponents once your career starts.
#[test]
fn a_new_careers_opener_has_last_seasons_film() {
    let dir = std::env::temp_dir().join(format!("afm-opener-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2025 }));
    {
        let w = g.world.as_ref().unwrap();
        let tapes = &w.gameday.tapes;
        let levels = |l: afm_engine::calendar::Level| tapes.iter().filter(|t| t.level == l).count();
        let (nfl, college) = (levels(afm_engine::calendar::Level::Nfl), levels(afm_engine::calendar::Level::College));
        println!("the world keeps {nfl} NFL and {college} college tapes");
        assert!(nfl >= 32, "every club's last games are on tape: {nfl}");
        assert!(college >= 100, "college teams' last games are on tape: {college}");
        // Two a team at most: the store is bounded by the teams.
        assert!(nfl <= 2 * w.nfl.len() && college <= 2 * w.programs.len());
    }
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(
        &mut g,
        "start_career",
        json!({ "name": "Test Coach", "age": 44, "background": "college_assistant", "job": job, "seed": 5, "calls": "staff" }),
    );
    to_game_morning(&mut g);
    let w = g.world.as_ref().unwrap();
    let opps = w.coming_opponents();
    assert!(
        w.gameday.tapes.iter().all(|t| t.level == afm_engine::calendar::Level::College),
        "only your level's film stays"
    );
    assert!(
        w.gameday.tapes.iter().all(|t| t.teams.iter().any(|x| opps.contains(x))),
        "only your coming opponents' film stays"
    );
    assert!(w.gameday.tapes.iter().any(|t| t.date < w.dates.start), "last season's film is in the room");
    let hub = ok(&mut g, "gameday", json!({}));
    let tapes = hub["tapes"].as_array().unwrap();
    assert!(!tapes.is_empty(), "the opener has last season's film: {hub}");
    println!("opener film: {} tapes of {}", tapes.len(), hub["opp"]["name"]);
    let _ = std::fs::remove_dir_all(dir);
}
