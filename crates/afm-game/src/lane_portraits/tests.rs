//! Who gets a portrait, the price first, and the library through every way a
//! save is copied, gone back to or deleted: a tiny invented career, the
//! game's own commands and real files. The pictures come from the pretend
//! service's painter, put in the library as the worker does.

use std::path::{Path, PathBuf};
use std::time::Duration;

use afm_ai::portraits::{Ask, FakePainter, Painter};
use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job as SeatJob, You};
use afm_engine::world::{PortalEntry, Stage, WorldOptions};

use super::*;

/// A tiny invented world.
fn world() -> World {
    World::empty(WorldOptions { seed: 5, scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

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

const MEN: usize = 4;

/// A career in an empty game folder with four men on your college roster and
/// the rest of the class in high school.
fn career(tag: &str) -> (Game, Vec<u32>) {
    let home = std::env::temp_dir().join(format!("afm-portraits-game-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let mut w = world();
    let job = SeatJob::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    w.add_class_aged(19);
    let boys: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(MEN).collect();
    let ids = boys.iter().map(|&i| join(&mut w, i)).collect();
    let mut g = Game::new(home);
    g.world = Some(w);
    (g, ids)
}

/// He joins your roster.
fn join(w: &mut World, i: usize) -> u32 {
    let pi = w.seat.and_then(|s| s.program).unwrap();
    let year = w.year;
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(pi);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    w.programs[pi].roster.push(i);
    w.people[i].player.id
}

fn boy(g: &Game) -> u32 {
    g.world.as_ref().unwrap().people.iter().find(|p| p.stage == Stage::HighSchool).unwrap().player.id
}

fn at(g: &Game, id: u32) -> usize {
    g.world.as_ref().unwrap().people.iter().position(|p| p.player.id == id).unwrap()
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn head() -> String {
    let words = "a head";
    let jpeg = FakePainter::default().paint(&Ask { words, head: &[] }).unwrap().jpeg;
    format!("data:image/jpeg;base64,{}", b64_encode(&jpeg))
}

fn on(g: &mut Game) {
    let n = ok(g, "portraits_status", json!({}))["team"]["due"].clone();
    ok(g, "portraits_on", json!({ "on": true, "men": n }));
}

/// The worker's part for everyone waiting: the request in the book, the
/// picture in the library, the job off the list. Answers how many it paid.
fn work(g: &Game) -> usize {
    let f = Folder::of(&g.home);
    let jobs = f.waiting();
    for (_, j) in &jobs {
        let mut book = Book::read(&f.book()).unwrap();
        assert_eq!(book.last_paid(&j.pic.path()).map(|i| i.ask.clone()), j.after, "paid for twice");
        let ask = book.ask(&j.pic.path(), RESERVE).unwrap();
        let made = FakePainter::default().paint(&Ask { words: &j.words, head: &[] }).unwrap();
        f.keep(&j.pic, &made.jpeg).unwrap();
        book.end(&ask, End::Made, PRICE, made.used, "").unwrap();
    }
    f.clear_waiting();
    jobs.len()
}

/// Asks for everyone still due, as the page does.
fn ask_all(g: &mut Game) -> usize {
    let next = ok(g, "portraits_due", json!({ "most": 24 }))["next"].clone();
    let head = head();
    for m in next.as_array().unwrap() {
        ok(g, "portraits_ask", json!({ "id": m["id"], "data": head }));
    }
    next.as_array().unwrap().len()
}

fn made(g: &Game) -> u32 {
    Book::read(&Folder::of(&g.home).book()).unwrap().month(&month_now()).made
}

fn shows(g: &mut Game, id: u32) -> bool {
    let big = ok(g, "portrait", json!({ "id": id }))["data"].is_string();
    let small = ok(g, "portraits", json!({ "ids": [id] }))["small"][id.to_string()].is_string();
    assert_eq!(big, small);
    big
}

fn clean(g: Game) {
    let _ = std::fs::remove_dir_all(&g.home);
}

#[test]
fn nothing_is_asked_for_before_you_say_yes_to_the_price() {
    let (mut g, ids) = career("price");
    let s = ok(&mut g, "portraits_status", json!({}));
    assert_eq!((&s["on"], &s["limit"], &s["worker"]["doing"]), (&json!(false), &json!(10.0), &json!("off")));
    assert_eq!((&s["team"]["men"], &s["team"]["due"], &s["team"]["agreed"]), (&json!(MEN), &json!(MEN), &json!(false)));
    assert!((s["team"]["cost"].as_f64().unwrap() - MEN as f64 * 0.043).abs() < 1e-9);
    let ask = json!({ "id": ids[0], "data": head() });
    assert!(g.call("portraits_ask", &ask).is_err() && g.call("portraits_due", &json!({})).is_err());
    // Yes to another number is no yes, and nothing is switched on.
    let e = g.call("portraits_on", &json!({ "on": true, "men": MEN - 1 })).unwrap_err();
    assert!(e.contains(&format!("That is {MEN} portraits")), "{e}");
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["on"], false);
    on(&mut g);
    assert_eq!(ok(&mut g, "portraits_ask", ask)["state"], "waiting");
    // Off empties the list; on again for the same team asks nothing new.
    ok(&mut g, "portraits_on", json!({ "on": false }));
    assert!(Folder::of(&g.home).waiting().is_empty());
    assert_eq!(ok(&mut g, "portraits_on", json!({ "on": true }))["on"], true);
    clean(g);
}

#[test]
fn only_your_own_men_get_one() {
    let (mut g, ids) = career("own");
    on(&mut g);
    let data = head();
    // Somebody else's man, a recruit, and a man on his way out.
    let him = boy(&g);
    assert!(g.call("portraits_ask", &json!({ "id": him, "data": data })).is_err());
    let i = at(&g, ids[0]);
    let w = g.world.as_mut().unwrap();
    let d = w.today;
    w.people[i].cal.portal =
        Some(PortalEntry { entered: d, decide_by: d.add(9), why: "playing time", held: false, looking: false });
    assert!(g.call("portraits_ask", &json!({ "id": ids[0], "data": data })).is_err());
    let next = ok(&mut g, "portraits_due", json!({}));
    assert_eq!((next["due"].as_u64(), next["frame"]["size"].clone()), (Some(MEN as u64 - 1), json!([896, 1120])));
    assert!(next["next"].as_array().unwrap().iter().all(|m| m["id"] != ids[0] && m["spec"].is_object()));
    // The recruit joins: now he is due.
    let i = at(&g, him);
    join(g.world.as_mut().unwrap(), i);
    assert_eq!(ok(&mut g, "portraits_ask", json!({ "id": him, "data": data }))["state"], "waiting");
    // A head of another size costs something else, so it is not taken.
    let small = format!("data:image/png;base64,{}", b64_encode(b"\x89PNG\r\n\x1a\n0000IHDR\0\0\0\x10\0\0\0\x10more"));
    assert!(g.call("portraits_ask", &json!({ "id": ids[1], "data": small })).is_err());
    clean(g);
}

#[test]
fn a_man_who_leaves_before_his_turn_is_never_paid_for() {
    let (mut g, ids) = career("leaves");
    on(&mut g);
    assert_eq!(ask_all(&mut g), MEN);
    let i = at(&g, ids[0]);
    let w = g.world.as_mut().unwrap();
    let pi = w.seat.and_then(|s| s.program).unwrap();
    w.programs[pi].roster.retain(|&k| k != i);
    w.people[i].college = Some((pi + 1) % w.programs.len());
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["waiting"], MEN - 1);
    assert_eq!(work(&g), MEN - 1);
    clean(g);
}

#[test]
fn he_shows_it_while_he_is_yours_and_gets_a_new_one_every_four_years() {
    let (mut g, ids) = career("years");
    on(&mut g);
    ask_all(&mut g);
    work(&g);
    assert!(shows(&mut g, ids[0]));
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["team"]["have"], MEN);
    // Another team: the drawn head in his new kit.
    let i = at(&g, ids[0]);
    let pi = g.world.as_ref().unwrap().people[i].college.unwrap();
    g.world.as_mut().unwrap().people[i].college = Some(pi + 1);
    assert!(!shows(&mut g, ids[0]));
    g.world.as_mut().unwrap().people[i].college = Some(pi);
    assert!(shows(&mut g, ids[0]));
    // Three years on it still stands; the fourth brings a new headshot, and
    // the old portrait shows until the new one is made.
    let season = g.world.as_ref().unwrap().dates.season;
    let prog = pi;
    let later = |g: &mut Game, years: i32| {
        let w = g.world.as_mut().unwrap();
        w.people[i].college_staff = vec![(season, prog, None, None)];
        w.dates = afm_engine::calendar::YearDates::new(season + years);
        w.today = w.dates.media_days.0;
    };
    let state = |g: &mut Game| ok(g, "portraits_ask", json!({ "id": ids[0], "data": head() }))["state"].clone();
    later(&mut g, 3);
    assert_eq!(state(&mut g), "have");
    later(&mut g, 4);
    assert!(shows(&mut g, ids[0]));
    let was = ok(&mut g, "portrait", json!({ "id": ids[0] }))["shot"].clone();
    assert_eq!(state(&mut g), "waiting");
    assert_eq!(work(&g), 1);
    let now = ok(&mut g, "portrait", json!({ "id": ids[0] }))["shot"].clone();
    assert_ne!(was, now);
    // Going back to a save from before shows the one from before.
    later(&mut g, 0);
    assert_eq!(ok(&mut g, "portrait", json!({ "id": ids[0] }))["shot"], was);
    clean(g);
}

/// A man who joins in January, before the Super Bowl ends the football year,
/// has one headshot, whatever season it is filed under.
#[test]
fn a_man_who_joins_in_january_is_paid_for_once() {
    let (mut g, ids) = career("january");
    on(&mut g);
    ask_all(&mut g);
    work(&g);
    let w = g.world.as_mut().unwrap();
    let i = w.people.iter().position(|p| p.player.id == ids[0]).unwrap();
    let was = w.photos(&w.people[i]).pop().unwrap().key;
    w.dates = afm_engine::calendar::YearDates::new(w.dates.season + 1);
    w.today = w.dates.media_days.0;
    assert_ne!(w.photos(&w.people[i]).pop().unwrap().key, was, "the case this test is about");
    all_there(&mut g, &ids, "in the new season");
    clean(g);
}

#[test]
fn high_school_careers_keep_the_drawn_heads() {
    let (mut g, _) = career("hs");
    let seat = g.world.as_mut().unwrap().seat.as_mut().unwrap();
    seat.program = None;
    let mut w = world();
    w.start_career(&you(), SeatJob::HighSchool(0), 7);
    g.world = Some(w);
    let s = ok(&mut g, "portraits_status", json!({}));
    assert_eq!(
        (&s["team"]["can"], &s["team"]["why"]),
        (&json!(false), &json!("High school careers keep the drawn heads."))
    );
    assert!(g.call("portraits_on", &json!({ "on": true, "men": 0 })).is_err());
    clean(g);
}

#[test]
fn the_limit_is_yours_and_has_a_top() {
    let (mut g, _) = career("limit");
    assert_eq!(ok(&mut g, "portraits_limit", json!({ "usd": 0.12 }))["limit"], 0.12);
    // Twelve cents: two at 4.3 with 5 kept free for the second.
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["team"]["fits"], 2);
    for bad in [json!(-1), json!(101), json!("x"), Value::Null] {
        assert!(g.call("portraits_limit", &json!({ "usd": bad })).is_err());
    }
    let first = ok(&mut g, "portraits_go_on", json!({}));
    assert_eq!(first["limit"], 0.12);
    let at = Folder::of(&g.home).settings().go_on;
    ok(&mut g, "portraits_go_on", json!({}));
    assert!(Folder::of(&g.home).settings().go_on > at);
    clean(g);
}

#[test]
fn one_that_may_be_paid_waits_for_your_word() {
    let (mut g, ids) = career("maybe");
    on(&mut g);
    let f = Folder::of(&g.home);
    let w = g.world.as_ref().unwrap();
    let i = at(&g, ids[0]);
    let id = pic(w, &w.people[i], &wanted(w, i, team(w).unwrap().1).unwrap());
    let mut book = Book::read(&f.book()).unwrap();
    let ask = book.ask(&id.path(), RESERVE).unwrap();
    book.end(&ask, End::Unclear, RESERVE, None, "cut off").unwrap();
    let s = ok(&mut g, "portraits_status", json!({}));
    assert_eq!((&s["maybe_paid"], &s["spent"]), (&json!(1), &json!(0.05)));
    assert_eq!((&s["team"]["due"], &s["team"]["maybe"][0]["id"]), (&json!(MEN - 1), &json!(ids[0])));
    let args = json!({ "id": ids[0], "data": head() });
    assert_eq!(ok(&mut g, "portraits_ask", args.clone())["state"], "maybe_paid");
    assert!(f.waiting().is_empty());
    let again = json!({ "id": ids[0], "data": args["data"], "again": true });
    assert_eq!(ok(&mut g, "portraits_ask", again)["state"], "waiting");
    assert_eq!(f.waiting()[0].1.after, Some(ask));
    clean(g);
}

/// Ids are given out in order and a man's looks number comes from his id, so
/// two careers on one world can both have a boy with the same two.
#[test]
fn another_man_under_the_same_id_never_gets_his_picture() {
    let (mut g, ids) = career("same-id");
    on(&mut g);
    ask_all(&mut g);
    work(&g);
    let i = at(&g, ids[0]);
    let was = g.world.as_ref().unwrap().people[i].name.clone();
    g.world.as_mut().unwrap().people[i].name = "Somebody Else".into();
    assert!(!shows(&mut g, ids[0]));
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["team"]["due"], 1);
    g.world.as_mut().unwrap().people[i].name = was;
    assert!(shows(&mut g, ids[0]));
    clean(g);
}

/// A head drawn for one man in one career isn't taken for whoever has his id
/// once another save is open.
#[test]
fn a_head_drawn_before_another_save_was_opened_is_turned_away() {
    let (mut g, ids) = career("for");
    on(&mut g);
    let next = ok(&mut g, "portraits_due", json!({ "most": 24 }))["next"].clone();
    let m = next.as_array().unwrap().iter().find(|m| m["id"] == ids[0]).unwrap().clone();
    let args = json!({ "id": ids[0], "for": m["for"], "data": head() });
    let i = at(&g, ids[0]);
    let was = std::mem::replace(&mut g.world.as_mut().unwrap().people[i].name, "Somebody Else".into());
    assert!(g.call("portraits_ask", &args).unwrap_err().contains("not drawn for"));
    g.world.as_mut().unwrap().people[i].name = was;
    assert_eq!(ok(&mut g, "portraits_ask", args)["state"], "waiting");
    clean(g);
}

/// The player page and the lists carry the portrait with the face, and say
/// where the next one stands only while portraits are on.
#[test]
fn the_player_page_and_the_lists_carry_it() {
    let (mut g, ids) = career("page");
    let of = |g: &mut Game, id: u32| ok(g, "face", json!({ "id": id }))["portrait"].clone();
    assert_eq!(of(&mut g, ids[0]), json!({ "pic": null, "next": null }));
    on(&mut g);
    assert_eq!(of(&mut g, ids[0])["next"]["state"], "due");
    assert_eq!(ask_all(&mut g), MEN);
    assert_eq!(of(&mut g, ids[0])["next"]["state"], "waiting");
    work(&g);
    let p = of(&mut g, ids[0]);
    assert!(p["pic"]["data"].as_str().unwrap().starts_with("data:image/jpeg;base64,"));
    assert_eq!((&p["next"]["state"], p["pic"]["year"].is_number()), (&json!("have"), true));
    let him = boy(&g);
    let list = ok(&mut g, "faces", json!({ "ids": [ids[0], him] }));
    let row = |id: u32| list["faces"].as_array().unwrap().iter().find(|f| f["id"] == id).unwrap().clone();
    assert!(row(ids[0])["portrait"].is_string() && row(him)["portrait"].is_null(), "{list}");
    // Off, he keeps the one he has.
    ok(&mut g, "portraits_on", json!({ "on": false }));
    let p = of(&mut g, ids[0]);
    assert!(p["pic"]["data"].is_string() && p["next"].is_null());
    clean(g);
}

/// Repeating one that may be paid takes his id: the page can't get his head
/// with the men who are due.
#[test]
fn a_repeat_is_one_man_by_his_id() {
    let (mut g, ids) = career("repeat");
    on(&mut g);
    let w = g.world.as_ref().unwrap();
    let i = at(&g, ids[0]);
    let id = pic(w, &w.people[i], &wanted(w, i, team(w).unwrap().1).unwrap());
    let mut book = Book::read(&Folder::of(&g.home).book()).unwrap();
    let ask = book.ask(&id.path(), RESERVE).unwrap();
    book.end(&ask, End::Refused, RESERVE, None, "no").unwrap();
    let all = ok(&mut g, "portraits_due", json!({ "most": 24 }))["next"].clone();
    assert!(all.as_array().unwrap().iter().all(|m| m["id"] != ids[0]));
    let one = ok(&mut g, "portraits_due", json!({ "id": ids[0] }))["next"].clone();
    assert_eq!((one.as_array().unwrap().len(), &one[0]["id"]), (1, &json!(ids[0])));
    // The same words with a man who is simply due name nobody.
    assert_eq!(ok(&mut g, "portraits_due", json!({ "id": ids[1] }))["next"], json!([]));
    assert_eq!(ok(&mut g, "face", json!({ "id": ids[0] }))["portrait"]["next"]["refused"], true);
    clean(g);
}

/// An NFL career on the morning of `day`, its club holding `men` men.
fn club(tag: &str, men: usize, day: impl Fn(&World) -> afm_engine::calendar::Date) -> (Game, usize) {
    let (mut g, _) = career(tag);
    let mut w = world();
    let open: Vec<usize> =
        (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year)).collect();
    let t = open[0];
    // The tiny world's clubs are short of a camp roster: men come over from
    // the others, under the deals they have.
    for &o in &open[1..] {
        while w.clubs[t].roster.len() < men && w.clubs[o].roster.len() > 1 {
            let i = w.clubs[o].roster.pop().unwrap();
            let c = w.people[i].pro.as_mut().unwrap();
            c.team = Some(t);
            if let Some(k) = c.contract.as_mut() {
                k.team = t;
            }
            w.clubs[t].roster.push(i);
        }
    }
    assert_eq!(w.clubs[t].roster.len(), men, "the tiny world has {men} pros");
    w.start_career(&you(), SeatJob::Nfl(t), 7);
    w.today = day(&w);
    g.world = Some(w);
    (g, t)
}

/// A club holds 90 men until the final cuts, and 37 of them go: only the 53
/// it would keep are paid for before that day, your own plan over your
/// staff's.
#[test]
fn a_camp_roster_pays_only_for_the_men_who_would_make_it() {
    let (mut g, t) = club("camp", 90, |w| w.dates.cutdown.date.add(-20));
    let team = |g: &mut Game| ok(g, "portraits_status", json!({}))["team"].clone();
    let s = team(&mut g);
    let due = s["due"].as_u64().unwrap();
    assert!((40..=53).contains(&due), "{s}");
    assert_eq!(due + s["later"].as_u64().unwrap(), 90);
    assert!(s["later_why"].as_str().unwrap().ends_with("more wait for a new deal or the final cuts."), "{s}");
    on(&mut g);
    let w = g.world.as_ref().unwrap();
    let mine = Safe::of(w, PhotoTeam::Nfl(t));
    let (inside, outside): (Vec<usize>, Vec<usize>) = w.clubs[t].roster.iter().partition(|&&i| mine.has(w, i));
    let kept = *outside.iter().find(|&&i| signed_for(w, i, w.year)).expect("a man the staff would cut");
    let id = |i: usize| w.people[i].player.id;
    let (cut, kept) = (id(inside[0]), id(kept));
    let state = |g: &mut Game, id: u32| ok(g, "face", json!({ "id": id }))["portrait"]["next"]["state"].clone();
    assert_eq!((state(&mut g, cut), state(&mut g, kept)), (json!("due"), json!("later")));
    assert!(g.call("portraits_ask", &json!({ "id": kept, "data": head() })).unwrap_err().contains("surer"));
    // Your word goes over the staff's, and a man you plan to cut leaves the
    // waiting list unpaid.
    ok(&mut g, "portraits_ask", json!({ "id": cut, "data": head() }));
    g.world.as_mut().unwrap().front_office.roster.plan = vec![(cut, Cut::Release), (kept, Cut::Keep)];
    assert_eq!((state(&mut g, cut), state(&mut g, kept)), (json!("later"), json!("due")));
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["waiting"], 0);
    clean(g);
}

/// From the final cuts on the 53 and the reserve list are due, the practice
/// squad waits, and once the season is over so does a man whose deal ends.
#[test]
fn the_practice_squad_and_expiring_deals_wait() {
    let (mut g, t) = club("season", 90, |w| w.dates.cutdown.date.add(30));
    let count = |g: &mut Game| {
        let s = ok(g, "portraits_status", json!({}))["team"].clone();
        (s["due"].as_u64().unwrap(), s["later"].as_u64().unwrap(), s["later_why"].as_str().unwrap().to_string())
    };
    let w = g.world.as_mut().unwrap();
    let men = w.clubs[t].roster.clone();
    let season = w.dates.season;
    for (k, &i) in men.iter().enumerate() {
        let c = w.people[i].pro.as_mut().unwrap();
        c.status = [Status::Roster, Status::Reserve, Status::PracticeSquad][if k < 60 { 0 } else { k % 2 + 1 }];
        let deal = c.contract.as_mut().unwrap();
        // The first five are signed through this season only.
        deal.years.truncate(1);
        deal.years[0].year = if k < 5 { season } else { season + 1 };
        deal.years[0].void = false;
    }
    let squad =
        men.iter().filter(|&&i| w.people[i].pro.as_ref().unwrap().status == Status::PracticeSquad).count() as u64;
    let words = format!("{squad} on the practice squad wait for a place on the 53.");
    assert_eq!(count(&mut g), (90 - squad, squad, words));
    let w = g.world.as_mut().unwrap();
    w.today = w.dates.black_monday;
    let (due, later, why) = count(&mut g);
    assert_eq!((due, later), (85 - squad, squad + 5));
    assert!(why.ends_with("wait for a new deal or a place on the 53."), "{why}");
    clean(g);
}

// --- Saves ------------------------------------------------------------------------------------------

fn save(g: &mut Game, args: Value) -> PathBuf {
    PathBuf::from(ok(g, "save", args)["saved"].as_str().unwrap())
}

/// The game started again and this save loaded, on a thread with the room a
/// career's load needs when the engine is built without optimizing.
fn load(home: &Path, save: &Path) -> Game {
    let mut g = Game::new(home.to_path_buf());
    let args = json!({ "path": save.display().to_string() });
    std::thread::scope(|s| {
        let open = || drop(ok(&mut g, "load", args));
        std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, open).unwrap().join().unwrap();
    });
    g
}

/// Lets a due autosave write, and answers its file.
#[cfg(unix)]
fn autosave(g: &mut Game) -> PathBuf {
    g.autosave.every = Duration::ZERO;
    g.autosave.touch("day");
    let path = crate::autosave::path_for(g).unwrap();
    assert_eq!(ok(g, "autosave_tick", json!({}))["state"], "saving");
    for _ in 0..240 {
        let s = ok(g, "autosave_status", json!({}));
        if s["state"] != "saving" {
            assert_eq!(s["state"], "saved", "{s}");
            return path;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the autosave did not end");
}

/// Every portrait is there and none is due again.
fn all_there(g: &mut Game, ids: &[u32], when: &str) {
    for &id in ids {
        assert!(shows(g, id), "{when}: {id} lost his portrait");
    }
    assert_eq!(ask_all(g), 0, "{when}: asked for again");
    assert!(Folder::of(&g.home).waiting().is_empty(), "{when}");
    assert_eq!(made(g), ids.len() as u32, "{when}: paid for again");
}

#[cfg(unix)]
#[test]
fn no_way_of_saving_loses_a_portrait_or_buys_it_again() {
    let (mut g, ids) = career("saves");
    let h = g.home.clone();
    let own = save(&mut g, json!({ "new": true }));
    // Made after this save was written: going back to it finds them.
    on(&mut g);
    assert_eq!(ask_all(&mut g), MEN);
    // The game closes with them still waiting, and they are made meanwhile.
    drop(g);
    let mut g = load(&h, &own);
    assert_eq!(ok(&mut g, "portraits_status", json!({}))["waiting"], MEN);
    assert_eq!(work(&g), MEN);
    all_there(&mut g, &ids, "in the save from before");

    let auto = autosave(&mut g);
    save(&mut g, json!({ "name": "Second" }));
    all_there(&mut g, &ids, "after Save As");
    drop(g);
    all_there(&mut load(&h, &auto), &ids, "from the autosave");
    let mut g = load(&h, &own);
    all_there(&mut g, &ids, "back in the first save");
    let own = PathBuf::from(
        ok(&mut g, "rename_save", json!({ "path": own, "name": "Renamed" }))["path"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| h.join("saves/Renamed.afmsave").display().to_string()),
    );
    drop(g);
    let mut g = Game::new(h.clone());
    for p in [&own, &auto] {
        ok(&mut g, "delete_save", json!({ "path": p }));
    }
    drop(g);
    let mut g = load(&h, &h.join("saves/Second.afmsave"));
    all_there(&mut g, &ids, "once the other saves are deleted");
    clean(g);
}
