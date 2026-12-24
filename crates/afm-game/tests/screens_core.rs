//! Lane 9, the screens' core: the inbox files and clears its mail, a letter
//! opens, is answered and saved, notes and "my players" keep, and every core
//! page's data comes back on a small world at a college seat.

mod common;

use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// Unread portal memos: players of yours who entered the portal today.
fn portal_mail(mail: &Value) -> u64 {
    let rows = mail["rows"].as_array().unwrap();
    rows.iter()
        .filter(|r| r["unread"] == true && r["keys"].as_array().is_some_and(|k| k.iter().any(|x| x == "Portal")))
        .count() as u64
}

#[test]
fn the_desk_files_answers_and_clears_its_mail() {
    let dir = std::env::temp_dir().join(format!("afm-core-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 11, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));

    // The welcome letter is waiting, unread, with its big moment, beside
    // your No. 2's first note of the guided week (lane 8, H12).
    // The world's own mail of that morning may come beside them: a player
    // of yours entering the portal in a coaching-change window still open
    // when you take the job (seed 11's Michigan on main b928a3c).
    let mail = ok(&mut g, "mail", json!({}));
    let world = portal_mail(&mail);
    assert_eq!(mail["unread"], 2 + world, "{mail}");
    // "Asking for you" answers: its count is the list's length, and an open
    // urgent card or none comes with it.
    let asking = ok(&mut g, "talk_asking", json!({}));
    assert_eq!(mail["asking"], asking["items"].as_array().unwrap().len(), "{mail} {asking}");
    for i in asking["items"].as_array().unwrap() {
        assert!(i["id"].is_string() && i["name"].is_string() && i["text"].is_string(), "{i}");
    }
    let welcome =
        mail["rows"].as_array().unwrap().iter().find(|r| r["head"] == "school").unwrap_or_else(|| panic!("{mail}"));
    let id = welcome["id"].as_str().unwrap().to_string();
    assert_eq!(ok(&mut g, "status", json!({}))["reveals"], 1);
    let reveals = ok(&mut g, "reveals", json!({}))["moments"].clone();
    assert_eq!(reveals[0]["kind"], "hire", "{reveals}");
    assert_eq!(ok(&mut g, "status", json!({}))["reveals"], 0);
    let letter = ok(&mut g, "letter", json!({ "id": id }));
    assert_eq!(letter["head"], "school", "{letter}");
    assert_eq!(ok(&mut g, "mail", json!({}))["unread"], 1 + world);

    // Saved mail survives the 30-day clearing; the rest goes.
    ok(&mut g, "mail_set", json!({ "id": id, "saved": true }));
    ok(&mut g, "holiday", json!({ "days": 45 }));
    // Each ask says who he is and whether Continue holds for it, and its
    // card what your staff knows and what happens if they take it; the
    // small ones go to your position coaches in one press (screen gaps
    // 12-22, gap 8).
    let asking = ok(&mut g, "talk_asking", json!({}));
    let items = asking["items"].as_array().unwrap();
    for i in items {
        assert!(i["who"].is_string() && i["tag"].is_string() && i["wait"].is_string(), "{i}");
    }
    let now = items.iter().filter(|i| i["tag"] == "Now").count();
    let waiting = afm_engine::world::folk::scene::waiting(g.world.as_ref().unwrap()).len();
    assert!(now <= waiting, "Now only where a meeting rings: {now} rows, {waiting} meetings");
    if !items.is_empty() {
        let know = asking["stops"]["know"].as_array().expect("its card");
        assert!(know.iter().any(|k| k["head"] == "If your staff takes it"), "{know:?}");
    }
    if asking["hand"].is_object() {
        let n = items.iter().filter(|i| i["small"] == true).count();
        assert!(g.call("talk_asking_hand", &json!({})).is_err(), "it asks first");
        let r = ok(&mut g, "talk_asking_hand", json!({ "confirmed": true }));
        assert_eq!(r["done"], true, "{r}");
        let after = ok(&mut g, "talk_asking", json!({}));
        assert!(after["items"].as_array().unwrap().len() < items.len() || n == 0, "{after}");
    }
    // Every page finds people by binary search on their id (`person_index`).
    let w = g.world.as_ref().unwrap();
    assert!(w.people.windows(2).all(|p| p[0].player.id < p[1].player.id), "people stay in id order");
    // Speed lane SP4: the Data pages and the desks find a man by that
    // binary search (`World::person_at`) or the sampled finder
    // (`PersonFinder`), not a map of everyone; for every id the open
    // tallies hold (none yet in this world's January), every seventh man
    // on the list and ids no one holds, both find the place the map found.
    let by_id: std::collections::HashMap<u32, usize> =
        w.people.iter().enumerate().map(|(k, p)| (p.player.id, k)).collect();
    let mut ids: Vec<u32> = w.tallies.players.rows().iter().map(|(_, p)| p.id).collect();
    for (_, s) in w.tallies.squads.rows() {
        ids.extend(s.starters.iter().map(|x| x.0));
    }
    let last = w.people.last().map_or(0, |p| p.player.id);
    ids.extend([0, 1, last, last + 1, u32::MAX]);
    ids.extend(w.people.iter().step_by(7).flat_map(|p| [p.player.id, p.player.id + 1]));
    let find = w.person_finder();
    for id in ids {
        assert_eq!(w.person_at(id), by_id.get(&id).copied(), "player {id}");
        assert_eq!(find.at(w, id), by_id.get(&id).copied(), "player {id}, the finder");
    }
    let mail = ok(&mut g, "mail", json!({}));
    let rows = mail["rows"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["id"] == id.as_str()), "the saved welcome letter stays");
    assert!(rows.len() > 1, "new mail arrived: {mail}");
    for r in rows.iter().filter(|r| r["saved"] == false) {
        assert!(r["clears_in"].is_null() || r["clears_in"].as_i64().unwrap() <= 10, "{r}");
    }
    // Every keyword the filter offers counts real mail; search finds letters.
    let keyed: i64 = mail["keywords"].as_array().unwrap().iter().map(|k| k["count"].as_i64().unwrap()).sum();
    assert!(keyed > 0, "{mail}");
    assert_eq!(ok(&mut g, "mail", json!({ "q": "zzzz-no-such-word" }))["rows"].as_array().unwrap().len(), 0);

    // The ⌘K bar: nothing under two letters, a person by name whatever the
    // case (twelve at most, the rest counted), a letter by its subject, and
    // a plain empty answer when nothing matches.
    let group = |v: &Value, name: &str| v["groups"].as_array().unwrap().iter().find(|x| x["name"] == name).cloned();
    assert!(ok(&mut g, "find", json!({ "q": "a" }))["groups"].as_array().unwrap().is_empty());
    assert!(ok(&mut g, "find", json!({ "q": "  " }))["groups"].as_array().unwrap().is_empty());
    assert!(ok(&mut g, "find", json!({ "q": "zzzz-no-such-word" }))["groups"].as_array().unwrap().is_empty());
    let who = g.world.as_ref().unwrap().people[g.world.as_ref().unwrap().people.len() / 2].name.clone();
    let lower = ok(&mut g, "find", json!({ "q": who.to_lowercase() }));
    let upper = ok(&mut g, "find", json!({ "q": who.to_uppercase() }));
    assert_eq!(lower, upper, "case does not matter");
    let players = group(&lower, "Players").unwrap_or_else(|| panic!("{who} is found: {lower}"));
    let items = players["items"].as_array().unwrap();
    assert!(items.len() <= 12 && players["more"].as_u64().is_some(), "{players}");
    assert!(items.iter().any(|i| i["name"] == who.as_str()), "{who} is among {players}");
    // A word that many names hold is counted past the twelve shown.
    let many = ok(&mut g, "find", json!({ "q": "an" }));
    let many = group(&many, "Players").unwrap();
    assert_eq!(many["items"].as_array().unwrap().len(), 12, "{many}");
    assert!(many["more"].as_u64().unwrap() > 0, "{many}");
    let subject = rows.iter().find(|r| r["id"] == id.as_str()).map(|r| r["subject"].as_str().unwrap().to_string());
    if let Some(subject) = subject.filter(|s| s.chars().count() >= 2 && !s.contains("[[")) {
        let found = ok(&mut g, "find", json!({ "q": subject }));
        let mails = group(&found, "Mail").unwrap_or_else(|| panic!("the letter is found by its subject: {found}"));
        assert!(mails["items"].as_array().unwrap().len() <= 5);
        assert!(mails["items"].as_array().unwrap().iter().any(|m| m["id"] == id.as_str()), "{mails}");
    }

    // An answer does what it says once, and is kept.
    if let Some(r) = rows.iter().find(|r| r["answers"].as_u64().unwrap_or(0) > 0 && r["answered"].is_null()) {
        let a = ok(&mut g, "mail_answer", json!({ "id": r["id"], "pick": 0 }));
        assert_eq!(a["answered"], 0, "{a}");
        assert!(
            g.call("mail_answer", &json!({ "id": r["id"], "pick": 0 })).is_err()
                || ok(&mut g, "letter", json!({ "id": r["id"] }))["answered"] == 0
        );
    }

    // My players, notes and the finder.
    let roster = ok(&mut g, "roster", json!({}));
    let pid = roster["rows"][0]["id"].as_u64().unwrap();
    // An answer above may have listed players already (the portal day's
    // "Add all named"): count what is there before adding mine.
    let before = ok(&mut g, "my_players", json!({}))["rows"].as_array().unwrap().len();
    assert_eq!(ok(&mut g, "list_add", json!({ "id": pid }))["listed"], true);
    ok(
        &mut g,
        "note_write",
        json!({ "text": "Quick feet.", "page": "Player page", "about": { "kind": "player", "id": pid }, "about_name": "him" }),
    );
    let mine = ok(&mut g, "my_players", json!({}));
    assert_eq!(mine["rows"].as_array().unwrap().len(), before + 1, "{mine}");
    let notes = ok(&mut g, "notes_all", json!({}));
    assert!(notes["notes"].as_array().unwrap().iter().any(|n| n["text"] == "Quick feet."), "{notes}");
    let found = ok(&mut g, "finder", json!({ "filters": [{ "field": "listed", "value": true }] }));
    assert_eq!(found["total"], before + 1, "{found}");
    assert_eq!(
        ok(&mut g, "list_remove", json!({ "id": pid }))["listed"],
        true,
        "a player with a note stays on the list"
    );

    // Every core page answers.
    let p = ok(&mut g, "profile", json!({ "id": pid }));
    for k in ["level_rating", "measurables", "key_mental", "fit", "seasons", "with_you", "recruiting"] {
        assert!(p.get(k).is_some(), "the player page has {k}");
    }
    assert!(p["key_mental"].as_array().unwrap().len() <= 5);
    assert!(p.get("potential_true").is_none() && p.get("ceiling").is_none(), "nothing hidden");
    // His level rating says where it stands (sanity check O3): a number on
    // his group's 1-99 scale with its words, and its hover says what it is
    // and names the range the lists show for the same read.
    let lv = p["level_rating"].clone();
    assert!(lv.is_null() || lv.is_object(), "{lv}");
    if lv.is_object() {
        let n = lv["n"].as_u64().unwrap_or(0);
        let words = lv["words"].as_str().unwrap_or("");
        assert!((1..=99).contains(&n) && words.starts_with("among "), "{lv}");
        let help = ok(&mut g, "help_level", json!({ "p": pid }));
        assert_eq!(help["title"], format!("{n} {words}"), "{help}");
        assert_eq!(help["rating"], n, "{help}");
        let r = p["ovr"].as_array().unwrap_or_else(|| panic!("a read behind the standing: {p}"));
        let shown = |v: &Value| if v.as_u64().unwrap_or(0) >= 100 { "99+".to_string() } else { v.to_string() };
        let range = format!("Lists show the same read as his rating, a range: {}-{}.", shown(&r[0]), shown(&r[1]));
        assert!(help["what"].as_str().is_some_and(|w| w.ends_with(&range)), "{help}");
    }
    let home = ok(&mut g, "dashboard", json!({}));
    assert!(!home["slides"].as_array().unwrap().is_empty(), "{home}");
    // The Home hero's three slides come first (lane 16), the season's own after.
    let kinds: Vec<&str> = home["slides"].as_array().unwrap().iter().filter_map(|s| s["kind"].as_str()).collect();
    assert_eq!(kinds[..3], ["stadium", "story", "room"], "{kinds:?}");
    let a = &home["slides"][0]["hero"];
    assert!(a["road"].is_array() && a["team"]["name"].is_string() && a["captains"].is_array(), "{a}");
    assert!(home["slides"][1]["hero"]["bars"].as_array().is_some_and(|b| !b.is_empty()), "{}", home["slides"][1]);
    assert!(home["slides"][2]["hero"]["facts"].as_array().is_some_and(|f| !f.is_empty()), "{}", home["slides"][2]);
    // Everyone in the team photo appears once.
    let c = &home["slides"][2]["hero"];
    let mut photo: Vec<u64> = ["back", "mid", "st", "caps"]
        .iter()
        .flat_map(|k| c[*k].as_array().into_iter().flatten().filter_map(|p| p["id"].as_u64()))
        .collect();
    let all = photo.len();
    photo.sort_unstable();
    photo.dedup();
    assert_eq!(photo.len(), all, "a player twice in the team photo: {c}");
    // "People to know first" lives only in the first week (H2); the
    // holiday above is long past it. The week itself is `handbook.rs`'s.
    assert!(home["know"].is_null(), "People to know first after the first week: {}", home["know"]);
    // The hover card names the season it shows by its year, and the season
    // still being played (a college season is filed only when its title game
    // finishes) is its own line, marked as so far.
    let peek = ok(&mut g, "peek", json!({ "kind": "player", "id": pid }));
    if let Some(label) = peek["last_label"].as_str() {
        assert!(label.ends_with(" season") && label[..4].parse::<i32>().is_ok(), "{peek}");
        assert!(peek["last"].as_str().is_some_and(|l| !l.starts_with("20")), "the year is in the label only: {peek}");
    }
    if let Some(label) = peek["now_label"].as_str() {
        assert!(label.contains(", so far (") && peek["now"].is_string(), "{peek}");
        if let Some(last) = peek["last_label"].as_str() {
            assert!(last[..4] < label[..4], "the so-far season comes after the last filed one: {peek}");
        }
    }
    let both = ok(&mut g, "compare", json!({ "ids": [pid] }));
    assert_eq!(both["players"][0]["last_label"], peek["last_label"], "{both}");
    // One form of the level rating on every page that shows it.
    assert_eq!(peek["level_rating"], lv, "{peek}");
    assert_eq!(both["players"][0]["level_rating"], lv, "{both}");
    for (cmd, args) in [
        ("find", json!({ "q": "Te" })),
        ("leaders", json!({})),
        ("situations", json!({})),
        ("decisions", json!({})),
        ("concepts", json!({})),
        ("your_numbers", json!({})),
        ("next_opponent", json!({})),
        ("prospects", json!({})),
        ("prospects", json!({ "level": "hs" })),
        ("prospect_card", json!({ "id": pid })),
        ("draft_data", json!({})),
        ("draft_data", json!({ "tab": "clubs" })),
        ("recruit_data", json!({})),
        ("recruit_data", json!({ "tab": "pipelines" })),
        ("portal_data", json!({})),
        ("coach_data", json!({})),
        ("coach_data", json!({ "level": "nfl", "role": "hc", "window": 0 })),
        ("coach_data", json!({ "level": "hs" })),
        ("money_data", json!({})),
        ("money_data", json!({ "kind": "nfl", "id": 3 })),
        ("money_data", json!({ "kind": "hs", "id": 5 })),
        ("infractions_world", json!({ "division": "all" })),
        ("infractions_world", json!({ "level": "nfl" })),
        ("infractions_world", json!({ "level": "hs", "state": "all" })),
        ("history", json!({})),
        ("history", json!({ "tab": "drafts" })),
        ("brackets", json!({})),
        ("feed", json!({ "kind": "national" })),
        ("calendar_month", json!({})),
        ("career_page", json!({})),
        ("team_page", json!({})),
        ("compare", json!({ "ids": [pid, roster["rows"][1]["id"]] })),
    ] {
        ok(&mut g, cmd, args);
    }
    // Compare shows only the skills in play at the compared men's positions,
    // the player page's own list (`attr_view`'s `in_play`), the union of
    // both spots for men at different ones; `all` shows all 67.
    let rows = roster["rows"].as_array().unwrap();
    let a = &rows[0];
    let b = rows.iter().find(|r| r["pos"] != a["pos"]).expect("a roster with two positions");
    let in_play = |g: &mut Game, id: &Value| -> std::collections::BTreeSet<String> {
        let v = ok(g, "attr_view", json!({ "id": id }));
        v["skills"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["in_play"] == true)
            .map(|s| s["key"].as_str().unwrap().to_string())
            .collect()
    };
    let keys = |c: &Value, i: usize| -> std::collections::BTreeSet<String> {
        c["players"][i]["groups"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|gr| gr["attrs"].as_array().unwrap().iter().map(|t| t["key"].as_str().unwrap().to_string()))
            .collect()
    };
    let same = ok(&mut g, "compare", json!({ "ids": [a["id"], a["id"]] }));
    assert_eq!(keys(&same, 0), in_play(&mut g, &a["id"]), "one position shows his own list: {same}");
    let mixed = ok(&mut g, "compare", json!({ "ids": [a["id"], b["id"]] }));
    let union: std::collections::BTreeSet<String> =
        in_play(&mut g, &a["id"]).union(&in_play(&mut g, &b["id"])).cloned().collect();
    assert_eq!(keys(&mixed, 0), union, "two positions show both lists: {mixed}");
    assert_eq!(keys(&mixed, 1), union, "{mixed}");
    assert_eq!(mixed["spots"].as_array().unwrap().len(), 2, "{mixed}");
    let skills = ok(&mut g, "attr_view", json!({ "id": a["id"] }))["skills"].as_array().unwrap().len();
    assert_eq!(mixed["hidden"].as_u64().unwrap() as usize + union.len(), skills, "{mixed}");
    let every = ok(&mut g, "compare", json!({ "ids": [a["id"], b["id"]], "all": true }));
    assert_eq!(keys(&every, 0).len(), skills, "{every}");
    assert_eq!(every["total"].as_u64().unwrap() as usize, skills, "{every}");

    let coach = home["boss"]["name"].as_str().unwrap_or_default().to_string();
    assert!(!coach.is_empty());
    let csv = ok(&mut g, "export_text", json!({ "name": "My Table!", "text": "a,b\n1,2\n" }));
    let path = csv["path"].as_str().unwrap();
    assert!(path.ends_with("my-table.csv"), "{path}");
    assert_eq!(std::fs::read_to_string(path).unwrap(), "a,b\n1,2\n");

    // The no-fire override (Settings, Testing): off at the start, marks the
    // career when turned on, keeps the mark when turned off, and the save's
    // header carries it to Load game.
    let nf = ok(&mut g, "no_fire", json!({}));
    assert!(nf["career"] == true && nf["on"] == false && nf["since"].is_null(), "{nf}");
    let nf = ok(&mut g, "no_fire_set", json!({ "on": true }));
    assert!(nf["on"] == true && nf["since"].is_string(), "{nf}");
    let nf = ok(&mut g, "no_fire_set", json!({ "on": false }));
    assert!(nf["on"] == false && nf["since"].is_string() && nf["spared"].as_array().unwrap().is_empty(), "{nf}");
    ok(&mut g, "save", json!({ "name": "no-fire test" }));
    let lib = ok(&mut g, "library", json!({}));
    assert!(lib["saves"].as_array().unwrap().iter().any(|s| s["meta"]["no_fire"].is_string()), "{lib}");

    // Sandbox mode (Settings, a test switch; no-fire is one of its
    // switches): the no-fire turn above marked the career, every other
    // switch waits; on, the frame shows it; the jump plays days; the save's
    // header carries the mark to Load game.
    let sb = ok(&mut g, "sandbox", json!({}));
    assert!(sb["career"] == true && sb["on"] == true && sb["since"].is_string(), "{sb}");
    let lifted =
        |sb: &Value, k: &str| sb["switches"].as_array().unwrap().iter().any(|s| s["key"] == k && s["lifted"] == true);
    assert!(!lifted(&sb, "film_hours") && !lifted(&sb, "no_fire"), "{sb}");
    let sb = ok(&mut g, "sandbox_switch", json!({ "key": "film_hours", "on": true }));
    assert!(sb["on"] == true && lifted(&sb, "film_hours") && !lifted(&sb, "nil_budget"), "{sb}");
    assert!(g.call("sandbox_switch", &json!({ "key": "nothing", "on": true })).is_err());
    assert_eq!(ok(&mut g, "status", json!({}))["sandbox"], true);
    let before = ok(&mut g, "sandbox", json!({}))["today"].as_str().unwrap().to_string();
    let r = ok(&mut g, "sandbox_jump", json!({ "days": 3 }));
    assert!(r["days"].as_i64().unwrap() >= 3, "{r}");
    let after = ok(&mut g, "sandbox", json!({}))["today"].as_str().unwrap().to_string();
    assert!(after > before, "{before} -> {after}");
    assert!(g.call("sandbox_jump", &json!({ "until": before })).is_err(), "not into the past");
    ok(&mut g, "save", json!({ "name": "sandbox test" }));
    let lib = ok(&mut g, "library", json!({}));
    assert!(lib["saves"].as_array().unwrap().iter().any(|s| s["meta"]["sandbox"].is_string()), "{lib}");
    let sb = ok(&mut g, "sandbox_set", json!({ "on": false }));
    assert!(sb["on"] == false && sb["since"].is_string(), "the mark stays: {sb}");
    assert!(g.call("sandbox_jump", &json!({ "days": 3 })).is_err(), "the jump needs sandbox mode on");
    assert_eq!(ok(&mut g, "status", json!({}))["sandbox"], false);
    let _ = std::fs::remove_dir_all(dir);
}

/// A title keeps the level it was won at (minor bug 293): a program that moved
/// up to FBS keeps its FCS titles as FCS on the world card, the History
/// champions, its banner, its team page, and its job file ("2 FCS titles").
#[test]
fn titles_keep_the_level_they_were_won_at() {
    use afm_engine::world::data::Division;
    use afm_game::views::TeamRef;
    let dir = std::env::temp_dir().join(format!("afm-titles-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 11, "history_years": 2, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job =
        jobs["jobs"].as_array().unwrap().iter().find(|j| j["division"] == "FBS").unwrap_or_else(|| panic!("{jobs}"));
    let p = job["ref"]["id"].as_u64().unwrap() as usize;

    // Every season on record was an FCS title, won before the move up.
    let w = g.world.as_mut().unwrap();
    let prog = &mut w.programs[p];
    assert_eq!(prog.division, Division::FBS);
    for s in prog.seasons.iter_mut() {
        s.division = Some(Division::FCS);
        s.national_title = true;
    }
    let n = prog.seasons.len();
    assert!(n >= 2, "{n} seasons");
    prog.titles = n as u32;
    let name = w.program_name(p).to_string();
    let w = g.world.as_ref().unwrap();

    // The world card's national champions and story leave them out.
    let card = afm_game::cards::card(w);
    assert!(card["world"]["nc"].as_array().unwrap().iter().all(|r| r[0] != name.as_str()), "{}", card["world"]);
    // The story's lines name champions by team, matched whole: a program
    // whose name is part of another's ("Georgia" in "Georgia Tech", "Pitt"
    // in "Pittsburgh Steelers") is not named by it.
    eprintln!("the program: {name}");
    for line in card["world"]["story"].as_array().unwrap() {
        let text = line[1].as_str().unwrap_or("");
        let teams: Vec<&str> = match line[0].as_str().unwrap_or("") {
            "Dynasty" => text.split(" won ").take(1).collect(),
            "The rival" => text.split(", ").take(1).collect(),
            "Everyone else" => text
                .split(". ")
                .next()
                .unwrap_or("")
                .split(", ")
                .filter_map(|x| x.rsplit_once(' ').map(|(t, _)| t))
                .collect(),
            _ => Vec::new(),
        };
        assert!(!teams.contains(&name.as_str()), "{}", card["world"]["story"]);
    }

    // History's champions file them under FCS.
    let champs = ok(&mut g, "history", json!({ "tab": "champions" }));
    let mine: Vec<&Value> =
        champs["body"].as_array().unwrap().iter().filter(|r| r["team"]["name"] == name.as_str()).collect();
    assert_eq!(mine.len(), n, "{champs}");
    assert!(mine.iter().all(|r| r["level"] == "FCS"), "{mine:?}");

    // The banner calls them FCS titles, never national ones.
    let w = g.world.as_ref().unwrap();
    let banner = afm_game::lane_core::hero::slides(w, TeamRef::College(p))[0].clone();
    let text = format!("{} {}", banner["title"], banner["sub"]);
    assert!(text.contains("FCS titles") && !text.contains("national"), "{text}");

    // The team page's seasons and the job file say FCS too.
    let page = ok(&mut g, "team_page", json!({ "kind": "college", "id": p }));
    assert!(page["seasons"].as_array().unwrap().iter().all(|s| s["nat_word"] == "FCS"), "{}", page["seasons"]);
    // The shared template's blocks: twelve units, never lumped, key players
    // from the roster, the conference table with this team in it, and the
    // class and portal books.
    assert_eq!(page["units"]["rows"].as_array().map(Vec::len), Some(12), "{}", page["units"]);
    assert!(page["key_players"].as_array().is_some_and(|k| !k.is_empty() && k.len() <= 3), "{}", page["key_players"]);
    if let Some(rows) = page["table"]["rows"].as_array() {
        assert_eq!(rows.iter().filter(|r| r["this"] == true).count(), 1, "{}", page["table"]);
    }
    assert!(page["books"]["needs"].is_array() && page["books"]["portal"]["in"].is_number(), "{}", page["books"]);
    assert!(page["seasons"].as_array().unwrap().iter().all(|s| s["w"].is_number()), "{}", page["seasons"]);
    // A high school's page is read as a recruiter reads it: the three to
    // know first with where each stands with you, the classes as dots, the
    // rest of the roster, where its players go and its coach.
    let hs_id = g
        .world
        .as_ref()
        .unwrap()
        .people
        .iter()
        .find(|x| x.stage == afm_engine::world::Stage::HighSchool)
        .map(|x| x.hs)
        .unwrap();
    let school = ok(&mut g, "team_page", json!({ "kind": "hs", "id": hs_id }));
    let hs = &school["hs"];
    assert!(hs["prospects"].as_array().is_some_and(|k| !k.is_empty() && k.len() <= 3), "{hs}");
    // No career here, so no college seat: he sees each man's own college interest.
    assert_eq!(hs["college_seat"], false, "{hs}");
    for pr in hs["prospects"].as_array().unwrap().iter().chain(hs["rest"].as_array().unwrap()) {
        assert!(pr["read"].is_array() && pr["stand"].is_string(), "{pr}");
        assert!(["mine", "visited", "none", "away"].contains(&pr["kind"].as_str().unwrap()), "{pr}");
    }
    let dots: usize = hs["classes"].as_array().unwrap().iter().map(|c| c["dots"].as_array().unwrap().len()).sum();
    assert_eq!(dots, hs["judged"].as_u64().unwrap() as usize, "every judged player is a dot: {hs}");
    assert!(hs["places"]["nfl"].is_number() && hs["places"]["rows"].is_array(), "{}", hs["places"]);
    assert!(school["key_players"].is_null(), "a school's three come with its middle");
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"].as_array().unwrap().iter().find(|j| j["ref"]["id"] == p).unwrap();
    assert_eq!(job["titles_text"], format!("{n} FCS titles"), "{job}");
    let _ = std::fs::remove_dir_all(dir);
}
