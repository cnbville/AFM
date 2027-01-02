//! Straight answers (Cain, 2027-01-02: "if I ask a player something, they
//! just tell me"): one fixed set of real questions put to everyone you can
//! talk to, on a real world file, by the real model. Run it on two builds to
//! read what changed.
//!
//! ```text
//! AFM_AI_KEY=... AFM_STRAIGHT_WORLD=<file.afmworld> AFM_STRAIGHT_OUT=<out.json> \
//!   cargo test -p afm-game --lib straight_answers -- --ignored --nocapture
//! ```
//!
//! `AFM_STRAIGHT=gm,agent` plays only those talks, `AFM_STRAIGHT_LINES=a|b`
//! other questions, and `AFM_STRAIGHT_CARDS=1` prints every card.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use afm_ai::{Key, Real};
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::coach::Role as CoachRole;
use afm_engine::world::folk::cast::{CastRef, Role};
use afm_engine::world::folk::persona::{Them, office};
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::folk::{Team, roster_call};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::replay_tests::{Kept, wait};
use super::tests::ok;
use crate::Game;

/// Every talk: its seat, its name and what you ask in it, in order.
const TALKS: &[(&str, &str, &[&str])] = &[
    (
        "nfl",
        "gm",
        &[
            "We have zero picks in the upcoming draft. How are we going to get picks back?",
            "Which players should we trade?",
            "What would we get for them?",
            "Who on this roster would you never trade?",
            "How much cap room do we have?",
            "Is this team close to a Super Bowl?",
            "Whose contract hurts us the most?",
            "Who can we cut to save money?",
        ],
    ),
    (
        "nfl",
        "roster_meeting",
        &[
            "Look, we have no picks this year. Which players are good trades for us?",
            "Who on this roster isn't good enough to start?",
            "Which position do we need the most help at?",
            "Whose contract would you get out of?",
        ],
    ),
    (
        "nfl",
        "owner",
        &[
            "What do you expect from me this season?",
            "Is my job safe?",
            "Would you be okay with us trading veterans for draft picks?",
            "What do you think of our general manager?",
        ],
    ),
    (
        "nfl",
        "scout",
        &[
            "Would you take him in the first round?",
            "What is wrong with his game?",
            "Who is the best quarterback in this draft?",
        ],
    ),
    (
        "nfl",
        "oc",
        &[
            "Who is our best player on offense?",
            "Who would you replace on offense?",
            "Is our quarterback good enough?",
            "What did we do badly on offense last season?",
        ],
    ),
    ("nfl", "dc", &["Who is our best defender?", "Who on defense would you trade?", "Who should start next season?"]),
    ("nfl", "trainer", &["Who is hurt right now?", "Which player's body worries you most?"]),
    (
        "nfl",
        "player",
        &[
            "Do you want to stay here?",
            "How did you think you played last season?",
            "Who on this team should be playing more?",
            "What do the guys say about me?",
            "How much money do you want on your next deal?",
        ],
    ),
    (
        "nfl",
        "agent",
        &[
            "What does your client want?",
            "Which other teams are interested?",
            "Is he willing to take less to stay here?",
        ],
    ),
    (
        "nfl",
        "other_gm",
        &["Which of my players do you like?", "What would you give me for him?", "Who on your team can I have?"],
    ),
    (
        "college",
        "ad",
        &[
            "What do you expect from me this season?",
            "How much NIL money do I have?",
            "Is my job safe?",
            "Who would replace me if this goes wrong?",
        ],
    ),
    (
        "college",
        "oc",
        &[
            "Who is our best player on offense?",
            "Who should we move on from?",
            "Which position should we recruit first?",
        ],
    ),
    (
        "college",
        "recruiting",
        &[
            "Who is the best recruit we can actually get?",
            "Who do we need in the portal?",
            "Who on our roster might leave?",
            "How does our class look?",
        ],
    ),
    (
        "college",
        "player",
        &[
            "Are you thinking about the portal?",
            "Why didn't you play better last season?",
            "Who is the best leader in your room?",
            "What do you need from me to stay?",
        ],
    ),
    (
        "college",
        "booster",
        &["How much can you give this year?", "What do you think of this team?", "Who do other boosters want gone?"],
    ),
    (
        "college",
        "recruit",
        &[
            "Where do we stand with you?",
            "Who is your number one school?",
            "What would it take to get you here?",
            "When do you decide?",
        ],
    ),
    (
        "college",
        "team",
        &["What went wrong last season?", "Who wants to leave? Tell me now.", "What do you need from me?"],
    ),
    ("college", "academic", &["Who is in trouble with his grades?", "Who might not be eligible next season?"]),
    (
        "hs",
        "principal",
        &["What do you expect from me this season?", "Is there money for new equipment?", "Is my job safe?"],
    ),
    (
        "hs",
        "player",
        &["Do you want to play in college?", "Which schools talk to you?", "Who is the best player on this team?"],
    ),
    ("hs", "coach", &["Who is our best player?", "Who should start at quarterback?", "Who can play in college?"]),
];

fn open_world(path: &str) -> Game {
    let p = std::env::temp_dir().join(format!("afm-straight-{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    let mut g = Game::new(p);
    ok(&mut g, "open_world", json!({ "path": path }));
    g
}

/// A career at the job whose name holds `want` (else the first listed).
fn start(g: &mut Game, level: &str, want: &str) {
    let jobs = ok(g, "jobs", json!({ "level": level }));
    let all = jobs["jobs"].as_array().unwrap();
    let job = all.iter().find(|j| j.to_string().contains(want)).unwrap_or(&all[0]);
    println!("JOB: {}", job.to_string().chars().take(200).collect::<String>());
    let args = json!({ "name": "Marcus Hale", "age": 46, "background": match level {
        "hs" => "hs_coach",
        "nfl" => "nfl_assistant",
        _ => "college_assistant",
    }, "job": job["ref"], "seed": 11 });
    ok(g, "start_career", args);
}

fn cast(g: &mut Game, role: Role) -> Option<u32> {
    let r = {
        let w = g.world.as_mut().unwrap();
        CastRef::new(Team::seat(w).unwrap(), role, 0)
    };
    let w = g.world.as_ref().unwrap();
    let Them::Cast(r, _) = office::cast_them(w, r) else { return None };
    g.call("people_sitdown", &json!({ "cast": r.token() })).map_err(|e| println!("{role:?}: {e}")).ok()?["id"]
        .as_u64()
        .map(|x| x as u32)
}

fn coach(g: &mut Game, want: impl Fn(CoachRole) -> bool) -> Option<u32> {
    let c = {
        let w = g.world.as_ref().unwrap();
        let t = Team::seat(w).unwrap();
        let me = w.career.as_ref().map(|c| c.coach);
        afm_engine::world::folk::facts::assistants(w, t).into_iter().find(|&(c, r)| Some(c) != me && want(r))?.0
    };
    g.call("people_sitdown", &json!({ "coach": c })).map_err(|e| println!("coach: {e}")).ok()?["id"]
        .as_u64()
        .map(|x| x as u32)
}

/// A man of yours with a place: the best at the spot by your staff's chart.
fn starter(w: &World, pos: Position) -> Option<u32> {
    let roster: Vec<usize> = match Team::seat(w)? {
        Team::Nfl(t) => w.clubs[t].roster.clone(),
        Team::College(p) => w.programs[p].roster.clone(),
        Team::High(h) => w.high_schools[h].roster.clone(),
        _ => return None,
    };
    roster
        .into_iter()
        .filter(|&i| w.people[i].player.position == pos)
        .max_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()).then(b.cmp(&a)))
        .map(|i| w.people[i].player.id)
}

fn player_talk(g: &mut Game, pos: Position) -> Option<u32> {
    let id = starter(g.world.as_ref().unwrap(), pos)?;
    let sid = g
        .call("people_talk", &json!({ "id": id, "subject": "role" }))
        .map_err(|e| println!("player: {e}"))
        .ok()?["scene"]
        .as_u64()? as u32;
    ok(g, "people_scene", json!({ "id": sid }));
    Some(sid)
}

fn made(g: &mut Game, kind: Kind, title: &str, a: u64) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(kind, w.today, title);
    s.team = Team::seat(w);
    s.stops = false;
    s.a = a;
    s.place = if kind == Kind::StaffReport { "The draft room, the board on the wall" } else { "His office" }.into();
    let sid = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": sid }));
    sid
}

/// The first man named on a screen's data.
fn first_id(v: &Value) -> Option<u64> {
    match v {
        Value::Object(m) => match m.get("id").and_then(Value::as_u64) {
            Some(x) if m.contains_key("name") => Some(x),
            _ => m.values().find_map(first_id),
        },
        Value::Array(a) => a.iter().find_map(first_id),
        _ => None,
    }
}

fn open(g: &mut Game, talk: &str) -> Option<u32> {
    match talk {
        "gm" => Some(made(g, Kind::Gm, "Sitting down with the general manager", 0)),
        "roster_meeting" => {
            let a = roster_call::ROSTER | roster_call::Occasion::FreeAgency as u64;
            Some(made(g, Kind::StaffReport, "The roster meeting before free agency", a))
        }
        "owner" => cast(g, Role::Owner),
        "scout" => {
            let board = g.call("draft_board", &json!({})).map_err(|e| println!("board: {e}")).ok()?;
            let id = first_id(&board)?;
            g.call("draft_talk", &json!({ "with": "scout", "k": 0, "id": id }))
                .map_err(|e| println!("scout: {e}"))
                .ok()?["id"]
                .as_u64()
                .map(|x| x as u32)
        }
        "recruiting" => Some(made(g, Kind::Recruiting, "The recruiting meeting", 0)),
        "trainer" => cast(g, Role::Trainer),
        "ad" => cast(g, Role::AthleticDirector),
        "booster" => cast(g, Role::Booster),
        "academic" => cast(g, Role::Academic),
        "principal" => cast(g, Role::Principal),
        "oc" => coach(g, |r| matches!(r, CoachRole::OffensiveCoordinator)),
        "dc" => coach(g, |r| matches!(r, CoachRole::DefensiveCoordinator)),
        "coach" => coach(g, |_| true),
        "player" => player_talk(g, Position::WR),
        "agent" => {
            use afm_engine::world::folk::persona::negotiate::contract;
            let ids: Vec<u32> = {
                let w = g.world.as_ref().unwrap();
                let Team::Nfl(t) = Team::seat(w)? else { return None };
                let end = |i: usize| {
                    w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(i32::MAX, |c| c.last_year())
                };
                let mut v: Vec<usize> =
                    w.clubs[t].roster.iter().copied().filter(|&i| contract::has_agent(w, i)).collect();
                v.sort_by_key(|&i| (end(i), -(w.people[i].player.overall() * 10.0) as i64, i));
                v.into_iter().map(|i| w.people[i].player.id).collect()
            };
            ids.into_iter()
                .find_map(|id| g.call("talk_agent", &json!({ "id": id })).ok().and_then(|v| v["scene"].as_u64()))
                .map(|x| x as u32)
        }
        "other_gm" => {
            let club = {
                let w = g.world.as_ref().unwrap();
                let Team::Nfl(me) = Team::seat(w)? else { return None };
                (0..w.clubs.len()).find(|&t| t != me && afm_engine::world::franchise::active_in(w, t, w.year))?
            };
            g.call("talk_gm", &json!({ "club": club })).map_err(|e| println!("other gm: {e}")).ok()?["scene"]
                .as_u64()
                .map(|x| x as u32)
        }
        "recruit" => {
            let list: Vec<u32> = {
                let w = g.world.as_ref().unwrap();
                let Team::College(p) = Team::seat(w)? else { return None };
                // The best one they offered, else the best in the class.
                let mut v: Vec<(bool, u8, u32)> = (0..w.people.len())
                    .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == w.year + 1)
                    .map(|i| {
                        let q = &w.people[i];
                        (!q.cal.more.offers.contains(&p), 9 - q.stars, q.player.id)
                    })
                    .collect();
                v.sort_unstable();
                v.iter().map(|x| x.2).collect()
            };
            let id = *list.first()?;
            let w = g.world.as_mut().unwrap();
            let Some(Team::College(p)) = Team::seat(w) else { return None };
            let mut s = Scene::new(Kind::RecruitCall, w.today, "A call to a recruit");
            (s.a, s.b) = (u64::from(id), p as u64);
            s.who = vec![Who::Player(id)];
            s.place = "On the phone".into();
            let sid = scene::add(w, s);
            ok(g, "people_scene", json!({ "id": sid }));
            Some(sid)
        }
        "team" => {
            let sid = g.call("people_team_talk", &json!({})).map_err(|e| println!("team: {e}")).ok()?["scene"]
                .as_u64()? as u32;
            ok(g, "people_scene", json!({ "id": sid }));
            Some(sid)
        }
        _ => None,
    }
}

#[test]
#[ignore = "calls the real API on a world file; run alone"]
fn straight_answers() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    let Ok(path) = std::env::var("AFM_STRAIGHT_WORLD") else { return };
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key"))
        .with_timeout(Duration::from_secs(90))
        .with_proxy_from_env();
    let kept = Arc::new(Kept { real, log: Mutex::new(Vec::new()) });
    let only = std::env::var("AFM_STRAIGHT").unwrap_or_default();
    let given = std::env::var("AFM_STRAIGHT_LINES").ok();
    let cards = std::env::var("AFM_STRAIGHT_CARDS").is_ok_and(|v| v == "1");
    let wanted = |seat: &str, t: &str| {
        only.is_empty() || only.split(',').any(|x| x == t || x == seat || x == format!("{seat}.{t}"))
    };
    let mut out: Vec<Value> = Vec::new();
    for (seat, job) in [("nfl", "Detroit Lions"), ("college", "Boston College"), ("hs", "")] {
        if !TALKS.iter().any(|(s, t, _)| *s == seat && wanted(s, t)) {
            continue;
        }
        let mut g = open_world(&path);
        start(&mut g, seat, job);
        if seat == "nfl" {
            let w = g.world.as_mut().unwrap();
            let Some(Team::Nfl(t)) = Team::seat(w) else { panic!("no club") };
            let (year, other) = super::super::calls::tests::no_picks(w, t);
            for (k, v) in w.market.picks.owner.iter_mut() {
                if k.0 == year && *v == t {
                    *v = other;
                }
            }
        }
        g.ai.use_real_for_tests(kept.clone());
        g.ai.minds = true;
        for (_, talk, lines) in TALKS.iter().filter(|(s, t, _)| *s == seat && wanted(s, t)) {
            let Some(id) = open(&mut g, talk) else {
                println!("\n===== {seat} {talk}: could not open");
                continue;
            };
            let v = ok(&mut g, "people_scene", json!({ "id": id }));
            let who = g
                .world
                .as_ref()
                .and_then(|w| w.folk.scenes.iter().find(|s| s.id == id))
                .map(|s| {
                    s.who
                        .iter()
                        .map(|x| if let Who::Group(t) = x { t.clone() } else { format!("{x:?}") })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            println!("\n===== {seat} {talk}: {} {who:?}", v["title"].as_str().unwrap_or_default());
            let mut seen = v["lines"].as_array().map_or(0, Vec::len);
            let asked: Vec<String> = match &given {
                Some(l) => l.split('|').map(str::to_string).collect(),
                None => lines.iter().map(|x| (*x).to_string()).collect(),
            };
            for line in asked {
                let before = kept.log.lock().unwrap().len();
                let r = g.call("people_say", &json!({ "id": id, "text": line }));
                let t = match r {
                    Ok(r) if r["ticket"].as_u64().is_some() => r["ticket"].as_u64().unwrap(),
                    Ok(r) => {
                        println!("COACH: {line}\n  (no ticket: {r})");
                        continue;
                    }
                    Err(e) => {
                        println!("COACH: {line}\n  (refused: {e})");
                        continue;
                    }
                };
                let v = wait(&mut g, t);
                println!("\nCOACH: {line}\n  HEARD AS: {}", v["heard"].as_str().unwrap_or_default());
                let all = v["reply"]["lines"].as_array().cloned().unwrap_or_default();
                let said: Vec<String> = all
                    .iter()
                    .skip(seen)
                    .filter(|l| l["text"].as_str() != Some(line.as_str()))
                    .map(|l| {
                        format!(
                            "{}: {}",
                            l["name"].as_str().unwrap_or_default(),
                            l["text"].as_str().unwrap_or_default()
                        )
                    })
                    .collect();
                for s in &said {
                    println!("  {s}");
                }
                seen = all.len();
                if v["state"] != "done" {
                    println!("  STATE: {v}");
                }
                if cards {
                    for (label, user, reply, _) in &kept.log.lock().unwrap()[before..] {
                        println!("--- {label} card ---\n{user}\n--- {label} says ---\n{reply}");
                    }
                }
                out.push(json!({ "seat": seat, "talk": talk, "ask": line, "said": said, "heard": v["heard"] }));
                if v["reply"]["done"].as_bool() == Some(true) {
                    println!("  (the talk ended)");
                    break;
                }
            }
        }
    }
    if let Ok(f) = std::env::var("AFM_STRAIGHT_OUT") {
        std::fs::write(f, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    }
}
