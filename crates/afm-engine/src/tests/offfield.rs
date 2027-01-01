//! Off-field trouble through the year (`world/folk/offfield.rs`; people
//! gaps 3 and 15): it comes night by night and not on camp's first day, a
//! ruling costs the games it names and no more, in the season or before it,
//! the NCAA's games follow a transfer, a head coach's rules move the risk,
//! and an old save's season-long absences end.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::{DevelopmentEvent, PlayingTime, Trait};
use crate::world::availability::{self, Bar};
use crate::world::coach::{Employer, Role};
use crate::world::folk::offfield::{self, Kind};
use crate::world::folk::rules::{self, Response, RuleKind, Violation};
use crate::world::folk::scene::{self, Kind as SceneKind, Scene};
use crate::world::folk::{Team, facts, leaving};
use crate::world::schedule::{Game, GameKind, Played};
use crate::world::{Stage, World};

/// Your college program with `n` sophomore backups on it.
fn room(n: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("scholarship");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let v = put(&mut w, p, n);
    (w, p, v)
}

/// `n` more sophomores at program `p`.
fn put(w: &mut World, p: usize, n: usize) -> Vec<usize> {
    let from = w.people.len();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (from..w.people.len()).take(n).collect();
    assert_eq!(v.len(), n);
    for &i in &v {
        let h = w.people[i].hs;
        w.high_schools[h].roster.retain(|&x| x != i);
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.stars = 2;
        for t in Trait::ALL {
            q.player.personality.traits.set(t, 10.0);
        }
        w.programs[p].roster.push(i);
    }
    v
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

/// Plays every game on a day (both teams score; nobody reads it).
fn play(w: &mut World, d: Date) {
    for g in w.college.as_mut().unwrap().games.iter_mut().filter(|g| g.date == d) {
        g.played = Some(Played { score: [21, 14], home_won: true, ..Default::default() });
    }
}

/// One game a week for `p` from `first`, `n` of them, as this season's
/// schedule.
fn schedule(w: &mut World, p: usize, first: Date, n: i32) {
    let o = (0..w.programs.len()).find(|&q| q != p).unwrap();
    let mut cs = crate::world::college::new_season(w);
    let one = cs.games[0].clone();
    cs.games = (0..n)
        .map(|k| Game {
            date: first.add(7 * k),
            home: p,
            away: o,
            division: w.programs[p].division,
            kind: GameKind::Regular,
            played: None,
            ..one.clone()
        })
        .collect();
    w.college = Some(cs);
}

#[test]
fn every_kind_averages_one_over_the_year_and_arrests_peak_in_summer() {
    let jan = Date::ymd(2025, 1, 1);
    for k in Kind::ALL {
        let mean = (0..365).map(|n| k.shape(jan.add(n))).sum::<f64>() / 365.0;
        assert!((mean - 1.0).abs() < 0.01, "{k:?} averages {mean}");
    }
    // 30.4% of arrests in May to July (the SEC's five years).
    let days = |a: Date, b: Date| (0..=a.days_to(b)).map(|n| Kind::Dui.shape(a.add(n))).sum::<f64>() / 365.0;
    let summer = days(Date::ymd(2025, 5, 1), Date::ymd(2025, 7, 31));
    assert!((summer - 0.304).abs() < 0.01, "May to July: {summer}");
    assert_eq!(Kind::Grades.shape(Date::ymd(2025, 7, 4)), 0.0, "no failing grades in July");
}

#[test]
fn trouble_falls_through_the_year_and_yours_waits_for_you() {
    let (mut w, p, v) = room(30);
    let other = (0..w.programs.len()).find(|&q| q != p).unwrap();
    let theirs = put(&mut w, other, 30);
    for &i in v.iter().chain(&theirs) {
        let t = &mut w.people[i].player.personality;
        (t.work_ethic, t.coachability) = (1.0, 1.0);
        t.traits.set(Trait::Professionalism, 1.0);
        t.traits.set(Trait::Temper, 20.0);
    }
    let start = w.today;
    let mut months = std::collections::BTreeSet::new();
    let (mut mine, mut others) = (0, 0);
    for n in 0..3 * 365 {
        let d = start.add(n);
        w.today = d;
        w.folk.courts.fresh.clear();
        offfield::night(&mut w, d);
        for (&who, m) in w.folk.offfield.matters.iter().filter(|x| x.1.day == d) {
            months.insert(d.parts().1);
            if m.team == Some(Team::College(p)) {
                mine += 1;
                let kind = m.kind.unwrap();
                assert_eq!(w.folk.courts.fresh.contains(&who), kind.police(), "{kind:?}");
                assert_eq!(m.dismiss_on, None, "nobody dismisses your player but you");
                assert!(!kind.police() || m.games == 0, "an arrest is yours to rule on");
            } else {
                others += 1;
            }
        }
    }
    assert!(mine > 3 && others > 3, "{mine} yours, {others} theirs");
    assert!(months.len() >= 8, "it falls through the year: {months:?}");
    let camp = w.people[v[0]].incident;
    crate::world::season::develop(&mut w, &[(v[0], PlayingTime::Backup)]);
    assert_eq!(w.people[v[0]].incident, camp, "camp rolls no trouble");
}

/// Rules on a break of yours from the office, as the game does.
fn rule(w: &mut World, i: usize, code: u32) {
    let who = id(w, i);
    let mut s = Scene::new(SceneKind::Discipline, w.today, "A break");
    s.a = who as u64;
    s.b = RuleKind::ALL.iter().position(|x| *x == RuleKind::Conduct).unwrap() as u64;
    s.stops = false;
    s.team = Team::seat(w);
    let sid = scene::add(w, s);
    w.folk.cases.push(Violation { id: who, kind: RuleKind::Conduct, date: w.today, scene: sid, prior: 0 });
    scene::open(w, sid).unwrap();
    scene::answer(w, sid, code).unwrap();
}

/// The games of yours he misses over a stretch of days, played as they come.
fn missed(w: &mut World, team: Team, who: u32, from: Date, to: Date) -> Vec<Date> {
    let mut out = Vec::new();
    for n in 1..=from.days_to(to) {
        let d = from.add(n);
        w.today = d;
        rules::day(w, d);
        if facts::team_games(w, team).iter().any(|g| g.0 == d) {
            if rules::sitting(w, who, d) {
                out.push(d);
            }
            play(w, d);
        }
    }
    out
}

#[test]
fn sit_him_for_the_next_game_costs_the_next_game_in_season_or_before_it() {
    let (mut w, p, v) = room(2);
    let team = Team::College(p);
    let first = w.dates.labor_day.add(-2);
    // In February, before there is a schedule.
    w.today = first.add(-200);
    schedule(&mut w, p, first, 0);
    let who = id(&w, v[0]);
    rule(&mut w, v[0], 503);
    let r = w.folk.rules.rulings.last().unwrap().response;
    assert_eq!(r, Response::BenchGame);
    let day = w.today;
    assert!(missed(&mut w, team, who, day, day.add(60)).is_empty());
    assert!(rules::sitting(&w, who, w.today), "two months on he still owes it");
    schedule(&mut w, p, first, 12);
    let day = w.today;
    assert_eq!(missed(&mut w, team, who, day, first.add(90)), vec![first], "the opener and no more");
    assert!(offfield::owed(&w, who).is_none());
    // In October.
    schedule(&mut w, p, first, 12);
    w.today = first.add(31);
    let who = id(&w, v[1]);
    // Trouble on file bars nobody: the games he owes do, and the depth
    // chart says how many.
    w.people[v[1]].cal.trouble = true;
    assert_eq!(availability::out(&w, v[1]), None);
    rule(&mut w, v[1], 503);
    let o = availability::out(&w, v[1]).expect("he sits");
    assert_eq!((o.bar, o.why.as_str()), (Bar::TeamRule, "suspended by you, 1 game to sit"));
    let day = w.today;
    assert_eq!(missed(&mut w, team, who, day, first.add(90)), vec![first.add(35)], "the next game and no more");
    assert!(availability::can_play(&w, v[1]), "served, he plays again");
}

#[test]
fn the_ncaas_games_are_not_your_call_and_follow_a_transfer() {
    let (mut w, p, v) = room(1);
    let team = Team::College(p);
    let first = w.dates.labor_day.add(-2);
    schedule(&mut w, p, first, 12);
    w.today = first.add(-20);
    let (i, who) = (v[0], id(&w, v[0]));
    let day = w.today;
    assert!(!offfield::happens(&mut w, i, Kind::Academic, day), "no case for the courts");
    let x = offfield::owed(&w, who).expect("he sits").clone();
    assert_eq!((x.games, x.ruled), (0, 4));
    let o = availability::out(&w, i).expect("he sits");
    assert_eq!((o.bar, o.why.as_str()), (Bar::Suspended, "ruled ineligible, 4 games to sit"));
    assert!(w.people[i].player.history.last().is_none_or(|h| h.events.has(DevelopmentEvent::Suspended)));
    assert_eq!(missed(&mut w, team, who, day, first.add(10)).len(), 2);
    assert_eq!(offfield::owed(&w, who).unwrap().left(), 2);
    // He moves: two more at his next school.
    let next = (0..w.programs.len()).find(|&q| q != p).unwrap();
    w.programs[p].roster.retain(|&x| x != i);
    w.programs[next].roster.push(i);
    w.people[i].college = Some(next);
    leaving::close(&mut w, who, team, leaving::Exit::Transferred);
    let x = offfield::owed(&w, who).expect("they go with him").clone();
    assert_eq!((x.team, x.left()), (Team::College(next), 2));
    assert!(!w.folk.out.iter().any(|x| x.0 == who), "off your list: {:?}", w.folk.out);
    // Games his coach gave him don't.
    offfield::lift(&mut w, who);
    assert_eq!(offfield::owed(&w, who).unwrap().left(), 2, "and no coach lifts them");
}

#[test]
fn another_school_rules_by_what_he_did_and_a_dismissed_man_is_off_the_team() {
    let (mut w, p, _) = room(1);
    let other = (0..w.programs.len()).find(|&q| q != p && w.programs[q].division == w.programs[p].division).unwrap();
    let open = w.dates.labor_day.add(-2);
    schedule(&mut w, other, open, 12);
    w.today = w.dates.labor_day.add(10);
    let men = put(&mut w, other, 40);
    let day = w.today;
    for &i in &men {
        w.people[i].on_notice = false;
        offfield::happens(&mut w, i, Kind::Dui, day);
    }
    let out = |w: &World| men.iter().filter(|&&i| rules::is_dismissed(w, id(w, i), w.today)).count();
    assert_eq!(out(&w), 0, "his school takes some days");
    assert!(men.iter().all(|&i| offfield::owed(&w, id(&w, i)).is_none_or(|x| x.left() <= 3)), "a DUI is a game or two");
    let going = w.folk.offfield.matters.values().filter(|m| m.dismiss_on.is_some()).count();
    assert!((1..20).contains(&going), "{going} of 40");
    let line = offfield::handover(&w, id(&w, men[0])).unwrap();
    assert!(line.starts_with("a DUI on ") && !line.ends_with("no games given"), "{line}");
    for n in 1..16 {
        let d = day.add(n);
        w.today = d;
        rules::day(&mut w, d);
        offfield::night(&mut w, d);
    }
    assert!(out(&w) >= going, "{} of {going} off the team", out(&w));
    let i = *men.iter().find(|&&i| rules::is_dismissed(&w, id(&w, i), w.today)).unwrap();
    assert!(w.people[i].notes.iter().any(|n| n.starts_with("Dismissed from the team at ")), "{:?}", w.people[i].notes);
    // He stays off it however long it takes him to find another school.
    for n in 16..300 {
        w.today = day.add(n);
        let d = w.today;
        rules::day(&mut w, d);
    }
    assert!(rules::is_dismissed(&w, id(&w, i), w.today));
}

/// An assistant doesn't rule: his head coach does, by the same standard as
/// any other, and he hears of it.
#[test]
fn an_assistants_head_coach_rules_on_his_men() {
    let (mut w, p, _) = room(1);
    let to = (0..w.programs.len()).find(|&q| q != p && w.programs[q].head_coach.is_some()).unwrap();
    crate::world::staff::take_job(&mut w, Employer::College(to), Role::OffensiveCoordinator);
    let first = w.dates.labor_day.add(-2);
    schedule(&mut w, to, first, 12);
    w.today = first.add(10);
    let men = put(&mut w, to, 20);
    let day = w.today;
    w.folk.cases.clear();
    for &i in &men {
        assert!(!offfield::happens(&mut w, i, Kind::TeamRules, day));
    }
    assert!(w.folk.cases.is_empty(), "no meeting in an assistant's office");
    let i = *men.iter().find(|&&i| offfield::owed(&w, id(&w, i)).is_some_and(|x| x.left() == 1)).expect("he sits");
    let o = availability::out(&w, i).unwrap();
    assert_eq!((o.bar, o.why.as_str()), (Bar::Suspended, "suspended by his coach, 1 game to sit"));
}

#[test]
fn your_rules_move_the_risk() {
    let (mut w, p, _) = room(1);
    let team = Some(Team::College(p));
    w.folk.rules.rules.clear();
    let loose = offfield::rules_factor(&w, team);
    for k in RuleKind::ALL {
        w.folk.rules.add(k, 3);
    }
    let strict = offfield::rules_factor(&w, team);
    assert!(strict < loose * 0.8, "{strict} against {loose}");
    // Another head coach's by his discipline.
    let q = (0..w.programs.len()).find(|&q| q != p && w.programs[q].head_coach.is_some()).unwrap();
    let c = w.programs[q].head_coach.unwrap();
    let at = |w: &mut World, d: f64| {
        w.coaches[c].ratings_mut().unwrap().discipline = d;
        offfield::rules_factor(w, Some(Team::College(q)))
    };
    assert!(at(&mut w, 17.0) < at(&mut w, 4.0));
}

#[test]
fn an_old_saves_season_long_absence_ends_on_load() {
    let (mut w, p, v) = room(3);
    let open = w.dates.labor_day.add(-2);
    schedule(&mut w, p, open, 12);
    w.today = w.dates.labor_day.add(20);
    for &i in &v {
        let who = id(&w, i);
        let q = &mut w.people[i];
        (q.incident, q.cal.trouble, q.on_notice) = (true, true, true);
        q.note("Off-field trouble at 19: a DUI.");
        w.college.as_mut().unwrap().out.insert(who, "suspended");
    }
    if let Some(h) = w.people[v[2]].player.history.last_mut() {
        h.events.add(DevelopmentEvent::Dismissed);
    }
    let gone = !w.people[v[2]].player.history.is_empty();
    w.folk.offfield = offfield::Book::default();
    offfield::after_load(&mut w);
    let cs = w.college.as_ref().unwrap();
    assert!(!cs.out.values().any(|x| *x == "suspended"), "nobody is out for the season");
    assert!(!rules::sitting(&w, id(&w, v[0]), w.today));
    assert_eq!(rules::is_dismissed(&w, id(&w, v[2]), w.today), gone, "his school's dismissal stands");
    assert_eq!(w.folk.offfield.matters.len(), 3);
    let day = w.today;
    offfield::night(&mut w, day.add(400));
    assert!(!w.people[v[0]].incident && !w.people[v[0]].cal.trouble, "a year on it is off the file");
}
