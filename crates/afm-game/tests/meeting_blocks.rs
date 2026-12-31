//! Cain 2026-11-15: with a meeting open, Continue must not carry on past it.
//! You hold it or hand it to your staff first.

mod common;

use afm_engine::world::desk::{Answer, Head, Mail};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

#[test]
fn an_open_meeting_stops_continue_until_it_is_held_or_handed_on() {
    let dir = std::env::temp_dir().join(format!("afm-meeting-blocks-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    // Whatever the takeover filed is your staff's: the test's own meeting is the one under test.
    ok(&mut g, "continue", json!({ "staff": true }));

    let (id, day, now) = {
        let w = g.world.as_mut().unwrap();
        let mut s = Scene::new(Kind::TeamMeeting, w.today, "A meeting that waits");
        s.minute = Some(0);
        (scene::add(w, s), w.today, w.now())
    };
    let r = ok(&mut g, "continue", json!({}));
    assert_eq!(r["blocked"]["meeting"], json!(id), "Continue names the meeting that waits");
    assert!(r["status"].is_object(), "the status still comes back for the bar");
    {
        let w = g.world.as_ref().unwrap();
        assert_eq!(w.today, day, "no day played");
        assert_eq!(w.now(), now, "the clock did not move");
        assert!(w.folk.scenes.iter().any(|s| s.id == id && !s.done), "the meeting stays open");
    }
    // Asked again, the same: it does not give way.
    assert_eq!(ok(&mut g, "continue", json!({}))["blocked"]["meeting"], json!(id));

    // Handed to your staff, the clock goes on.
    ok(&mut g, "people_hand", json!({ "id": id }));
    let r = ok(&mut g, "continue", json!({}));
    assert!(r.get("blocked").is_none(), "nothing waits now");
    assert!(g.world.as_ref().unwrap().now() > now, "the clock moved on");
    let _ = std::fs::remove_dir_all(dir);
}

/// A college career on the seed-12 world, its takeover's meetings handed on.
fn college_career(tag: &str) -> (Game, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("afm-needs-{tag}-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    ok(&mut g, "continue", json!({ "staff": true }));
    (g, dir)
}

/// A letter to answer by `by`, with an answer that does something.
fn letter(w: &afm_engine::world::World, id: u64, subject: &str, by: afm_engine::calendar::Date) -> Mail {
    Mail {
        id,
        date: w.today,
        minute: 0,
        head: Head::Memo,
        org: "Test".into(),
        org_line: String::new(),
        from: "Test".into(),
        role: "Test".into(),
        to: "You".into(),
        subject: subject.into(),
        body: Vec::new(),
        table: Vec::new(),
        attach: Vec::new(),
        sign: "Test".into(),
        keys: 0,
        about: None,
        answers: vec![Answer { label: "Call him".into(), does: "He hears from you.".into(), act: 1, target: 0 }],
        answered: None,
        answer_by: Some(by),
        read: false,
        saved: false,
        loud: 2,
        ids: Vec::new(),
        org_team: None,
        why: Vec::new(),
        count: 0,
        leads: 0,
        if_not: "The test's own default happens.".into(),
        job: None,
    }
}

/// The seed 402 sanity check (T1; the iMac pass: 12 meetings on 1 January,
/// each holding Continue alone, and "0 need you" in the inbox while 4
/// waited): every meeting that waits is on one list, Continue names them
/// all with who takes each, the inbox counts them, and handing them on
/// lets the days play.
#[test]
fn every_waiting_meeting_is_on_one_list() {
    let (mut g, dir) = college_career("meetings");
    let ids: Vec<u32> = {
        let w = g.world.as_mut().unwrap();
        (0..3)
            .map(|k| {
                let mut s = Scene::new(Kind::TeamMeeting, w.today, format!("Meeting number {k}"));
                s.minute = Some(0);
                scene::add(w, s)
            })
            .collect()
    };
    let r = ok(&mut g, "continue", json!({}));
    let list = r["blocked"]["list"].as_array().expect("Continue lists every meeting that waits").clone();
    for id in &ids {
        let row = list.iter().find(|m| m["id"] == json!(id)).expect("each meeting is named");
        assert_eq!(row["holds"], json!(true));
        assert!(!row["if_not"].as_str().unwrap_or("").is_empty(), "each says what happens if you hand it on");
    }
    // The pinned row leads with what holds the clock.
    let pinned = r["status"]["pinned"].as_array().unwrap();
    assert_eq!(pinned[0]["holds"], json!(true), "{pinned:?}");
    assert!(r["status"]["needs"].as_u64().unwrap() >= 3);
    // The inbox's "Needs you" counts them, letter or not.
    let inbox = ok(&mut g, "mail", json!({ "show": "need" }));
    assert!(inbox["need"].as_u64().unwrap() >= 3, "the inbox counts the meetings that wait: {}", inbox["need"]);
    let shown = inbox["decisions"].as_array().unwrap().len()
        + inbox["rows"].as_array().unwrap().iter().filter(|m| m["kind"] == json!("need")).count();
    assert_eq!(shown as u64, inbox["need"].as_u64().unwrap(), "every open decision has one row in Needs you");
    // Handed on together, the days play.
    let r = ok(&mut g, "continue", json!({ "staff": true }));
    assert!(r.get("blocked").is_none());
    let w = g.world.as_ref().unwrap();
    assert!(ids.iter().all(|id| w.folk.scenes.iter().any(|s| s.id == *id && s.done)), "all three handed on");
    let _ = std::fs::remove_dir_all(dir);
}

/// The seed 402 sanity check, item 26 (agreed by Cain 2026-12-01; the
/// hands-on pass: 13 recruits' calls in a game week, each with its own
/// sheet and confirm): Continue offers "Hand today's routine meetings to my
/// staff". Today's routine meetings come with a line on what each man will
/// do, the ones later today too; the button hands them all on and leaves
/// what is yours waiting.
#[test]
fn todays_routine_meetings_go_to_the_staff_in_one_press() {
    let (mut g, dir) = college_career("routine");
    // In a calm first month your staff has these already (`folk::calm`).
    ok(&mut g, "calm_set", json!({ "pace": "full" }));
    let (mine, routine, now) = {
        let w = g.world.as_mut().unwrap();
        let mut add = |kind: Kind, title: &str, minute: u16| {
            let mut s = Scene::new(kind, w.today, title);
            s.minute = Some(minute);
            scene::add(w, s)
        };
        let mine = add(Kind::TeamMeeting, "A meeting that is yours", 0);
        // Two briefings that wait now and one set for late tonight.
        let routine = vec![
            add(Kind::Tour, "A tour that waits", 0),
            add(Kind::Plan, "A plan that waits", 0),
            add(Kind::Academic, "A report late tonight", 23 * 60 + 59),
        ];
        (mine, routine, w.now())
    };
    let r = ok(&mut g, "continue", json!({}));
    let b = &r["blocked"];
    let rows = b["routine"].as_array().expect("Continue lists today's routine meetings").clone();
    for id in &routine {
        let row = rows.iter().find(|m| m["id"] == json!(id)).expect("each routine meeting is named");
        assert_eq!(row["routine"], json!(true));
        assert!(!row["if_not"].as_str().unwrap_or("").is_empty(), "each says what its man will do");
    }
    assert!(rows.iter().all(|m| m["id"] != json!(mine)), "a meeting that is yours is not routine");
    let list = b["list"].as_array().unwrap();
    let yours = list.iter().find(|m| m["id"] == json!(mine)).expect("yours waits on the list");
    assert_eq!(yours["routine"], json!(false));

    // The button: the routine ones go, yours still holds the clock.
    let r = ok(&mut g, "continue", json!({ "staff": "routine" }));
    assert_eq!(r["blocked"]["meeting"], json!(mine), "what is yours still waits");
    assert!(r["blocked"]["routine"].as_array().unwrap().is_empty(), "no routine meeting is left today");
    {
        let w = g.world.as_ref().unwrap();
        assert_eq!(w.now(), now, "the clock waits for yours");
        for id in &routine {
            let s = w.folk.scenes.iter().find(|s| s.id == *id).unwrap();
            assert!(s.done && s.handed.is_some(), "{} was handed to the staff", s.title);
        }
    }
    ok(&mut g, "people_hand", json!({ "id": mine }));
    let r = ok(&mut g, "continue", json!({ "staff": "routine" }));
    assert!(r.get("blocked").is_none(), "nothing waits now");
    assert!(g.world.as_ref().unwrap().now() > now, "the clock moved on");
    let _ = std::fs::remove_dir_all(dir);
}

/// A letter's day to answer by (T1): open until its day, then not (the
/// lesson letter stayed "Needs you" a week after its day); and a holiday
/// never runs past it: it comes back on its day and names it.
#[test]
fn a_letter_due_on_the_way_brings_the_holiday_back() {
    use afm_engine::world::decisions;
    let (mut g, dir) = college_career("letter");
    let due = {
        let w = g.world.as_mut().unwrap();
        let due = w.today.add(3);
        let a = letter(w, 0x7E57_0001, "Answer this before Friday", due);
        let b = letter(w, 0x7E57_0002, "This one's day has passed", w.today.add(-1));
        let c = w.career.as_mut().unwrap();
        c.desk.mails.push(a);
        c.desk.mails.push(b);
        let w = g.world.as_ref().unwrap();
        let c = w.career.as_ref().unwrap();
        assert!(decisions::mail_open(w, &c.desk.mails[c.desk.mails.len() - 2]));
        assert!(
            !decisions::mail_open(w, &c.desk.mails[c.desk.mails.len() - 1]),
            "a day passed: what happens without you has happened"
        );
        let open = decisions::open(w);
        let d = open.iter().find(|d| d.source == decisions::Source::Mail(0x7E57_0001)).expect("on the list");
        assert!(d.costs && d.by.is_some());
        assert_eq!(d.if_not, "The test's own default happens.");
        due
    };
    // Holidays until the letter's day: one that runs past it fails.
    for _ in 0..6 {
        let r = ok(&mut g, "holiday", json!({ "days": 7 }));
        let today = g.world.as_ref().unwrap().today;
        assert!(today <= due, "the holiday ran past the letter's day");
        if today == due {
            let why: Vec<String> =
                r["why"].as_array().unwrap().iter().map(|x| x["text"].as_str().unwrap_or("").to_string()).collect();
            assert!(
                why.iter().any(|t| t.contains("Answer this before Friday") && t.contains("If you don't")),
                "{why:?}"
            );
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
    }
    panic!("the holiday never came back for the letter");
}

/// July 1's NIL payday (Y2: 22 players had no deal and the holiday ran past
/// it): with players on no deal it is on the list a month ahead, with what
/// it costs, and a holiday comes back for it on its day.
#[test]
fn the_nil_payday_with_players_on_no_deal_brings_the_holiday_back() {
    use afm_engine::world::decisions::{self, Source};
    let (mut g, dir) = college_career("nil");
    let payday = {
        let w = g.world.as_mut().unwrap();
        // The desk is set up the first time its day runs or it is read;
        // the career is only a few hours old.
        afm_engine::world::front_office::college::ready(w);
        let payday = w.today.add(10);
        w.dates.money_year = payday;
        w.front_office.college.deals.clear();
        w.front_office.college.coll_deals.clear();
        payday
    };
    {
        let w = g.world.as_ref().unwrap();
        let Some(j) = afm_engine::world::front_office::college::paying(w) else {
            panic!("a college head coach's desk pays his program");
        };
        assert!(afm_engine::world::front_office::college::without_deal(w, j).0 > 0);
        let d =
            decisions::open(w).into_iter().find(|d| d.source == Source::NilPayday).expect("the payday is on the list");
        assert!(d.costs && d.if_not.contains("paid nothing"), "{d:?}");
    }
    for _ in 0..6 {
        let r = ok(&mut g, "holiday", json!({ "days": 14 }));
        let today = g.world.as_ref().unwrap().today;
        assert!(today <= payday, "the holiday ran past the payday");
        if today == payday {
            let why: Vec<String> =
                r["why"].as_array().unwrap().iter().map(|x| x["text"].as_str().unwrap_or("").to_string()).collect();
            assert!(why.iter().any(|t| t.contains("NIL payday")), "{why:?}");
            // Once it is paid, the collective's one letter names every
            // scholarship player it left with nothing, and the NIL desk
            // keeps the same list.
            for _ in 0..12 {
                if g.world.as_ref().unwrap().today > payday {
                    break;
                }
                ok(&mut g, "continue", json!({ "staff": true }));
            }
            let mails = &g.world.as_ref().unwrap().career.as_ref().unwrap().desk.mails;
            let paid: Vec<_> = mails.iter().filter(|m| m.subject.starts_with("NIL payday:")).collect();
            assert_eq!(paid.len(), 1, "one letter a payday");
            let named = paid[0].ids.len();
            assert!(named > 0 && paid[0].subject.contains("got nothing"), "{}", paid[0].subject);
            assert!(paid[0].table.len() > named, "a row for each of the {named}");
            let desk = ok(&mut g, "nil_desk", json!({}));
            assert_eq!(desk["paid"]["men"].as_array().unwrap().len(), named, "{}", desk["paid"]);
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
    }
    panic!("the holiday never came back for the payday");
}

/// Lane J7: a recruit whose yes waits for a place in your class is on the
/// needs list naming him, and the recruiting office writes one letter, not
/// one a day.
#[test]
fn a_yes_that_waits_for_a_place_is_on_the_list_and_writes_one_letter() {
    use afm_engine::world::decisions::{self, Source};
    use afm_engine::world::front_office::class_places::Alert;
    use afm_engine::world::front_office::college::{self as fc, Target};
    use afm_game::lane_core::mail;
    let (mut g, dir) = college_career("places");
    let (id, name, day) = {
        let w = g.world.as_mut().unwrap();
        fc::ready(w);
        let year = fc::next_class(w);
        let Some(p) = w.people.iter().find(|p| {
            p.stage == afm_engine::world::Stage::HighSchool
                && p.class_of == year
                && p.cal.commit.is_none()
                && p.cal.signed.is_none()
        }) else {
            panic!("a recruit of the class signing next");
        };
        let (id, name) = (p.player.id, p.name.clone());
        let day = w.today;
        let d = &mut w.front_office.college;
        d.board.retain(|t| t.id != id);
        d.board.push(Target {
            id,
            added: day,
            by: fc::Source::You,
            offered: Some(day),
            pulled: None,
            priority: false,
            nil: None,
            nil_coll: None,
            years: 0,
            why: None,
            seen: Default::default(),
        });
        d.class_places.year = year;
        d.class_places.waiting = vec![(id, day)];
        d.class_places.told = 1;
        d.class_places.alerts = vec![Alert { date: day, waiting: vec![id], left: -1 }];
        (id, name, day)
    };
    {
        let w = g.world.as_ref().unwrap();
        let row = decisions::open(w)
            .into_iter()
            .find(|d| d.source == Source::ClassPlace(id))
            .expect("the waiting yes is on the needs list");
        assert!(row.what.contains(&name) && !row.costs && !row.holds, "{row:?}");
    }
    // The letter is written once, however many times the days are read.
    let count = |g: &Game| {
        g.world
            .as_ref()
            .unwrap()
            .career
            .as_ref()
            .unwrap()
            .desk
            .mails
            .iter()
            .filter(|m| m.subject.contains("for a place in the class"))
            .count()
    };
    {
        let w = g.world.as_mut().unwrap();
        w.career.as_mut().unwrap().desk.through = Some(day.add(-1));
        mail::after_days(w);
    }
    assert_eq!(count(&g), 1, "the day the yes began to wait");
    {
        let w = g.world.as_mut().unwrap();
        w.today = day.add(2);
        mail::after_days(w);
        w.today = day.add(3);
        mail::after_days(w);
    }
    assert_eq!(count(&g), 1, "not daily");
    // The class has places and only your staff's plan stops him: the letter
    // says the call is yours, never that the class has no place.
    {
        let w = g.world.as_mut().unwrap();
        w.front_office.college.class_places.alerts.push(Alert { date: day.add(4), waiting: vec![id], left: 3 });
        w.today = day.add(4);
        mail::after_days(w);
    }
    assert_eq!(count(&g), 1);
    let mails = &g.world.as_ref().unwrap().career.as_ref().unwrap().desk.mails;
    let call = mails.iter().find(|m| m.subject.contains("your call")).expect("the letter that asks for your word");
    let body = call.body.join(" ");
    assert!(body.contains("Force Sign") && body.contains("3 places left"), "{body}");
    let _ = std::fs::remove_dir_all(dir);
}

/// T3 of the seed 402 sanity check: a holiday doesn't come back for another
/// level's big day (the NFL's, for a college coach), the dialog lists that
/// day switched off, the recap says what he missed, every return names its
/// reason, and a date switched on cuts the holiday to its morning.
#[test]
fn a_holiday_passes_other_big_days_and_names_every_return() {
    use afm_engine::calendar::{Event, Kind, Level, Loudness};
    let (mut g, dir) = college_career("big");
    let (start, line) = {
        let w = g.world.as_mut().unwrap();
        let line = "The NFL's own huge day, nothing to do with a college job.";
        w.calendar.post(Event::new(w.today.add(2), Level::Nfl, Kind::Game, Loudness::Huge, line));
        (w.today, line)
    };
    // The dialog lists it, and it is not switched on for you.
    let p = ok(&mut g, "people_holiday_preview", json!({ "days": 7 }));
    let row = p["big"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["text"].as_str().is_some_and(|t| t.contains(line)))
        .expect("listed")
        .clone();
    assert_eq!(row["mine"], json!(false), "another level's day is not yours");
    assert_eq!(row["date"], json!(start.add(2).0));
    assert!(p["decisions"].is_array(), "the open decisions that fall due are listed too");
    // Holidays on past it: every return names a reason, none is for the NFL's day.
    for _ in 0..8 {
        let r = ok(&mut g, "holiday", json!({ "days": 7 }));
        let why: Vec<&str> = r["why"].as_array().unwrap().iter().filter_map(|x| x["text"].as_str()).collect();
        assert!(!why.is_empty(), "a return with no reason");
        assert!(!why.contains(&line), "it came back for another level's day: {why:?}");
        if g.world.as_ref().unwrap().today > start.add(2) {
            break;
        }
    }
    assert!(g.world.as_ref().unwrap().today > start.add(2), "the holiday passed the day");
    // The recap holds it under "Big days elsewhere".
    let recap = ok(&mut g, "reveal_recap", json!({}));
    let elsewhere = recap["groups"].as_array().unwrap().iter().find(|x| x["kind"] == json!("elsewhere"));
    let rows = elsewhere.expect("a group of big days elsewhere")["rows"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["x"].as_str().is_some_and(|x| x.contains(line))), "{rows:?}");
    // A date switched on cuts the holiday to its morning and names it.
    let day = {
        let w = g.world.as_mut().unwrap();
        let day = w.today.add(3);
        w.calendar.post(Event::new(day, Level::Nfl, Kind::Game, Loudness::Huge, "Another league day."));
        day
    };
    let r = ok(&mut g, "holiday", json!({ "days": 7, "stop_dates": [day.0] }));
    let w = g.world.as_ref().unwrap();
    let why: Vec<&str> = r["why"].as_array().unwrap().iter().filter_map(|x| x["text"].as_str()).collect();
    assert!(w.today <= day, "it ran past the day you switched on");
    if w.today == day {
        assert!(why.iter().any(|t| t.contains("a day you picked") && t.contains("Another league day.")), "{why:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A holiday the screen watches shows each day it reaches and plays on a
/// slice at a time; it ends where it stands when you say, with the days that
/// played in the recap's answer, and anything else that moves the clock ends
/// it too.
#[test]
fn a_holiday_shows_its_days_and_ends_when_you_say() {
    let (mut g, dir) = college_career("away");
    let start = g.world.as_ref().unwrap().today;
    let mut r = ok(&mut g, "holiday", json!({ "days": 90, "run": "start" }));
    let mut last = 0;
    while r["going"] == json!(true) && last < 2 {
        let w = g.world.as_ref().unwrap();
        let day = r["day"].as_i64().unwrap();
        assert_eq!(day, start.days_to(w.today) as i64, "the day it is on: {r}");
        assert!(day >= last && r["days"].as_i64() == Some(90) && r["clock"].is_string(), "{r}");
        last = day;
        if last < 2 {
            r = ok(&mut g, "holiday", json!({ "run": "on" }));
        }
    }
    // A decision or news of the first days can bring it back sooner; then it
    // says so, as ever. Watched on, it ends at your word.
    if r["going"] == json!(true) {
        let at = g.world.as_ref().unwrap().now();
        r = ok(&mut g, "holiday", json!({ "run": "stop" }));
        assert_eq!(g.world.as_ref().unwrap().now(), at, "back at the stop it had reached");
        assert_eq!(r["why"][0]["text"], json!(format!("You came back early, after {last} of 90 days.")), "{r}");
        assert_eq!(r["days"].as_i64(), Some(last), "{r}");
    }
    assert!(r["status"].is_object() && !r["why"].as_array().unwrap().is_empty(), "{r}");
    // Over: nothing to play on.
    let r = ok(&mut g, "holiday", json!({ "run": "on" }));
    assert_eq!(r["ended"], json!(true), "{r}");
    // A day played by something else ends a holiday under way.
    let r = ok(&mut g, "holiday", json!({ "days": 90, "run": "start" }));
    if r["going"] == json!(true) {
        ok(&mut g, "day", json!({}));
        assert_eq!(ok(&mut g, "holiday", json!({ "run": "on" }))["ended"], json!(true));
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Force Sign (Cain 2026-12-23): a recruit who would say yes to a full class
/// has it in his menu, his file and his board row; it asks first, saying how
/// far over the class goes, and then he is yours on the spot and nobody is
/// without a place for him.
#[test]
fn force_sign_takes_a_waiting_yes_past_a_full_class() {
    use afm_engine::world::front_office::{class_places, college as fc};
    use afm_engine::world::{CommitTiming, Stage, World, counts};
    use afm_game::lane_core::moves;
    let (mut g, dir) = college_career("force");
    let id = {
        let w = g.world.as_mut().unwrap();
        fc::ready(w);
        let j = w.seat.unwrap().program.unwrap();
        let year = fc::next_class(w);
        let free = |w: &World| {
            w.people
                .iter()
                .position(|p| {
                    p.stage == Stage::HighSchool
                        && p.class_of == year
                        && p.cal.commit.is_none()
                        && p.cal.signed.is_none()
                        && !w.front_office.college.board.iter().any(|t| t.id == p.player.id)
                })
                .expect("a recruit of the class signing next")
        };
        // Commitments fill the class.
        while counts::places_left(w, j).open > 0 {
            let i = free(w);
            w.people[i].cal.commit = Some((j, w.today, false));
        }
        // The first recruit, easy to please and holding only your offer, who
        // would say yes to it.
        let mut yes = None;
        for _ in 0..40 {
            let him = free(w);
            let p = &mut w.people[him];
            p.cal.offers.clear();
            p.cal.early_offers.clear();
            p.cal.commit_timing = Some(CommitTiming::Summer(0));
            (p.player.personality.traits.ego, p.player.personality.traits.ambition) = (1, 1);
            p.player.personality.traits.loyalty = 20;
            p.player.personality.love_of_game = 20.0;
            let id = p.player.id;
            fc::offer(w, id).unwrap();
            if fc::force_block(w, id).is_none() {
                yes = Some(id);
                break;
            }
        }
        let id = yes.expect("a recruit who would say yes");
        // As the day's close writes it.
        let book = &mut w.front_office.college.class_places;
        (book.year, book.waiting) = (year, vec![(id, w.today)]);
        id
    };
    let has = |g: &Game| {
        moves::player(g.world.as_ref().unwrap(), id).iter().any(|m| m["k"] == "force_sign" && m["why"].is_null())
    };
    assert!(has(&g), "under More");
    let board = ok(&mut g, "recruit_board", json!({}));
    let row = board["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(id)).expect("on the board").clone();
    assert_eq!((&row["force"], &row["past"]), (&json!(true), &json!("class")), "{row}");
    assert_eq!(ok(&mut g, "recruit_file", json!({ "id": id }))["force"], json!(true));
    let asks = g.call("recruit_force", &json!({ "id": id })).expect_err("it asks first");
    assert!(asks.contains("confirm") && asks.contains("goes 1 over"), "{asks}");
    ok(&mut g, "recruit_force", json!({ "id": id, "confirmed": true }));
    let w = g.world.as_ref().unwrap();
    assert!(w.people.iter().any(|p| p.player.id == id && p.cal.commit.is_some()), "he committed today");
    assert!(class_places::over(w).is_empty(), "nobody is without a place for him");
    assert!(!has(&g), "nothing left to force");
    let _ = std::fs::remove_dir_all(dir);
}

/// The calm first month (`folk::calm`): the men who may leave are one page
/// with your staff's suggestion, one staff note a day tells you what they
/// took, and the switch turns any day.
#[test]
fn a_calm_first_month_is_one_page_and_one_note() {
    let dir = std::env::temp_dir().join(format!("afm-calm-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 12, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let jobs = ok(&mut g, "jobs", json!({ "level": "college" }));
    let job = jobs["jobs"][0]["ref"].clone();
    let start = json!({ "name": "Test Coach", "job": job, "seed": 3, "pace": "slow" });
    assert!(g.call("start_career", &start).is_err(), "only Calm or Full");
    ok(&mut g, "start_career", json!({ "name": "Test Coach", "job": job, "seed": 3 }));
    let c = ok(&mut g, "calm", json!({}));
    assert_eq!((&c["pace"], &c["on"]), (&json!("calm"), &json!(true)), "Calm unless you choose: {c}");

    // Your staff holds what is its own; your days stop for the page.
    let mut page = None;
    for _ in 0..80 {
        let w = g.world.as_ref().unwrap();
        page = scene::waiting(w).into_iter().find(|s| afm_engine::world::folk::calm::is_page(s)).map(|s| s.id);
        if page.is_some() {
            break;
        }
        let ids: Vec<u32> = scene::waiting(w).iter().map(|s| s.id).collect();
        for id in ids {
            ok(&mut g, "people_hand", json!({ "id": id }));
        }
        ok(&mut g, "continue", json!({}));
    }
    let page = page.expect("the page of the men who may leave");
    let s = ok(&mut g, "people_scene", json!({ "id": page }));
    let men = s["leavers"]["men"].as_array().unwrap().clone();
    assert!(!men.is_empty(), "{s}");
    let see = men.iter().filter(|m| m["see"] == json!(true)).count();
    assert!(see <= afm_engine::world::folk::calm::SEE_YOURSELF, "{men:?}");
    let first = men[0]["id"].clone();
    // Letting a man go asks first; a page with nobody let go doesn't.
    if let Some(m) = men.iter().find(|m| m["asked"].is_object()) {
        let e = g.call("calm_leavers", &json!({ "scene": page, "see": [], "go": [m["id"]] })).unwrap_err();
        assert!(e.contains("\"confirm\""), "{e}");
    }
    let r = ok(&mut g, "calm_leavers", json!({ "scene": page, "see": [first], "go": [] }));
    assert!(r["say"].as_str().unwrap().contains("You see 1 man yourself"), "{r}");

    // The note is in the inbox with what they took; the letters behind it
    // have no row of their own and are still found.
    let mail = ok(&mut g, "mail", json!({}));
    let rows = mail["rows"].as_array().unwrap();
    let notes: Vec<_> =
        rows.iter().filter(|m| m["subject"].as_str().unwrap().starts_with("Staff note, ")).cloned().collect();
    assert!(!notes.is_empty(), "{mail:#}");
    let subjects: std::collections::BTreeSet<_> = notes.iter().map(|m| m["subject"].to_string()).collect();
    assert_eq!(subjects.len(), notes.len(), "one note a day");
    let mut behind = 0;
    for n in &notes {
        let l = ok(&mut g, "letter", json!({ "id": n["id"] }));
        for b in l["behind"].as_array().into_iter().flatten() {
            behind += 1;
            assert!(rows.iter().all(|m| m["id"] != b["id"]), "behind the note, not beside it");
            let back = ok(&mut g, "letter", json!({ "id": b["id"] }));
            assert_eq!(back["note"], n["id"], "the way back to the note");
        }
    }
    assert!(behind > 0, "letters that ask nothing are behind the notes");

    // Full, and what your staff still had is yours.
    assert_eq!(ok(&mut g, "calm_set", json!({ "pace": "full" }))["on"], json!(false));
    assert!(g.world.as_ref().unwrap().folk.scenes.iter().all(|s| s.done || !s.with_staff));
    let _ = std::fs::remove_dir_all(dir);
}
