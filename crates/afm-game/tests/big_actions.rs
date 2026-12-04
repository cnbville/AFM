//! Big actions (sanity check lane A1): a move in the world asks first and
//! says what it costs, and nothing happens until you say yes; the watch
//! stops any command that changes a roster, a staff, a contract or an
//! offer without a row in the table; your own lists take an undo.

mod common;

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

    // The screens' reads and plans move nothing: the watch runs on each.
    for (cmd, args) in [
        ("status", json!({})),
        ("roster", json!({})),
        ("recruit_board", json!({})),
        ("visits_desk", json!({})),
        ("portal_desk", json!({})),
        ("nil_desk", json!({})),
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
    // Turning a trade call down is no move: nothing to ask.
    assert!(big::gate(g.world.as_ref(), "fo_call", &json!({ "k": 0, "yes": false })).is_none());
    let _ = std::fs::remove_dir_all(dir);
}
