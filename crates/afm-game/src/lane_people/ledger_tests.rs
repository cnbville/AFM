//! Where a promise stands (sanity check seed 402, hands-on J5): your
//! ledger shows each open promise's state with its reason, the test it is
//! judged by and the days it is read and judged; behind or owed first;
//! every open promise listed, the closed ones folded; a booster's clean
//! program reads behind on the day one of your players is arrested.

use afm_engine::calendar::{Date, Level, Weekday, day_text};
use afm_engine::game::stats::{GameStats, StatLine};
use afm_engine::player::PlayingTime;
use afm_engine::positions::Position;
use afm_engine::world::data::Division;
use afm_engine::world::folk::arrests::ArrestRuling;
use afm_engine::world::folk::cast::{CastRef, Role, Want};
use afm_engine::world::folk::rules::Response;
use afm_engine::world::folk::talks::{self, Promise, PromiseKind, PromiseTo};
use afm_engine::world::folk::{Team, promise};
use afm_engine::world::seat::{Job, SeatGame, You};
use afm_engine::world::{Stage, World, WorldOptions};
use serde_json::{Value, json};

use crate::Game;
use crate::views::date_text;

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

/// The tiny world with your career at a college and `n` linebackers of
/// yours, here for every game.
fn world(n: usize) -> (World, usize, Vec<u32>) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let coach = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    let arrived = w.today.add(-300);
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    assert_eq!(v.len(), n, "the tiny world has {n} boys to make yours");
    let mut ids = Vec::new();
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.player.position = Position::LB;
        q.trust = 0.5;
        q.trust_in = coach;
        let id = q.player.id;
        w.programs[p].roster.push(i);
        w.training.arrived.push((id, arrived));
        ids.push(id);
    }
    (w, p, ids)
}

/// One of your games on `d`: each man's defensive snaps.
fn game(w: &mut World, p: usize, d: Date, lines: &[(u32, u32)]) {
    let opp = (0..w.programs.len()).find(|&j| j != p).unwrap();
    let mut stats = GameStats::default();
    for &(who, snaps) in lines {
        stats.players[0].insert(who, StatLine { snaps_def: snaps, tackles: 3, games: 1, ..Default::default() });
    }
    w.seat_games.push(SeatGame {
        date: d,
        level: Level::College,
        teams: [p, opp],
        names: [w.program_name(p).to_string(), w.program_name(opp).to_string()],
        stats,
        replay: Vec::new(),
        marks: Vec::new(),
        gone: Vec::new(),
        spread: None,
        neutral: false,
        talks: Default::default(),
        whistle: None,
        mine: None,
        hurt: Vec::new(),
        rested: Vec::new(),
    });
}

/// A promise said today, judged on `due`.
fn said(w: &mut World, to: PromiseTo, kind: PromiseKind, due: Date) {
    let team = Team::seat(w);
    let (made, who) = (w.today, "a man of yours".to_string());
    w.folk.promises.push(Promise { made, due, who, team, ..Promise::blank(to, kind) });
}

/// The first Monday at least two weeks out.
fn monday_after(d: Date) -> Date {
    let mut m = d.add(14);
    while m.weekday() != Weekday::Mon {
        m = m.add(1);
    }
    m
}

fn game_with(w: World) -> Game {
    let dir = std::env::temp_dir().join(format!("afm-ledger-{}-{}", std::process::id(), w.today.0));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::new(dir);
    g.world = Some(w);
    g
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn rows(v: &Value, key: &str) -> Vec<Value> {
    v[key].as_array().cloned().unwrap_or_default()
}

#[test]
fn a_promise_behind_reads_behind_with_its_reason_and_every_open_one_shows() {
    let (mut w, p, ids) = world(15);
    let start = w.today;
    let mon = monday_after(start);
    let due = mon.add(120);
    // A start for the first man, a start for the second, his position for
    // twelve more: fourteen open promises, more than the old ledger's twelve.
    talks::promise(&mut w, PromiseTo::Player(ids[0]), PromiseKind::Start, 0);
    let k0 = w.folk.promises.len() - 1;
    w.folk.promises[k0].due = due;
    said(&mut w, PromiseTo::Player(ids[1]), PromiseKind::Start, due.add(-7));
    for &id in &ids[2..14] {
        said(&mut w, PromiseTo::Player(id), PromiseKind::Position(Position::LB as u8), due.add(30));
    }
    // And one already kept.
    said(&mut w, PromiseTo::Player(ids[14]), PromiseKind::Start, start);
    let last = w.folk.promises.len() - 1;
    w.folk.promises[last].kept = Some(true);

    // Two games: the first man on the field for 10 of 60 snaps, the second
    // for all of them. Monday's read puts the first man's promise behind.
    game(&mut w, p, mon.add(-9), &[(ids[0], 10), (ids[1], 60)]);
    game(&mut w, p, mon.add(-2), &[(ids[0], 10), (ids[1], 60)]);
    w.today = mon;
    promise::week(&mut w, mon);
    assert_eq!(promise::State::of(w.folk.promises[k0].state), promise::State::Behind, "the read");
    // Wednesday, before anything new.
    w.today = mon.add(2);
    w.played = 0;
    let mut g = game_with(w);

    let a = ok(&mut g, "people_agenda", json!({}));
    let open = rows(&a, "promises");
    assert_eq!(open.len(), 14, "every open promise shows: {open:#?}");
    let first = &open[0];
    assert_eq!(first["state"], "behind", "behind sorts first: {first}");
    assert_eq!(first["stateName"], "Behind");
    assert_eq!(first["index"], k0);
    let why = first["why"].as_str().unwrap();
    assert!(why.contains("10 of 60 snaps against"), "the last game he played: {why}");
    assert!(why.contains("Started in 0 of his 2 games so far."), "his count: {why}");
    let test = first["test"].as_str().unwrap();
    assert!(test.contains("a start (half the most snaps on his side of the ball)"), "{test}");
    assert!(test.contains("3 of every 4 games he's healthy for"), "{test}");
    assert_eq!(first["read"], day_text(mon), "the Monday read it stands on");
    assert_eq!(first["next"], day_text(mon.add(7)), "the next read");
    assert_eq!(first["due"], date_text(due));
    // The rest are on track, by the day each is judged.
    let rest: Vec<&str> = open[1..].iter().map(|r| r["state"].as_str().unwrap()).collect();
    assert!(rest.iter().all(|s| *s == "on_track"), "{rest:?}");
    assert_eq!(open[1]["index"], k0 + 1, "the second start is judged first");
    assert!(open[1]["why"].as_str().unwrap().contains("Started in 2 of his 2 games so far."), "{}", open[1]);
    for r in &open {
        assert!(!r["test"].as_str().unwrap_or("").is_empty(), "every open promise says its test: {r}");
    }
    assert!(open[2]["test"].as_str().unwrap().contains("He's still at"), "a position's test: {}", open[2]);
    // The kept one folds below.
    let closed = rows(&a, "closed");
    assert_eq!(closed.len(), 1, "{closed:#?}");
    assert_eq!(closed[0]["state"], "kept");

    // His page carries the same row.
    let page = ok(&mut g, "people_player", json!({ "id": ids[0] }));
    let his = rows(&page, "promises");
    assert_eq!(his.len(), 1, "{his:#?}");
    assert_eq!(his[0]["stateName"], "Behind");
    assert_eq!(his[0]["why"], first["why"]);
}

#[test]
fn a_clean_program_reads_behind_on_the_first_arrest_since() {
    let (mut w, _, ids) = world(1);
    let team = Team::seat(&w).unwrap();
    let today = w.today;
    let to = PromiseTo::Cast(CastRef::new(team, Role::Booster, 0), 0);
    said(&mut w, to, PromiseKind::Booster(Want::Clean), today.add(200));
    let k = w.folk.promises.len() - 1;
    let mut g = game_with(w);
    let a = ok(&mut g, "people_agenda", json!({}));
    let row = rows(&a, "promises").into_iter().find(|r| r["index"] == k).unwrap();
    assert_eq!(row["state"], "on_track", "clean so far: {row}");
    assert!(row["test"].as_str().unwrap().starts_with("No case or arrest against your players"), "{row}");
    assert_eq!(row["read"], Value::Null, "judged on its day, not each Monday");

    // One of your players is arrested and you rule on it.
    let w = g.world.as_mut().unwrap();
    let case = today.add(3);
    w.folk.rules.arrests.push(ArrestRuling {
        id: ids[0],
        case,
        charge: "a DUI arrest".into(),
        response: Response::Talk,
        date: case,
        star: false,
        court: false,
        held: 0,
        captain: 0,
    });
    w.today = today.add(4);
    let a = ok(&mut g, "people_agenda", json!({}));
    let row = rows(&a, "promises").into_iter().find(|r| r["index"] == k).unwrap();
    assert_eq!(row["state"], "behind", "{row}");
    assert_eq!(row["stateName"], "Behind");
    let why = row["why"].as_str().unwrap();
    assert!(why.contains("a DUI arrest"), "the case that breaks it: {why}");
}

/// Promises in your own words (custom promises PW1): in a one-on-one the
/// builder offers the facts that fit him, the card says how it's judged,
/// giving your word puts your line and his answer in the meeting and the
/// promise on the ledger with your words, and cutting him then names it
/// on the confirm card.
#[test]
fn your_word_in_a_meeting_lands_on_the_ledger_and_a_cut_names_it() {
    let (mut w, _, ids) = world(1);
    let id = ids[0];
    let sid = talks::start_talk_on(&mut w, id, talks::Topic::Subject(talks::Subject::Role)).unwrap();
    let mut g = game_with(w);
    let scene = ok(&mut g, "people_scene", json!({ "id": sid }));
    assert_eq!(scene["promise"], true, "you can give him your word here");
    let facts = ok(&mut g, "people_promise_facts", json!({ "id": sid }));
    assert_eq!(facts["care"], true);
    let roster = rows(&facts, "facts").into_iter().find(|f| f["key"] == "roster").expect("his place is a fact");
    let words = "You've got a home here.";
    let draft = json!({ "id": sid, "fact": roster["code"], "span": 0, "words": words });
    let card = ok(&mut g, "people_promise_preview", draft.clone());
    assert!(card["plain"].as_str().unwrap().contains("keeps his place"), "{card}");
    assert!(!rows(&card, "judged").is_empty() && !rows(&card, "sees").is_empty());
    let after = ok(&mut g, "people_promise_make", draft);
    let lines = rows(&after, "lines");
    assert!(lines.iter().any(|l| l["by"] == 1 && l["typed"] == words), "your line");
    assert_eq!(lines.last().map(|l| l["by"].clone()), Some(json!(2)), "he answers");
    let agenda = ok(&mut g, "people_agenda", json!({}));
    let row = rows(&agenda, "promises").into_iter().find(|r| r["words"] == words).expect("on the ledger");
    assert!(row["what"].as_str().unwrap().contains("keeps his place"));
    // Cutting him asks first and names your word.
    let no = g.call("college_cut", &json!({ "id": id })).unwrap_err();
    let v: Value = serde_json::from_str(&no).unwrap();
    let word = rows(&v["confirm"], "word");
    assert_eq!(word.len(), 1, "{v}");
    assert!(word[0].as_str().unwrap().contains("keeps his place"));
}

/// A plan that lands later names your word too (UI lane L6 with PW1): a cut
/// filed for the cutdown asks when you file it, and the card says which
/// promise it breaks, as a release today would.
#[test]
fn a_cut_filed_for_the_cutdown_names_your_word() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let t = (0..w.clubs.len())
        .filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    let i = *w.clubs[t]
        .roster
        .iter()
        .find(|&&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == afm_engine::world::pro::Status::Roster))
        .expect("a man on your 53");
    let (id, name) = (w.people[i].player.id, w.people[i].name.clone());
    let due = w.today.add(200);
    said(&mut w, PromiseTo::Player(id), PromiseKind::Start, due);
    let mut g = game_with(w);
    let no = g.call("fo_plan", &json!({ "id": id, "cut": "release" })).unwrap_err();
    let v: Value = serde_json::from_str(&no).unwrap();
    assert_eq!(v["confirm"]["cmd"], "fo_plan", "{v}");
    let word = rows(&v["confirm"], "word");
    assert_eq!(word.len(), 1, "{v}");
    assert!(word[0].as_str().unwrap().contains(&name), "{v}");
}

/// Where your own people and your own job stand reaches the screens: a
/// player's page, the Boss tab and your contract, his term grades, and what
/// you're waiting on on the agenda and on Home.
#[test]
fn stands_grades_and_what_you_wait_on_reach_the_screens() {
    let (mut w, _, ids) = world(15);
    let coach = (0..w.coaches.len()).find(|&c| w.coaches[c].job.is_none()).expect("a coach out of work");
    let by = w.today.add(3);
    w.folk.hiring.talks.push(afm_engine::world::folk::hiring::Talk {
        coach,
        opened: w.today,
        thinking: Some((by, Default::default())),
        ..Default::default()
    });
    let mut g = game_with(w);
    let p = ok(&mut g, "people_player", json!({ "id": ids[0] }));
    assert!(p["stand"]["hand"].is_string(), "{}", p["stand"]);
    let boss = ok(&mut g, "people_boss", json!({}));
    let you = ok(&mut g, "career_page", json!({}));
    assert!(boss["stand"]["hand"].is_string());
    assert_eq!(boss["stand"], you["stand"], "one read of your job");
    let grades = ok(&mut g, "school_grades", json!({ "id": ids[0] }));
    assert!(rows(&grades, "rows").iter().any(|r| r["what"] == "Last term"), "{grades}");
    let waits = rows(&ok(&mut g, "people_agenda", json!({})), "waitingOn");
    assert!(waits.iter().any(|r| r["by"] == json!(afm_engine::calendar::text::day_text(by))), "{waits:?}");
    assert_eq!(rows(&ok(&mut g, "dashboard", json!({})), "waiting_on"), waits);
}

/// The Rules tab on an arrest: the ruling waits at the top of your rulings,
/// then stands in the list beside the team-rule ones; a man suspended
/// indefinitely shows what ends it in place of a date, and taking him back
/// asks first.
#[test]
fn an_arrest_ruling_shows_on_the_rules_tab_and_its_suspension_ends_there() {
    let (mut w, _, ids) = world(2);
    let who = ids[0];
    let i = afm_engine::world::folk::person(&w, who).unwrap();
    afm_engine::world::folk::courts::amateur(&mut w, i, "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.a == who as u64 && !s.done).cloned().expect("it comes to you");
    w.today = s.date;
    let mut g = game_with(w);
    let r = ok(&mut g, "people_rules", json!({}));
    assert_eq!(rows(&r, "waiting").len(), 1, "{r}");
    assert_eq!(r["waiting"][0]["id"], s.id);
    assert!(rows(&r, "rulings").is_empty());

    afm_engine::world::folk::scene::open(g.world.as_mut().unwrap(), s.id).unwrap();
    afm_engine::world::folk::scene::answer(g.world.as_mut().unwrap(), s.id, 520).unwrap();
    let r = ok(&mut g, "people_rules", json!({}));
    assert!(rows(&r, "waiting").is_empty(), "ruled");
    let row = &r["rulings"][0];
    assert_eq!(
        (row["rule"].as_str(), row["response"].as_str()),
        (Some("A DUI"), Some("suspended indefinitely")),
        "{row}"
    );
    let out = &r["out"][0];
    assert_eq!((&out["id"], &out["through"], &out["back"]), (&json!(who), &Value::Null, &json!(true)), "{out}");
    assert!(out["until"].as_str().unwrap().contains("reinstate"), "{out}");

    let e = g.call("people_reinstate", &json!({ "id": who })).unwrap_err();
    assert!(e.contains("Reinstate"), "it asks first: {e}");
    let r = ok(&mut g, "people_reinstate", json!({ "id": who, "confirmed": true }));
    assert!(rows(&r, "out").is_empty() && r["said"].as_str().unwrap().contains("reinstated"), "{r}");
    assert_eq!(r["rulings"][0]["response"], "reinstated");
    assert_eq!(rows(&r, "rulings").len(), 2);
}

/// The Rules tab says how your men show up to lifts, and a skipped lift
/// opens his case from the stop once.
#[test]
fn a_skipped_lift_is_taken_up_under_your_rules() {
    use afm_engine::training::attend::rule::Skips;
    use afm_engine::world::folk::rules::RuleKind;
    let (mut w, _, ids) = world(2);
    w.folk.rules.set_rule(RuleKind::Lifts, 1);
    let who = ids[0];
    let two = [0, 2, 0, 0, 0];
    w.training.skips.men.insert(who, Skips { weeks: two, open: two, ..Default::default() });
    let mut g = game_with(w);
    let r = ok(&mut g, "people_rules", json!({}));
    let line = rows(&r, "kinds").into_iter().find(|x| x["key"] == "lifts").expect("its own line");
    assert_eq!(line["strict"], 1);
    assert!(line["now"].as_str().unwrap().contains("skipped 2 lifts"), "{line}");
    assert!(g.call("people_rule_case", &json!({ "id": ids[1] })).unwrap_err().contains("no skipped lift"));
    let sid = ok(&mut g, "people_rule_case", json!({ "id": who }))["scene"].clone();
    let s = ok(&mut g, "people_scene", json!({ "id": sid }));
    assert!(s.to_string().contains("lift"), "{s}");
    assert!(g.call("people_rule_case", &json!({ "id": who })).unwrap_err().contains("already"));
}

/// A captaincy taken away stands in your rulings with the way to give it
/// back, on his moves too; giving it back asks first, and both go once it is
/// done.
#[test]
fn a_captaincy_taken_away_is_given_back_from_the_rules_tab() {
    use afm_engine::world::folk::captain::taken;
    let (mut w, p, ids) = world(3);
    let who = ids[0];
    let i = afm_engine::world::folk::person(&w, who).unwrap();
    w.programs[p].captains = vec![i];
    afm_engine::world::folk::courts::amateur(&mut w, i, "a DUI", 1);
    let s = w.folk.scenes.iter().find(|s| s.a == who as u64 && !s.done).cloned().expect("it comes to you");
    w.today = s.date;
    let moves = |w: &World| {
        let v = crate::lane_core::moves::player(w, who);
        v.into_iter().find(|m| m["k"] == "captaincy_back")
    };
    assert!(moves(&w).is_none(), "nothing to give back yet");
    let mut g = game_with(w);
    let w = g.world.as_mut().unwrap();
    afm_engine::world::folk::scene::open(w, s.id).unwrap();
    afm_engine::world::folk::scene::answer(w, s.id, taken::SEASON).unwrap();
    afm_engine::world::folk::scene::answer(w, s.id, taken::ALONE).unwrap();
    assert!(w.programs[p].captains.is_empty());
    assert!(moves(w).is_some_and(|m| m["why"].is_null()));
    let r = ok(&mut g, "people_rules", json!({}));
    let row = &r["rulings"][0];
    assert_eq!((&row["response"], &row["captaincy_back"]), (&json!("stripped of his captaincy"), &json!(who)), "{row}");
    let e = g.call("people_captaincy_back", &json!({ "id": who })).unwrap_err();
    assert!(e.contains("captaincy back?"), "it asks first: {e}");
    let r = ok(&mut g, "people_captaincy_back", json!({ "id": who, "confirmed": true }));
    assert!(
        r["said"].as_str().unwrap().contains("a captain again") && r["rulings"][0]["captaincy_back"].is_null(),
        "{r}"
    );
    let w = g.world.as_ref().unwrap();
    assert!(w.programs[p].captains == [i] && moves(w).is_none());
}

/// A pro's status says he is suspended, and by whom, for as long as he sits.
#[test]
fn a_suspended_pros_status_says_so() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let t = (0..w.clubs.len())
        .filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    let i = w.clubs[t].roster[0];
    w.people[i].pro.as_mut().unwrap().suspended = 2;
    let text = |w: &World| crate::views::status_text(w, &w.people[i]);
    assert_eq!(text(&w), "Suspended by the league, 2 games to sit");
    w.people[i].pro.as_mut().unwrap().suspended = 0;
    assert_eq!(text(&w), "");
}
