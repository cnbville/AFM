//! Every true argument counts: a fact a coach gives to win someone over, on
//! the real model, to your players, a room, a recruit, your staff, your
//! boss, an agent and another club's GM. Each line is said in a fresh talk
//! with the real ear and a stand-in voice, and what the ear read, what the
//! game made of it and how the voice was told he took it are printed, so a
//! run shows where a fact is lost: not listed as a claim, not tied to a
//! want of his, not checked, or not weighed.
//!
//! `AFM_ARG_WHO` picks the talks (all when empty), `AFM_ARG_RUNS` says each
//! line that many times (1), `AFM_ARG_FILE` gives other lines
//! (`who|line`, one to a row), `AFM_ARG_OUT` a file for every line as JSON,
//! `AFM_EAR_RULES_FILE` and `AFM_EAR_SCHEMA_FILE` try other rules and
//! another form with no build (`checks::ear`, `AFM_EAR_DUMP`). Run with
//! `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_arguments -- --ignored --nocapture`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use afm_ai::fake::body;
use afm_ai::{Failure, Key, Model, Real, Reply, Request};
use afm_engine::game::stats::StatLine;
use afm_engine::save;
use afm_engine::world::folk::cast::{self, CastRef};
use afm_engine::world::folk::persona::{Them, office};
use afm_engine::world::folk::{Team, person};
use afm_engine::world::tally::{self, squads};
use serde_json::{Value, json};

use super::super::calls::tests as calls_tests;
use super::super::{ear::EAR, voice::VOICE};
use super::leverage_tests::mcneil;
use super::tests::{game, ok, talk};
use super::{recruit_tests as rt, weigh_yours_tests as yours};
use crate::Game;

/// The lines, by who hears them. Each holds one fact or more the coach gives
/// as a reason, true in the talk's own world where the game keeps it. They
/// are said the way coaches talk: mostly without naming the want.
const LINES: &str = "\
staff|Your defense gave up 17 points a game last year. That gets noticed around the country.
staff|Your defense gives up 17 points a game. You've earned your place here, and I want you to stay.
staff|This team went 10-3 last year with you running the defense. You can win here with me.
staff|Look, we won ten games last year. That's not by accident, and you were a big part of it.
staff|We gave up 17 a game. Offenses hated playing us. That's your scheme, and I'm not touching it.
staff|We went from five wins to ten in one year. Stick around and see where this goes.
staff|I'm not blowing smoke. 10-3. 17 points a game. Nobody's looking to replace the guy who did that.
staff|Our offense only scored 22 a game and we still won ten. That's on your side of the ball.
boss|We went 10-3 last year. Give me your backing and we'll win more than that.
boss|Two other schools have called me this week. I want to win here, but I need to know you're behind me.
boss|We won ten games last year. That's double the year before.
boss|Ten wins last year puts this program back on the map.
boss|Our defense gave up 17 a game last year. That travels.
boss|You asked for a winner. We went 10-3.
boss|I know the budget's tight, but a 10-3 season fills the stadium.
boss|Ten and three last year. I think I've earned a little patience on the staff question.
player|You've started all four games. That job is yours.
player|Twelve catches and 160 yards in four games. Scouts see that.
player|We went 10-3 last year. You're not going to find that in many places.
player|This team won ten games last year. I want you here when we do it again.
player|Look at your numbers, 160 yards in four games. You're getting better every week.
player|I've started you four straight weeks. That tells you where you stand with me.
player|Ten wins last year, and you've got 160 yards already. We're building something and you're in the middle of it.
team|We went 10-3 last year. Nobody gave us that.
team|Ten wins last year. This room did that.
team|Last year we gave up 17 a game. Nobody in this league wants to line up against us.
team|Five wins two years ago, ten last year. You want to be somewhere that matters? You're in it.
team|Ten wins gets scouts in the building. They came for all of you.
team|We went 10-3 and people still don't respect us.
recruit|Two freshmen started at corner for us last year. Same spot you play.
recruit|We're the only FBS school that's offered you.
recruit|The other three that offered you are FCS. We play on a bigger stage than that.
recruit|We won seven games last year and we're just getting started.
recruit|Nobody else at this level has put an offer in front of you. I did, because I watched your film.
recruit|If you want to play on TV, look at who's offered you. Three FCS schools and us.
recruit|I've got two corners who started as freshmen last fall. Ask them how long they waited.
agent|{market}. We're the ones at the table.
agent|You know his market as well as I do. {market}.
agent|He's on six million a year right now. What we're putting in front of you is a raise.
agent|We won eleven games last year. He wants to win, and this is the place.
agent|He caught 40 balls last year. That's not number one receiver money.
agent|He missed five games last year with the hamstring. That's what I'm working with on the guarantee.
agent|I've got no one else at his spot. He'd start for us from day one, same as last year.
gm|Five clubs have called me about {mine} this week.
gm|{his} makes eleven million a year, and you're right up against the cap.
gm|You gave up 28 points a game last year. {mine} fixes that.
gm|You went 5-12 last year. A second-round pick helps you more than a 30-year-old does.
gm|Nobody else has called on {his}. I'm the one on the phone.
gm|{mine} has started 48 straight games. He's an upgrade for you the day he lands.
gm|You finished near the bottom of the league in scoring. {mine} had 1,100 yards last year.
";

/// The real ear, and a stand-in for the voice; the last reading and the
/// last voice card are kept.
struct EarOnly {
    real: Real,
    rules: Option<String>,
    form: Option<Value>,
    got: Mutex<(Value, String)>,
}

impl Model for EarOnly {
    fn call(&self, req: &Request) -> Result<Reply, Failure> {
        if req.label == EAR {
            let mut req = req.clone();
            if let Some(r) = &self.rules {
                req.rules = r.clone();
            }
            if let Some(f) = &self.form {
                req.schema = Some(f.clone());
            }
            let r = self.real.call(&req)?;
            self.got.lock().unwrap().0 = serde_json::from_str(&r.text).unwrap_or_default();
            return Ok(r);
        }
        if req.label == VOICE {
            self.got.lock().unwrap().1 = req.user.clone();
        }
        Reply::from_body(body(&json!({ "line": "I hear you, Coach.", "colour": "" }).to_string(), 900, 60), 0)
    }
}

/// A talk opened once: its world as a file, the talk, and the words this
/// world fills in (`{market}`, `{his}`, `{mine}`).
struct Talk {
    file: PathBuf,
    sid: u32,
    fill: Vec<(&'static str, String)>,
}

/// The season just played is last year's, as in a real world in the spring:
/// the empty test world keeps none, and "last year" would name nothing.
fn last_year(g: &mut Game) {
    let w = g.world.as_mut().expect("a world");
    w.tallies.season = w.today.year() - 1;
}

/// A season line for every other program in your division, so your 17 a
/// game has a place to stand in.
fn rivals(g: &mut Game) {
    let w = g.world.as_mut().expect("a world");
    let Some(Team::College(p)) = Team::seat(w) else { return };
    let div = w.programs[p].division;
    for k in (0..w.programs.len()).filter(|&k| k != p && w.programs[k].division == div) {
        let off = (k % 12) as u32;
        let s = squads::Season {
            level: 0,
            team: k as u32,
            games: 13,
            wins: 6,
            losses: 7,
            points_for: 13 * (20 + off),
            points_against: 13 * (18 + off),
            ..Default::default()
        };
        w.tallies.squads.seasons.insert(squads::key(tally::Level::College, k as u32), s);
    }
}

/// Opens one talk and writes its world out, so each line starts it fresh
/// without building the world again.
fn open(who: &str) -> Option<Talk> {
    let name = format!("args-{who}");
    let mut fill = Vec::new();
    let (mut g, sid) = match who {
        "staff" | "boss" => {
            let (mut g, _, _) = game(&name, true);
            last_year(&mut g);
            let (dc, _) = mcneil(&mut g, (10, 3), 216)?;
            rivals(&mut g);
            let at = if who == "staff" {
                json!({ "coach": dc })
            } else {
                let w = g.world.as_ref()?;
                let team = Team::seat(w)?;
                let Them::Cast(r, _) = office::cast_them(w, CastRef::new(team, cast::boss_role(team), 0)) else {
                    return None;
                };
                json!({ "cast": r.token() })
            };
            let sid = ok(&mut g, "people_sitdown", at)["id"].as_u64()?;
            (g, sid as u32)
        }
        "player" | "team" => {
            let (mut g, _, him) = game(&name, true);
            last_year(&mut g);
            mcneil(&mut g, (10, 3), 216)?;
            rivals(&mut g);
            let l = StatLine { rec: 3, targets: 5, rec_yds: 40.0, graded: 40, grade_sum: 7.0, ..StatLine::default() };
            yours::games(&mut g, him, 4, &l);
            let sid = if who == "player" {
                talk(&mut g, him, "role")
            } else {
                super::replay_tests::fill_room(g.world.as_mut()?, 44);
                ok(&mut g, "people_team_talk", json!({}))["scene"].as_u64()? as u32
            };
            (g, sid)
        }
        "recruit" => {
            let (g, _, sid, ..) = rt::andreas(&name, false);
            (g, sid)
        }
        _ => {
            use afm_engine::world::folk::persona::negotiate::leverage;
            let (mut g, _, t, id) = calls_tests::game(&name, true);
            let w = g.world.as_ref()?;
            let sid = if who == "agent" {
                let n = leverage::other_bidders(w, person(w, id)?)?;
                let market =
                    if n == 0 { "Nobody else has called on him".into() } else { format!("{n} other clubs want him") };
                fill.push(("{market}", market));
                ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64()?
            } else {
                let club = (0..w.clubs.len()).find(|&c| {
                    c != t && afm_engine::world::franchise::active_in(w, c, w.year) && !w.clubs[c].roster.is_empty()
                })?;
                let his = w.clubs[club].roster[0];
                fill.push(("{his}", w.people[his].name.clone()));
                fill.push(("{mine}", w.people[person(w, id)?].name.clone()));
                let his = w.people[his].player.id;
                ok(&mut g, "talk_gm", json!({ "club": club, "id": his }))["scene"].as_u64()?
            };
            (g, sid as u32)
        }
    };
    ok(&mut g, "people_scene", json!({ "id": sid }));
    let file = std::env::temp_dir().join(format!("afm-args-{}-{who}.afmworld", std::process::id()));
    save::write_world(g.world.as_ref()?, &file, "test", "today", None).ok()?;
    Some(Talk { file, sid, fill })
}

/// One line in a fresh talk, and what became of it.
fn one(real: Real, rules: Option<String>, form: Option<Value>, who: &str, k: usize, t: &Talk, line: &str) -> Value {
    let line = t.fill.iter().fold(line.to_string(), |l, (a, b)| l.replace(a, b));
    let home = std::env::temp_dir().join(format!("afm-args-{}-g{k}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut g = Game::new(home);
    g.world = Some(save::read_world(&t.file).expect("the talk's world"));
    let (sid, m) = (t.sid, Arc::new(EarOnly { real, rules, form, got: Mutex::new((Value::Null, String::new())) }));
    g.ai.use_real_for_tests(m.clone());
    g.ai.minds = false;
    let (items, team): (Vec<(String, String)>, bool) = {
        let w = g.world.as_ref().unwrap();
        let s = super::tests::scene_of(&g, sid);
        let room = super::room_of(w, &s);
        let p = super::parts_of(s.kind);
        let team = super::group::is_group(&s);
        let (c, _) = if team {
            super::super::group::ear(w, &s, &room, &p, "")
        } else {
            super::super::cards::ear(w, &s, &room, &p, "")
        };
        (c.items.iter().map(|i| (i.tag.clone(), i.text.clone())).collect(), team)
    };
    let ticket = ok(&mut g, "people_say", json!({ "id": sid, "text": line }))["ticket"].as_u64().expect("a ticket");
    let start = Instant::now();
    let v = loop {
        let v = ok(&mut g, "ai_poll", json!({ "ticket": ticket }));
        if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
            break v;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let (read, card) = m.got.lock().unwrap().clone();
    let weighed: Vec<&str> =
        card.lines().filter(|l| l.contains("The coach argued") || l.contains("The coach made his case")).collect();
    let text = |tag: &Value| items.iter().find(|i| Some(i.0.as_str()) == tag.as_str()).map(|i| i.1.clone());
    let claims: Vec<Value> = read["acts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["act"] == "claim")
        .map(|a| {
            json!({ "kind": a["claim"], "value": a["value"], "about": a["about"], "for": a["speaks_to"],
                "want": text(&a["speaks_to"]) })
        })
        .collect();
    let hits: Vec<String> = read["hits"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|h| format!("{} {} {}", h["on"], h["how"], text(&h["item"]).unwrap_or_default()))
        .collect();
    let acts: Vec<&Value> = read["acts"].as_array().into_iter().flatten().map(|a| &a["act"]).collect();
    json!({ "who": who, "team": team, "line": line, "acts": acts, "claims": claims, "hits": hits,
        "heard": v["heard"], "state": v["state"], "weighed": weighed, "items": items })
}

#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_arguments() {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let raw = env("AFM_AI_KEY");
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = || {
        let r = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
        if env("AFM_AI_PROXY") == "1" { r.with_proxy_from_env() } else { r }
    };
    let rules = std::fs::read_to_string(env("AFM_EAR_RULES_FILE")).ok();
    let form =
        std::fs::read_to_string(env("AFM_EAR_SCHEMA_FILE")).ok().and_then(|x| serde_json::from_str::<Value>(&x).ok());
    let lines = std::fs::read_to_string(env("AFM_ARG_FILE")).unwrap_or_else(|_| LINES.into());
    let (only, runs) = (env("AFM_ARG_WHO"), env("AFM_ARG_RUNS").parse::<usize>().unwrap_or(1));
    let todo: Vec<(String, String)> = lines
        .lines()
        .filter_map(|l| l.split_once('|'))
        .filter(|(who, _)| only.is_empty() || only.split(',').any(|x| x == *who))
        .flat_map(|(who, l)| (0..runs).map(|_| (who.to_string(), l.to_string())))
        .collect();
    let talks: std::collections::BTreeMap<&str, Talk> = todo
        .iter()
        .map(|x| x.0.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter_map(|x| Some((x, open(x)?)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, Value)>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..env("AFM_ARG_JOBS").parse::<usize>().unwrap_or(6) {
            let work = || {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((who, l)) = todo.get(n) else { break };
                    let v = match talks.get(who.as_str()) {
                        Some(t) => one(real(), rules.clone(), form.clone(), who, n, t, l),
                        None => json!({ "who": who, "line": l, "state": "no talk" }),
                    };
                    done.lock().unwrap().push((n, v));
                }
            };
            // The game's own calls need more room than a thread's 2 MB.
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, work).expect("a thread");
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|x| x.0);
    // By who hears it: lines, lines with a fact read, tied to a want, weighed.
    let mut tally: std::collections::BTreeMap<String, [u32; 4]> = Default::default();
    for (_, v) in &done {
        let claims = v["claims"].as_array().cloned().unwrap_or_default();
        let tied = claims.iter().any(|c| c["want"].as_str().is_some_and(|x| x.starts_with("what ")));
        let row = tally.entry(v["who"].as_str().unwrap_or_default().into()).or_default();
        let weighed = v["weighed"].as_array().is_some_and(|x| !x.is_empty());
        for (k, yes) in [true, !claims.is_empty(), tied, weighed].into_iter().enumerate() {
            row[k] += u32::from(yes);
        }
        println!("\n[{}] {}", v["who"].as_str().unwrap_or_default(), v["line"].as_str().unwrap_or_default());
        println!("  acts {}", json!(v["acts"]));
        for c in &claims {
            println!("  claim {} {} about {} for {} {}", c["kind"], c["value"], c["about"], c["for"], c["want"]);
        }
        println!("  hits {}\n  heard {}\n  weighed {}", v["hits"], v["heard"], v["weighed"]);
        if v["state"] != "done" {
            println!("  state {}", v["state"]);
        }
    }
    println!("\nwho: lines, a fact read, tied to a want, weighed");
    for (who, r) in &tally {
        println!("{who}: {} {} {} {}", r[0], r[1], r[2], r[3]);
    }
    let out = env("AFM_ARG_OUT");
    if !out.is_empty() {
        let rows: Vec<String> = done.iter().map(|(_, v)| v.to_string()).collect();
        std::fs::write(out, rows.join("\n") + "\n").expect("the out file");
    }
}
