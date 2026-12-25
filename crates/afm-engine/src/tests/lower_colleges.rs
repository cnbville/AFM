//! Colleges below the FBS after 2026 (final college pass, piece 32): a
//! school with no league finds one near it, a league short of members
//! refills or ends, two far leagues never go on as one, the leagues that
//! take nobody stay as they are, a move costs its real years without a
//! postseason, a school that drops football lets everyone go, and who
//! starts, keeps or ends it follows what the school is.

use super::legacy::{seat, you};
use crate::calendar::Date;
use crate::calendar::rules::automatic_bid;
use crate::player::PlayingTime;
use crate::world::clock::PortalWindow;
use crate::world::coach::{Employer, Group, Junior, Post};
use crate::world::data::Division;
use crate::world::finance::college;
use crate::world::front_office::market;
use crate::world::lower::{self, Read, closed_league, leagues, least, levels, members, most, next_home, stops, takes};
use crate::world::new_teams;
use crate::world::people::Staffer;
use crate::world::program;
use crate::world::recruiting;
use crate::world::seat::Job;
use crate::world::staff::{self, roads};
use crate::world::yours::{News, Weight};
use crate::world::{SPIN_UP_YEARS, Signed, Stage, World, WorldOptions};

/// The colleges with nobody in them, at the start of a season.
fn world(year: i32) -> World {
    let start_year = year + SPIN_UP_YEARS as i32;
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year, ..Default::default() });
    crate::world::finance::ensure(&mut w);
    assert_eq!(w.year, year);
    w
}

fn find(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("{name}"))
}

/// The colleges' own year, without its games: July's moves, December's
/// boards, and February when both take effect.
fn play(w: &mut World, years: i32) {
    for _ in 0..years {
        let year = w.year;
        w.today = Date::ymd(year, 7, 1);
        lower::summer(w, year);
        w.today = Date::ymd(year, 12, 5);
        stops::decide(w, year);
        stops::farewell(w);
        w.year += 1;
        w.today = Date::ymd(w.year, 2, 15);
        college::switch(w);
        program::apply_history(w);
    }
}

/// One stop, decided by hand.
fn stop(w: &mut World, p: usize, closes: bool) {
    let prog = &w.programs[p];
    let s = stops::Stop {
        program: p,
        division: prog.division,
        conference: prog.conference.clone(),
        last: w.year,
        closes,
        why: vec!["it has only 640 students".to_string()],
    };
    w.programs[p].dark.push((w.year + 1, i32::MAX));
    w.lower.stops.push(s);
}

fn news(w: &World, key: &str) -> Option<News> {
    w.career.as_ref()?.yours.news.iter().rev().find(|n| n.key.starts_with(key)).cloned()
}

/// Six years of moves: the same world twice makes the same ones, every
/// school plays in a league of its level that has room for it, the leagues
/// that take nobody took nobody, and every stop says why.
#[test]
fn six_years_of_moves_hold_together() {
    let start = world(2030);
    let mut w = world(2030);
    play(&mut w, 6);
    let mut twin = world(2030);
    play(&mut twin, 6);
    assert_eq!(serde_json::to_string(&w.lower).unwrap(), serde_json::to_string(&twin.lower).unwrap());
    let homes = |w: &World| w.programs.iter().map(|p| (p.division, p.conference.clone())).collect::<Vec<_>>();
    assert_eq!(homes(&w), homes(&twin));
    assert_ne!(homes(&w), homes(&start), "nobody moved in six years");

    for d in lower::LEVELS {
        for (name, m) in lower::standing(&w, d, w.year) {
            let was = members(&start, d, &name, start.year);
            assert!(m.len() <= most(d).max(was.len()), "{name} holds {} at {d:?}", m.len());
            if closed_league(&name) {
                assert!(m.iter().all(|p| was.contains(p)), "somebody joined the {name}");
            }
        }
    }
    for (p, (now, was)) in w.programs.iter().zip(&start.programs).enumerate() {
        let home = |p: &program::Program| (p.division, p.conference.clone());
        if closed_league(&was.conference) || was.division == Division::JUCO && w.states[was.state].code == "CA" {
            assert_eq!(home(now), home(was), "{} left a league nobody leaves", was.real_name);
        }
        if was.division == Division::FBS && was.plays(start.year) {
            assert!(now.plays(w.year), "{} dropped football", was.real_name);
        }
        // Nobody changes level twice inside its eight years.
        assert!(w.lower.moved.iter().filter(|m| m.program == p).count() <= 1, "{}", was.real_name);
    }
    assert!(!w.lower.stops.is_empty(), "no college dropped football in six years");
    for s in &w.lower.stops {
        let prog = &w.programs[s.program];
        assert!(!prog.plays(s.last + 1) || !s.closes, "{} plays on", prog.real_name);
        assert!(!s.closes || !stops::public(prog), "{} is public and closed", prog.real_name);
        assert!(!s.why.is_empty() && s.why.iter().all(|x| !x.contains("NaN") && !x.contains("inf")), "{:?}", s.why);
        assert!(prog.story.iter().any(|x| x.0 == s.last), "{} went without a word", prog.real_name);
    }
}

/// A school without a league finds one near it within a few summers, as a
/// new program does: the best that would have it, not the far one that
/// needs members the most.
#[test]
fn an_independent_finds_a_league_near_it() {
    for (name, d) in [("Carthage", Division::D3), ("Baker", Division::NAIA), ("Slippery Rock", Division::D2)] {
        let mut w = world(2030);
        let p = find(&w, name);
        assert_eq!(w.programs[p].division, d);
        w.programs[p].conference = "Independent".to_string();
        play(&mut w, 4);
        assert!(!w.programs[p].conference.contains("Independent"), "{name} still plays alone");
        let read = Read::new(&w);
        let m = members(&w, d, &w.programs[p].conference, w.year);
        let miles = m.iter().filter(|&&q| q != p).map(|&q| read.miles(p, q)).sum::<f64>() / (m.len() - 1) as f64;
        assert!(miles < 300.0, "{name} rides {miles:.0} miles to the {}", w.programs[p].conference);
    }
}

/// A league that loses half its schools finds others, or it ends and its
/// schools play elsewhere: it never goes on short for years.
#[test]
fn a_short_league_refills_or_ends() {
    let mut w = world(2030);
    let m = members(&w, Division::D3, "MIAC", 2030);
    assert!(m.len() > 6, "the MIAC has {}", m.len());
    for &p in &m[4..] {
        w.programs[p].dark.push((2031, i32::MAX));
    }
    play(&mut w, 6);
    let now = members(&w, Division::D3, "MIAC", w.year);
    let ended = w.lower.leagues.iter().any(|l| l.name == "MIAC" && !l.founded);
    assert!(ended && now.is_empty() || now.len() >= least(Division::D3), "the MIAC plays on with {}", now.len());
}

/// Two leagues that are too few don't go on as one across half the
/// country: the Southern Athletic Association's schools in Minnesota.
#[test]
fn far_leagues_never_join() {
    let mut w = world(2030);
    let cut = |w: &mut World, name: &str| {
        let m = members(w, Division::D3, name, 2030);
        for &p in &m[4..] {
            w.programs[p].dark.push((2031, i32::MAX));
        }
        m[..4].to_vec()
    };
    let (south, north) = (cut(&mut w, "SAA"), cut(&mut w, "UMAC"));
    for _ in 0..4 {
        play(&mut w, 1);
        assert!(south.iter().all(|&p| w.programs[p].conference != "UMAC"));
        assert!(north.iter().all(|&p| w.programs[p].conference != "SAA"));
    }
}

/// Who a league takes in: the Ivy League and California's junior college
/// leagues nobody, the SWAC the Black colleges, the Patriot League colleges
/// that pick their students, Mississippi's its own.
#[test]
fn a_league_takes_its_own_kind() {
    let w = world(2030);
    let read = Read::new(&w);
    let yes = |league: &str, d: Division, name: &str| takes(&w, &read, league, d, find(&w, name));
    assert!(!yes("Ivy", Division::FCS, "Holy Cross") && !yes("NESCAC", Division::D3, "Carthage"));
    assert!(yes("SWAC", Division::FCS, "Tennessee State") && !yes("SWAC", Division::FCS, "Montana"));
    assert!(yes("Patriot", Division::FCS, "William & Mary") && !yes("Patriot", Division::FCS, "Youngstown State"));
    assert!(yes("PFL", Division::FCS, "Butler") && !yes("PFL", Division::FCS, "Montana"));
    assert!(!yes("MACCC", Division::JUCO, "Butler CC") && !yes("KJCCC", Division::JUCO, "Butte"));
    assert!(!yes("ICCAC", Division::JUCO, "Carthage"), "a four-year college in a junior college league");
}

/// Division III leagues of six keep their playoff place since 2022: the
/// April 2026 list has the ASC, SCAC and UMAC on it.
#[test]
fn six_schools_make_a_league() {
    let w = world(2026);
    for d in [Division::FCS, Division::D2, Division::NAIA, Division::D3] {
        assert_eq!(least(d), 6, "{d:?}");
        assert!(automatic_bid(d, "A league", 6, 2026) && !automatic_bid(d, "A league", 5, 2026), "{d:?}");
    }
    assert!(!automatic_bid(Division::D3, "A league", 6, 2021) && automatic_bid(Division::D3, "A league", 7, 2021));
    for name in ["ASC", "SCAC", "UMAC"] {
        assert_eq!(members(&w, Division::D3, name, 2026).len(), 6, "{name}");
    }
}

/// The seasons without a postseason after a move, by each level's rule on
/// its day.
#[test]
fn a_move_costs_its_real_years() {
    use Division::{D2, D3, FBS, FCS, JUCO, NAIA};
    for (from, to, season, wait) in [
        // Since June 2026 an FBS newcomer plays for a bowl at once; its
        // last FCS season stays closed. Before, its first one up there too.
        (FCS, FBS, 2030, Some((2029, 2029))),
        (FCS, FBS, 2025, Some((2024, 2025))),
        (D2, FCS, 2030, Some((2030, 2032))),
        (D3, FCS, 2030, Some((2030, 2033))),
        (D2, FCS, 2019, Some((2019, 2022))),
        (NAIA, D2, 2030, Some((2030, 2031))),
        (NAIA, D3, 2030, Some((2030, 2032))),
        (D2, NAIA, 2030, None),
        (JUCO, NAIA, 2030, None),
    ] {
        assert_eq!(levels::wait(from, to, season), wait, "{from:?} to {to:?} in {season}");
    }
}

/// A world played through 2024 and 2025 finds the schools that really moved
/// in their transitions in 2026, also when it loads from an older file.
#[test]
fn the_real_moves_of_2026_sit_out() {
    let mut w = world(2024);
    for y in 2024..=2026 {
        w.year = y;
        w.today = Date::ymd(y, 2, 15);
        program::apply_history(&mut w);
    }
    let out = ["West Georgia", "West Florida", "New Haven", "Mercyhurst", "Saint Francis (PA)"];
    let open = ["North Dakota State", "Montana", "Mount Union"];
    let check = |w: &World, when: &str| {
        for name in out {
            assert!(w.programs[find(w, name)].in_transition(2026), "{name} plays for the title {when}");
        }
        for name in open {
            assert!(!w.programs[find(w, name)].in_transition(2026), "{name} is shut out {when}");
        }
    };
    check(&w, "at the start");
    for p in &mut w.programs {
        p.waiting = None;
    }
    levels::waiting_after_load(&mut w);
    check(&w, "after a load");
}

/// A school called up to the FBS plays its last season below it without
/// the playoffs, and for a bowl in its first one up there.
#[test]
fn a_call_up_sits_out_one_season() {
    let mut w = world(2030);
    let p = find(&w, "Montana");
    w.today = Date::ymd(2030, 7, 1);
    college::announce(&mut w, p, "Mountain West", true);
    assert!(w.programs[p].in_transition(2030) && !w.programs[p].in_transition(2031));
    assert_eq!(next_home(&w, p), (Division::FBS, "Mountain West"));
    w.year = 2031;
    w.today = Date::ymd(2031, 2, 15);
    college::switch(&mut w);
    assert_eq!((w.programs[p].division, w.programs[p].conference.as_str()), (Division::FBS, "Mountain West"));
}

/// A stop at a school that isn't yours: its commit and its signee are free
/// that day, its players can transfer and play at once, its later games are
/// off and its coaches are out when the year turns.
#[test]
fn a_stop_lets_everyone_go() {
    let mut w = seat("college");
    let p = find(&w, "Carthage");
    assert!(w.programs[p].head_coach.is_some(), "Carthage has a coach");
    let coach = w.programs[p].head_coach.unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let boys: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(5).collect();
    for &i in &boys[..3] {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Starter);
        w.programs[p].roster.push(i);
    }
    let today = w.today;
    w.people[boys[3]].cal.commit = Some((p, today, false));
    let signed =
        Signed { program: p, walk_on: false, date: today, early_enrollee: false, flipped: false, committed: None };
    w.people[boys[4]].cal.signed = Some(signed);
    stop(&mut w, p, false);
    stops::farewell(&mut w);
    assert!(w.people[boys[3]].cal.commit.is_none() && w.people[boys[4]].cal.signed.is_none());
    assert!(!w.deals.iter().any(|d| d.year > year && (d.home == p || d.away == p)), "a game stays on the books");
    let close = w.today.add(15);
    recruiting::portal_open(&mut w, PortalWindow::Winter, close);
    for &i in &boys[..3] {
        let e = w.people[i].cal.portal.as_ref().unwrap_or_else(|| panic!("{} stays", w.people[i].name));
        assert_eq!(e.why, "program dropped");
    }
    let employer = Employer::College(p);
    let young = staff::new_junior(&mut w, employer, Post::Analyst, None);
    let strength = Staffer { name: "Paul Strong".to_string(), rating: 12, born: year - 45, ..Staffer::default() };
    w.programs[p].support.strength = strength;
    w.year += 1;
    program::apply_history(&mut w);
    assert!(w.programs[p].head_coach.is_none() && w.coaches[coach].job.is_none(), "the coach stays on the books");
    assert!(w.coaches[young].junior_now().is_none() && staff::juniors_of(&w, employer).is_empty());
    assert_eq!(w.programs[p].support.strength.rating, 0);
    assert!(w.support_market.free.iter().any(|f| f.who.name == "Paul Strong" && f.out == year + 1));
}

/// Your own school's news: a move and a stop each hold the clock with a
/// letter, and the board's question comes a season ahead.
#[test]
fn your_own_school_tells_you() {
    let mut w = world(2030);
    let p = find(&w, "Carthage");
    w.start_career(&you(), Job::College(p), 7);
    w.today = Date::ymd(2030, 7, 1);
    leagues::go(&mut w, p, Division::NAIA, "Mid-States", "The school wants a level its budget can carry.".to_string());
    let n = news(&w, "job:move:").expect("told of the move");
    assert_eq!(n.weight, Weight::Stop);
    assert!(n.letter.unwrap().body[0].contains("the NAIA"));
    stop(&mut w, p, true);
    w.programs[p].head_coach = Some(0);
    stops::farewell(&mut w);
    let n = news(&w, "job:stop:").expect("told of the stop");
    assert_eq!(n.weight, Weight::Stop);
    let body = n.letter.unwrap().body.join(" ");
    assert!(body.contains("close the school") && body.contains("640 students"), "{body}");

    // A school whose students have left it: some summer its board asks, and
    // the letter says why.
    let mut w = world(2030);
    let p = find(&w, "Carthage");
    w.start_career(&you(), Job::College(p), 7);
    w.lower.students = w.programs.iter().map(|p| p.enrollment).collect();
    w.lower.since = 2026;
    w.programs[p].enrollment = 600;
    let asked = |w: &World| w.lower.table.iter().any(|x| x.0 == p);
    for y in 2030..2050 {
        w.year = y;
        w.today = Date::ymd(y, 7, 1);
        lower::summer(&mut w, y);
        assert_eq!(asked(&w), news(&w, "job:board:").is_some(), "{y}");
        if asked(&w) {
            break;
        }
    }
    let n = news(&w, "job:board:").expect("its board asks what football costs");
    assert_eq!(n.weight, Weight::Letter);
    let body = n.letter.unwrap().body.join(" ");
    assert!(body.contains("its students have fallen from"), "{body}");

    // A sound school's board keeps football, and you hear that too.
    let mut w = world(2030);
    let p = find(&w, "Carthage");
    w.start_career(&you(), Job::College(p), 7);
    w.today = Date::ymd(2030, 12, 5);
    w.lower.table = vec![(p, 0.5)];
    stops::decide(&mut w, 2030);
    assert!(w.programs[p].plays(2031) && w.lower.table.is_empty());
    assert!(news(&w, "job:kept:").is_some());

    // Between jobs, on an analyst's post at a school that ends football.
    let me = market::me(&w).unwrap();
    roads::resign(&mut w).unwrap();
    let q = find(&w, "Ripon");
    let post =
        Junior { employer: Employer::College(q), post: Post::Analyst, group: Group::QB, since: 2030, until: None };
    w.coaches[me].junior = Some(post);
    stop(&mut w, q, false);
    stops::farewell(&mut w);
    let said = &w.career.as_ref().unwrap().market.log.last().unwrap().1;
    assert!(said.contains("drops football. Your analyst post there ends in February."), "{said}");
    w.year += 1;
    program::apply_history(&mut w);
    assert!(w.coaches[me].junior_now().is_none());
}

/// A college that closed never starts football again; one that only
/// dropped it can.
#[test]
fn a_closed_school_stays_closed() {
    let mut w = world(2030);
    let p = find(&w, "Carthage");
    stop(&mut w, p, true);
    assert!(w.lower.closed(p));
    for y in 2031..2071 {
        w.year = y;
        w.today = Date::ymd(y, 2, 15);
        crate::world::new_teams::year_start(&mut w);
        assert!(!w.programs[p].plays(y), "it plays in {y}");
    }
}

/// A selective college from Division I may go to Division III, never to
/// the levels that take nearly all who ask, and Division III's own stay.
/// The federal academies keep their level, their students and their
/// football.
#[test]
fn selective_colleges_and_academies_stay_what_they_are() {
    let mut w = world(2030);
    let leaves = |w: &World, name: &str, to| levels::leaves(&w.programs[find(w, name)], to);
    for name in ["Holy Cross", "Bucknell", "Richmond"] {
        assert!(leaves(&w, name, Division::D2) < 0.1, "{name} goes to Division II");
        assert_eq!(leaves(&w, name, Division::D3), 1.0, "{name}");
    }
    assert_eq!(leaves(&w, "Murray State", Division::D2), 1.0);
    assert_eq!(leaves(&w, "Carthage", Division::NAIA), 1.0);
    for to in [Division::NAIA, Division::D2, Division::FCS] {
        assert!(leaves(&w, "MIT", to) < 0.05);
    }

    let academies = program::SMALL_ACADEMIES.map(|n| find(&w, n));
    let read = Read::new(&w);
    let lv = stops::Levels::new(&w, 2030);
    let had = academies.map(|p| w.programs[p].enrollment);
    for p in academies {
        assert!(stops::risk(&w, &read, &lv, p, 2030).is_none());
        for to in lower::LEVELS {
            assert_eq!(levels::leaves(&w.programs[p], to), 0.0);
        }
    }
    assert!(stops::risk(&w, &read, &lv, find(&w, "Carthage"), 2030).is_some());
    play(&mut w, 3);
    assert_eq!(academies.map(|p| w.programs[p].enrollment), had, "Congress sets their size");
    assert_ne!(w.programs[find(&w, "Carthage")].enrollment, world(2030).programs[find(&w, "Carthage")].enrollment);
}

/// Colleges that pick their students hardly start football: in 40 years of
/// starts next to none asks a B+, though an even draw by size would have
/// brought one in eight. Every college that dropped it has its real size.
#[test]
fn colleges_that_look_for_students_start_football() {
    let mut w = world(2030);
    let strict = |w: &World, p: usize| w.programs[p].admissions_bar >= 3.3;
    assert!(strict(&w, find(&w, "Caltech")) && strict(&w, find(&w, "Emory")));
    let mut began: Vec<usize> = Vec::new();
    for y in 2031..2071 {
        w.year = y;
        w.today = Date::ymd(y, 2, 15);
        let before = w.new_teams.programs.len();
        new_teams::college::year(&mut w);
        began.extend(w.new_teams.programs[before..].iter().map(|n| n.program));
    }
    let picky = began.iter().filter(|&&p| strict(&w, p)).count();
    assert!(began.len() > 150 && picky * 40 < began.len(), "{picky} of {}", began.len());
    // A file from before the real numbers held 8,000 for each college that
    // had dropped football.
    let m = find(&w, "Morris Brown");
    assert_eq!(w.programs[m].enrollment, 432);
    w.programs[m].enrollment = 8_000;
    program::students_after_load(&mut w);
    assert_eq!(w.programs[m].enrollment, 432);
    // A file from before the bars of colleges without a team gets them.
    let p = find(&w, "Brandeis");
    let new = w.new_teams.programs.iter().any(|n| n.program == p);
    if !new {
        let bar = w.programs[p].admissions_bar;
        w.programs[p].admissions_bar = 2.5;
        program::admissions_after_load(&mut w);
        assert_eq!(w.programs[p].admissions_bar, bar);
    }
}

/// Pacific played in Division I-A until 1995. When it comes back it starts
/// as an FCS team does, and no FBS league asks before it has played two
/// seasons.
#[test]
fn a_team_that_comes_back_starts_over() {
    let mut w = world(2030);
    let p = find(&w, "Pacific");
    let was = (w.programs[p].fans, w.programs[p].tradition, w.programs[p].recent);
    assert_eq!(w.programs[p].division, Division::FBS);
    new_teams::college::start(&mut w, p, Division::FCS, 2031, 2032);
    let now = &w.programs[p];
    assert_eq!(now.division, Division::FCS);
    assert!(now.fans < 0.7 * was.0 && now.tradition < 0.5 * was.1 && now.recent < 0.5 * was.2);
    let fans: Vec<f64> =
        w.programs.iter().filter(|q| q.division == Division::FCS && q.plays(2030)).map(|q| q.fans).collect();
    let mean = fans.iter().sum::<f64>() / fans.len() as f64;
    assert!((now.fans / mean - 1.0).abs() < 0.35, "{:.2} against {mean:.2}", now.fans);

    let q = &mut w.programs[p];
    (q.stadium, q.conference) = (20_000, "Big Sky".to_string());
    let asks: Vec<bool> = (2031..=2035).map(|y| levels::could_step(&w.programs[p], y)).collect();
    assert_eq!(asks, [false, false, false, true, true], "two seasons, 2032 and 2033, come first");
}
