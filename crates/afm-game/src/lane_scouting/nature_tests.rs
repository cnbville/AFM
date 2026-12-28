//! The two lines at the top of his character part (`nature_json`) with
//! nothing known yet: each says what would tell you, with the button for
//! it, and the button works.

use afm_engine::world::data::Division;
use afm_engine::world::scouting::{Kind, public};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{Stage, World, WorldOptions};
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

fn game(name: &str, nfl: bool) -> Game {
    let p = std::env::temp_dir().join(format!("afm-nature-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = if nfl {
        Job::Nfl(w.nfl.iter().position(|t| t.head_coach.is_some()).unwrap())
    } else {
        Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap())
    };
    w.start_career(&you(), job, 7);
    let mut g = Game::new(p);
    g.world = Some(w);
    g
}

fn lines(g: &mut Game, id: u32) -> [Value; 2] {
    let f = g.call("scout_file", &json!({ "id": id })).unwrap();
    assert!(f["character"].as_array().unwrap().iter().all(|c| c["name"] != "Work ethic"), "it has its own line");
    let n = &f["nature"];
    assert_eq!((n[0]["title"].as_str(), n[1]["title"].as_str()), (Some("Away from the ball"), Some("In the week")));
    [n[0].clone(), n[1].clone()]
}

fn names(l: &Value) -> Vec<&str> {
    l["ways"].as_array().unwrap().iter().map(|x| x["ask"].as_str().unwrap()).collect()
}

#[test]
fn another_clubs_man_nobody_knows_says_whom_to_ask() {
    let mut g = game("pro", true);
    let w = g.world.as_ref().unwrap();
    let mine = w.seat.unwrap().nfl_team;
    let id = w
        .people
        .iter()
        .find(|p| {
            p.stage == Stage::Pro
                && p.pro.as_ref().is_some_and(|c| c.team.is_some() && c.team != mine)
                && !matches!(p.player.position.name(), "K" | "P" | "LS")
        })
        .expect("another club's man")
        .player
        .id;
    let [ball, week] = lines(&mut g, id);
    // Every club has the league's film, so his effort may be known already.
    // His week never is, however much of it there is.
    assert!(week["said"].is_null() && !week["tell"].as_str().unwrap().is_empty(), "{week}");
    assert!(names(&ball).contains(&"Pro film"), "{ball}");
    assert_eq!(names(&week), ["Call his old staff"]);
    assert!(week["tell"].as_str().unwrap().starts_with("Film never shows it."));
    // The button puts the call on the list, once.
    g.call("scout_ask", &json!({ "id": id, "kind": "Call his old staff" })).unwrap();
    assert!(g.world.as_ref().unwrap().scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == Kind::OldStaff));
    let [_, week] = lines(&mut g, id);
    assert_eq!(week["ways"][0]["asked"], true);
}

#[test]
fn a_prospect_nobody_may_speak_to_yet_says_so() {
    let mut g = game("prospect", true);
    let w = g.world.as_mut().unwrap();
    w.add_class_aged(20);
    let c = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    let year = w.year;
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool && p.player.position.name() == "WR").unwrap();
    let id = w.people[i].player.id;
    let p = &mut w.people[i];
    (p.stage, p.college, p.class_of, p.college_seasons) = (Stage::College, Some(c), year - 1, 1);
    w.programs[c].roster.push(i);
    assert!(!public::may_speak(w, i));
    let [_, week] = lines(&mut g, id);
    assert!(names(&week).is_empty() && week["tell"].as_str().unwrap().contains("hasn't cleared"), "{week}");
    let no = g.call("scout_ask", &json!({ "id": id, "kind": "Call his position coach" })).unwrap_err();
    assert!(no.contains("can't speak"), "{no}");
    // A senior's coaches talk, and so does he.
    let w = g.world.as_mut().unwrap();
    (w.people[i].class_of, w.people[i].college_seasons) = (year - 4, 4);
    assert!(public::may_speak(w, i));
    let [_, week] = lines(&mut g, id);
    assert!(names(&week).contains(&"Call his position coach"), "{week}");
    g.call("scout_ask", &json!({ "id": id, "kind": "Call his position coach" })).unwrap();
}

#[test]
fn a_recruit_nobody_has_met_says_who_would_know() {
    let mut g = game("recruit", false);
    let w = g.world.as_mut().unwrap();
    w.add_class_aged(17);
    let id =
        w.people.iter().find(|p| p.stage == Stage::HighSchool && p.player.position.name() == "WR").unwrap().player.id;
    let [ball, week] = lines(&mut g, id);
    assert!(ball["said"].is_null() && week["said"].is_null());
    assert!(names(&ball).contains(&"Film study"), "{ball}");
    assert_eq!(names(&week), ["Evaluate in person", "Call his coach"]);
    // The film study is in the file today: his effort shows, his week doesn't.
    g.call("scout_ask", &json!({ "id": id, "kind": "Film study" })).unwrap();
    let [ball, week] = lines(&mut g, id);
    assert!(ball["said"].is_string() && ball["source"] == "From one look at his film", "{ball}");
    assert!(week["said"].is_null(), "{week}");
}
