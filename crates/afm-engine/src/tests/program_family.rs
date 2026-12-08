//! Coach life lane CL6 (`world/folk/program_family.rs`,
//! `docs/design/coach-life.md`, item 6 and answer 4): your family in the
//! program. Your partner's evening with a recruit's family counts on his
//! official visit by her makeup and how home is going; the players who
//! can't get home eat at your table on Thanksgiving; the spouses' circle
//! settles a new family and hears what a player hasn't told you; your son
//! starts high school where you live, moves with you, leans to your program
//! and the room and the stands watch whether he earned his place. On the
//! tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::background::Decider;
use crate::world::coach::Employer;
use crate::world::folk::Team;
use crate::world::folk::life::{Event, Happening};
use crate::world::folk::program_family::{self as pf, TABLE};
use crate::world::folk::scene::Kind;
use crate::world::{Stage, Visit, World};

fn married(w: &mut World, warmth: f64, home: f32) {
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = "Married".into();
    p.spouse = "Megan".into();
    crate::world::folk::your_people::redraw(w);
    let c = w.career.as_mut().unwrap();
    c.people.partner.as_mut().unwrap().makeup.warmth = warmth;
    c.life.set = true;
    c.life.home = home;
}

/// Puts `n` boys of a new class aged `age` on team `t`'s roster (the seat
/// worlds have no players), all at one spot when `pos` says so.
fn fill(w: &mut World, t: Team, n: usize, age: u32, pos: Option<Position>) -> Vec<usize> {
    let before = w.people.len();
    w.add_class_aged(age);
    let new: Vec<usize> = (before..w.people.len()).take(n).collect();
    for &i in &new {
        if let Some(x) = pos {
            w.people[i].player.position = x;
        }
        match t {
            Team::College(j) => {
                let q = &mut w.people[i];
                q.stage = Stage::College;
                q.college = Some(j);
                q.college_seasons = 1;
                w.programs[j].roster.push(i);
            }
            Team::High(h) => {
                let old = w.people[i].hs;
                w.high_schools[old].roster.retain(|&x| x != i);
                w.people[i].hs = h;
                w.high_schools[h].roster.push(i);
            }
            _ => {}
        }
    }
    new
}

/// Two of them at one spot, the second rated 4 or more better.
fn pair(w: &World, list: &[usize]) -> (usize, usize) {
    for &a in list {
        for &b in list {
            if w.people[b].player.overall() - w.people[a].player.overall() >= 4.0 {
                return (a, b);
            }
        }
    }
    panic!("no pair 4 apart");
}

fn posted(w: &World, text: &str) -> usize {
    w.calendar.events.values().flatten().filter(|e| e.text.contains(text)).count()
}

fn program(w: &World) -> usize {
    match Team::seat(w).unwrap() {
        Team::College(j) => j,
        _ => panic!("a college seat"),
    }
}

/// Answer 4's sizes: an ordinary evening adds nothing to the built weekend,
/// a warm host in a good home adds, a cold one in a strained home costs,
/// and less when he decides himself.
#[test]
fn the_dinner_counts_by_her_and_home() {
    assert_eq!(pf::share(0.0, 0.0, 1.0), 0.0, "an ordinary evening");
    assert!(pf::share(1.0, 1.0, 1.0) > 0.4, "warm and happy");
    assert!(pf::share(-1.0, -1.0, 1.0) < -0.4, "cold and strained");
    assert!(pf::share(5.0, 5.0, 1.0) <= pf::DINNER_MAX, "capped");
    let parent = pf::share(1.0, 0.0, pf::family_say(Decider::Parent));
    let him = pf::share(1.0, 0.0, pf::family_say(Decider::Himself));
    assert!(parent > him && him > 0.0, "his family's say: {parent} against {him}");
}

/// The dinner is kept for his decision and lifts his appeal only at your
/// program and only with an official visit there.
#[test]
fn a_dinner_at_your_house_moves_the_official_visit() {
    let mut w = seat("college");
    married(&mut w, 17.0, 0.95);
    let j = program(&w);
    w.add_class_aged(17);
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool).expect("a recruit");
    w.people[i].family.decider = Decider::Parent;
    let id = w.people[i].player.id;
    let d = Date::ymd(w.year, 9, 5).on_or_after(Weekday::Fri);
    w.today = d;
    w.people[i].cal.visits.push((j, d, Visit::Official));
    let before = crate::world::recruiting::appeal(&w, i, j, Some(0.0));
    pf::dinners(&mut w, d, j, &[i]);
    let s = pf::dinner_share(&w, id, j);
    assert!(s > 0.3, "a warm host in a happy home: {s}");
    assert_eq!(pf::dinner_share(&w, id, j + 1), 0.0, "another school's weekend has none of it");
    let after = crate::world::recruiting::appeal(&w, i, j, Some(0.0));
    let lift = after - before;
    let want = crate::world::recruiting::OFFICIAL_PULL * s;
    assert!((lift - want).abs() < 1e-9, "the weekend's share: {lift} against {want}");
    assert!(posted(&w, "Official visit dinner at your house. Megan hosted") == 1);
    // No partner at home: nothing kept, the ordinary weekend.
    let mut w2 = seat("college");
    let j2 = program(&w2);
    pf::dinners(&mut w2, d, j2, &[i]);
    assert_eq!(pf::dinner_share(&w2, id, j2), 0.0, "single: an assistant's wife hosts the ordinary evening");
}

/// Thanksgiving: the Monday's question, and the dinner on the night: a
/// moment with you and a lift for each man at your table.
#[test]
fn the_players_who_cant_get_home_eat_at_your_table() {
    let mut w = seat("college");
    married(&mut w, 15.0, 0.7);
    let t = Team::seat(&w).unwrap();
    fill(&mut w, t, 60, 19, None);
    let guests = pf::guests(&w, t);
    assert!(!guests.is_empty(), "a college team has men far from home");
    for &i in &guests {
        if let Team::College(j) = t {
            assert!(
                crate::world::recruiting::home_miles(&w.high_schools, &w.people[i], &w.programs[j]) > pf::GO_HOME_MILES
            );
        }
    }
    let day = w.dates.thanksgiving;
    w.today = day.add(-3);
    pf::dawn(&mut w, day.add(-3));
    let k = w.folk.scenes.iter().position(|s| s.kind == Kind::Family && s.a == TABLE && !s.done);
    // A team that plays on Thanksgiving eats together after the game.
    let plays = crate::world::plans::upcoming(&w).iter().any(|g| g.date == day);
    assert!(!plays, "the seat's team is off on Thanksgiving");
    let k = k.expect("the Monday's question");
    let mut s = w.folk.scenes[k].clone();
    pf::open(&mut w, &mut s);
    assert_eq!(s.picks.len(), 3);
    pf::answer(&mut w, &mut s, 975);
    assert_eq!(w.career.as_ref().unwrap().people.program.table, Some((w.year, 0)));
    w.today = day;
    pf::night(&mut w, day);
    let id = w.people[guests[0]].player.id;
    let moods = w.folk.moods.iter().find(|x| x.0 == id).expect("his mood moved");
    assert!(moods.1.iter().any(|n| n.1 == crate::world::folk::talks::Reason::Table as u8), "{moods:?}");
    assert_eq!(posted(&w, "Thanksgiving at your house"), 1);
    let mem = &w.career.as_ref().unwrap().people.partner.as_ref().unwrap().memory;
    assert!(mem.iter().any(|m| m.saw == crate::world::folk::your_people::Saw::HostedTeam), "she remembers it");
}

/// The spouses' circle: a new family settles sooner, and it hears a hard
/// time a player hasn't told you.
#[test]
fn the_spouses_circle_settles_you_and_hears_things() {
    let mut w = seat("college");
    married(&mut w, 17.0, 0.7);
    let t = Team::seat(&w).unwrap();
    fill(&mut w, t, 20, 19, None);
    let d = Date::ymd(w.year, 3, 1).on_or_after(Weekday::Sun);
    w.today = d;
    let e = w.coaches[w.career.as_ref().unwrap().coach].job.unwrap().employer;
    pf::moved(&mut w, d, e);
    w.career.as_mut().unwrap().family.mood = 0.4;
    let ids: Vec<u32> = t.roster(&w).iter().take(8).map(|&i| w.people[i].player.id).collect();
    for &id in &ids {
        w.folk.life.events.push(Happening { id, event: Event::Homesick, date: d, told: false });
    }
    for k in 0..10 {
        let x = d.add(7 * k);
        w.today = x;
        pf::week(&mut w, x);
    }
    let mood = w.career.as_ref().unwrap().family.mood;
    assert!(mood > 0.4, "settling in: {mood}");
    assert!(mood <= 0.4 + 10.0 * pf::SETTLE_WEEK + 1e-6);
    // Homesick from day 0 is past the 30 days by week 5: some heard in
    // those weeks, each once, and you know them from then on.
    let heard = w.folk.life.events.iter().filter(|e| ids.contains(&e.id) && e.told).count();
    assert!(heard >= 1, "the circle heard it");
    assert!(heard < ids.len(), "not everything reaches the circle");
    assert_eq!(posted(&w, "He hasn't told you himself."), heard);
}

/// Your son: at a college seat he starts ninth grade where you live, leans
/// to your program, and moves with you.
#[test]
fn your_son_comes_with_you() {
    let mut w = seat("college");
    let year = w.year;
    {
        let p = &mut w.career.as_mut().unwrap().you.profile;
        p.status = "Married".into();
        p.spouse = "Megan".into();
        p.children = vec![("Jack".into(), year - 14)];
        p.children_she = vec![Some(false)];
    }
    crate::world::folk::your_people::redraw(&mut w);
    let j = program(&w);
    // A freshman class at the high school in your town.
    let h0 = pf::hs_for(&w, Employer::College(j)).expect("a high school where you live");
    fill(&mut w, Team::High(h0), 5, 14, None);
    for i in 0..w.people.len() {
        if w.people[i].hs == h0 {
            w.people[i].class_of = year + 4;
        }
    }
    let aug = Date::ymd(year, 8, 1);
    w.today = aug;
    pf::dawn(&mut w, aug);
    let id = pf::son(&w).expect("a freshman in your town");
    let i = crate::world::storylines::pi(&w, id).unwrap();
    assert!(w.people[i].name.starts_with("Jack"));
    let e = Employer::College(j);
    assert_eq!(Some(w.people[i].hs), pf::hs_for(&w, e), "the high school where you live");
    assert_eq!(pf::son_lean(&w, id, j), pf::SON_LEAN);
    assert_eq!(pf::son_lean(&w, id, j + 1), 0.0);
    // You take a high school job: he plays for you there.
    let h = (0..w.high_schools.len()).find(|&h| h != w.people[i].hs).unwrap();
    pf::moved(&mut w, aug.add(30), Employer::HighSchool(h));
    assert_eq!(w.people[i].hs, h);
    assert!(w.high_schools[h].roster.contains(&i));
}

/// "Daddy ball": your son starting over a better teammate costs the town's
/// support at your high school, and at a college the room sees him as your
/// guy.
#[test]
fn the_room_and_the_stands_watch_your_son() {
    let mut w = seat("hs");
    let Some(Team::High(h)) = Team::seat(&w) else { panic!() };
    let roster = fill(&mut w, Team::High(h), 12, 16, Some(Position::QB));
    let (son, better) = pair(&w, &roster);
    w.legacy.hs.son = Some((0, w.people[son].player.id));
    w.people[son].last_role = Some(PlayingTime::Starter);
    for &k in &roster {
        if k != son && w.people[k].player.position == w.people[son].player.position {
            w.people[k].last_role = Some(PlayingTime::Backup);
        }
    }
    let gap = pf::son_favored(&w, h);
    assert!((3.0..=6.0).contains(&gap), "{gap}");
    assert_eq!(pf::daddy_ball(&w, h), pf::DADDY_BALL * gap);
    // Fair: he earned it.
    w.people[better].last_role = Some(PlayingTime::Starter);
    w.people[son].last_role = Some(PlayingTime::Backup);
    assert_eq!(pf::son_favored(&w, h), 0.0);

    // At a college the room reads the chart for your guy.
    let mut w = seat("college");
    let j = program(&w);
    let roster = fill(&mut w, Team::College(j), 12, 19, Some(Position::QB));
    let (son, better) = pair(&w, &roster);
    w.legacy.hs.son = Some((0, w.people[son].player.id));
    let roles = vec![(son, PlayingTime::Starter), (better, PlayingTime::Backup)];
    crate::world::folk::bonds::favoritism(&mut w, &roles);
    assert!(w.folk.bonds.passed.contains_key(&w.people[better].player.id), "passed over for the coach's son");
}
