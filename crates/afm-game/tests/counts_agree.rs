//! Every count agrees (sanity check O4): a college seat on a small world
//! walks its first year on holiday, through the summer, the season, the
//! December signing period and the January portal window and declarations
//! to 10 January. On each stop every screen that shows how many men are on
//! the roster, how many places they take or how many are in a class shows
//! the number of the engine's one function for that count
//! (`afm_engine::world::counts`), with that function's words, so two
//! screens never disagree about the same thing.

mod common;

use afm_engine::calendar::Date;
use afm_engine::world::World;
use afm_engine::world::counts;
use afm_engine::world::folk::Team;
use afm_engine::world::front_office::college as desk;
use afm_engine::world::under_limit;
use afm_game::Game;
use serde_json::{Value, json};

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    match g.call(cmd, &args) {
        Ok(v) => v,
        Err(e) => panic!("{cmd}: {e}"),
    }
}

/// A count on screen: a number, or a number written as text (Home's facts).
fn n(v: &Value) -> usize {
    v.as_u64()
        .map(|x| x as usize)
        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
        .unwrap_or_else(|| panic!("not a count: {v}"))
}

fn rows(v: &Value) -> usize {
    v.as_array().unwrap_or_else(|| panic!("not a list: {v}")).len()
}

/// What the engine counts today for program `j`.
struct Truth {
    when: String,
    roster: counts::RosterCount,
    next: counts::Places,
    sign: i32,
    class: counts::Class,
    left: counts::PlacesLeft,
    fall: i32,
    fall_class: counts::Class,
}

fn truth(w: &World, j: usize) -> Truth {
    let fall = counts::next_fall(w);
    let sign = desk::next_class(w);
    Truth {
        when: format!("{}-{:02}-{:02}", w.today.year(), w.today.month(), w.today.day()),
        roster: counts::roster_count(w, Team::College(j)),
        next: counts::places_next(w, j, fall),
        sign,
        class: counts::class(w, j, sign),
        left: counts::places_left(w, j),
        fall,
        fall_class: counts::class(w, j, fall),
    }
}

/// Every screen's counts on today's date, against the engine's.
fn agree(g: &mut Game) -> Truth {
    let w = g.world.as_ref().unwrap();
    let (_, j) = w.seat_team().expect("a college seat");
    let t = truth(w, j);
    let when = t.when.clone();
    let on = t.roster.on;
    assert_eq!(on, counts::roster(w, Team::College(j)).len(), "{when}");
    assert_eq!(t.roster.playing_on(), counts::playing_on(w, Team::College(j)).len(), "{when}");

    // The roster: one row a man on the books on the Squad, the roster list
    // and the portal desk, the same number beside each, in its own words.
    let squad = ok(g, "sb_roster", json!({}));
    assert_eq!(rows(&squad["rows"]), on, "{when}: the Squad's rows");
    assert_eq!(n(&squad["count"]["n"]), on, "{when}: the Squad's count");
    assert_eq!(squad["count"]["words"], json!(t.roster.words()), "{when}");
    assert!(
        t.roster.words().starts_with(&format!("{on} {}", t.roster.label())),
        "{when}: the count says what it counts: {}",
        t.roster.words()
    );
    let list = ok(g, "roster", json!({}));
    assert_eq!(rows(&list["rows"]), on, "{when}: the roster list");
    let portal = ok(g, "portal_desk", json!({}));
    assert_eq!(rows(&portal["roster"]), on, "{when}: the portal desk's roster");
    assert_eq!(n(&portal["counts"]["roster"]["n"]), on, "{when}: the portal desk's count");
    let done = portal["roster"].as_array().unwrap().iter().filter(|r| r["done"] == json!(true)).count();
    assert_eq!(done, t.roster.done, "{when}: the men whose college football is over");
    let in_portal = portal["roster"].as_array().unwrap().iter().filter(|r| r["in_portal"] == json!(true)).count();
    assert_eq!(in_portal, t.roster.portal, "{when}: the men in the portal");

    // Home: the room's first fact is the roster.
    let home = ok(g, "dashboard", json!({}));
    let slides = home["slides"].as_array().unwrap().clone();
    let room = slides.iter().find(|s| s["kind"] == "room").expect("Home's room");
    let facts = room["hero"]["facts"].as_array().unwrap();
    assert_eq!(n(&facts[0]["n"]), on, "{when}: Home's roster");
    assert!(facts[0]["t"].as_str().unwrap().contains(&t.roster.text()), "{when}: {}", facts[0]["t"]);

    // Next fall's places: the portal desk's and the cap board's are one.
    assert_eq!(n(&portal["counts"]["next"]["n"]), t.next.used, "{when}: the portal desk's places next fall");
    assert_eq!(portal["counts"]["next"]["words"], json!(t.next.words()), "{when}");
    let cap = ok(g, "board_cap", json!({}));
    let s = &cap["scholarships"];
    assert_eq!(n(&s["places"]["n"]), n(&s["counted"]), "{when}: the cap board's places");
    assert_eq!(n(&s["count"]["n"]), on, "{when}: the cap board's roster");
    if !s["next"].is_null() {
        assert_eq!(n(&s["next"]["n"]), t.next.used, "{when}: the cap board's places next fall");
    }

    // The roster count against the limit: one number and one sentence on
    // every page that shows it, and the page behind it adds up to it.
    let w = g.world.as_ref().unwrap();
    let head = under_limit::headline(w, j);
    let words = under_limit::standing(&head, under_limit::limit(w, j, head.season).rule);
    let count = ok(g, "roster_count", json!({}));
    for (page, c) in [
        ("the Squad", &squad["head"]),
        ("the portal desk", &portal["counts"]["head"]),
        ("the cap board", &s["places"]),
        ("the recruiting board", &ok(g, "recruit_board", json!({}))["class"]["roster"]),
        ("the walk-on desk", &ok(g, "walkons_desk", json!({}))["count"]),
        ("the Roster count page", &count["count"]),
    ] {
        assert_eq!(n(&c["n"]), head.used, "{when}: {page}'s count against the limit");
        assert_eq!(n(&c["of"]), head.limit, "{when}: {page}'s limit");
        assert_eq!(c["standing"], json!(words), "{when}: {page}'s words");
    }
    println!("{when}: {words}");

    // The class signing next: the board, the map, the team page and Home's
    // slide count it with `counts::class`, and its places left with
    // `counts::places_left`.
    let cls = &t.class;
    let board = ok(g, "recruit_board", json!({}));
    let plan = &board["class"];
    assert_eq!(plan["year"].as_i64(), Some(i64::from(t.sign)), "{when}: the board's class");
    assert_eq!(n(&plan["count"]["n"]), cls.total(), "{when}: the board's class count");
    assert_eq!(plan["count"]["words"], json!(cls.words()), "{when}");
    assert_eq!(n(&plan["count"]["committed"]), cls.committed(), "{when}");
    assert_eq!(n(&plan["count"]["signed"]), cls.signed(), "{when}");
    assert_eq!(n(&plan["count"]["offers_out"]), cls.offers_out(), "{when}");
    assert_eq!(n(&plan["left"]["n"]), t.left.open, "{when}: the board's places left");
    assert_eq!(plan["left"]["words"], json!(t.left.words()), "{when}");
    let by_pos = plan["by_pos"].as_array().unwrap();
    let men: usize = by_pos.iter().map(|r| n(&r["committed"]) + n(&r["signed"]) + n(&r["walk_ons"])).sum();
    assert_eq!(men, cls.total(), "{when}: the board's class by position");
    let open: usize = by_pos.iter().map(|r| n(&r["open"])).sum();
    assert_eq!(open, t.left.at.iter().sum::<usize>(), "{when}: the board's places left by position");

    // The map shows the class on scholarship, by home state.
    let map = ok(g, "recruit_map", json!({}));
    let aid = cls.total() - cls.walk_ons();
    assert_eq!(n(&map["class"]["commits"]), aid, "{when}: the map's class");
    assert_eq!(n(&map["class"]["open"]), t.left.open, "{when}: the map's places left");
    let by_state: usize = map["states"].as_array().unwrap().iter().map(|s| n(&s["commits"])).sum();
    assert_eq!(by_state, aid, "{when}: the map's class by state");

    // Signing day's board reads the same class on any day: its rows are the
    // class's men and its targets still out are the class's offers out.
    let sd = ok(g, "signing_board", json!({}));
    assert_eq!(sd["year"].as_i64(), Some(i64::from(t.sign)), "{when}: signing day's class");
    assert_eq!(sd["class"]["words"], json!(cls.words()), "{when}: signing day's class");
    assert_eq!(sd["left"], json!(t.left.words()), "{when}: signing day's places left");
    let rows = |k: &str| sd[k].as_array().map_or(0, Vec::len);
    assert_eq!(rows("due") + rows("signed") + n(&sd["walk_ons"]), cls.total(), "{when}: signing day's class rows");
    assert_eq!(rows("out"), cls.offers_out(), "{when}: signing day's targets still out");
    // The class pages it keeps: every man who held off and every man lost
    // has his reason.
    for d in sd["results"].as_array().expect("the kept signing days") {
        let today = d["signed"].as_array().unwrap().iter().filter(|r| r["today"] == true).count();
        assert_eq!(n(&d["signed_n"]), today, "{when}: who signed that day");
        for r in d["held"].as_array().unwrap().iter().chain(d["lost"].as_array().unwrap()) {
            assert!(r["why"].as_str().is_some_and(|x| !x.is_empty()), "{when}: no reason on {r}");
        }
    }

    let page = ok(g, "team_page", json!({}));
    let books = &page["books"];
    assert_eq!(books["sign_year"].as_i64(), Some(i64::from(t.sign)), "{when}");
    assert_eq!(n(&books["class"]["n"]), cls.total(), "{when}: the team page's class");
    assert_eq!(n(&books["committed"]), aid, "{when}: the team page's class on scholarship");

    // (A commitment's news slide draws the same scene, without the count.)
    let slide = slides.iter().find(|s| s["kind"] == "recruit" && s["stat_label"] == "In the class");
    match slide {
        Some(x) => assert_eq!(n(&x["stat"]), cls.total(), "{when}: Home's class slide"),
        None => assert_eq!(cls.total(), 0, "{when}: Home shows a class slide once anyone is in the class"),
    }

    // Home's room counts the class arriving next fall (out of season).
    if let Some(f) = facts.iter().find(|f| f["t"].as_str().is_some_and(|x| x.starts_with("in the class of"))) {
        assert_eq!(n(&f["n"]), t.fall_class.total(), "{when}: Home's class of {}", t.fall);
        assert!(f["t"].as_str().unwrap().starts_with(&t.fall_class.text()), "{when}: {}", f["t"]);
        if t.fall == t.sign {
            assert_eq!(n(&f["n"]), cls.total(), "{when}: one class, one number");
        }
    }
    println!(
        "{when}: {} · next fall {} · class of {}: {} · {} · class of {} arriving: {}",
        t.roster.words(),
        t.next.words(),
        t.sign,
        cls.words(),
        t.left.words(),
        t.fall,
        t.fall_class.total()
    );
    t
}

/// The draft live from your chair: your staff picks through the night, then
/// the rush on the last (a live draft holds the clock until it is done).
fn draft_through(g: &mut Game) {
    for _ in 0..400 {
        let room = ok(g, "draft_live", json!({}));
        // Between the draft's nights the room waits while the days run.
        if !room["live"].as_bool().unwrap_or(false) || room["waiting"] == json!(true) {
            return;
        }
        if room["rush"].as_bool().unwrap_or(false) {
            ok(g, "draft_rush", json!({ "confirmed": true }));
            return;
        }
        let cmd = if room["on_clock"].as_bool().unwrap_or(false) { "draft_auto" } else { "draft_go" };
        ok(g, cmd, json!({ "until": "yours", "confirmed": true }));
    }
    panic!("the draft didn't finish");
}

/// On holiday to the morning of `d`: a holiday comes back early for a huge
/// moment, so it goes again from there.
fn holiday_to(g: &mut Game, d: Date) {
    for _ in 0..200 {
        let today = g.world.as_ref().unwrap().today;
        if today >= d {
            return;
        }
        ok(g, "holiday", json!({ "days": today.days_to(d) }));
        draft_through(g);
    }
    panic!("the holiday never reached {}-{:02}-{:02}", d.year(), d.month(), d.day());
}

#[test]
fn every_screen_counts_the_roster_and_the_class_the_same() {
    let dir = std::env::temp_dir().join(format!("afm-counts-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    common::build_world(&mut g, json!({ "seed": 7, "history_years": 1, "scale": 0.04, "engine_from": 2026 }));
    let job = ok(&mut g, "jobs", json!({ "level": "college" }))["jobs"][0]["ref"].clone();
    ok(
        &mut g,
        "start_career",
        json!({ "name": "Count Coach", "age": 45, "background": "college_assistant", "job": job, "seed": 5 }),
    );
    let first = agree(&mut g);
    let y = first.fall;
    // The spring and summer, when the class signing next is a year past the
    // one arriving; the season; the December signing period; the January
    // window and the declarations.
    let mut split = first.fall != first.sign;
    for d in
        [Date::ymd(y, 7, 1), Date::ymd(y, 12, 1), Date::ymd(y, 12, 22), Date::ymd(y + 1, 1, 5), Date::ymd(y + 1, 1, 10)]
    {
        holiday_to(&mut g, d);
        let t = agree(&mut g);
        split |= t.fall != t.sign;
    }
    assert!(split, "the walk passes a day when the class signing next is not the one arriving next fall");
    let _ = std::fs::remove_dir_all(dir);
}
