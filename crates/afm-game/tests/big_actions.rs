//! Big actions (sanity check lane A1): a move in the world asks first and
//! says what it costs, and nothing happens until you say yes; the watch
//! stops any command that changes a roster, a staff, a contract or an
//! offer without a row in the table; your own lists take an undo.

mod common;

use afm_engine::world::Stage;
use afm_engine::world::front_office::college as fc;
use afm_game::{Game, big};
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// The question a big command answers with, without your yes.
fn asked(g: &mut Game, cmd: &str, args: Value) -> Value {
    let before = big::print::of(g.world.as_ref().unwrap());
    let r = g.call(cmd, &args);
    let e = r.expect_err(&format!("{cmd} ran without asking first"));
    let v: Value = serde_json::from_str(&e).unwrap_or_else(|_| panic!("{cmd} refused with plain words: {e}"));
    let c = v["confirm"].clone();
    assert_eq!(c["cmd"], cmd);
    for k in ["title", "what", "back", "ok"] {
        assert!(c[k].as_str().is_some_and(|x| !x.is_empty()), "{cmd}: no {k} in {c}");
    }
    assert_eq!(big::print::of(g.world.as_ref().unwrap()), before, "{cmd} moved something before your yes");
    c
}

fn world(g: &mut Game) {
    common::build_world(g, json!({ "seed": 21, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
}

#[test]
fn a_college_coach_is_asked_first_and_his_lists_undo() {
    let dir = std::env::temp_dir().join(format!("afm-big-college-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    world(&mut g);
    assert!(g.watch, "the watch runs in tests");
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));

    // Two recruits nobody has offered from here.
    let w = g.world.as_ref().unwrap();
    let kids: Vec<u32> = (0..w.people.len())
        .filter(|&k| fc::recruitable(w, k).is_ok())
        .filter(|&k| !w.front_office.college.board.iter().any(|t| t.id == w.people[k].player.id))
        .map(|k| w.people[k].player.id)
        .take(2)
        .collect();
    assert_eq!(kids.len(), 2, "two recruits to work with");
    let (a, b) = (kids[0], kids[1]);
    let name = |g: &Game, id: u32| {
        let w = g.world.as_ref().unwrap();
        w.people[afm_engine::world::folk::person(w, id).unwrap()].name.clone()
    };

    // An offer asks first, by name, and goes out on your yes.
    ok(&mut g, "recruit_add", json!({ "id": a }));
    let c = asked(&mut g, "recruit_offer", json!({ "id": a }));
    assert!(c["title"].as_str().unwrap().contains(&name(&g, a)), "{c}");
    let before = big::print::of(g.world.as_ref().unwrap());
    ok(&mut g, "recruit_offer", json!({ "id": a, "confirmed": true }));
    assert_ne!(big::print::of(g.world.as_ref().unwrap()), before, "the offer went out");
    // Pulling it asks too, and says what a pull costs.
    let c = asked(&mut g, "recruit_pull", json!({ "id": a }));
    assert!(c["title"].as_str().unwrap().starts_with("Pull"), "{c}");
    // A no is only "false" or nothing: a string doesn't count as your yes.
    asked(&mut g, "recruit_pull", json!({ "id": a, "confirmed": "true" }));

    // Your board is your own list: taking a man off it comes back on the toast.
    ok(&mut g, "recruit_add", json!({ "id": b }));
    let at = |g: &Game| g.world.as_ref().unwrap().front_office.college.board.iter().position(|t| t.id == b);
    let was = at(&g);
    let r = ok(&mut g, "recruit_remove", json!({ "id": b }));
    let token = r["undo"]["token"].clone();
    assert!(token.is_u64(), "the toast offers an undo: {r}");
    assert_eq!(at(&g), None);
    ok(&mut g, "undo", json!({ "token": token }));
    assert_eq!(at(&g), was, "back where he was");
    // Only the latest change keeps its undo, once.
    assert!(g.call("undo", &json!({ "token": token })).is_err());

    // Your list of players: off it, and back in the same place.
    ok(&mut g, "list_add", json!({ "id": a }));
    ok(&mut g, "list_add", json!({ "id": b }));
    let listed = |g: &Game| {
        g.world.as_ref().unwrap().career.as_ref().unwrap().desk.listed.iter().map(|l| l.id).collect::<Vec<_>>()
    };
    let list = listed(&g);
    let r = ok(&mut g, "list_remove", json!({ "id": a }));
    ok(&mut g, "undo", json!({ "token": r["undo"]["token"] }));
    assert_eq!(listed(&g), list);

    // Letting a coordinator go: calling him in moves nothing, and the
    // answer that lets him go asks first.
    let staff = ok(&mut g, "people_staff", json!({}));
    let dc = staff["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["role"].as_str().unwrap_or("").to_lowercase().contains("defensive coordinator"))
        .and_then(|r| r["coach"].as_u64());
    if let Some(dc) = dc {
        let s = ok(&mut g, "people_fire", json!({ "coach": dc }));
        let sid = s["scene"].as_u64().unwrap();
        let mut sc = ok(&mut g, "people_scene", json!({ "id": sid }));
        for _ in 0..8 {
            let Some(fin) = sc["picks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| [70, 71, 72].contains(&p["code"].as_u64().unwrap_or(0)))
                .cloned()
            else {
                let code = sc["picks"][0]["code"].clone();
                sc = ok(&mut g, "people_answer", json!({ "id": sid, "code": code }));
                continue;
            };
            let c = asked(&mut g, "people_answer", json!({ "id": sid, "code": fin["code"] }));
            assert!(c["title"].as_str().unwrap().starts_with("Say it"), "{c}");
            ok(&mut g, "people_answer", json!({ "id": sid, "code": fin["code"], "confirmed": true }));
            break;
        }
    }

    // The NIL desk's numbers are plans paid on 1 July (lane L6): a number set
    // and every deal cleared ask first, with the payday.
    ok(&mut g, "nil_desk", json!({}));
    let man = {
        let w = g.world.as_ref().unwrap();
        let j = w.seat.unwrap().program.unwrap();
        w.programs[j]
            .roster
            .iter()
            .map(|&i| &w.people[i])
            .find(|p| p.stage == Stage::College && p.college == Some(j) && fc::contract_of(w, p.player.id).is_none())
            .map(|p| p.player.id)
            .expect("a player on the roster")
    };
    let c = asked(&mut g, "nil_set", json!({ "id": man, "amount": 1234.0 }));
    assert!(c["what"].as_str().unwrap().contains("1 Jul"), "{c}");
    let c = asked(&mut g, "nil_clear", json!({}));
    assert!(c["what"].as_str().unwrap().contains("1 Jul"), "{c}");

    // Change NIL on his page (his More menu): the move is open only where the
    // desk has boxes for him, reads his desk row and sends the desk's nil_set.
    let (paid, off) = {
        let w = g.world.as_ref().unwrap();
        let j = w.seat.unwrap().program.unwrap();
        let mine = |on: bool| {
            w.programs[j]
                .roster
                .iter()
                .map(|&i| &w.people[i])
                .find(|p| p.stage == Stage::College && p.college == Some(j) && fc::on_payroll(w, p, j) == on)
                .map(|p| p.player.id)
        };
        (mine(true).expect("a player on the payroll"), mine(false))
    };
    let has = |g: &mut Game, id: u32| {
        ok(g, "moves", json!({ "id": id }))
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["k"] == "nil_deal" && m["why"].is_null())
    };
    assert!(has(&mut g, paid), "Change NIL for a man on the payroll");
    let row = ok(&mut g, "nil_player", json!({ "id": paid }));
    assert_eq!(row["row"]["id"].as_u64(), Some(paid as u64), "{row}");
    assert!(row["budget"]["left"].is_number(), "{row}");
    if let Some(off) = off {
        assert!(!has(&mut g, off), "no Change NIL for a man off the payroll");
        assert!(g.call("nil_player", &json!({ "id": off })).is_err());
    }
    assert!(!has(&mut g, a), "no Change NIL for a recruit");

    // A pay cut from his menu: the money it frees, asked first, and his
    // answer where the NIL desk keeps his answers.
    let roster: Vec<u32> = {
        let w = g.world.as_ref().unwrap();
        let j = w.seat.unwrap().program.unwrap();
        w.programs[j].roster.iter().map(|&i| w.people[i].player.id).filter(|&id| id != paid).collect()
    };
    let (him, now) = roster
        .iter()
        .find_map(|&id| {
            let v = g.call("pay_cut", &json!({ "id": id })).ok()?;
            v["why"].is_null().then(|| v["now"].as_f64()).flatten().filter(|n| *n > 1.0).map(|n| (id, n))
        })
        .expect("a man whose pay can be cut");
    let cut = json!({ "id": him, "amount": (now * 0.9).round() });
    let c = asked(&mut g, "pay_cut_ask", cut.clone());
    assert!(c["cost"].as_str().unwrap().contains("Your money left"), "{c}");
    let r = ok(&mut g, "pay_cut_ask", json!({ "id": him, "amount": cut["amount"], "confirmed": true }));
    assert!(r["verdict"].is_string() && r["answer"]["text"].as_str().is_some_and(|t| !t.is_empty()), "{r}");

    // One menu wherever you look at him (Cain, 2026-12-23): your own player
    // has the same moves in the same order once he is in the portal; the
    // ones the portal shuts stay, each with its reason.
    let keys = |v: &Value| -> Vec<String> {
        v["moves"].as_array().unwrap().iter().map(|m| m["k"].as_str().unwrap().to_string()).collect()
    };
    let why = |v: &Value, k: &str| -> Option<String> {
        let m = v["moves"].as_array().unwrap().iter().find(|m| m["k"] == k);
        m.unwrap_or_else(|| panic!("{k} is on his menu: {v}"))["why"].as_str().map(str::to_string)
    };
    let before = ok(&mut g, "move_menu", json!({ "id": paid }));
    assert!(before["name"].as_str().is_some_and(|n| !n.is_empty()), "{before}");
    assert_eq!(why(&before, "cut"), None, "{before}");
    let enter = |g: &mut Game, on: bool| {
        let w = g.world.as_mut().unwrap();
        let today = w.today;
        let p = w.people.iter_mut().find(|p| p.player.id == paid).unwrap();
        p.cal.portal = on.then(|| afm_engine::world::PortalEntry {
            entered: today,
            decide_by: today.add(30),
            why: "Playing time",
            held: false,
            looking: false,
        });
    };
    enter(&mut g, true);
    let after = ok(&mut g, "move_menu", json!({ "id": paid }));
    assert_eq!(keys(&before), keys(&after));
    for k in ["cut", "plan_cut"] {
        assert!(why(&after, k).is_some_and(|t| !t.is_empty()), "{k} says why: {after}");
    }
    // Cut player on his page is the same cut: shut with the portal's reason,
    // open again once he's back, and not there for a recruit.
    let button = |g: &mut Game, id: u32| ok(g, "profile", json!({ "id": id }))["cut_button"].clone();
    let b = button(&mut g, paid);
    assert_eq!(b["why"].as_str().map(str::to_string), why(&after, "cut"), "{b}");
    enter(&mut g, false);
    let b = button(&mut g, paid);
    let rows: Vec<&str> = b["rows"].as_array().unwrap().iter().map(|m| m["k"].as_str().unwrap()).collect();
    assert_eq!(rows, ["cut", "cut_season", "plan_cut"], "{b}");
    assert!(b["why"].is_null() && b["rows"][0]["why"].is_null(), "{b}");
    assert!(button(&mut g, a).is_null(), "no cut for a recruit");

    // A cut and a release on a day of their own (summer start, lane SS4):
    // each asks once, when filed, and its switches ask nothing.
    let listed = |g: &mut Game, id: u32, t: &str| {
        ok(g, "moves", json!({ "id": id })).as_array().unwrap().iter().any(|m| m["k"] == "plan_cut" && m["t"] == t)
    };
    assert!(listed(&mut g, paid, "Plan his cut"));
    assert!(!listed(&mut g, a, "Plan his cut"), "no plan for a recruit");
    let menu = ok(&mut g, "plan_menu", json!({ "id": paid }));
    let day = g.world.as_ref().unwrap().today.add(30);
    let words = afm_engine::calendar::date_text(day);
    let c = asked(&mut g, "plan_cut", json!({ "id": paid, "when": "date", "date": day.to_string() }));
    assert!(c["what"].as_str().unwrap().contains(&words), "{c}");
    assert!(
        g.call(
            "plan_cut",
            &json!({ "id": paid, "when": "date", "date": menu["from"].as_str().unwrap().replace("20", "19") })
        )
        .is_err()
    );
    ok(&mut g, "plan_cut", json!({ "id": paid, "when": "date", "date": day.to_string(), "confirmed": true }));
    assert!(listed(&mut g, paid, "His planned cut"));
    ok(&mut g, "plan_switch", json!({ "id": paid, "on": false }));
    ok(&mut g, "plan_switch", json!({ "id": paid, "on": true }));
    ok(&mut g, "plan_teller", json!({ "id": paid, "myself": true }));
    // Outside the power conferences an assistant signs a season at a time:
    // on 1 January his last deal is up and the next is signed in February,
    // so he has no contract's end to wait for. Sign this season's first.
    let coach = ok(&mut g, "people_staff", json!({}))["rows"][0]["coach"].clone();
    let w = g.world.as_mut().unwrap();
    let (year, him) = (w.year, coach.as_u64().unwrap() as usize);
    let deal = w.coaches[him].contract.as_mut().expect("his deal");
    deal.through = deal.through.max(year);
    let c = asked(&mut g, "plan_release", json!({ "coach": coach, "when": "contract" }));
    assert!(c["cost"].as_str().unwrap().contains("nothing"), "{c}");
    ok(&mut g, "plan_release", json!({ "coach": coach, "when": "contract", "confirmed": true }));
    let v = ok(&mut g, "planned", json!({}));
    assert_eq!(v["players"][0]["day"].as_str(), Some(words.as_str()), "{v}");
    assert_eq!((v["players"][0]["myself"].as_bool(), v["players"][0]["on"].as_bool()), (Some(true), Some(true)), "{v}");
    assert_eq!(v["coaches"][0]["owed"].as_str(), Some("Nothing"), "{v}");
    assert!(ok(&mut g, "profile", json!({ "id": paid }))["planned_cut"].is_object());
    // The lists of your own players mark him from the status.
    let mark = ok(&mut g, "status", json!({}))["planned_cuts"][paid.to_string()].clone();
    assert_eq!(
        (mark["on"].as_bool(), mark["words"].as_str()),
        (Some(true), Some(format!("on {words}").as_str())),
        "{mark}"
    );
    ok(&mut g, "plan_take_off", json!({ "id": paid }));
    ok(&mut g, "plan_take_off", json!({ "coach": coach }));
    let v = ok(&mut g, "planned", json!({}));
    assert_eq!((v["players"].as_array().unwrap().len(), v["coaches"].as_array().unwrap().len()), (0, 0), "{v}");

    // The screens' reads and plans move nothing: the watch runs on each.
    for (cmd, args) in [
        ("status", json!({})),
        ("roster", json!({})),
        ("recruit_board", json!({})),
        ("visits_desk", json!({})),
        ("portal_desk", json!({})),
        ("nil_desk", json!({})),
        ("nil_player", json!({ "id": man })),
        ("people_staff", json!({})),
        ("people_agenda", json!({})),
        ("inbox", json!({})),
        ("calendar", json!({})),
        ("moves", json!({ "id": a })),
        ("player", json!({ "id": a })),
        ("recruit_file", json!({ "id": a })),
        ("my_players", json!({})),
        ("recruit_move", json!({ "id": b, "to": 0 })),
        ("recruit_priority", json!({ "id": b, "on": true })),
    ] {
        let _ = g.call(cmd, &args);
    }

    leaves_and_takes_the_roads(&mut g);
    let _ = std::fs::remove_dir_all(dir);
}

/// Leaving your job and the roads out of work (coaching careers gap 6):
/// resigning and retiring ask first with what they cost, and out of work
/// the market names the road you're on and offers the others.
fn leaves_and_takes_the_roads(g: &mut Game) {
    let road = |g: &mut Game| ok(g, "market", json!({}))["roads"].clone();
    assert!(road(g).is_null(), "no roads while you have a job");
    let c = asked(g, "career_retire", json!({}));
    assert!(c["cost"].as_str().is_some_and(|x| x.contains("give up")), "the pay he gives up: {c}");
    let c = asked(g, "career_resign", json!({}));
    assert!(c["title"].as_str().unwrap().starts_with("Resign at"), "{c}");
    assert!(c["what"].as_str().unwrap().contains("ends today"), "{c}");
    let v = ok(g, "career_resign", json!({ "confirmed": true }));
    assert_eq!(v["status"]["seat"]["out_of_work"], true, "{}", v["status"]["seat"]);
    assert_eq!(road(g)["on"], "look");

    // A year out asks, and searches leave you alone until you end it.
    let c = asked(g, "career_road", json!({ "road": "year" }));
    assert!(c["what"].as_str().unwrap().contains("No one calls you"), "{c}");
    ok(g, "career_road", json!({ "road": "year", "confirmed": true }));
    let r = road(g);
    assert_eq!((&r["on"], &r["quiet"]), (&json!("year"), &json!(true)), "{r}");
    ok(g, "career_road", json!({ "road": "look" }));
    assert_eq!(road(g)["quiet"], false);

    // An analyst post, when a program has one: it asks, it is what the
    // screens say you do, and leaving it asks.
    if let Some(p) = road(g)["posts"].as_array().unwrap().first() {
        let p = p["team"]["ref"]["id"].clone();
        asked(g, "career_road", json!({ "road": "analyst", "program": p }));
        ok(g, "career_road", json!({ "road": "analyst", "program": p, "confirmed": true }));
        let r = road(g);
        assert_eq!(r["on"], "analyst", "{r}");
        asked(g, "career_road", json!({ "road": "look" }));
        ok(g, "career_road", json!({ "road": "look", "confirmed": true }));
    }

    // Retired: the page says so, and coming back needs no question.
    let c = asked(g, "career_retire", json!({}));
    assert_eq!(c["cost"].as_str().unwrap_or(""), "", "nothing to give up without a job: {c}");
    ok(g, "career_retire", json!({ "confirmed": true }));
    assert_eq!(road(g)["on"], "retired");
    let me = g.world.as_ref().unwrap().career.as_ref().unwrap().coach;
    assert_eq!(ok(g, "coach", json!({ "id": me }))["now"], "Retired");
    ok(g, "career_road", json!({ "road": "look" }));
    assert_eq!(road(g)["on"], "look");
}

/// A recruit who can't sign as things stand (hands-on lane J17): the pill's
/// reason is on the board's row, his file, Find and the signing day board,
/// it is the line in the dialog before an offer, and a visit, a promise or
/// your own time on him asks first with it. A recruit who qualifies asks
/// nothing for those.
#[test]
fn a_recruit_who_cant_sign_says_so_wherever_you_act_on_him() {
    let dir = std::env::temp_dir().join(format!("afm-big-cant-sign-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    world(&mut g);
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    let (under, fine, why, class_of) = {
        let w = g.world.as_ref().unwrap();
        let Some(afm_game::views::TeamRef::College(j)) = afm_game::views::mine(w) else { panic!("a college seat") };
        let next = fc::next_class(w);
        let free = |k: usize| {
            let p = &w.people[k];
            p.class_of == next
                && p.stage == afm_engine::world::Stage::HighSchool
                && fc::recruitable(w, k).is_ok()
                && p.cal.commit.is_none()
                && !w.front_office.college.board.iter().any(|t| t.id == p.player.id)
        };
        let u =
            (0..w.people.len()).find(|&k| free(k) && fc::short_of_line(w, j, k).is_some()).expect("one under the line");
        let f =
            (0..w.people.len()).find(|&k| free(k) && fc::short_of_line(w, j, k).is_none()).expect("one who qualifies");
        (w.people[u].player.id, w.people[f].player.id, fc::short_of_line(w, j, u).unwrap(), next)
    };
    assert!(why.starts_with("Your staff:") && why.contains("can't sign with you"), "{why}");
    ok(&mut g, "recruit_add", json!({ "id": under }));
    ok(&mut g, "recruit_add", json!({ "id": fine }));

    // The board's row and his file carry the reason; the other man's none.
    let board = ok(&mut g, "recruit_board", json!({}));
    let row = |id: u32| board["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(id)).unwrap().clone();
    assert_eq!(row(under)["cant_sign"], json!(why));
    assert!(row(fine)["cant_sign"].is_null());
    assert_eq!(ok(&mut g, "recruit_file", json!({ "id": under }))["cant_sign"], json!(why));
    assert!(ok(&mut g, "recruit_file", json!({ "id": fine }))["cant_sign"].is_null());
    // Find: on your board his file reads it, so the search does too.
    let name = {
        let w = g.world.as_ref().unwrap();
        w.people[afm_engine::world::folk::person(w, under).unwrap()].name.clone()
    };
    let found = ok(&mut g, "find_recruits", json!({ "q": name, "filters": [], "class": class_of }));
    let hit = found["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(under)).cloned();
    assert_eq!(hit.expect("Find finds him by name")["cant_sign"], json!(why));

    // The dialog before an offer says it; the other man's says nothing of it.
    let c = asked(&mut g, "recruit_offer", json!({ "id": under }));
    assert_eq!(c["cost"], json!(why), "{c}");
    let c = asked(&mut g, "recruit_offer", json!({ "id": fine }));
    assert_eq!(c["cost"], json!(""), "{c}");
    let c = asked(&mut g, "recruit_offer_many", json!({ "ids": [under, fine] }));
    assert!(c["cost"].as_str().unwrap().contains(&name), "{c}");
    ok(&mut g, "recruit_offer", json!({ "id": under, "confirmed": true }));

    // A visit and your own time ask first, with his reason.
    for (cmd, args) in [
        ("visit_set", json!({ "id": under, "kind": "official", "date": 0 })),
        ("recruit_priority", json!({ "id": under, "on": true })),
    ] {
        let c = asked(&mut g, cmd, args);
        assert_eq!(c["cost"], json!(why), "{cmd}: {c}");
        assert_eq!(c["kind"], json!("heed"), "{cmd}: {c}");
    }
    // A promise is a plan of its own (lane L6): it asks for every man, with
    // when he'd be paid, and his reason when he can't sign.
    let c = asked(&mut g, "recruit_promise", json!({ "id": under, "nil": 10000.0 }));
    assert_eq!(c["cost"], json!(why), "{c}");
    assert_eq!(c["kind"], json!("offer"), "{c}");
    assert!(c["what"].as_str().unwrap().contains("1 July"), "{c}");
    let c = asked(&mut g, "recruit_promise", json!({ "id": fine, "nil": 10000.0 }));
    assert_eq!(c["cost"], json!(""), "{c}");
    // Taking your time back or clearing a promise asks nothing, nor does
    // your time on a man who qualifies.
    for (cmd, args) in [
        ("recruit_priority", json!({ "id": under, "on": false })),
        ("recruit_promise", json!({ "id": under })),
        ("recruit_priority", json!({ "id": fine, "on": true })),
        ("visit_set", json!({ "id": fine, "kind": "official", "date": 0 })),
    ] {
        if let Err(e) = g.call(cmd, &args) {
            assert!(!e.contains("\"confirm\""), "{cmd} asked: {e}");
        }
    }

    // Signing day's board: he holds your offer, or your commitment.
    let sd = ok(&mut g, "signing_board", json!({}));
    let on_day = ["due", "out"]
        .iter()
        .flat_map(|k| sd[*k].as_array().cloned().unwrap_or_default())
        .find(|r| r["id"] == json!(under))
        .expect("he is on signing day's board");
    assert_eq!(on_day["cant_sign"], json!(why));
    let _ = std::fs::remove_dir_all(dir);
}

/// The watch: a change to any of the four parts is seen, and a command
/// that made it without a row in the table is stopped by name.
#[test]
fn the_watch_names_a_move_made_without_asking() {
    let dir = std::env::temp_dir().join(format!("afm-big-watch-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    world(&mut g);
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    let w = g.world.as_mut().unwrap();
    let j = w.seat.unwrap().program.unwrap();

    let was = big::print::of(w);
    let gone = w.programs[j].roster.pop().unwrap();
    assert_eq!(was.changed(&big::print::of(w)), Some(big::Kind::Roster));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| big::after(Some(&*w), "made_up_move", was)));
    let why = caught.expect_err("the watch stops it");
    let why = why.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(why.contains("made_up_move") && why.contains("big::TABLE"), "{why}");
    w.programs[j].roster.push(gone);

    let was = big::print::of(w);
    // Any coach the program employs: a coordinator who left in the winter
    // carousel is a vacancy until it is filled, so the offensive coordinator
    // may be missing on the day the career starts.
    let p = &w.programs[j];
    let c =
        p.oc.or(p.dc).or_else(|| p.position_coaches.iter().flatten().next().copied()).expect("a coach on the staff");
    let job = w.coaches[c].job.take();
    assert_eq!(was.changed(&big::print::of(w)), Some(big::Kind::Staff));
    w.coaches[c].job = job;

    let was = big::print::of(w);
    let k = w.programs[j].roster[0];
    let walk = w.people[k].later.walk_on;
    w.people[k].later.walk_on = !walk;
    assert_eq!(was.changed(&big::print::of(w)), Some(big::Kind::Contract));
    w.people[k].later.walk_on = walk;

    let was = big::print::of(w);
    let kid = (0..w.people.len()).find(|&k| fc::recruitable(w, k).is_ok()).unwrap();
    w.people[kid].cal.offers.push(j);
    assert_eq!(was.changed(&big::print::of(w)), Some(big::Kind::Offer));
    w.people[kid].cal.offers.pop();
    assert_eq!(big::print::of(w), big::print::of(w));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_nfl_release_says_what_it_costs() {
    let dir = std::env::temp_dir().join(format!("afm-big-nfl-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    world(&mut g);
    let job = ok(&mut g, "jobs", json!({ "level": "nfl" }))["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    let w = g.world.as_ref().unwrap();
    let t = w.seat.unwrap().nfl_team.unwrap();
    let id = w.clubs[t]
        .roster
        .iter()
        .find(|&&i| w.people[i].pro.as_ref().is_some_and(|c| c.contract.is_some()))
        .map(|&i| w.people[i].player.id)
        .unwrap();
    let c = asked(&mut g, "fo_release", json!({ "id": id }));
    assert!(c["cost"].as_str().unwrap().contains("dead money"), "{c}");
    let other = (t + 1) % 32;
    let c = asked(&mut g, "fo_trade_propose", json!({ "team": other, "give_players": [id], "get_picks": [] }));
    assert!(c["what"].as_str().unwrap().contains("you give"), "{c}");
    // A pay cut from his menu says what it does to the cap, and asks first.
    let roster: Vec<u32> =
        g.world.as_ref().map(|w| w.clubs[t].roster.iter().map(|&i| w.people[i].player.id).collect()).unwrap();
    let (him, floor) = roster
        .iter()
        .find_map(|&id| {
            let v = g.call("pay_cut", &json!({ "id": id })).ok()?;
            v["floor"].as_f64().map(|f| (id, f))
        })
        .expect("a man whose pay can be cut");
    let m = ok(&mut g, "move_menu", json!({ "id": him }));
    assert!(m["moves"].as_array().unwrap().iter().any(|m| m["k"] == "pay_cut" && m["why"].is_null()), "{m}");
    let c = asked(&mut g, "pay_cut_ask", json!({ "id": him, "amount": floor }));
    assert!(c["cost"].as_str().unwrap().contains("cap number goes from"), "{c}");
    let r = ok(&mut g, "pay_cut_ask", json!({ "id": him, "amount": floor, "confirmed": true }));
    assert!(r["verdict"].is_string() && r["text"].as_str().is_some_and(|t| !t.is_empty()), "{r}");
    // Turning a trade call down is no move: nothing to ask.
    assert!(big::gate(g.world.as_ref(), "fo_call", &json!({ "k": 0, "yes": false })).is_none());

    // Plans that land later ask when you file them, with when they land
    // (lane L6); a plan that keeps things as they are asks nothing.
    let w = g.world.as_ref().unwrap();
    let men: Vec<u32> = w.clubs[t]
        .roster
        .iter()
        .filter(|&&i| w.people[i].pro.as_ref().is_some_and(|c| c.contract.is_some() && c.team == Some(t)))
        .map(|&i| w.people[i].player.id)
        .take(2)
        .collect();
    let c = asked(&mut g, "fo_plan", json!({ "id": men[0], "cut": "release" }));
    assert!(c["what"].as_str().unwrap().contains("cutdown"), "{c}");
    assert!(big::gate(g.world.as_ref(), "fo_plan", &json!({ "id": men[0], "cut": "keep" })).is_none());
    // The move bar's ticked players: one question, one answer.
    let c = asked(&mut g, "fo_plan", json!({ "ids": men, "cut": "release" }));
    assert!(c["title"].as_str().unwrap().starts_with("Cut 2 players"), "{c}");
    let r = ok(&mut g, "fo_plan", json!({ "ids": men, "cut": "release", "confirmed": true }));
    assert!(r["text"].as_str().unwrap().starts_with("2 players: cut"), "{r}");
    let r = ok(&mut g, "fo_plan", json!({ "ids": men, "cut": null }));
    assert!(r["text"].as_str().unwrap().contains("your staff makes the call"), "{r}");
    // A squad player left open asks; protecting him asks nothing.
    ok(&mut g, "fo_protect", json!({ "id": men[0], "on": true }));
    let c = asked(&mut g, "fo_protect", json!({ "id": men[0], "on": false }));
    assert!(c["title"].as_str().unwrap().starts_with("Stop protecting"), "{c}");
    // A claim says when the wire closes; withdrawing it asks nothing.
    let fa = {
        let w = g.world.as_mut().unwrap();
        let i = (0..w.people.len())
            .find(|&i| {
                w.people[i].stage == Stage::Pro
                    && w.people[i].pro.as_ref().is_some_and(|c| c.team.is_none() && c.contract.is_none())
            })
            .expect("a free agent");
        w.people[i].pro.as_mut().unwrap().on_waivers = true;
        w.people[i].player.id
    };
    let c = asked(&mut g, "fo_claim", json!({ "id": fa, "on": true }));
    assert!(c["what"].as_str().unwrap().contains("4 PM ET"), "{c}");
    let r = ok(&mut g, "fo_claim", json!({ "id": fa, "on": true, "confirmed": true }));
    assert!(r["text"].as_str().unwrap().contains("decided at 4 PM ET"), "{r}");
    ok(&mut g, "fo_claim", json!({ "id": fa, "on": false }));
    // A supplemental bid that could never land is refused, not asked.
    let r = g.call("supp_bid", &json!({ "id": fa, "round": 3 }));
    assert!(matches!(&r, Err(e) if e.contains("after 2019")), "{r:?}");

    // From the final cuts on, Roster moves is the 53 day by day (screen gaps
    // read, gap 15): no cut to plan, and each move asks with today's cost.
    let w = g.world.as_mut().unwrap();
    w.today = w.dates.cutdown.date.add(10);
    let x = ok(&mut g, "fo_cutdown", json!({}));
    assert_eq!(x["season"], true, "{x}");
    let no = g.call("fo_plan", &json!({ "id": men[0], "cut": "release" })).unwrap_err();
    assert!(no.contains("final cuts are made"), "{no}");
    let rows = x["rows"].as_array().unwrap();
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|r| r["cut"]["dead"].is_number() && r["waivers"].is_boolean() && r["ir"]["t"].is_string()));
    let r = rows.iter().find(|r| r["waivers"] == true).expect("a man who goes through waivers");
    let c = asked(&mut g, "fo_release", json!({ "id": r["id"] }));
    assert!(c["what"].as_str().unwrap().contains("on waivers today"), "{c}");
    // Cut player on his page: the release today; no plan ahead in the NFL,
    // and it says so.
    let b = ok(&mut g, "profile", json!({ "id": r["id"] }))["cut_button"].clone();
    assert!(b["why"].is_null() && b["rows"][0]["k"] == "release", "{b}");
    assert!(b["rows"][1]["why"].as_str().is_some_and(|t| t.contains("on the day")), "{b}");
    assert!(c["cost"].as_str().unwrap().contains("dead money"), "{c}");
    if let Some(r) = rows.iter().find(|r| r["squad"]["ok"] == true) {
        let c = asked(&mut g, "fo_to_squad", json!({ "id": r["id"] }));
        assert!(c["what"].as_str().unwrap().contains("practice squad"), "{c}");
        // The same move on his menu wherever you look at him.
        let m = ok(&mut g, "move_menu", json!({ "id": r["id"] }));
        let m = m["moves"].as_array().unwrap().iter().find(|m| m["k"] == "to_squad").expect("the move on his menu");
        assert!(m["why"].is_null(), "{m}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The letters about trade offers on your desk, newest last.
fn trade_letters(g: &mut Game, starts: &str) -> Vec<Value> {
    let mails = g.world.as_ref().unwrap().career.as_ref().unwrap().desk.mails.clone();
    mails
        .into_iter()
        .filter(|m| m.subject.starts_with(starts))
        .map(|m| ok(g, "letter", json!({ "id": m.id.to_string() })))
        .collect()
}

#[test]
fn trade_offers_come_to_your_inbox() {
    let dir = std::env::temp_dir().join(format!("afm-trade-mail-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    world(&mut g);
    let job = ok(&mut g, "jobs", json!({ "level": "nfl" }))["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));

    // Shop a good man, not a star: clubs that can pay for him answer.
    let mut roster = ok(&mut g, "fo_trades", json!({}))["roster"].as_array().unwrap().clone();
    roster.retain(|r| r["unavailable"].is_null());
    roster.sort_by_key(|r| std::cmp::Reverse(r["points"].as_i64().unwrap_or(0)));
    let him = roster.get(roster.len() / 4).expect("a man to shop").clone();
    let (id, name) = (him["id"].as_u64().unwrap(), him["name"].as_str().unwrap().to_string());
    ok(&mut g, "tf_start", json!({ "id": id, "open": true, "ask": "best", "paydown": 0.5, "agent": false }));
    for _ in 0..4 {
        if !trade_letters(&mut g, "Trade finder: ").is_empty() {
            break;
        }
        ok(&mut g, "continue", json!({ "staff": true }));
    }
    let letters = trade_letters(&mut g, "Trade finder: ");
    assert_eq!(letters.len(), 1, "one letter for the request: {letters:?}");
    let m = &letters[0];
    assert!(m["subject"].as_str().unwrap().contains(&name), "{m}");
    let body = m["body"].to_string();
    assert!(body.contains("fo_finder?id="), "no door to the offers: {body}");
    let offers = ok(&mut g, "tf_view", json!({ "id": id }))["shop"]["bids"].as_array().unwrap().clone();
    let open: Vec<&Value> = offers.iter().filter(|b| b["state"] == "offer").collect();
    assert!(!open.is_empty(), "no club made an offer: {body}");
    // A header and one row a club.
    assert_eq!(m["table"].as_array().unwrap().len(), open.len() + 1, "{m}");

    // Turning one down corrects the letter, which stays read.
    ok(&mut g, "tf_lapse", json!({ "id": id, "club": open[0]["club"], "walk": false }));
    let after = trade_letters(&mut g, "Trade finder: ");
    assert_eq!(after.len(), 1);
    assert!(after[0]["body"].to_string().contains("you turned it down"), "{}", after[0]["body"]);

    // A second man on the block has a letter of his own.
    let other = roster.get(roster.len() / 4 + 1).expect("a second man to shop").clone();
    let other_id = other["id"].as_u64().unwrap();
    ok(&mut g, "tf_start", json!({ "id": other_id, "open": true, "ask": "best", "paydown": 0.5, "agent": false }));
    for _ in 0..4 {
        if trade_letters(&mut g, "Trade finder: ").len() == 2 {
            break;
        }
        ok(&mut g, "continue", json!({ "staff": true }));
    }
    let two = trade_letters(&mut g, "Trade finder: ");
    assert_eq!(two.len(), 2, "one letter a player: {two:?}");
    let second = other["name"].as_str().unwrap();
    assert!(two.iter().any(|m| m["subject"].as_str().unwrap().contains(second)), "{two:?}");

    // A club's own call: a letter, and another once it runs out.
    let w = g.world.as_mut().unwrap();
    let t = w.seat.unwrap().nfl_team.unwrap();
    let buyer = (t + 1) % 32;
    let pick = afm_engine::world::front_office::deals::picks_of(w, buyer)[0];
    let until = w.today.add(1);
    let call = afm_engine::world::front_office::deals::Call {
        date: w.today,
        until,
        buyer,
        player: id as u32,
        picks: vec![pick],
        answered: false,
        declined: false,
    };
    w.front_office.trades.calls.push(call);
    for _ in 0..40 {
        ok(&mut g, "continue", json!({ "staff": true }));
        if g.world.as_ref().unwrap().today > until.add(1) {
            break;
        }
    }
    let letters = trade_letters(&mut g, "Trade call: ");
    assert_eq!(letters.len(), 1, "one letter a player: {letters:?}");
    assert!(letters[0]["subject"].as_str().unwrap().ends_with("ran out"), "{}", letters[0]);
    let _ = std::fs::remove_dir_all(dir);
}
