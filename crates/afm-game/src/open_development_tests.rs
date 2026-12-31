//! Exercise the same commands as the coaching-style and Development screens.
//! Only the generated fixture and its disposable copies are ever opened.
use crate::Game;
use afm_engine::save::{FORMAT_VERSION, OPEN_FORMAT_VERSION, OPEN_WORLD_VERSION, read_meta, read_world, write_world};
use afm_engine::{Attr, Position};
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;

fn call(g: &mut Game, cmd: &str, body: Value) -> Value {
    g.call(cmd, &body).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn version(path: &Path) -> u32 {
    let mut bytes = [0; 12];
    std::fs::File::open(path).unwrap().read_exact(&mut bytes).unwrap();
    assert_eq!(&bytes[..8], b"AFMWORLD");
    u32::from_le_bytes(bytes[8..].try_into().unwrap())
}

fn fresh_world(label: &str) -> (Game, std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("afm-open-{label}-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut g = Game::new(dir.clone());
    let fresh = dir.join("fixture.afmsave");
    let cache = std::env::var_os("AFM_GEN2_TEST_DIR").map(|path| Path::new(&path).join("seed7-04-v2.afmsave"));
    if let Some(source) = cache.as_ref().filter(|path| path.exists()) {
        std::fs::copy(source, &fresh).unwrap();
        g.world = Some(read_world(&fresh).unwrap());
    } else {
        call(&mut g, "build_world", json!({"seed":7,"history_years":1,"scale":0.04,"engine_from":2026}));
        write_world(g.world.as_ref().unwrap(), &fresh, "gen2-test", "", None).unwrap();
        if let Some(path) = &cache {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::copy(&fresh, path).unwrap();
        }
    }
    assert_eq!(version(&fresh), FORMAT_VERSION);
    assert!(!g.world.as_ref().unwrap().open_development());
    (g, dir, fresh)
}

#[test]
fn open_development_career_commands_and_saved_week() {
    let (mut g, dir, fresh) = fresh_world("career");
    let job = call(&mut g, "jobs", json!({"level":"college"}))["jobs"][0]["ref"].clone();
    let mut args = json!({"name":"Test Coach","age":41,"background":"college_assistant","job":job,
                          "start":"head","seed":99,"open_development":true});
    let mut invalid = args.clone();
    invalid["open_development"] = json!("legacy");
    for start in ["start_career", "start_career_seat"] {
        assert!(g.call(start, &invalid).is_err());
        g.world.as_mut().unwrap().options.yearly_growth = true;
        assert!(g.call(start, &args).is_err());
        assert!(g.world.as_ref().unwrap().career.is_none());
        g.world.as_mut().unwrap().options.yearly_growth = false;
    }
    let started = call(&mut g, "start_career_seat", args.clone());
    assert_eq!(started["open_development"], true);
    assert!(g.call("start_career_seat", &args).is_err());
    let w = g.world.as_ref().unwrap();
    let team = w.training_team().unwrap();
    let i = team
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].player.train.pending())
        .max_by_key(|&i| w.people[i].player.position == Position::EDGE)
        .expect("an active practice year");
    let id = w.people[i].player.id;
    println!("seed 7, {} active roster slots, player {} {:?}", team.roster.len(), id, w.people[i].player.position);
    let points = [Attr::FinesseRush.index(), Attr::PlayRecognition.index()];
    call(&mut g, "practice_points", json!({"id":id,"points":points}));
    let dev = call(&mut g, "practice_plan", json!({"id":id,"recovery":2}));
    assert_eq!(dev["plan"]["recovery"], 2);
    assert!(dev["plan"]["instruction"].is_null());
    let snapshot = |game: &Game| {
        let w = game.world.as_ref().unwrap();
        let p = &w.people[i].player;
        (p.attributes, p.train, p.learning, w.career.as_ref().unwrap().open_sessions.clone())
    };
    let untouched = snapshot(&g);
    let args_preview = json!({"id":id, "code":Attr::PlayRecognition.index()});
    let preview = call(&mut g, "player_dev_project", args_preview.clone());
    assert_eq!(preview, call(&mut g, "player_dev_project", args_preview));
    assert_eq!(snapshot(&g), untouched);
    let simulate = |minutes| {
        afm_engine::world::craft_work::focus_projection(
            g.world.as_ref().unwrap(),
            id,
            Attr::PlayRecognition,
            minutes,
            2,
        )
    };
    let (none, half, full) = (simulate(0.0), simulate(15.0), simulate(30.0));
    assert_eq!(none.len(), 2);
    assert_eq!(none[1].0, none[1].1);
    assert!(none[1].1 < half[1].1 && half[1].1 < full[1].1, "{none:?} {half:?} {full:?}");
    assert_eq!(snapshot(&g), untouched);
    println!("preview at 0, 15, 30 min {none:?} {half:?} {full:?}");
    for bad in [json!(-1), json!(3), json!("2"), Value::Null] {
        assert!(g.call("practice_plan", &json!({"id":id,"recovery":bad})).is_err());
    }
    let before = call(&mut g, "save", json!({"name":"Before Monday"}))["saved"].as_str().unwrap().to_string();
    assert_eq!(version(Path::new(&before)), OPEN_FORMAT_VERSION);
    let advance = |g: &mut Game| {
        let w = g.world.as_mut().unwrap();
        for _ in 0..9 {
            w.advance_day();
            if w.career.as_ref().unwrap().open_sessions.iter().any(|r| r.id == id) {
                break;
            }
        }
        let p = &w.people.iter().find(|p| p.player.id == id).unwrap().player;
        let receipt = w
            .career
            .as_ref()
            .unwrap()
            .open_sessions
            .iter()
            .find(|r| r.id == id)
            .expect("the real Monday tick recorded the player's work");
        assert_eq!(receipt.assignments.map(|x| x.0), [Some(Attr::FinesseRush), Some(Attr::PlayRecognition)]);
        assert!(
            w.people.iter().enumerate().any(|(j, other)| !team.roster.contains(&j)
                && other.player.learning.is_some_and(|history| history != Default::default())),
            "a CPU player worked"
        );
        (p.attributes, p.train, p.learning, receipt.clone())
    };
    let paid = advance(&mut g);
    call(&mut g, "load", json!({"path":before}));
    assert_eq!(advance(&mut g), paid);
    let after = call(&mut g, "save", json!({"name":"After Monday"}))["saved"].as_str().unwrap().to_string();
    call(&mut g, "load", json!({"path":after}));
    let w = g.world.as_ref().unwrap();
    let p = &w.people.iter().find(|p| p.player.id == id).unwrap().player;
    assert_eq!((p.attributes, p.train, p.learning), (paid.0, paid.1, paid.2));
    let dev = call(&mut g, "player_dev", json!({"id":id}));
    let plan = &dev["plan"];
    assert_eq!(plan["recovery"], 2);
    assert!(plan["instruction"]["date"].is_string());
    assert_eq!(plan["instruction"]["work"].as_array().unwrap().len(), 2);
    for row in plan["instruction"]["work"].as_array().unwrap() {
        assert!(row.as_object().unwrap().keys().all(|k| k == "label" || k == "minutes"));
    }
    println!(
        "week {:?}, save sizes {} / {}",
        paid.3,
        std::fs::metadata(&before).unwrap().len(),
        std::fs::metadata(&after).unwrap().len()
    );
    drop(g);
    let mut standard = Game::new(dir.clone());
    standard.world = Some(read_world(&fresh).unwrap());
    args.as_object_mut().unwrap().remove("open_development");
    assert_eq!(call(&mut standard, "start_career", args)["open_development"], false);
    assert!(standard.call("practice_plan", &json!({"id":id, "recovery":2})).is_err());
    assert!(standard.world.as_ref().unwrap().people.iter().all(|person| person.player.learning.is_none()));
    drop(standard);
    std::fs::remove_dir_all(dir).unwrap();
}

/// A world whose past is on Open development (`WorldOptions::open_history`)
/// says so in its file, starts open careers only, an NFL job's too, and
/// hands its weeks over to the career.
#[test]
fn an_open_world_starts_open_careers_only() {
    use afm_engine::world::{World, WorldOptions};
    let dir = std::env::temp_dir().join(format!("afm-open-past-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut g = Game::new(dir.clone());
    let opts = WorldOptions {
        seed: 33,
        scale: 0.001,
        history_years: 0,
        start_year: 2038,
        open_history: true,
        ..Default::default()
    };
    let mut w = World::begin_recorded(opts, None, None);
    // Two Mondays of its own, before anybody's career.
    let on = w.today.add(14);
    assert!(w.play_on_to(on, |_| true));
    assert!(w.open_development() && w.career.is_none() && w.options.observed_draft);
    let boys = |w: &World| w.people.iter().filter(|p| p.player.learning.is_some()).count();
    assert!(boys(&w) > 100);
    let fresh = dir.join("open.afmworld");
    write_world(&w, &fresh, "open-test", "", None).unwrap();
    assert_eq!(version(&fresh), OPEN_WORLD_VERSION);
    assert!(read_meta(&fresh).unwrap().open_development);
    g.world = Some(read_world(&fresh).unwrap());
    assert_eq!(boys(g.world.as_ref().unwrap()), boys(&w));
    assert_eq!(call(&mut g, "setup", json!({}))["open_world"], true);
    let job = call(&mut g, "jobs", json!({"level":"nfl"}))["jobs"][0]["ref"].clone();
    let mut args = json!({"name":"Test Coach","age":41,"background":"college_assistant","job":job,
                          "start":"head","seed":92,"open_development":false});
    let no = g.call("start_career_seat", &args).unwrap_err();
    assert!(no.contains("Open development"), "{no}");
    assert!(g.world.as_ref().unwrap().career.is_none());
    args.as_object_mut().unwrap().remove("open_development");
    assert_eq!(call(&mut g, "start_career_seat", args)["open_development"], true);
    let c = g.world.as_ref().unwrap().career.as_ref().unwrap();
    assert!(c.open_development && c.logs_begun && c.usual_drive.is_some() && c.rooms.is_some());
    assert!(c.last_instruction.is_some_and(|d| d >= on.add(-7)));
    let saved = call(&mut g, "save", json!({"name":"Open past"}))["saved"].as_str().unwrap().to_string();
    assert_eq!(version(Path::new(&saved)), OPEN_FORMAT_VERSION);
    call(&mut g, "load", json!({"path":saved}));
    assert!(g.world.as_ref().unwrap().open_development());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A seeded pro roster needs no historical college seasons. Exercise both
/// writer versions and roster ownership even before the long run completes.
#[test]
fn open_development_pro_roster_uses_the_same_commands() {
    use afm_engine::world::{World, WorldOptions};
    let dir = std::env::temp_dir().join(format!("afm-open-pro-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut g = Game::new(dir.clone());
    g.world = Some(World::empty(WorldOptions {
        seed: 33,
        scale: 0.001,
        history_years: 0,
        start_year: 2038,
        ..Default::default()
    }));
    let fresh = dir.join("pro.afmworld");
    write_world(g.world.as_ref().unwrap(), &fresh, "pro-test", "", None).unwrap();
    assert_eq!(version(&fresh), FORMAT_VERSION);
    let job = call(&mut g, "jobs", json!({"level":"nfl"}))["jobs"][0]["ref"].clone();
    let args = json!({"name":"Test Coach","age":41,"background":"college_assistant","job":job,
                      "start":"head","seed":92,"open_development":true});
    assert_eq!(call(&mut g, "start_career_seat", args)["open_development"], true);
    let w = g.world.as_ref().unwrap();
    let team = w.training_team().unwrap();
    let edge = |&i: &usize| w.people[i].player.position == Position::EDGE;
    let id = w.people[team.roster.iter().copied().find(edge).unwrap()].player.id;
    let other = w.people[(0..w.people.len()).filter(|i| !team.roster.contains(i)).find(edge).unwrap()].player.id;
    assert!(g.call("practice_plan", &json!({"id":other,"recovery":2})).is_err());
    let points = [Attr::FinesseRush.index(), Attr::PlayRecognition.index()];
    call(&mut g, "practice_points", json!({"id":id,"points":points}));
    let dev = call(&mut g, "practice_plan", json!({"id":id,"recovery":2}));
    assert_eq!(dev["plan"]["recovery"], 2);
    assert_eq!(
        dev["plan"]["second_focus"],
        json!({
            "key": Attr::PlayRecognition.key(), "label": Attr::PlayRecognition.label()
        })
    );
    assert_eq!(dev["projects"]["skill"]["options"], json!([]));
    // His own hours on his page, with reasons that add up to them, and in
    // the Players table; what the focus brings by the end of each year.
    let own = &dev["own"];
    let hours = own["hours"].as_f64().unwrap();
    let moved: f64 = own["why"].as_array().unwrap().iter().map(|r| r["h"].as_f64().unwrap()).sum();
    assert_eq!(own["typical"], 6.0);
    assert!((6.0 + moved - hours).abs() < 0.6, "{own}");
    let table = call(&mut g, "practice", json!({}));
    let rows = table["players"].as_array().unwrap();
    assert_eq!(rows.iter().find(|r| r["id"] == id).unwrap()["own"], own["hours"]);
    assert!(rows.iter().all(|r| r["own"].is_number()));
    let project = call(&mut g, "player_dev_project", json!({"id":id,"code":Attr::FinesseRush.index()}));
    let years = project["years"].as_array().unwrap();
    assert_eq!(years.len(), 3);
    assert!(years.iter().all(|y| y["with"].is_array() && y["without"].is_array()), "{years:?}");
    assert!(years.windows(2).all(|y| y[1]["gap"].as_f64() >= y[0]["gap"].as_f64()), "{years:?}");
    let message = g.call("player_dev_project_start", &json!({"id":id,"what":"finesseRush"})).unwrap_err();
    assert!(message.contains("weekly priority"), "{message}");
    for bad in [json!([35, 35]), json!([35, 56, 0]), json!(null), json!([256]), json!([-1]), json!(["35"])] {
        assert!(g.call("practice_points", &json!({"id":id,"points":bad})).is_err());
    }
    assert!(g.call("player_dev_project", &json!({"id":id,"code":256})).is_err());
    assert!(g.call("practice_plan", &json!({"id":id,"focus":Attr::PlayRecognition.key()})).is_err());
    let intact = call(&mut g, "player_dev", json!({"id":id}));
    assert_eq!(intact["craft"]["points"], dev["craft"]["points"]);
    let saved = call(&mut g, "save", json!({"name":"Pro plan"}))["saved"].as_str().unwrap().to_string();
    assert_eq!(version(Path::new(&saved)), OPEN_FORMAT_VERSION);
    call(&mut g, "load", json!({"path":saved}));
    let read = call(&mut g, "player_dev", json!({"id":id}));
    assert_eq!(read["plan"]["open_development"], true);
    assert_eq!(read["plan"]["recovery"], 2);
    assert_eq!(read["plan"]["second_focus"], dev["plan"]["second_focus"]);
    let promoted = call(&mut g, "practice_plan", json!({"id":id,"focus":""}));
    assert_eq!(promoted["plan"]["focus"], Attr::PlayRecognition.key());
    assert!(promoted["plan"]["second_focus"].is_null());
    assert_eq!(promoted["craft"]["set"], 1);
    let w = g.world.as_ref().unwrap();
    assert!(w.people.iter().all(|person| person.player.learning.is_some()));
    println!("NFL {id}, {} roster slots, v2 to v3 save and load, protected other team {other}", team.roster.len());
    drop(g);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Run explicitly to exercise the real daily clock, including annual camp
/// and new cohorts. The two injury entries are controlled inputs. The
/// practice calendar, permissions, time charges and return are the game's.
#[test]
#[ignore = "plays a complete AFM year"]
fn open_development_full_year_and_two_returns() {
    use afm_engine::calendar::Weekday;
    use afm_engine::game::sim::InjuryKind;
    use afm_engine::training::seat::Hurt;
    let (mut g, dir, _) = fresh_world("calendar");
    let job = call(&mut g, "jobs", json!({"level":"college"}))["jobs"][0]["ref"].clone();
    call(
        &mut g,
        "start_career_seat",
        json!({
            "name":"Test Coach","age":41,"background":"college_assistant","job":job,
            "start":"head","seed":99,"open_development":true
        }),
    );
    let w = g.world.as_mut().unwrap();
    let (year, seat) = (w.year, w.seat);
    let kickoff = w.dates.fall_camp.add(7).on_or_after(Weekday::Mon);
    while w.today < kickoff {
        w.advance_day();
    }
    let i = w
        .training_team()
        .unwrap()
        .roster
        .into_iter()
        .filter(|&i| w.people[i].player.position == Position::EDGE && w.people[i].player.train.pending())
        .filter(|&i| !w.training.hurt_out(w.people[i].player.id, w.today))
        .min_by_key(|&i| w.people[i].player.age)
        .expect("a healthy EDGE at camp");
    let id = w.people[i].player.id;
    let points = [Attr::FinesseRush.index(), Attr::PlayRecognition.index()];
    call(&mut g, "practice_points", json!({"id":id,"points":points}));
    call(&mut g, "practice_plan", json!({"id":id,"recovery":2}));
    let w = g.world.as_mut().unwrap();
    let mut film = [0; 2];
    let mut lift = [0; 2];
    let mut returns = [0; 2];
    for week in 0..12 {
        let d = kickoff.add(week * 7);
        while w.today < d {
            w.advance_day();
        }
        let spell = (week / 6) as usize;
        let hurt = week % 6 < 3;
        let (kind, target) =
            if spell == 0 { (InjuryKind::Knee, Attr::Strength) } else { (InjuryKind::Shoulder, Attr::LowerBody) };
        if week % 6 == 0 {
            w.training.hurt.push(Hurt { id, kind: Some(kind), from: d, until: d.add(21), how: "practice".into() });
        }
        w.advance_day();
        let c = w.career.as_ref().unwrap();
        assert_eq!(c.last_instruction, Some(d));
        let r = c.open_sessions.iter().find(|r| r.id == id).expect("a weekly work log");
        assert_eq!(r.monday, d.0);
        println!("calendar {week}, {r:?}");
        if hurt {
            assert_eq!(r.assignments[0], (Some(Attr::FinesseRush), 0));
            film[spell] += r.replacements[0].1 as u32;
            if r.replacements[1].1 > 0 {
                assert_eq!(r.replacements[1], (Some(target), 15));
                lift[spell] += 15;
            }
        } else if !w.training.hurt_out(id, d) {
            assert_eq!(r.replacements, [(None, 0); 2]);
            returns[spell] += r.assignments[0].1 as u32;
        }
    }
    println!("player {id}, extra film {film:?}, extra lifting {lift:?}, field after return {returns:?}");
    assert!(film.iter().all(|&n| n > 0));
    assert!(returns.iter().all(|&n| n > 0));
    w.advance_year();
    assert_eq!(w.year, year + 1);
    // The year can cost him his job (an NCAA case has), and a coach without
    // a team has no week to log: he sits down at the same college again.
    if w.training_team().is_none() {
        w.seat = seat;
    }
    let next = w.today.on_or_after(Weekday::Mon);
    while w.today <= next {
        w.advance_day();
    }
    let c = w.career.as_ref().unwrap();
    assert!(c.open_development);
    assert_eq!(c.last_instruction, Some(next));
    let receipts = c.open_sessions.clone();
    assert!(!receipts.is_empty());
    let file = dir.join("next-year.afmsave");
    write_world(w, &file, "after rollover", "", None).unwrap();
    assert_eq!(version(&file), OPEN_FORMAT_VERSION);
    drop(g);
    let loaded = read_world(&file).unwrap();
    assert_eq!(loaded.year, year + 1);
    assert!(loaded.open_development());
    assert_eq!(loaded.career.as_ref().unwrap().open_sessions, receipts);
    println!("{} → {}, {} saved work logs", year, loaded.year, receipts.len());
    drop(loaded);
    std::fs::remove_dir_all(dir).unwrap();
}
