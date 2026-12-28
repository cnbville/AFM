//! A scripted season per seat (final build rule B6): start a career at a
//! high school, a college and an NFL club, Continue through a whole year,
//! open every screen at every stop (and the players, coaches, teams and
//! games those screens name), save and reload, and report every error and
//! every suspicious value ("NaN", "undefined", empty names, "later").
//!
//! Usage: seat_season [world file | "build"] [days] [seats, e.g. hs,college,nfl,other]
//! ("other" is a club in another league: the CFL, arena football or a
//! spring league; "gznfl", "gzcollege" and "gzhs" start at a new team, as
//! the setup's Ground zero does.)
//! With "build" a small world is made first (seed 7, 2 years, scale 0.05).
//! `AFM_SEAT_OUT=report.json` writes the full report; `AFM_SEAT_SAVE_END=dir`
//! keeps each seat's save from the end of its run. `AFM_SEAT_LEAN=1` only
//! plays (no screens at the stops), for long runs; `AFM_SEAT_TEAM=Allen`
//! takes that team's job instead of the third on the list; `AFM_SEAT_STORIES=1`
//! prints your team's stories by family per season and the lines that
//! reached the same person twice in a season (the storylines' design
//! checks).

use afm_engine::calendar::date_text;
use afm_engine::same::Same;
use std::collections::BTreeSet;
use std::time::Instant;

use afm_game::Game;
use serde_json::{Value, json};

struct Run {
    errors: Vec<String>,
    smells: BTreeSet<String>,
    calls: usize,
    slow: Vec<String>,
    /// Stops that looked at finding players: turns the fields tried.
    finds: usize,
}

impl Run {
    fn call(&mut self, g: &mut Game, cmd: &str, args: Value) -> Option<Value> {
        self.calls += 1;
        let t = Instant::now();
        let r = g.call(cmd, &args);
        let ms = t.elapsed().as_millis();
        if ms > 1500
            && !matches!(cmd, "continue" | "day" | "save" | "load" | "open_world" | "build_world" | "start_career")
        {
            self.slow.push(format!("{cmd} {args} took {ms} ms"));
        }
        match r {
            Ok(v) => {
                smell(cmd, &v, "", &mut self.smells);
                Some(v)
            }
            Err(e) => {
                self.errors.push(format!("{cmd} {args}: {e}"));
                None
            }
        }
    }
}

/// The draft in your war room, as a person runs it: your first pick from
/// the top of your board, the staff's after that, a trade call taken if one
/// comes, then the undrafted rush.
fn draft(run: &mut Run, g: &mut Game) {
    let mut first = true;
    let mut traded = false;
    for _ in 0..400 {
        let Some(room) = run.call(g, "draft_live", json!({})) else { return };
        // The draft room (update 2, lane 9C) at every step.
        run.call(g, "dr_room", json!({}));
        // Between the draft's nights the room waits while the clock runs on.
        if !room["live"].as_bool().unwrap_or(false) || room["waiting"] == json!(true) {
            return;
        }
        if room["rush"].as_bool().unwrap_or(false) {
            run.call(g, "draft_rush", json!({ "confirmed": true }));
            run.call(g, "draft_record", json!({}));
            return;
        }
        if !room["on_clock"].as_bool().unwrap_or(false) {
            run.call(g, "draft_go", json!({ "until": "yours" }));
        } else if first && let Some(id) = room["board"][0]["id"].as_u64() {
            first = false;
            run.call(g, "draft_pick", json!({ "confirmed": true, "id": id }));
        } else if !traded && room["offers"].as_array().is_some_and(|o| !o.is_empty()) {
            traded = true;
            run.call(g, "draft_accept", json!({ "confirmed": true, "offer": 0 }));
        } else {
            run.call(g, "draft_auto", json!({ "confirmed": true }));
        }
    }
    run.errors.push("the draft didn't finish in 400 steps".into());
}

/// Your team's stories by family and season, the world's by family, and
/// the lines that reached the same person twice in a season.
/// `since`: the run's first day; the line checks read only what the run
/// itself told (a save's history may come from an older build).
fn story_counts(w: &afm_engine::world::World, seat: &str, since: afm_engine::calendar::Date) {
    use afm_engine::world::storylines::{BeatKind, Family, Who, catalogue};
    use std::collections::BTreeMap;
    let me = afm_engine::world::stories::seat_team(w);
    let all: Vec<_> = w.storylines.open.iter().chain(&w.storylines.ended).collect();
    let mut seasons: BTreeMap<i32, BTreeMap<&str, (u32, u32)>> = BTreeMap::new();
    for s in all.iter().filter(|s| s.you.is_some() || me.is_some_and(|t| s.about(t))) {
        let e = seasons.entry(s.season).or_default().entry(s.family().name()).or_default();
        e.0 += 1;
        e.1 += u32::from(s.public);
    }
    println!("\n{seat}: your team's stories by season (opened, of them public)");
    for (y, fams) in &seasons {
        let n: u32 = fams.values().map(|x| x.0).sum();
        let row: Vec<String> = Family::ALL
            .iter()
            .filter_map(|f| fams.get(f.name()).map(|x| format!("{} {}/{}", f.name(), x.0, x.1)))
            .collect();
        println!("  {y}: {n} stories: {}", row.join(", "));
    }
    let mut world: BTreeMap<i32, BTreeMap<&str, (u32, u32)>> = BTreeMap::new();
    for &(y, kind, opened, public) in &w.storylines.counts {
        let e = world.entry(y).or_default().entry(catalogue::def(kind).family.name()).or_default();
        e.0 += opened;
        e.1 += public;
    }
    println!("{seat}: the world's stories by season (opened/public)");
    for (y, fams) in &world {
        let (n, p): (u32, u32) = fams.values().fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
        let row: Vec<String> = fams.iter().map(|(f, x)| format!("{f} {}/{}", x.0, x.1)).collect();
        println!("  {y}: {n} opened, {p} public: {}", row.join(", "));
    }
    // A bank line told twice to the same person in one season.
    let told = |b: &BeatKind| {
        !matches!(b, BeatKind::Fact | BeatKind::Move | BeatKind::Private | BeatKind::Denial | BeatKind::Seed)
    };
    let mut seen: std::collections::HashMap<(Who, i32), Vec<&str>> = std::collections::HashMap::new();
    let (mut twice, mut lines) = (Vec::new(), 0);
    for s in &all {
        let Some(lead) = s.lead() else { continue };
        for b in s.beats.iter().filter(|b| told(&b.what) && !b.text.is_empty() && b.date.0 >= since.0) {
            lines += 1;
            let season = w.season_of(b.date);
            let v = seen.entry((lead, season)).or_default();
            if v.contains(&b.text.as_str()) {
                twice.push(format!("{season} {}: {}", s.def().key, b.text));
            } else {
                v.push(&b.text);
            }
        }
    }
    println!("{seat}: {lines} told lines, {} reached the same person twice in a season", twice.len());
    for t in twice.iter().take(12) {
        println!("  TWICE {}", t.chars().take(160).collect::<String>());
    }
    // The same line twice inside one story.
    let mut again = Vec::new();
    for s in &all {
        let mut v: Vec<&str> = Vec::new();
        for b in s.beats.iter().filter(|b| told(&b.what) && !b.text.is_empty() && b.date.0 >= since.0) {
            if v.iter().any(|t| *t == b.text) {
                again.push(format!("{} #{}: {}", s.def().key, s.id, b.text));
            }
            v.push(&b.text);
        }
    }
    println!("{seat}: {} lines repeated inside one story", again.len());
    for t in again.iter().take(6) {
        println!("  AGAIN {}", t.chars().take(160).collect::<String>());
    }
    // How long stories run, and how they end, by family.
    let today = w.today;
    let open: Vec<_> = w.storylines.open.iter().filter(|s| s.phase.open()).collect();
    let mut ages: Vec<i32> = open.iter().map(|s| s.opened.days_to(today)).collect();
    ages.sort_unstable();
    let q = |p: f64| ages.get(((ages.len() as f64 - 1.0) * p).round() as usize).copied().unwrap_or(0);
    println!(
        "{seat}: {} open stories, age in days: median {}, 90th {}, max {}; {} older than a year",
        open.len(),
        q(0.5),
        q(0.9),
        q(1.0),
        ages.iter().filter(|&&a| a > 365).count()
    );
    let mut old: Vec<_> = open.iter().filter(|s| s.opened.days_to(today) > 365).collect();
    old.sort_by_key(|s| s.opened);
    for s in old.iter().take(6) {
        println!(
            "  OLD {} #{} since {}: {} beats, heat {:.0}, {}",
            s.def().key,
            s.id,
            date_text(s.opened),
            s.beats.len(),
            s.heat,
            afm_engine::world::storylines::view::question(w, s)
        );
    }
    let mut ends: BTreeMap<&str, (u32, u32, i64)> = BTreeMap::new();
    for s in all.iter().filter(|s| !s.phase.open()) {
        let e = ends.entry(s.family().name()).or_default();
        if s.phase == afm_engine::world::storylines::Phase::Fizzled {
            e.1 += 1;
        } else {
            e.0 += 1;
        }
        e.2 += i64::from(s.opened.days_to(s.closed.unwrap_or(today)));
    }
    let row: Vec<String> =
        ends.iter().map(|(f, x)| format!("{f} {}/{} ({}d)", x.0, x.1, x.2 / i64::from((x.0 + x.1).max(1)))).collect();
    println!("{seat}: ended by family (answered/fizzled, mean days): {}", row.join(", "));
    // Questions asking for a name the story can't fill, by kind and name
    // (stories from the run itself; the world file's older ones apart).
    let mut gaps: std::collections::BTreeMap<String, (u32, u32)> = std::collections::BTreeMap::new();
    let mut older = 0;
    for s in &all {
        let g = afm_engine::world::storylines::tell::question_gaps(w, s);
        if g.is_empty() {
            continue;
        }
        if s.opened < since {
            older += 1;
            continue;
        }
        let e = gaps.entry(format!("{} needs {}", s.def().key, g.join(", "))).or_insert((0, s.id));
        e.0 += 1;
    }
    let total: u32 = gaps.values().map(|x| x.0).sum();
    println!("{seat}: {total} stories from the run ask for a name they can't fill ({older} from before it)");
    let mut by: Vec<_> = gaps.into_iter().collect();
    by.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(&b.0)));
    for (k, (n, id)) in by.iter().take(10) {
        println!("  GAP {k}: {n} (e.g. #{id})");
    }
}

/// Values a player should never see.
fn smell(cmd: &str, v: &Value, path: &str, out: &mut BTreeSet<String>) {
    match v {
        Value::String(s) => {
            let low = s.to_lowercase();
            for bad in ["nan", "undefined", "infinity", "todo", "placeholder", "lorem", "built later", "coming soon"] {
                // Whole words for these: "Loreman" and "Todora" are real surnames.
                let hit = if matches!(bad, "nan" | "lorem" | "todo") {
                    low.split(|c: char| !c.is_alphanumeric()).any(|w| w == bad)
                } else {
                    low.contains(bad)
                };
                if hit {
                    out.insert(format!("{cmd}{path}: \"{}\"", s.chars().take(120).collect::<String>()));
                }
            }
            if (path.ends_with(".name") || path.ends_with(".text")) && s.trim().is_empty() {
                out.insert(format!("{cmd}{path}: empty"));
            }
        }
        Value::Number(n) => {
            if n.as_f64().is_some_and(|x| !x.is_finite()) {
                out.insert(format!("{cmd}{path}: not finite"));
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate().take(400) {
                smell(cmd, x, &format!("{path}[{}]", if i < 3 { i.to_string() } else { "*".into() }), out);
            }
        }
        Value::Object(o) => {
            // A meeting's narration (`by` 0) has no speaker's name.
            let narration = o.get("by").and_then(Value::as_u64) == Some(0);
            for (k, x) in o {
                if narration && k == "name" {
                    continue;
                }
                smell(cmd, x, &format!("{path}.{k}"), out);
            }
        }
        _ => {}
    }
}

/// Every id-looking reference in a reply: players, coaches, teams.
fn refs(v: &Value, players: &mut BTreeSet<u64>, coaches: &mut BTreeSet<u64>, teams: &mut BTreeSet<(String, u64)>) {
    match v {
        Value::Object(o) => {
            if let (Some(Value::String(k)), Some(Value::Number(i))) = (o.get("kind"), o.get("id"))
                && matches!(k.as_str(), "nfl" | "college" | "hs" | "other")
            {
                teams.insert((k.clone(), i.as_u64().unwrap_or(0)));
            }
            if let Some(Value::String(go)) = o.get("go").or(o.get("link")) {
                let id = o.get("id").and_then(Value::as_u64);
                match (go.as_str(), id) {
                    ("player", Some(i)) => {
                        players.insert(i);
                    }
                    ("coach", Some(i)) => {
                        coaches.insert(i);
                    }
                    _ => {}
                }
            }
            for (k, x) in o {
                if let Some(i) = x.as_u64() {
                    match k.as_str() {
                        "player_id" | "pid" => {
                            players.insert(i);
                        }
                        "coach_id" | "cid" => {
                            coaches.insert(i);
                        }
                        _ => {}
                    }
                }
                refs(x, players, coaches, teams);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| refs(x, players, coaches, teams)),
        _ => {}
    }
}

fn resident_gb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|x| x.parse::<f64>().ok()))
        })
        .map(|kb| kb / 1024.0 / 1024.0)
        .unwrap_or(0.0)
}

/// The screens every stop opens, with no arguments (your own team).
const SCREENS: &[&str] = &[
    "status",
    "home",
    "dashboard",
    "inbox",
    "news",
    "calendar",
    "calendar_board",
    "team",
    "roster",
    "schedule",
    "standings",
    "staff",
    "depth",
    "training",
    "practice",
    "plans",
    "designer",
    "squad",
    "boards",
    "recruiting",
    "contracts",
    "games",
    "you",
    "card",
    "money_books",
    "money_league",
    "l8_started",
    "l8_help",
];

/// Screens a club in another league doesn't have: it practises on its own
/// staff's plan and runs its staff's playbook (its sidebar leaves them out).
const NOT_OTHER: &[&str] = &["training", "practice", "plans", "designer", "squad", "boards", "recruiting", "contracts"];

/// Game day talks (lane 14): on a game morning the pregame room with a
/// challenge and with a captain, the talk said; the first such game is
/// played live to the end on the staff's calls, with your halftime talk
/// and every sideline word your own.
/// Lane 14's talks off the game day, held the way a player would: each
/// kind once a run (a home visit, a college's call, a job interview, the
/// staff meeting, a one-on-one with a subject change), each answered with
/// its first pick until it ends.
fn off_field_talks(run: &mut Run, g: &mut Game, held: &mut std::collections::BTreeSet<String>) {
    let Some(a) = run.call(g, "people_agenda", json!({})) else { return };
    let waiting: Vec<(u64, String)> = a["waiting"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s["today"] == json!(true) || s["late"] == json!(true))
        .filter_map(|s| Some((s["id"].as_u64()?, s["kind"].as_str()?.to_string())))
        .filter(|(_, k)| {
            matches!(k.as_str(), "HomeVisit" | "CollegeCall" | "JobInterview" | "StaffMeeting" | "CombineTalk")
        })
        .collect();
    // A one-on-one face to face (D1), turned to another subject once.
    if !held.contains("OneOnOne")
        && let Some(room) = run.call(g, "people_room", json!({}))
        && let Some(pid) = room["rows"][0]["id"].as_u64()
        && let Some(t) = g.call("people_talk", &json!({ "id": pid, "subject": "role" })).ok()
        && let Some(sid) = t["scene"].as_u64()
    {
        held.insert("OneOnOne".into());
        run.call(g, "people_scene", json!({ "id": sid }));
        run.call(g, "people_subject", json!({ "id": sid, "subject": "team" }));
        for _ in 0..6 {
            let Some(s) = run.call(g, "people_scene", json!({ "id": sid })) else { break };
            if s["done"] == json!(true) {
                break;
            }
            let Some(code) = s["picks"][0]["code"].as_u64() else { break };
            run.call(g, "people_answer", json!({ "confirmed": true, "id": sid, "code": code }));
        }
    }
    for (id, kind) in waiting {
        if !held.insert(kind) {
            continue;
        }
        for _ in 0..8 {
            let Some(s) = run.call(g, "people_scene", json!({ "id": id })) else { break };
            if s["done"] == json!(true) {
                break;
            }
            let Some(code) = s["picks"][0]["code"].as_u64() else { break };
            run.call(g, "people_answer", json!({ "confirmed": true, "id": id, "code": code }));
        }
    }
}

fn game_talks(run: &mut Run, g: &mut Game, lived: &mut bool) {
    let Some(now) = run.call(g, "gameday_now", json!({})) else { return };
    if now["today"] != json!(true) || now["live"] != json!("none") {
        return;
    }
    let Some(room) = run.call(g, "talk_room", json!({})) else { return };
    run.call(g, "talk_room", json!({ "move": "challenge", "tone": "fiery", "subject": "them" }));
    if let Some(c) = room["captains"]["voices"][0]["id"].as_u64() {
        run.call(g, "talk_room", json!({ "move": "captain", "tone": "calm", "who": c }));
    }
    run.call(g, "talk_say", json!({ "move": "straight", "tone": "firm", "subject": "us" }));
    // The game kicks off at its kickoff stop (the six-part day).
    if *lived || now["at_kick"] != json!(true) {
        return;
    }
    *lived = true;
    let Some(mut st) = run.call(g, "gameday_kickoff", json!({})) else { return };
    for _ in 0..600 {
        if st["status"] != json!("live") {
            break;
        }
        let ask = st["pending"]["ask"].as_str().unwrap_or("");
        let next = if let Some(w) = st["words"][0].as_object() {
            json!({ "kind": "word", "id": w["id"], "move": "straight", "tone": "calm" })
        } else if ask == "halftime" && st["halftime"]["talked"] == json!(false) {
            run.call(g, "talk_room", json!({}));
            json!({ "kind": "talk", "move": "challenge", "tone": "firm", "subject": "us" })
        } else if ask == "halftime" {
            json!({ "kind": "halftime" })
        } else {
            json!({ "kind": "staff", "stop": "every" })
        };
        match run.call(g, "live_answer", next) {
            Some(v) => st = v,
            None => break,
        }
    }
    run.call(g, "day", json!({}));
}

fn visit_all(run: &mut Run, g: &mut Game, extra: &[(String, Value)], seat: &str) {
    let mut players = BTreeSet::new();
    let mut coaches = BTreeSet::new();
    let mut teams = BTreeSet::new();
    // The Handbook's pages with their live examples (lane 8).
    for p in afm_game::lane_handbook::PAGES {
        run.call(g, "l8_page", json!({ "page": p, "panel": true }));
    }
    for s in SCREENS {
        if seat == "other" && NOT_OTHER.contains(s) {
            continue;
        }
        if let Some(v) = run.call(g, s, json!({})) {
            refs(&v, &mut players, &mut coaches, &mut teams);
            // The calendar's months either side and the first date ahead.
            if *s == "calendar_board" {
                for k in ["prev", "next"] {
                    if let Some(m) = v[k].as_str() {
                        run.call(g, s, json!({ "month": m }));
                    }
                }
                if let Some(d) = v["ahead"][0]["iso"].as_str() {
                    run.call(g, s, json!({ "day": d }));
                }
            }
            if *s == "roster" {
                for r in v["rows"].as_array().into_iter().flatten() {
                    if let Some(i) = r["id"].as_u64() {
                        players.insert(i);
                    }
                }
            }
            if *s == "staff" {
                for r in v["rows"].as_array().into_iter().flatten() {
                    if let Some(i) = r["id"].as_u64() {
                        coaches.insert(i);
                    }
                }
            }
            if *s == "games" {
                let n = v["games"].as_array().map_or(0, Vec::len);
                if n > 0 {
                    run.call(g, "game", json!({ "index": n - 1 }));
                    // The game's film (lane 13): its index, a dozen snaps,
                    // the grade sheet, then the film room closes.
                    if let Some(f) = run.call(g, "film", json!({ "index": n - 1 })) {
                        let ns: Vec<Value> =
                            f["plays"].as_array().into_iter().flatten().step_by(12).map(|p| p["n"].clone()).collect();
                        run.call(g, "film_plays", json!({ "index": n - 1, "n": ns }));
                        run.call(g, "film_grades", json!({ "index": n - 1 }));
                        run.call(g, "film_close", json!({}));
                    }
                }
            }
        }
    }
    // The storylines (update 2, lane 1): this week, every story it lists,
    // the season's chapters, your career's, the jobs and "Previously".
    if let Some(v) = run.call(g, "storylines_week", json!({})) {
        let ids: BTreeSet<u64> = ["mine", "following", "ended", "others"]
            .iter()
            .flat_map(|k| v[*k].as_array().into_iter().flatten().filter_map(|c| c["id"].as_u64()))
            .collect();
        for &id in ids.iter().take(10) {
            if let Some(st) = run.call(g, "storylines_story", json!({ "id": id })) {
                refs(&st, &mut players, &mut coaches, &mut teams);
            }
        }
    }
    for cmd in ["storylines_chapters", "storylines_career", "storylines_jobs", "storylines_previously"] {
        run.call(g, cmd, json!({}));
    }
    // The chases (update 2, lane 2): your legacy, your level's five, the
    // strip their screens show and the ambition picker, answered the way a
    // player would: the first three, the first said out loud.
    if seat != "other" {
        for cmd in ["legacy_page", "legacy_chases", "legacy_strip"] {
            if let Some(v) = run.call(g, cmd, json!({})) {
                refs(&v, &mut players, &mut coaches, &mut teams);
            }
        }
        if let Some(p) = run.call(g, "legacy_ambitions", json!({}))
            && p["open"] == json!(true)
        {
            let room = p["max"].as_u64().unwrap_or(3) as usize - p["held"].as_array().map_or(0, Vec::len);
            let ids: Vec<u64> =
                p["offers"].as_array().into_iter().flatten().filter_map(|o| o["id"].as_u64()).take(room).collect();
            for (k, id) in ids.iter().enumerate() {
                run.call(g, "legacy_pick", json!({ "id": id, "on": true }));
                if k == 0 {
                    run.call(g, "legacy_loud", json!({ "id": id, "loud": true }));
                }
            }
            run.call(g, "legacy_keep", json!({ "later": false }));
        }
    }
    // The schedule page (update 2, lane 6): every season it holds game by
    // game and two from the book, the JV tab and the seasons ahead, then
    // the scouting report and the series history for this season's
    // opponents.
    if let Some(v) = run.call(g, "schedule", json!({})) {
        refs(&v, &mut players, &mut coaches, &mut teams);
        let seasons: Vec<&Value> = v["seasons"].as_array().into_iter().flatten().collect();
        let held = seasons.iter().filter(|s| s["held"] == json!(true));
        let book = seasons.iter().filter(|s| s["held"] != json!(true)).take(2);
        for y in held.chain(book).filter_map(|s| s["year"].as_i64()) {
            if let Some(p) = run.call(g, "schedule", json!({ "season": y })) {
                refs(&p, &mut players, &mut coaches, &mut teams);
            }
        }
        let me = v["team"]["ref"]["id"].clone();
        let mut seen = BTreeSet::new();
        for r in v["rows"].as_array().into_iter().flatten().filter(|r| r["kind"] == json!("game")) {
            let o = r["opp"]["ref"].clone();
            if !seen.insert(o.to_string()) {
                continue;
            }
            if v["can_scout"] == json!(true) && r["opp"]["mine"] != json!(true) && seen.len() <= 4 {
                run.call(g, "schedule_scout", o.clone());
            }
            let rival = !r["rivalry"].is_null()
                || (v["level"] == json!("hs") && !r["name"].is_null() && r["playoff"] != json!(true));
            if rival {
                run.call(g, "schedule_series", json!({ "kind": o["kind"], "id": o["id"], "of": me }));
            }
        }
    }
    // The year as a ribbon (update 2, lane 6, V13).
    if seat != "other" {
        run.call(g, "year_board", json!({}));
    }
    // The scouting fresh look (update 2, lane 8): the evaluation desk and
    // three files' "your look" side; one move a stop where the seat has one
    // (the rules can refuse a move, so moves go straight to the game).
    if seat != "other"
        && let Some(v) = run.call(g, "eval_home", json!({}))
    {
        refs(&v, &mut players, &mut coaches, &mut teams);
        let ids: Vec<u64> = players.iter().take(3).copied().collect();
        for id in &ids {
            if let Some(f) = run.call(g, "eval_file", json!({ "id": id }))
                && let Some(t) = f["trips"].as_array().into_iter().flatten().find(|t| t["date"].is_string())
            {
                let _ = g.call("eval_trip", &json!({ "id": id, "kind": t["kind"] }));
                if let Some(r) = f["rooms"].as_array().and_then(|r| r.first()) {
                    // The room as a timed talk (lane 14, D8), played to its end.
                    if let Ok(t) = g.call("eval_interview_talk", &json!({ "id": id, "room": r["room"] }))
                        && let Some(sid) = t["scene"].as_u64()
                    {
                        for _ in 0..12 {
                            let Some(s) = run.call(g, "people_scene", json!({ "id": sid })) else { break };
                            if s["done"] == json!(true) {
                                break;
                            }
                            let Some(code) = s["picks"][0]["code"].as_u64() else { break };
                            run.call(g, "people_answer", json!({ "confirmed": true, "id": sid, "code": code }));
                        }
                    }
                    let _ = g.call(
                        "eval_interview",
                        &json!({ "id": id, "room": r["room"], "spent": { "football": 6, "family": 4 } }),
                    );
                }
            }
        }
        if v["minimums"].as_array().is_some_and(|m| m.is_empty()) && seat != "hs" {
            run.call(g, "eval_minimum", json!({ "pos": "CB", "measure": "arm", "value": 31.0, "drop": false }));
        }
        if let Some(m) = v["meetings"].as_array().and_then(|m| m.first())
            && let Some(it) = m["items"].as_array().into_iter().flatten().find(|it| it["settled"] == json!(0))
        {
            run.call(g, "eval_settle", json!({ "meeting": m["index"], "id": it["id"], "side": 3 }));
        }
        if let Some(r) = v["nfl"]["review"]["scouts"].as_array().and_then(|s| s.first()) {
            run.call(g, "eval_review_call", json!({ "place": r["place"], "call": "renew" }));
        }
        if let Some(j) = v["college"]["advisory"]["juniors"].as_array().and_then(|j| j.first()) {
            let _ = g.call("eval_advisory", &json!({ "id": j["id"], "on": true }));
            run.call(g, "eval_talk", json!({ "id": j["id"], "say": 1 }));
        }
        // Lane 7 (update 3): coverage, outside football, your class, the
        // path at our place, the offer chain, and one film watch of your own
        // a stop (the rules and your hours can refuse it).
        run.call(g, "l7_coverage", json!({}));
        if seat == "hs" {
            run.call(g, "l7_class_fit", json!({}));
        } else if let Some(o) = run.call(g, "l7_outside", json!({}))
            && let Some(a) = o["rows"].as_array().and_then(|r| r.first())
            && players.len() % 7 == 0
        {
            let _ = g.call("l7_outside_sign", &json!({ "confirmed": true, "key": a["key"] }));
        }
        if seat == "college"
            && let Some(c) = run.call(g, "recruit_chain", json!({}))
            && c["waiting"].as_array().is_some_and(|x| !x.is_empty())
        {
            let _ = g.call("chain_sign_all", &json!({ "confirmed": true }));
        }
        if let Some(&id) = ids.first() {
            let _ = g.call("l7_path", &json!({ "id": id }));
            let _ = g.call("scout_ask", &json!({ "id": id, "kind": "Watch his film now" }));
        }
        if let Some(a) = v["hs"]["athletes"].as_array().and_then(|a| a.first()) {
            run.call(g, "eval_athlete", json!({ "confirmed": true, "key": a["key"] }));
        }
        // Lane 9 (update 3): the film room's home, a player's brief, one
        // cut-up watched snap by snap to your verdict (your hours can
        // refuse it), its report, your next opponent's tape, and the days
        // you are there when they come round.
        lane9(run, g, &ids);
    }
    // The hunt (next update, lane 11): the page, a target named from its
    // suggestions when there is none, his player page, and the seat's
    // own lever once.
    if seat != "other" {
        lane11(run, g);
    }
    // Your staff and the ranges (update 2, lane 3): the quality page, each
    // member's detail and ratings page with his key reads' cards, and the
    // cards for a few of your players' ranges.
    if let Some(q) = run.call(g, "staff_quality", json!({}))
        && q["none"] != json!(true)
    {
        let rows: Vec<Value> = q["depts"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|d| d["rows"].as_array().cloned().unwrap_or_default())
            .collect();
        for r in rows.iter().take(40) {
            let who = r["who"].clone();
            run.call(g, "staff_member", json!({ "who": who }));
            run.call(g, "coach_ratings", json!({ "who": who }));
            for f in r["reads"].as_array().into_iter().flatten() {
                if let Some(n) = f["now"].as_array() {
                    run.call(g, "rr_staff", json!({ "who": who, "k": f["key"], "lo": n[0], "hi": n[1] }));
                }
            }
        }
        if let Some(ro) = run.call(g, "roster", json!({})) {
            for p in ro["rows"].as_array().into_iter().flatten().take(6) {
                if let Some(o) = p["ovr"].as_array() {
                    for k in ["ovr", "speed", "strength", "agility", "jumping", "playRecognition"] {
                        run.call(g, "rr_card", json!({ "p": p["id"], "k": k, "lo": o[0], "hi": o[1] }));
                    }
                }
                // Help on every screen (update 3, lane 6): the level rating's
                // card, where his page shows one (his page is "profile": the
                // plain "player" view carries no level rating).
                if run.call(g, "profile", json!({ "id": p["id"] })).is_some_and(|v| v["level_rating"].is_object()) {
                    run.call(g, "help_level", json!({ "p": p["id"] }));
                }
            }
        }
        // Every attribute's own words (H1).
        if let Some(all) = run.call(g, "help_attrs", json!({})) {
            for a in all.as_array().into_iter().flatten() {
                run.call(g, "help_attr", json!({ "k": a["key"] }));
            }
        }
    }
    // The game boards (update 2, lane 9): the last kept game's flow and
    // line battles, both passers' pass maps, the cap or NIL budget this
    // year and next, the locker room and every tab of the race.
    if seat != "other" {
        let n = run.call(g, "games", json!({})).and_then(|v| v["games"].as_array().map(Vec::len)).unwrap_or(0);
        if n > 0 {
            if let Some(v) = run.call(g, "board_flow", json!({ "index": n - 1 })) {
                refs(&v, &mut players, &mut coaches, &mut teams);
            }
            if let Some(v) = run.call(g, "board_battles", json!({ "index": n - 1 })) {
                refs(&v, &mut players, &mut coaches, &mut teams);
            }
            if let Some(v) = run.call(g, "game", json!({ "index": n - 1 })) {
                let ids: Vec<Value> = (0..2)
                    .filter_map(|k| {
                        v["sides"][k]["passing"].as_array().and_then(|r| r.first()).map(|r| r["id"].clone())
                    })
                    .collect();
                for id in ids {
                    run.call(g, "board_passmap", json!({ "id": id }));
                }
            }
        }
        let year = run.call(g, "status", json!({})).and_then(|v| v["season"].as_i64()).unwrap_or(0);
        run.call(g, "board_cap", json!({}));
        run.call(g, "board_cap", json!({ "year": year + 1 }));
        if let Some(v) = run.call(g, "board_locker", json!({})) {
            refs(&v, &mut players, &mut coaches, &mut teams);
        }
        if let Some(v) = run.call(g, "board_polls", json!({})) {
            let tabs: Vec<Value> = v["tabs"].as_array().into_iter().flatten().map(|t| t["k"].clone()).collect();
            for t in tabs {
                run.call(g, "board_polls", json!({ "tab": t }));
            }
        }
    }
    // Finding players (update 2, lane 7): the seat's search, its filters,
    // sorts, chart, Compare and drawers; a high school's Colleges calling.
    for v in find_stops(run, g, seat) {
        refs(&v, &mut players, &mut coaches, &mut teams);
    }
    // The deeper game plan (update 2, lane 5): the Plans page's boards,
    // the depth chart's packages, the week's plan, the teams like us and
    // the fit reads; as the head coach a guideline set, the drafted sheet
    // sent back once and approved, and a game rule changed for one game.
    // A new team with no players yet (ground zero) has no game plan to
    // read: the Plans pages say so.
    let dress = run.call(g, "status", json!({})).is_none_or(|v| v["ground"] != json!(true))
        || run.call(g, "gz_page", json!({})).is_some_and(|v| v["dress"] == json!(true));
    if seat != "other" && dress {
        let head = run.call(g, "dp_identity", json!({})).is_some_and(|v| v["head"] == json!(true));
        run.call(g, "dp_rules", json!({}));
        let (mut bye, mut studied) = (false, true);
        for side in ["offense", "defense"] {
            if let Some(v) = run.call(g, "dp_scout", json!({ "side": side })) {
                bye = v["bye"] == json!(true);
                studied = v["studied"] == json!(true);
            }
        }
        for unit in ["offense", "defense", "kicking"] {
            run.call(g, "dp_installs", json!({ "unit": unit }));
        }
        if let Some(v) = run.call(g, "dp_packages", json!({})) {
            for p in v["packages"].as_array().into_iter().flatten() {
                run.call(g, "dp_packages", json!({ "board": p["key"] }));
            }
        }
        for role in ["oc", "dc"] {
            run.call(g, "dp_fit_staff", json!({ "role": role }));
        }
        for pos in ["CB", "S"] {
            run.call(g, "dp_fit_recruits", json!({ "pos": pos }));
        }
        let week = run.call(g, "dp_week", json!({})).is_some_and(|v| v["has"] == json!(true));
        let mut sheets = 0;
        for side in ["offense", "defense"] {
            if run.call(g, "dp_sheet", json!({ "side": side })).is_some_and(|v| v["has"] == json!(true)) {
                sheets += 1;
            }
            run.call(g, "dp_sheet", json!({ "side": side, "wet": true }));
            run.call(g, "dp_like_us", json!({ "side": side }));
        }
        if head {
            run.call(g, "dp_guide", json!({ "key": "man", "to": 50, "firm": "lean" }));
            run.call(g, "dp_rules_set", json!({ "two": "chart" }));
            if sheets == 2 {
                run.call(g, "dp_sheet_review", json!({ "side": "offense", "part": 1, "approve": false, "notes": [0] }));
                for side in ["offense", "defense"] {
                    run.call(g, "dp_sheet_review", json!({ "side": side, "approve": true }));
                }
            }
            if week {
                run.call(g, "gameday_rules", json!({ "fourth": "numbers" }));
                run.call(g, "dp_week_set", json!({ "if": { "k": 0, "on": true } }));
                run.call(g, "dp_week", json!({}));
            }
            if bye && !studied {
                run.call(g, "dp_study", json!({ "side": "offense" }));
            }
        }
    }
    // The player and roster boards (update 2, lane 9A): the depth chart in
    // the stadium on every tab and formation, a backup moved up and the
    // spot given back to the staff, the needs map's three falls, the
    // roster, and the shape, career arc and body boards of a few of your
    // players and of players the other screens named.
    if seat != "other" {
        let tabs = run.call(g, "sb_depth", json!({})).map(|d| d["tabs"].clone()).unwrap_or_default();
        let mut moved = false;
        for t in tabs.as_array().into_iter().flatten() {
            for f in t["forms"].as_array().into_iter().flatten() {
                let args = json!({ "tab": t["key"], "form": f["key"] });
                let Some(v) = run.call(g, "sb_depth", args.clone()) else { continue };
                if moved || f["key"] != json!("offense") {
                    continue;
                }
                let spot = v["slots"].as_array().into_iter().flatten().position(|s| {
                    s["controls"] == json!(true) && s["picks"][1].is_object() && s["picks"][0].is_object()
                });
                if let Some(k) = spot {
                    let mv = json!({ "tab": t["key"], "form": f["key"], "slot": k, "n": 2 });
                    run.call(g, "sb_depth_up", mv);
                    run.call(g, "sb_depth_reset", args);
                    moved = true;
                }
            }
        }
        for year in 0..3 {
            run.call(g, "sb_needs", json!({ "year": year }));
        }
        let mut ids: Vec<u64> = run
            .call(g, "sb_roster", json!({}))
            .map(|r| {
                r["rows"].as_array().into_iter().flatten().filter_map(|p| p["id"].as_u64()).step_by(9).take(5).collect()
            })
            .unwrap_or_default();
        // Players whose page opens: the boards are its tabs.
        ids.extend(players.iter().copied().filter(|&p| g.call("profile", &json!({ "id": p })).is_ok()).take(3));
        for id in ids {
            for cmd in ["sb_shape", "sb_arc", "sb_body"] {
                run.call(g, cmd, json!({ "id": id }));
            }
        }
    }
    // The draft outlook (update 2, lane 9C) at a college or a high school.
    if seat == "college" || seat == "hs" {
        run.call(g, "dr_outlook", json!({}));
    }
    for (cmd, args) in extra {
        if let Some(v) = run.call(g, cmd, args.clone()) {
            refs(&v, &mut players, &mut coaches, &mut teams);
        }
    }
    run.call(g, "news", json!({ "mine": true }));
    run.call(g, "search", json!({ "q": "a" }));
    run.call(g, "money_league", json!({ "level": "college" }));
    for &p in players.iter().take(12) {
        run.call(g, "player", json!({ "id": p }));
    }
    // Your own players' Development tab (lane 11).
    if let Some(sq) = if seat == "other" { None } else { run.call(g, "squad", json!({})) } {
        for r in sq["rows"].as_array().into_iter().flatten().take(6) {
            if let Some(i) = r["id"].as_u64() {
                // And the projection on its Focus sub-tab, for each thing
                // it offers (individual practice topic 9c).
                if let Some(d) = run.call(g, "player_dev", json!({ "id": i })) {
                    let cr = &d["craft"];
                    let codes: Vec<u64> = ["seen", "tools", "ratings"]
                        .iter()
                        .filter_map(|k| cr[*k].as_array().and_then(|a| a.first()).and_then(|x| x["code"].as_u64()))
                        .collect();
                    for c in codes {
                        run.call(g, "player_dev_project", json!({ "id": i, "code": c }));
                    }
                }
            }
        }
    }

    for &c in coaches.iter().take(6) {
        run.call(g, "coach", json!({ "id": c }));
    }
    // Finding and hiring coaches (lane 18): any coach's read, the search
    // with and without filters, a page further on, and coaches to watch.
    for &c in coaches.iter().take(3) {
        run.call(g, "hiring_coach", json!({ "coach": c }));
    }
    if seat == "college" || seat == "nfl" {
        run.call(g, "hiring_search", json!({ "role": "dc" }));
        run.call(g, "hiring_search", json!({ "role": "dl", "level": "hs", "sort": "potential", "page": 1 }));
        run.call(g, "hiring_search", json!({ "role": "oc", "job": "junior", "known": true }));
    }
    for level in ["college", "hs", "nfl"] {
        run.call(g, "hiring_watch", json!({ "level": level }));
    }
    // The other leagues (X7): every league's page, and their clubs named
    // on the screens (a club's page is `league_team`).
    for k in 0..afm_engine::world::pro::other::LEAGUE_COUNT {
        run.call(g, "leagues", json!({ "league": k }));
    }
    for (k, i) in teams.iter().filter(|t| t.0 != "other").take(6) {
        for s in ["team", "roster", "schedule", "staff", "money_books"] {
            run.call(g, s, json!({ "kind": k, "id": i }));
        }
    }
    for (_, i) in teams.iter().filter(|t| t.0 == "other").take(4) {
        run.call(g, "league_team", json!({ "id": i }));
    }
}

/// A new team's page at a stop (lane 10): queue the first open players
/// and visit the first zoned junior, as a person would.
fn ground_zero(run: &mut Run, g: &mut Game) {
    let Some(st) = run.call(g, "status", json!({})) else { return };
    if !st["ground"].as_bool().unwrap_or(false) {
        return;
    }
    let Some(p) = run.call(g, "gz_page", json!({})) else { return };
    if p["kind"] == "nfl"
        && !p["drafted"].as_bool().unwrap_or(true)
        && p["queue"].as_array().is_none_or(|q| q.is_empty())
    {
        let ids: Vec<u64> =
            p["open"].as_array().into_iter().flatten().filter_map(|x| x["id"].as_u64()).take(3).collect();
        run.call(g, "gz_queue", json!({ "ids": ids }));
    }
    if p["kind"] == "hs"
        && let Some(id) = p["zone"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|x| x["grade"] == "Junior" && !x["pitched"].as_bool().unwrap_or(false))
            .and_then(|x| x["id"].as_u64())
        && p["pitched"].as_u64().unwrap_or(0) < 3
    {
        run.call(g, "gz_pitch", json!({ "id": id }));
    }
}

/// One stop's look at finding players (update 2, lane 7): the default
/// search, then seven of its fields as filters (alone with "not seen" both
/// ways, and joined by "or" to the default's) and as sorts both ways, the
/// other classes and levels, the chart, Compare, the offers and insider
/// drawers, and one saved search kept for the inbox (forgotten and saved
/// again now and then). The fields turn from stop to stop, so a season
/// tries every one. A high school coach opens Colleges calling.
fn find_stops(run: &mut Run, g: &mut Game, seat: &str) -> Vec<Value> {
    let cmd = match seat {
        "college" => "find_recruits",
        "nfl" => "find_prospects",
        "hs" => {
            // Colleges calling, its map's data, and the races of two of
            // your players with offers (board 8).
            let mut out: Vec<Value> = run.call(g, "colleges_calling", json!({})).into_iter().collect();
            let ids: Vec<u64> = out
                .first()
                .and_then(|p| p["players"].as_array())
                .into_iter()
                .flatten()
                .filter(|p| p["offers"].as_u64().unwrap_or(0) > 0)
                .filter_map(|p| p["id"].as_u64())
                .take(2)
                .collect();
            for id in ids {
                out.extend(run.call(g, "recruit_race", json!({ "id": id })));
            }
            return out;
        }
        _ => return Vec::new(),
    };
    let Some(page) = run.call(g, cmd, json!({})) else { return Vec::new() };
    let fields: Vec<Value> = page["catalog"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|c| c["fields"].as_array().cloned().unwrap_or_default())
        .collect();
    let mut out = Vec::new();
    run.finds += 1;
    let defaults: Vec<Value> = page["filters"].as_array().cloned().unwrap_or_default();
    for n in 0..fields.len().min(7) {
        let f = &fields[(run.finds * 7 + n) % fields.len()];
        let k = f["k"].clone();
        let filter = match f["kind"].as_str() {
            Some("num") if n % 2 == 0 => json!({ "k": k, "op": "ge", "v": 0 }),
            Some("num") => json!({ "k": k, "op": "between", "v": -1000, "v2": 100_000 }),
            Some("word") => json!({ "k": k, "op": "ge", "v": 1 }),
            Some("flag") => json!({ "k": k, "op": "is", "v": if n % 2 == 0 { "yes" } else { "no" } }),
            _ => json!({ "k": k, "op": "is", "v": "a" }),
        };
        run.call(g, cmd, json!({ "filters": [filter.clone()], "unseen": n % 2 == 0 }));
        let mut joined = defaults.clone();
        let mut or = filter.clone();
        or["or"] = json!(true);
        joined.push(or);
        run.call(g, cmd, json!({ "filters": joined, "page": 1 }));
        if f["kind"] != json!("text") {
            run.call(g, cmd, json!({ "filters": [], "sort": k, "dir": if n % 2 == 0 { 1 } else { -1 } }));
        }
    }
    for c in page["classes"].as_array().into_iter().flatten().skip(1) {
        out.extend(run.call(g, cmd, json!({ "class": c, "filters": [] })));
    }
    let levels: &[&str] = if seat == "nfl" { &["fbs", "fcs", "small"] } else { &["juco", "portal"] };
    for l in levels {
        run.call(g, cmd, json!({ "level": l }));
    }
    let nums: Vec<&Value> = fields.iter().filter(|f| f["kind"] == json!("num")).map(|f| &f["k"]).collect();
    let rows: Vec<Value> = page["rows"].as_array().cloned().unwrap_or_default();
    let ids: Vec<u64> = rows.iter().filter_map(|r| r["id"].as_u64()).take(3).collect();
    if nums.len() > 1 {
        let x = nums[run.finds % nums.len()];
        let y = nums[(run.finds + 1) % nums.len()];
        run.call(g, cmd, json!({ "filters": [], "x": x, "y": y, "compare": ids, "picked": ids }));
    }
    if let Some(r) = rows.iter().find(|r| r["offers"].as_u64().unwrap_or(0) > 0) {
        out.extend(run.call(g, "find_offers", json!({ "id": r["id"] })));
    }
    // The recruiting map and three recruits' races (boards 7 and 8).
    if seat == "college" {
        out.extend(run.call(g, "recruit_map", json!({})));
        let board: Vec<u64> = run
            .call(g, "recruit_board", json!({}))
            .and_then(|b| b["rows"].as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|r| r["id"].as_u64())
            .skip(run.finds % 5)
            .take(3)
            .collect();
        for id in board {
            out.extend(run.call(g, "recruit_race", json!({ "id": id })));
        }
    }
    if let Some(k) = page["insiders"].as_array().and_then(|d| d.first()).map(|d| d["k"].clone()) {
        out.extend(run.call(g, "find_insider", json!({ "desk": k })));
    }
    match page["saved"].as_array().and_then(|s| s.first()).map(|s| s["k"].clone()) {
        Some(k) if run.finds % 10 == 5 => {
            run.call(g, "find_forget", json!({ "k": k }));
        }
        Some(k) => {
            run.call(g, cmd, json!({ "saved": k }));
        }
        None => {
            run.call(g, "find_save", json!({ "name": "Seat check", "spec": page["spec"] }));
        }
    }
    out.push(page);
    out
}

/// One stop on the hunt (lane 11).
fn lane11(run: &mut Run, g: &mut Game) {
    run.call(g, "l8_page", json!({ "page": "hunt", "panel": true }));
    let Some(h) = run.call(g, "hunt_page", json!({})) else { return };
    if h["yours"].is_null() {
        if let Some(id) = h["suggest"][0]["id"].as_u64() {
            run.call(g, "hunt_name", json!({ "id": id }));
            run.call(g, "player", json!({ "id": id }));
            let h = run.call(g, "hunt_page", json!({})).unwrap_or_default();
            // The college seat banks money and holds a place; refusals
            // (no NIL era, no money left) go straight to the game.
            if h["seat"] == json!("college") {
                let _ = g.call("hunt_bank", &json!({ "nil": 50_000.0, "hold": true }));
            }
        }
    } else if let Some(id) = h["yours"]["player"]["id"].as_u64() {
        run.call(g, "player", json!({ "id": id }));
    }
}

/// One stop in the film room (lane 9).
fn lane9(run: &mut Run, g: &mut Game, ids: &[u64]) {
    let Some(h) = run.call(g, "film_home", json!({})) else { return };
    if let Some(&id) = ids.get(1).or(ids.first()) {
        run.call(g, "film_brief", json!({ "id": id }));
        if g.call("film_open", &json!({ "id": id, "mode": "full" })).is_ok() {
            for _ in 0..40 {
                let Some(s) = run.call(g, "film_session", json!({})) else { break };
                if s["open"] != json!(true) {
                    break;
                }
                let r = match s["step"].as_u64() {
                    Some(0) => g.call("film_snap", &json!({})),
                    Some(1) => g.call("film_call", &json!({ "pick": 0 })),
                    Some(2) => {
                        let _ = g.call("film_runback", &json!({}));
                        let _ = g.call("film_mark", &json!({ "tag": 2 }));
                        g.call("film_next", &json!({}))
                    }
                    _ => g.call("film_verdict", &json!({ "answer": 2 })),
                };
                if r.is_err() {
                    let _ = g.call("film_leave", &json!({}));
                    break;
                }
            }
            run.call(g, "film_report", json!({}));
        }
    }
    if let Some(t) = h["opp"].as_array().and_then(|t| t.first())
        && g.call("film_opp", &json!({ "date": t["date"], "home": t["home"], "away": t["away"], "mode": "quick" }))
            .is_ok()
    {
        run.call(g, "gameday", json!({}));
    }
    if let Some(q) = h["queue"].as_array().and_then(|q| q.iter().find(|q| q["state"] == json!(0))) {
        let _ = g.call("film_queue_skip", &json!({ "k": q["k"] }));
    }
    if let Some(t) = h["trips"].as_array().and_then(|t| t.first()) {
        if t["how"] == json!("visit") {
            if g.call("there_visit", &json!({ "id": t["id"] })).is_ok() {
                let _ = g.call("there_choose", &json!({ "key": "warmups" }));
                let _ = g.call("there_choose", &json!({ "key": "trainer" }));
                let _ = g.call("there_leave", &json!({}));
            }
        } else if g.call("there_stands", &json!({ "id": t["id"] })).is_ok() {
            let _ = g.call("film_leave", &json!({}));
        }
    }
    if h["camp_day"] == json!(true) && g.call("camp_open", &json!({})).is_ok() {
        let _ = g.call("camp_coach", &json!({ "group": 2 }));
        run.call(g, "camp", json!({}));
        let _ = g.call("camp_close", &json!({}));
    }
    if h["signing_day"] == json!(true) {
        run.call(g, "signing_board", json!({}));
    }
    if !h["combine"].is_null() {
        run.call(g, "combine_week", json!({}));
    }
    run.call(g, "film_home", json!({}));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let world = args.get(1).cloned().unwrap_or_else(|| "build".into());
    let days: i32 = args.get(2).and_then(|x| x.parse().ok()).unwrap_or(365);
    let seats: Vec<String> =
        args.get(3).cloned().unwrap_or_else(|| "hs,college,nfl".into()).split(',').map(String::from).collect();
    // Extra commands to open at every stop: AFM_SEAT_EXTRA='cmd1,cmd2?k=v&k2=v2'
    // (arguments after a question mark, numbers as numbers).
    let extra: Vec<(String, Value)> = std::env::var("AFM_SEAT_EXTRA")
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (cmd, q) = s.split_once('?').unwrap_or((s, ""));
            let mut a = serde_json::Map::new();
            for kv in q.split('&').filter(|x| !x.is_empty()) {
                let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
                let v = v.replace("%20", " ");
                a.insert(k.to_string(), v.parse::<i64>().map_or_else(|_| json!(v), |n| json!(n)));
            }
            (cmd.to_string(), Value::Object(a))
        })
        .collect();
    let lean = std::env::var_os("AFM_SEAT_LEAN").is_some();
    let dir = std::env::temp_dir().join(format!("afm-seat-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    let t = Instant::now();
    let fresh = if world == "build" {
        g.call("build_world", &json!({ "seed": 7, "history_years": 2, "scale": 0.05 })).expect("build");
        let p = g.call("save", &json!({ "name": "fresh" })).expect("save")["saved"].as_str().unwrap().to_string();
        g.save_path = None;
        // Keep the small world for later runs: AFM_SEAT_KEEP=path.
        if let Ok(keep) = std::env::var("AFM_SEAT_KEEP") {
            let _ = std::fs::copy(&p, &keep);
        }
        p
    } else {
        world
    };
    println!("world ready in {:.0}s", t.elapsed().as_secs_f64());
    let mut report = vec![];
    let mut total_errors = 0;
    for seat in &seats {
        let mut run = Run { errors: vec![], smells: BTreeSet::new(), calls: 0, slow: vec![], finds: 0 };
        let t = Instant::now();
        if let Err(e) = g.call("open_world", &json!({ "path": fresh })) {
            println!("{seat}: can't open the world: {e}");
            total_errors += 1;
            continue;
        }
        // A ground zero seat (lane 10, SK68): gznfl, gzcollege or gzhs
        // builds a new team; the screens are its level's.
        let ground = seat.starts_with("gz");
        let base = seat.strip_prefix("gz").unwrap_or(seat).to_string();
        let seat = &base;
        let level = seat.as_str();
        let jobs =
            run.call(&mut g, if ground { "gz_jobs" } else { "jobs" }, json!({ "level": level })).unwrap_or(json!({}));
        // A team by name (AFM_SEAT_TEAM=Allen), else the third on the list.
        let named = std::env::var("AFM_SEAT_TEAM").ok().and_then(|n| {
            jobs["jobs"].as_array().and_then(|a| a.iter().find(|j| j["name"].as_str() == Some(n.as_str())).cloned())
        });
        let Some(job) =
            named.or_else(|| jobs["jobs"].as_array().and_then(|a| a.get(a.len().min(3).saturating_sub(1))).cloned())
        else {
            println!("{seat}: no jobs listed");
            total_errors += 1;
            continue;
        };
        let bg = match seat.as_str() {
            "hs" => "hs_coach",
            "nfl" | "other" => "nfl_assistant",
            _ => "college_assistant",
        };
        let start = json!({ "name": "Seat Tester", "age": 44, "background": bg, "job": job["ref"], "seed": 3 });
        if ground {
            let mut s = start.clone();
            s["start"] = json!("ground");
            run.call(&mut g, "start_career_seat", s);
            ground_zero(&mut run, &mut g);
        } else if run.call(&mut g, "start_career", start.clone()).is_none() {
            // The background key may differ: fall back to the default one.
            let mut s = start;
            s["background"] = json!("college_assistant");
            run.call(&mut g, "start_career", s);
        }
        if !lean {
            visit_all(&mut run, &mut g, &extra, seat);
        }
        let begin = g.world.as_ref().map(|w| w.today).unwrap();
        let mut stops = 0;
        let mut longest = 0.0f64;
        let mut longest_span = String::new();
        let mut peak = resident_gb();
        let mut saved_once = false;
        let mut lived = false;
        let mut held = std::collections::BTreeSet::new();
        // The six-part day's speed gate: each world day's Continue time and
        // stops (a quiet day is one with exactly six stops).
        let mut by_day: std::collections::BTreeMap<i32, (f64, usize)> = std::collections::BTreeMap::new();
        let step_cmd = std::env::var("AFM_SEAT_CMD").unwrap_or_else(|_| "continue".to_string());
        while g.world.as_ref().map(|w| begin.days_to(w.today)).unwrap_or(days) < days
            && stops < days as usize * 10 + 100
        {
            let tc = Instant::now();
            let from = g.world.as_ref().map(|w| date_text(w.today)).unwrap_or_default();
            let day0 = g.world.as_ref().map(|w| w.today.0).unwrap_or_default();
            // AFM_SEAT_CMD=day plays whole days without the section stops,
            // to weigh what the stops themselves cost.
            let r = run.call(&mut g, step_cmd.as_str(), json!({ "staff": true }));
            let e = by_day.entry(day0).or_default();
            e.0 += tc.elapsed().as_secs_f64();
            e.1 += 1;
            if tc.elapsed().as_secs_f64() > longest {
                longest = tc.elapsed().as_secs_f64();
                let to = g.world.as_ref().map(|w| date_text(w.today)).unwrap_or_default();
                longest_span = format!("{from} to {to}");
            }
            stops += 1;
            peak = peak.max(resident_gb());
            if r.is_none() {
                break;
            }
            // The draft live from your chair (lane 7): Continue stops in the war room.
            if r.as_ref().is_some_and(|v| v["studio"]["screen"] == json!("warroom")) {
                if !lean {
                    visit_all(&mut run, &mut g, &extra, seat);
                }
                draft(&mut run, &mut g);
            }
            // A story meeting stopped Continue (storylines): read it, then
            // answer as the screen's first pick would (lean runs too, so a
            // stop never waits).
            if let Some(id) = r.as_ref().and_then(|v| v["story"].as_u64())
                && let Some(m) = run.call(&mut g, "storylines_meeting", json!({ "id": id }))
                && let Some(code) = m["opts"][0]["code"].as_u64()
            {
                run.call(&mut g, "people_answer", json!({ "confirmed": true, "id": id, "code": code }));
            }
            // One move a stop in your hottest story that has one, the way a
            // player would answer from its page.
            if let Some(v) = run.call(&mut g, "storylines_week", json!({})) {
                let first = v["mine"].as_array().into_iter().flatten().find_map(|c| c["id"].as_u64());
                if let Some(id) = first
                    && let Some(st) = run.call(&mut g, "storylines_story", json!({ "id": id }))
                    && let Some(code) = st["moves"][0]["code"].as_u64()
                {
                    run.call(&mut g, "storylines_move", json!({ "id": id, "code": code }));
                }
            }
            if lean {
                continue;
            }
            visit_all(&mut run, &mut g, &extra, seat);
            game_talks(&mut run, &mut g, &mut lived);
            off_field_talks(&mut run, &mut g, &mut held);
            if ground {
                ground_zero(&mut run, &mut g);
            }
            // Save and reload once in season, after the first game (a new
            // team without games yet: after its first 120 days).
            let played = g.world.as_ref().map(|w| !w.seat_games().is_empty()).unwrap_or(false)
                || ground && g.world.as_ref().is_some_and(|w| begin.days_to(w.today) > 120);
            if played && !saved_once {
                saved_once = true;
                let before = run.call(&mut g, "status", json!({}));
                if let Some(s) = run.call(&mut g, "save", json!({ "name": format!("seat {seat}"), "confirmed": true }))
                {
                    let path = s["saved"].as_str().unwrap_or_default().to_string();
                    run.call(&mut g, "load", json!({ "path": path }));
                    let after = run.call(&mut g, "status", json!({}));
                    if before != after {
                        run.errors.push(format!("status changed across save and load: {before:?} vs {after:?}"));
                    }
                }
            }
        }
        if !saved_once && !lean {
            run.errors.push("no game of yours was played in the run, so save and load was not tested".into());
        }
        if std::env::var_os("AFM_SEAT_STORIES").is_some()
            && let Some(w) = g.world.as_ref()
        {
            story_counts(w, seat, begin);
        }
        // The stories wrote your year (lane 8): your hire and games on the
        // timeline, and your office opened.
        if let Some(v) = run.call(&mut g, "stories_story", json!({}))
            && v["entries"].as_array().is_none_or(|a| a.is_empty())
        {
            run.errors.push("your career story has no entries after the run".into());
        }
        // Keep each seat's save from the end of the run for a look in the
        // browser: AFM_SEAT_SAVE_END=dir.
        if let Ok(d) = std::env::var("AFM_SEAT_SAVE_END")
            && let Some(s) = run.call(&mut g, "save", json!({ "name": format!("seat {seat} end"), "confirmed": true }))
        {
            let to = std::path::Path::new(&d).join(format!("{seat}-end.afmsave"));
            let _ = std::fs::copy(s["saved"].as_str().unwrap_or_default(), to);
        }
        let secs = t.elapsed().as_secs_f64();
        // Your games in the run and how they went: a season with too few
        // games is a bug the call checks alone don't see.
        let (games, won, lost) = g.world.as_ref().map_or((0, 0, 0), |w| {
            let Some((_, me)) = w.seat_team() else { return (0, 0, 0) };
            let mine: Vec<_> = w.seat_games().iter().filter(|x| x.date.0 >= begin.0).collect();
            let won = mine
                .iter()
                .filter(|x| {
                    let side = usize::from(x.teams[1] == me);
                    x.stats.score[side] > x.stats.score[1 - side]
                })
                .count();
            let lost = mine
                .iter()
                .filter(|x| {
                    let side = usize::from(x.teams[1] == me);
                    x.stats.score[side] < x.stats.score[1 - side]
                })
                .count();
            (mine.len(), won, lost)
        });
        println!(
            "\n== {seat}: {} at {}: {stops} stops, {} calls, {secs:.0}s, longest Continue {longest:.1}s ({longest_span}), resident peak {peak:.2} GB; your games {games} ({won}-{lost})",
            job["name"].as_str().unwrap_or("?"),
            jobs["level"].as_str().unwrap_or(level),
            run.calls
        );
        let mut quiet: Vec<f64> = by_day.values().filter(|x| x.1 == 6).map(|x| x.0).collect();
        quiet.sort_by(f64::same_cmp);
        if !quiet.is_empty() {
            println!(
                "quiet days (six stops): {}, median {:.3}s, 90th {:.3}s, max {:.3}s for the six",
                quiet.len(),
                quiet[quiet.len() / 2],
                quiet[quiet.len() * 9 / 10],
                quiet[quiet.len() - 1]
            );
        }
        println!("errors: {}", run.errors.len());
        for e in run.errors.iter().take(40) {
            println!("  ERR {e}");
        }
        println!("smells: {}", run.smells.len());
        for s in run.smells.iter().take(40) {
            println!("  SMELL {s}");
        }
        for s in run.slow.iter().take(10) {
            println!("  SLOW {s}");
        }
        total_errors += run.errors.len();
        report
            .push(json!({ "seat": seat, "stops": stops, "calls": run.calls, "secs": secs, "longest_continue": longest, "longest_span": longest_span,
            "peak_gb": peak, "by_day": by_day.iter().map(|(d, x)| json!([d, x.0, x.1])).collect::<Vec<_>>(), "games": games, "won": won, "lost": lost, "errors": run.errors, "smells": run.smells, "slow": run.slow }));
    }
    if let Ok(p) = std::env::var("AFM_SEAT_OUT") {
        let _ = std::fs::write(p, serde_json::to_string_pretty(&report).unwrap_or_default());
    }
    let _ = std::fs::remove_dir_all(dir);
    println!("\ntotal errors: {total_errors}");
    std::process::exit(i32::from(total_errors > 0));
}
