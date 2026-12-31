//! The portal's opening day (lane J8 of the seed 402 sanity check, Cain
//! 2026-12-02: "one live day per window"): the board that opens when an
//! era's window does, at the office hour, and again at the evening. The
//! design is `docs/design/portal-opening-day.md`; the world's side
//! (which days, the six hours, who means most, the two moves) is
//! `world/portal_day.rs`.
//!
//! The board reads what the world already holds, one source for each part:
//! - **The men who asked to go** (`portal_day::asked`, best first by what
//!   they mean to the team): your staff's read from J1 (`stay_seen`), his
//!   talk and its hour, and the three choices: see him today
//!   (`portal_day_see`), hand it to his position coach (`people_hand`, the
//!   meeting's own hand-off) and let him go (`portal_day_go`).
//! - **The six hours** (`portal_day::slots`): who holds each.
//! - **The pool at your positions of need** (`portal_tape::board_on`, J11):
//!   the day's entrants there, your staff's reads as they come in through
//!   the afternoon, and how many it has watched.
//! - **Your targets and who is after them** (`portal_interest`, J6's place
//!   line): the same words as the portal desk's.
//! - **The evening**: who you saw, who your staff saw, who you let go, who
//!   waits for tomorrow, and what tomorrow's tape still needs.
//!
//! Nothing here moves the world but the two moves; a hidden number
//! (his lean, his bar) never reaches the board, only your staff's words.

use afm_engine::calendar::{Date, date_text};
use afm_engine::world::folk::scene::Scene;
use afm_engine::world::scouting::portal_tape;
use afm_engine::world::stay_seen::Seer;
use afm_engine::world::{Person, World, portal_day};
use serde_json::{Value, json};

use crate::lane_frontoffice::college::portal_interest;
use crate::lane_squadboards::needs as needs_map;
use crate::reads::{self, Read};
use crate::views::{self, TeamRef};
use crate::{Game, Reply};

pub fn call(game: &mut Game, cmd: &str, args: &Value) -> Option<Reply> {
    let id = || args.get("id").and_then(Value::as_u64).map(|x| x as u32).ok_or_else(|| "Missing id.".to_string());
    Some(match cmd {
        "portal_day_board" => game.w().map(board),
        "portal_day_see" => game.wm().and_then(|w| Ok(json!({ "say": portal_day::see_today(w, id()?)? }))),
        "portal_day_go" => game.wm().and_then(|w| Ok(json!({ "say": portal_day::let_go(w, id()?)? }))),
        _ => return None,
    })
}

/// Where the day stands on your clock.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Before the office hour: the window isn't open.
    Dawn,
    /// The window is open and the day is on.
    Day,
    /// From 7 PM: the day closes.
    Evening,
}

fn stage(w: &World) -> Stage {
    use afm_engine::calendar::Moment;
    if w.now() < Moment::at(w.today, 10, 0) {
        return Stage::Dawn;
    }
    let m = w.local_now().minute;
    if !(5 * 60..19 * 60).contains(&m) { Stage::Evening } else { Stage::Day }
}

/// A man on the board: his name, spot, class, public stars and school.
fn man(w: &World, p: &Person) -> Value {
    json!({
        "id": p.player.id,
        "name": p.name,
        "pos": p.player.position.name(),
        "class": views::class_text(w, p),
        "stars": p.stars,
        "role": afm_engine::world::eligibility::label_role(w, p).map(views::role_words),
        "school": p.college.map(|c| w.program_name(c).to_string()),
    })
}

/// "74-80", or a dash while nobody has seen him.
fn range(r: Read) -> String {
    match r {
        Read::Range(lo, hi) => format!("{lo}\u{2013}\u{2060}{hi}"),
        Read::NotSeen => "\u{2013}".into(),
    }
}

/// A talk that waits: when, and whether it is today's.
fn talk_json(w: &World, s: &Scene) -> Value {
    json!({
        "scene": s.id,
        "date": date_text(s.date),
        "today": s.date == w.today,
        "coach": s.with_staff,
        "at": s.minute.filter(|_| s.date == w.today).map(afm_engine::calendar::zone::clock),
    })
}

fn board(w: &World) -> Value {
    // The day is the head coach's (`portal_day::opening`): an assistant's
    // page says so, never that no window opens.
    let Some(TeamRef::College(j)) = views::mine(w).filter(|_| w.seat_head()) else {
        return json!({ "seat": "none" });
    };
    let open = portal_day::opening(w, w.today);
    let next = portal_day::next_opening(w).filter(|_| open.is_none());
    let mut v = json!({
        "seat": "college",
        "school": w.program_name(j),
        "day": open.is_some(),
        "window": open.map(|o| o.name),
        "closes": open.map(|o| date_text(o.close)),
        // The window under way past its opening day.
        "running": portal_day::open_now(w).map(|(d, o)| json!({
            "name": o.name, "opened": date_text(d), "closes": date_text(o.close),
        })),
        "next": next.map(|(d, n)| json!({ "date": date_text(d), "name": n })),
        "clock": w.clock_text(),
        "opens": w.clock_of(afm_engine::calendar::Moment::at(w.today, 10, 0)),
    });
    if open.is_none() {
        return v;
    }
    let st = stage(w);
    v["stage"] = json!(match st {
        Stage::Dawn => "dawn",
        Stage::Day => "day",
        Stage::Evening => "evening",
    });
    if st == Stage::Dawn {
        return v;
    }
    let seer = Seer::new(w);
    // The men who asked to see you, best first.
    let asked: Vec<usize> = portal_day::asked(w);
    let slots = portal_day::slots(w);
    let rows: Vec<Value> = asked
        .iter()
        .enumerate()
        .map(|(rank, &i)| {
            let p = &w.people[i];
            let id = p.player.id;
            let mut r = man(w, p);
            r["rank"] = json!(rank + 1);
            r["stay"] = seer.read(w, i).map_or(Value::Null, |s| crate::lane_people::stay_json(w, &s));
            let talk = portal_day::talk_of(w, id);
            r["talk"] = talk.map_or(Value::Null, |s| talk_json(w, s));
            // The choices still open to you on this man.
            let today = talk.is_some_and(|s| s.date == w.today);
            r["can_see"] = json!(portal_day::seeing(w, id).is_ok());
            // In your calm first month his position coach may have it already.
            r["can_hand"] = json!(talk.is_some_and(|s| !s.with_staff));
            r["can_go"] = json!(talk.is_some());
            r["held_today"] = json!(today);
            r
        })
        .collect();
    v["asked"] = json!(rows);
    v["hours"] = json!(
        slots
            .iter()
            .map(|s| {
                let who = s.id.and_then(|id| views::person_index(w, id)).map(|i| {
                    let p = &w.people[i];
                    json!({ "id": p.player.id, "name": p.name, "pos": p.player.position.name() })
                });
                json!({ "at": afm_engine::calendar::zone::clock(s.at), "past": s.past, "who": who })
            })
            .collect::<Vec<_>>()
    );
    v["hours_left"] = json!(slots.iter().filter(|s| !s.past && s.id.is_none()).count());
    pool(w, j, &mut v);
    v["targets"] = json!(targets(w, j));
    if st == Stage::Evening {
        v["tonight"] = tonight(w, j);
    }
    v
}

/// The pool at your positions of need: the day's entrants there, with your
/// staff's reads as they come in.
fn pool(w: &World, j: usize, v: &mut Value) {
    let me = TeamRef::College(j);
    let map = needs_map::draw(w, me);
    let staff_read = |k: usize| match reads::overall(w, k) {
        Read::Range(lo, hi) => Some((lo, hi)),
        Read::NotSeen => None,
    };
    let entered: usize = w
        .people
        .iter()
        .filter(|p| p.cal.portal.is_some_and(|e| e.entered == w.today) && p.college.is_some_and(|c| c != j))
        .count();
    v["entered"] = json!(entered);
    let Some(board) = portal_tape::board_on(w, &map, &staff_read) else {
        v["pool"] = json!({ "needs": [], "fits": [], "waiting": [], "watched": 0, "all": 0 });
        return;
    };
    let today = |e: &portal_tape::Entrant| w.people[e.i].cal.portal.is_some_and(|x| x.entered == w.today);
    let tally = board.tally(today);
    let needs: Vec<Value> = tally
        .iter()
        .filter(|t| t.entrants > 0)
        .map(|t| {
            let (one, many) = crate::lane_ratings::pos_words(t.pos);
            json!({
                "pos": t.pos.name(), "name": if t.entrants == 1 { one } else { many },
                "verdict": t.verdict, "entrants": t.entrants, "watched": t.watched, "passed": t.passed,
            })
        })
        .collect();
    let row = |e: &portal_tape::Entrant| {
        let p = &w.people[e.i];
        let verdict = board.needs.iter().find(|x| x.0 == e.pos).map(|x| x.2).unwrap_or("");
        let mut r = man(w, p);
        r["read"] = json!(range(reads::overall(w, e.i)));
        r["need"] = json!(verdict);
        r
    };
    let fits: Vec<Value> = board.fits().into_iter().filter(|e| today(e)).take(10).map(row).collect();
    let waiting: Vec<Value> =
        board.entrants.iter().filter(|e| today(e) && e.read.is_none() && e.worth).take(8).map(row).collect();
    let all: usize = tally.iter().map(|t| t.entrants).sum();
    let watched: usize = tally.iter().map(|t| t.watched).sum();
    let passed: usize = tally.iter().map(|t| t.passed).sum();
    v["pool"] = json!({
        "needs": needs, "fits": fits, "waiting": waiting,
        "all": all, "watched": watched, "passed": passed,
    });
}

/// Your portal targets still shopping, and who else is after them.
fn targets(w: &World, j: usize) -> Vec<Value> {
    use afm_engine::world::front_office::portal;
    let mut out: Vec<Value> = Vec::new();
    for t in w.front_office.college.portal.iter().filter(|t| !t.settled) {
        let Some(i) = views::person_index(w, t.id) else { continue };
        let p = &w.people[i];
        if p.cal.portal.is_none() {
            continue;
        }
        let race = portal::race(w, i);
        let it = portal_interest(w, j, i, t, &race);
        let rivals: Vec<String> =
            race.iter().filter(|r| r.0 != j).take(3).map(|r| w.program_name(r.0).to_string()).collect();
        let mut r = man(w, p);
        r["offered"] = json!(t.offered.map(date_text));
        r["lean"] = json!(it.words);
        r["tone"] = json!(it.tone);
        r["place"] = it.place.as_ref().map_or(Value::Null, |l| l.json(w));
        r["rivals"] = json!(rivals);
        out.push(r);
    }
    out.truncate(12);
    out
}

/// Tonight: what the day came to, and what waits for tomorrow.
fn tonight(w: &World, j: usize) -> Value {
    let today = w.today;
    let day = |s: &&Scene| s.date == today && s.done && portal_day::is_asked(s);
    let name_of = |s: &Scene| {
        views::person_index(w, s.a as u32).map(|i| json!({ "id": w.people[i].player.id, "name": w.people[i].name }))
    };
    let done: Vec<&Scene> = w.folk.scenes.iter().filter(day).collect();
    let let_go = |s: &Scene| s.outcome.iter().any(|l| l == portal_day::LET_GO);
    let saw: Vec<Value> = done.iter().filter(|s| s.handed.is_none() && !let_go(s)).filter_map(|s| name_of(s)).collect();
    let handed: Vec<Value> = done.iter().filter(|s| s.handed.is_some()).filter_map(|s| name_of(s)).collect();
    let went: Vec<Value> = done.iter().filter(|s| let_go(s)).filter_map(|s| name_of(s)).collect();
    let tomorrow = today.add(1);
    let waiting = portal_day::asked(w);
    let by_day = |d: Date| -> usize {
        waiting.iter().filter(|&&i| portal_day::talk_of(w, w.people[i].player.id).is_some_and(|s| s.date == d)).count()
    };
    let deciding = portal_day::deciding_on(w, tomorrow);
    // What tomorrow's tape still needs: the entrants at positions of need
    // nobody of yours has watched yet and the public says are worth it.
    let me = TeamRef::College(j);
    let map = needs_map::draw(w, me);
    let staff_read = |k: usize| match reads::overall(w, k) {
        Read::Range(lo, hi) => Some((lo, hi)),
        Read::NotSeen => None,
    };
    let owed = portal_tape::board_on(w, &map, &staff_read)
        .map(|b| b.entrants.iter().filter(|e| e.read.is_none() && e.worth).count())
        .unwrap_or(0);
    json!({
        "saw": saw, "handed": handed, "let_go": went,
        "waiting": waiting.len(),
        "tomorrow_talks": by_day(tomorrow),
        "deciding_tomorrow": deciding,
        "tape_owed": owed,
        "entered_mine": w.people.iter().filter(|p| p.college == Some(j) && p.cal.portal.is_some_and(|e| e.entered == today)).count(),
    })
}
