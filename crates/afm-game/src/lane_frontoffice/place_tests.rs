//! Lane J6's proof: the daily list and the man's file print the same place
//! in his race for the same man on the same day, a recruit's on the board
//! and his file, a transfer's on the portal desk and his file, with the
//! same move and the same school that passed you; and the day's close keeps
//! it, so the next day reads its move against it.

use std::path::PathBuf;

use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::front_office::college as fc;
use afm_engine::world::front_office::places::Place;
use afm_engine::world::front_office::{places, portal};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{PortalEntry, Stage, World, WorldOptions};
use serde_json::{Value, json};

use crate::Game;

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

fn home(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("afm-j6-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// A tiny world with you at an FBS program and its desk set up, as the
/// day you take the job: (the world, your program). The first FBS school
/// is Air Force; when `takes`, the first that takes transfers and offers
/// anyone instead (the service academies take none and offer only boys
/// who apply: `ncaa::takes_transfers`, `recruiting::academy_applicant`).
pub(super) fn college_at(takes: bool) -> (World, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let mine = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && (!takes || afm_engine::world::ncaa::takes_transfers(p)))
        .unwrap();
    w.start_career(&you(), Job::College(mine), 7);
    fc::ready(&mut w);
    (w, mine)
}

/// `list`'s row for him.
fn row(list: &Value, id: u32) -> Value {
    list.as_array().unwrap().iter().find(|r| r["id"] == json!(id)).cloned().expect("his row on the list")
}

/// The last close kept for him, replaced by one where you stood `places`
/// lower and every school ahead of you today but the best was already
/// ahead (so the best one passed you today).
fn plant(w: &mut World, id: u32, portal: bool, race: &[(usize, f64)], j: usize, places: u16) {
    let k = race.iter().position(|r| r.0 == j).unwrap();
    let ahead: Vec<u16> = race[..k].iter().skip(1).map(|r| r.0 as u16).collect();
    let desk = &mut w.front_office.college;
    desk.places.retain(|p| !(p.id == id && p.portal == portal));
    desk.places.push(Place {
        id,
        portal,
        date: w.today.add(-1),
        place: (k + 1) as u16 + places,
        of: race.len() as u16,
        ahead,
        moved: None,
        passed: None,
    });
}

/// The move and the pass `plant` leaves, as both screens print them.
fn planted(w: &World, race: &[(usize, f64)], j: usize, r: &Value) {
    let k = race.iter().position(|x| x.0 == j).unwrap();
    assert_eq!(r["moved"], json!("up 3 today"), "{r}");
    assert_eq!(r["dir"], json!(3));
    if k > 0 {
        assert_eq!(r["passed"], json!(format!("{} passed you today", w.program_name(race[0].0))), "{r}");
        assert!(r["passer"]["name"].is_string(), "the school that passed you links to its page: {r}");
    } else {
        assert!(r["passed"].is_null(), "you lead: nobody passed you: {r}");
    }
}

#[test]
fn a_recruit_reads_the_same_place_on_the_board_and_in_his_file() {
    // A school that offers anyone: an academy offers only to boys who apply.
    let (mut w, mine) = college_at(true);
    w.add_class_aged(17);
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool)
        .min_by_key(|&i| (w.people[i].class_of, i))
        .expect("a senior");
    let id = w.people[i].player.id;
    // Eleven other FBS schools offered him before you did.
    let others: Vec<usize> =
        (0..w.programs.len()).filter(|&q| q != mine && w.programs[q].division == Division::FBS).take(11).collect();
    w.people[i].cal.offers.extend(&others);
    // Your offer (your staff's board may have him already).
    let _ = fc::add(&mut w, id);
    let _ = fc::offer(&mut w, id);
    assert!(w.front_office.college.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none()));
    let race = fc::race_at(&w, i);
    let of = race.len();
    assert!(of >= 12, "his race is the schools that offered him, yours among them: {of}");
    let n = race.iter().position(|r| r.0 == mine).unwrap() + 1;
    let mut g = Game::new(home("recruit"));
    g.world = Some(w);

    // The same day, the same place: the board's row, his file and the
    // file's own list of his top schools.
    let board = g.call("recruit_board", &json!({})).unwrap();
    let file = g.call("recruit_file", &json!({ "id": id })).unwrap();
    let on_board = row(&board["rows"], id)["race"].clone();
    assert!(on_board.is_object(), "the board shows your place: {on_board}");
    assert_eq!(on_board, file["race"], "the board and his file print the same place");
    assert_eq!(on_board["n"], json!(n));
    assert_eq!(on_board["of"], json!(of));
    assert_eq!(on_board["text"], json!(format!("{} of {of}", super::place::ord(n))));
    let yours = file["schools"].as_array().unwrap().iter().find(|s| s["yours"] == json!(true)).cloned();
    assert_eq!(yours.expect("your program among his schools")["n"], json!(n), "his top schools agree");
    assert_eq!(file["schools_n"], json!(of));

    // Yesterday you were three places lower and his best school was behind
    // you: both print the move and the pass with today's date.
    let w = g.world.as_mut().unwrap();
    plant(w, id, false, &race, mine, 3);
    let board = g.call("recruit_board", &json!({})).unwrap();
    let file = g.call("recruit_file", &json!({ "id": id })).unwrap();
    let on_board = row(&board["rows"], id)["race"].clone();
    assert_eq!(on_board, file["race"]);
    planted(g.world.as_ref().unwrap(), &race, mine, &on_board);

    // The day closes: your desk keeps where you stood, and the next
    // morning both read the move against it, with its day.
    let w = g.world.as_mut().unwrap();
    let closed = w.today;
    w.advance_day();
    let w = g.world.as_ref().unwrap();
    // He is in a race the desk keeps while your offer stands and he hasn't
    // signed (open, or committed to you or elsewhere).
    let offered = w.front_office.college.board.iter().any(|t| t.id == id && t.offered.is_some() && t.pulled.is_none());
    let live = offered
        && matches!(
            fc::standing(&w.programs, &w.people[i], mine),
            fc::Standing::Open | fc::Standing::CommittedHere | fc::Standing::CommittedElsewhere
        );
    assert!(live, "a senior with a dozen offers is still in his race the next morning");
    let kept = places::last(w, id, false).expect("the close kept his race").clone();
    assert_eq!(kept.date, closed);
    assert_eq!(kept.of as usize, fc::race_at(w, i).len());
    assert!(
        kept.moved.is_some_and(|m| m.0 == closed) || kept.place == n as u16 + 3,
        "the close dated the move against the last one: {kept:?}"
    );
    let board = g.call("recruit_board", &json!({})).unwrap();
    let file = g.call("recruit_file", &json!({ "id": id })).unwrap();
    let on_board = row(&board["rows"], id)["race"].clone();
    assert_eq!(on_board, file["race"], "the next day too");
    assert_eq!(on_board["n"], json!(kept.place), "nothing has moved since the close");
}

#[test]
fn a_transfer_reads_the_same_place_on_the_portal_desk_and_in_his_file() {
    let (mut w, mine) = college_at(true);
    w.add_class_aged(20);
    // Not at a service academy: a third-year cadet owes his service and no
    // window takes him (`ncaa::service_owed`).
    let q = (0..w.programs.len())
        .find(|&q| {
            q != mine
                && w.programs[q].division == Division::FBS
                && !afm_engine::world::ncaa::service_academy(&w.programs[q])
        })
        .unwrap();
    let year = w.year;
    // A backup at another FBS program who wants out: the window takes him
    // on its first day, and he decides in ten days.
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(q);
    p.path.push(q);
    p.class_of = year - 2;
    p.college_seasons = 2;
    p.last_role = Some(PlayingTime::Backup);
    p.cal.lean = 1.0;
    w.programs[q].roster.push(i);
    portal::open_window_now(&mut w, 20);
    let today = w.today;
    let e = w.people[i].cal.portal.get_or_insert(PortalEntry {
        entered: today,
        decide_by: today,
        why: "playing time",
        held: false,
        looking: false,
    });
    (e.entered, e.decide_by, e.held) = (today, today.add(10), false);
    let id = w.people[i].player.id;
    let said = fc::portal_offer(&mut w, id, None, None).unwrap();
    // A backup on a thin world's rosters may take your offer on the spot:
    // his yes is taken back, so he is still shopping for the screens.
    let t = w.front_office.college.portal.iter_mut().find(|t| t.id == id).expect("your target");
    t.committed = None;
    assert!(portal::race(&w, i).iter().any(|r| r.0 == mine), "your offer puts you in his race: {said}");
    let race = portal::race(&w, i);
    let n = race.iter().position(|r| r.0 == mine).unwrap() + 1;
    let mut g = Game::new(home("transfer"));
    g.world = Some(w);

    let desk = g.call("portal_desk", &json!({ "pos": "ALL", "division": "ALL" })).unwrap();
    let file = g.call("portal_file", &json!({ "id": id })).unwrap();
    let listed = row(&desk["targets"], id)["race"].clone();
    assert!(listed.is_object(), "the portal desk shows your place: {listed}");
    assert_eq!(listed, file["race"], "the portal desk and his file print the same place");
    assert_eq!(listed["n"], json!(n));
    assert_eq!(listed["of"], json!(race.len()));
    assert_eq!(file["schools_n"], json!(race.len()));
    let yours = file["schools"].as_array().unwrap().iter().find(|s| s["yours"] == json!(true)).cloned();
    assert_eq!(yours.expect("your program among his schools")["n"], json!(n), "his top schools agree");
    // "Where you stand" reads the same race: your column's place and its
    // count of schools.
    let stand = &file["stand"];
    let col = stand["columns"].as_array().unwrap().iter().find(|c| c["yours"] == json!(true)).cloned();
    assert_eq!(col.expect("your column")["place"], json!(n), "where you stand agrees: {stand}");
    assert_eq!(stand["schools"], json!(race.len()));

    let w = g.world.as_mut().unwrap();
    plant(w, id, true, &race, mine, 3);
    let desk = g.call("portal_desk", &json!({ "pos": "ALL", "division": "ALL" })).unwrap();
    let file = g.call("portal_file", &json!({ "id": id })).unwrap();
    let listed = row(&desk["targets"], id)["race"].clone();
    assert_eq!(listed, file["race"]);
    planted(g.world.as_ref().unwrap(), &race, mine, &listed);
}
