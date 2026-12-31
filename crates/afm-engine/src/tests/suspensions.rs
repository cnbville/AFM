//! How a college head coach's suspension is served
//! (`infractions::suspension`): in games his team plays, by the man
//! wherever he is a head coach, and the ones his school and his conference
//! hand out themselves.

use crate::calendar::infractions::{Body, Pending, RuleId};
use crate::calendar::{Date, Level};
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::infractions::case::Steps;
use crate::world::infractions::suspension::{self, By, UNTIL_HE_ANSWERS};
use crate::world::infractions::{self as inf, Channel, Forum, Org, Party, Penalty, case};
use crate::world::schedule::{Game, GameKind, Played};
use crate::world::{World, WorldOptions, college, led};

/// A world in season with every team's schedule empty.
fn season() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.start_recording();
    let mut cs = college::new_season(&w);
    cs.started = true;
    cs.games.clear();
    cs.credited = vec![(0, 0); w.programs.len()];
    w.college = Some(cs);
    w
}

/// The FBS programs with a full staff, a conference and a head coach whose
/// season it is (one hired during it sits nowhere).
fn staffed(w: &World) -> Vec<usize> {
    let ok = |p: &usize| {
        let q = &w.programs[*p];
        let his = |c: usize| w.coaches[c].job.is_some_and(|j| j.first_season() <= w.dates.season);
        q.division == Division::FBS
            && q.head_coach.is_some_and(his)
            && q.oc.is_some()
            && q.dc.is_some()
            && !q.conference.contains("Independent")
    };
    (0..w.programs.len()).filter(ok).collect()
}

fn on(w: &World, m: u32, d: u32) -> Date {
    Date::ymd(w.dates.season, m, d)
}

fn schedule(w: &mut World, p: usize, days: &[(u32, u32)]) {
    let other = (0..w.programs.len()).rev().find(|&x| x != p && w.programs[x].head_coach.is_some()).unwrap();
    for &(m, d) in days {
        let g = Game::new(on(w, m, d), p, other, Division::FBS, GameKind::Regular);
        w.college.as_mut().unwrap().games.push(g);
    }
}

fn kind(program: usize, season: i32, games: u8, coach: Option<usize>, by: By) -> Penalty {
    Penalty::Suspension { program, season, interim: None, games, coach, from: None, served: 0, by }
}

fn ruled(w: &mut World, p: usize, penalties: Vec<Penalty>) -> u32 {
    let mut c = inf::Case::new(w, Forum::Rules(Body::Ncaa), Org::Program(p), Channel::Paper);
    c.ruled = true;
    c.penalties = penalties;
    w.infractions.cases.push(c);
    w.infractions.cases.len() as u32 - 1
}

/// Each day to `d`, the head coach's team winning the games it has. The
/// days its head coach missed.
fn to(w: &mut World, p: usize, d: Date) -> Vec<Date> {
    let mut missed = Vec::new();
    while w.today < d {
        w.today = w.today.add(1);
        let today = w.today;
        crate::world::folk::backchannel::day(w, today);
        let cs = w.college.as_ref().unwrap();
        let Some(k) = cs.games.iter().position(|g| g.involves(p) && g.date == today && g.played.is_none()) else {
            continue;
        };
        if w.programs[p].sideline.is_some() {
            missed.push(today);
        }
        let out = led::kickoff(w, Level::College);
        let cs = w.college.as_mut().unwrap();
        cs.games[k].played = Some(Played::default());
        cs.results[p].wins += 1;
        led::played(w, out);
        suspension::played(w, &[p]);
    }
    missed
}

fn served(w: &World, c: u32) -> Vec<(u8, u8, By)> {
    let its = |p: &Penalty| match *p {
        Penalty::Suspension { games, served, by, .. } => Some((games, served, by)),
        _ => None,
    };
    w.infractions.cases[c as usize].penalties.iter().filter_map(its).collect()
}

#[test]
fn a_late_august_opener_counts_and_a_bye_week_does_not() {
    let mut w = season();
    let p = staffed(&w)[0];
    let hc = w.programs[p].head_coach.unwrap();
    schedule(&mut w, p, &[(8, 29), (9, 5), (9, 19), (9, 26)]);
    let y = w.dates.season;
    let c = ruled(&mut w, p, vec![kind(p, y, 3, Some(hc), By::Ruling)]);
    w.today = on(&w, 8, 10);
    let back = suspension::span(&w, &w.infractions.cases[c as usize], &w.infractions.cases[c as usize].penalties[0]);
    assert_eq!(back.unwrap().back, Some(on(&w, 9, 20)), "the day after his third game");
    let before = w.career_record(hc);
    let end = on(&w, 10, 1);
    let missed = to(&mut w, p, end);
    assert_eq!(missed, vec![on(&w, 8, 29), on(&w, 9, 5), on(&w, 9, 19)]);
    assert_eq!(served(&w, c), vec![(3, 3, By::Ruling)]);
    assert_eq!(w.programs[p].sideline, None);
    assert_eq!(led::uncredited(&w, Employer::College(p)).wins, 1, "the fourth is his");
    assert_eq!(w.career_record(hc), (before.0 + 1, before.1));
    // Out of games: nothing carries.
    suspension::season_over(&mut w, y);
    assert!(suspension::of_season(&w, y + 1).is_empty());
}

#[test]
fn a_man_who_left_sits_at_the_next_school_that_hires_him() {
    let mut w = season();
    let two = staffed(&w);
    let (p, q) = (two[0], two[1]);
    let hc = w.programs[p].head_coach.unwrap();
    let y = w.dates.season;
    let order = Penalty::ShowCause { coach: hc, years: 3, until: y + 2, head: true };
    let c = ruled(&mut w, p, vec![order, kind(p, y, 12, Some(hc), By::Ruling)]);
    // A second one, with nothing to hold him past its season.
    let short = ruled(&mut w, p, vec![kind(p, y, 1, Some(hc), By::Ruling)]);
    w.today = on(&w, 7, 1);
    crate::world::staff::leave(&mut w, hc, "fired for cause");
    assert!(suspension::of_season(&w, y).is_empty(), "his old school's next man never sits for him");
    let its = |w: &World| {
        let x = &w.infractions.cases[c as usize];
        suspension::span(w, x, &x.penalties[1]).unwrap()
    };
    assert_eq!(its(&w).waits, Some(y + 2));
    suspension::season_over(&mut w, y);
    assert!(!its(&w).over && its(&w).waits == Some(y + 2));
    let x = &w.infractions.cases[short as usize];
    assert!(matches!(x.penalties[0], Penalty::Suspension { season, .. } if season == y), "over with its season");
    // Another school takes him on with the order still running.
    let old = w.programs[q].head_coach.unwrap();
    crate::world::staff::leave(&mut w, old, "retired");
    w.year += 1;
    w.dates = crate::calendar::YearDates::new(y + 1);
    crate::world::staff::hire(&mut w, hc, Employer::College(q), Role::HeadCoach);
    let at: Vec<usize> = suspension::of_season(&w, y + 1).iter().map(|s| s.at).collect();
    assert_eq!(at, vec![q]);
    assert_eq!(its(&w).waits, None);
}

#[test]
fn a_school_s_own_games_come_off_the_ncaa_s() {
    let mut w = season();
    let p = staffed(&w)[0];
    let hc = w.programs[p].head_coach.unwrap();
    schedule(&mut w, p, &[(9, 5), (9, 12), (9, 19), (9, 26)]);
    let y = w.dates.season;
    let c = ruled(&mut w, p, vec![kind(p, y, 2, Some(hc), By::School)]);
    w.today = on(&w, 8, 25);
    let d = on(&w, 9, 20);
    assert_eq!(to(&mut w, p, d).len(), 2);
    // The NCAA says three: one is left for the next season. Two: none is.
    for (says, left) in [(3, Some(1)), (2, None)] {
        let mut w2 = served(&w, c);
        assert_eq!(w2.pop(), Some((2, 2, By::School)));
        let had = w.infractions.cases[c as usize].penalties.clone();
        let v = suspension::joined(&mut w, c, vec![kind(p, y + 1, says, Some(hc), By::Ruling)]);
        let ncaa = v.iter().find_map(|p| match *p {
            Penalty::Suspension { games, by: By::Ruling, .. } => Some(games),
            _ => None,
        });
        assert_eq!(ncaa, left);
        assert_eq!(v.len(), 1 + left.is_some() as usize);
        w.infractions.cases[c as usize].penalties = had;
    }
    // One that hasn't begun gives way to the ruling's.
    let c = ruled(&mut w, p, vec![kind(p, y + 1, 2, Some(hc), By::School)]);
    let v = suspension::joined(&mut w, c, vec![kind(p, y + 1, 3, Some(hc), By::Ruling)]);
    assert_eq!(v, vec![kind(p, y + 1, 3, Some(hc), By::Ruling)]);
}

#[test]
fn a_notice_that_charges_him_makes_some_schools_sit_him() {
    let mut w = season();
    let p = staffed(&w)[0];
    let hc = w.programs[p].head_coach.unwrap();
    schedule(&mut w, p, &[(9, 5), (9, 12), (9, 19), (9, 26), (10, 3)]);
    w.today = on(&w, 9, 14);
    let n = 200;
    let mut sat = 0;
    for _ in 0..n {
        let c = ruled(&mut w, p, Vec::new());
        suspension::charged(&mut w, c, hc, 3.6);
        match w.infractions.cases[c as usize].penalties.as_slice() {
            [] => {}
            [Penalty::Suspension { games: 2, from: Some(d), by: By::School, season, .. }] => {
                assert!(*d == w.today && *season == w.dates.season, "in season he sits the next games");
                sat += 1;
            }
            x => panic!("{x:?}"),
        }
    }
    assert!((40..=80).contains(&sat), "three schools in ten: {sat} of {n}");
    let end = on(&w, 10, 5);
    assert_eq!(to(&mut w, p, end), vec![on(&w, 9, 19), on(&w, 9, 26)]);
    // Nothing proven: what he hasn't sat is off.
    let next = w.dates.season + 1;
    let c = ruled(&mut w, p, vec![kind(p, next, 2, Some(hc), By::School)]);
    suspension::dropped(&mut w, c);
    assert!(served(&w, c).is_empty());
}

/// Staff caught scouting opponents in person: the conference sits him for
/// the regular season's last three, and the games stay on his record.
#[test]
fn a_conference_sits_a_head_coach_and_his_record_keeps_the_games() {
    let mut w = season();
    let p = staffed(&w)[0];
    let hc = w.programs[p].head_coach.unwrap();
    schedule(&mut w, p, &[(9, 5), (10, 31), (11, 7), (11, 14), (11, 21), (11, 28)]);
    let mut c = None;
    for _ in 0..60 {
        w.today = on(&w, 10, 15);
        let aide = w.programs[p].dc.unwrap();
        let mut a = inf::Act::new(&w, RuleId::OffCampusScouting, Org::Program(p), Party::Coach(aide));
        (a.willful, a.goes_on, a.head) = (true, true, Some(hc));
        let k = inf::act(&mut w, a);
        for ch in [Channel::Paper, Channel::Enforcement, Channel::Press] {
            inf::knowers::lead(&mut w, k, ch, None);
        }
        if case::sure(&w, k) < 0.5 {
            continue;
        }
        let mut x = inf::Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(p), Channel::Paper);
        x.opened = Some(w.today);
        x.steps = Some(Box::new(Steps::at(case::Stage::Investigation, w.today.add(300))));
        let id = inf::open(&mut w, x, &[k]);
        w.infractions.open = vec![id];
        c = Some(id);
        break;
    }
    let c = c.expect("three leads make it sure");
    let before = w.career_record(hc);
    let end = on(&w, 12, 1);
    assert_eq!(to(&mut w, p, end), vec![on(&w, 11, 7), on(&w, 11, 14), on(&w, 11, 21)]);
    assert_eq!(served(&w, c), vec![(3, 3, By::Conference)]);
    assert!(!w.led.iter().any(|x| x.at == Employer::College(p)), "every game is the head coach's");
    college::record_regular_season(&mut w);
    assert_eq!(w.career_record(hc), (before.0 + 5, before.1));
}

/// Under the Commission's agreement a school sits a head coach who won't
/// answer until he does, and his refusal goes to the NCAA.
#[test]
fn a_head_coach_who_refuses_the_commission_sits_until_he_answers() {
    let mut w = season();
    let p = staffed(&w)[0];
    let hc = w.programs[p].head_coach.unwrap();
    schedule(&mut w, p, &[(9, 5), (9, 12), (9, 19), (9, 26), (10, 3), (10, 10), (10, 17)]);
    w.today = on(&w, 9, 8);
    let refused = |w: &mut World| {
        let mut a = inf::Act::new(w, RuleId::UnclearedDeal, Org::Program(p), Party::Coach(hc));
        a.dollars = 100_000.0;
        let k = inf::act(w, a);
        let mut x = inf::Case::new(w, Forum::Rules(Body::Commission), Org::Program(p), Channel::Paper);
        x.steps = Some(Box::new(Steps::at(case::Stage::Investigation, w.today)));
        let c = inf::open(w, x, &[k]);
        suspension::holds_out(w, c, &[k]).then_some(c)
    };
    assert!((0..400).all(|_| refused(&mut w).is_none()), "nothing binds the school before the agreement");
    w.infractions.passed.push((Pending::CommissionAgreement, w.today));
    let c = (0..2_000).find_map(|_| refused(&mut w)).expect("one in a while refuses");
    w.infractions.open = vec![c];
    assert_eq!(served(&w, c), vec![(UNTIL_HE_ANSWERS, 0, By::School)]);
    let next = w.infractions.cases[c as usize].steps.as_ref().unwrap().next;
    let missed = to(&mut w, p, next.add(-1));
    let n = missed.len() as u8;
    assert_eq!(served(&w, c), if n > 0 || next > w.today { vec![(UNTIL_HE_ANSWERS, n, By::School)] } else { vec![] });
    w.today = next;
    case::day(&mut w);
    assert_eq!(served(&w, c), if n > 0 { vec![(n, n, By::School)] } else { vec![] }, "he answered");
    assert_eq!(w.programs[p].sideline, None, "and is back");
    let x = &w.infractions.cases[c as usize];
    assert!(x.ruled && x.penalties.contains(&Penalty::Referral), "the refusal is the NCAA's: {:?}", x.penalties);
    let ncaa = w.infractions.cases.last().unwrap();
    assert!(ncaa.forum == Forum::Rules(Body::Ncaa));
    assert!(ncaa.acts.iter().all(|&k| w.infractions.acts[k as usize].rule == RuleId::FailureToCooperate));
}

/// A file from before games were counted picks up where it was.
#[test]
fn an_older_file_s_suspension_goes_on_from_the_games_played() {
    let old = |season: i32, p: usize, i: Option<usize>, hc: usize| -> Penalty {
        let v = serde_json::json!({ "Suspension": { "program": p, "season": season, "interim": i, "games": 3, "coach": hc } });
        serde_json::from_value(v).unwrap()
    };
    let mut w = season();
    let p = staffed(&w)[0];
    let (hc, oc) = (w.programs[p].head_coach.unwrap(), w.programs[p].oc);
    schedule(&mut w, p, &[(9, 5), (9, 12), (9, 19), (9, 26)]);
    let y = w.dates.season;
    w.today = on(&w, 9, 1);
    let c = ruled(&mut w, p, Vec::new());
    let d = on(&w, 9, 8);
    to(&mut w, p, d);
    w.infractions.cases[c as usize].penalties =
        vec![old(y, p, oc, hc), old(y - 1, p, None, hc), old(y + 1, p, None, hc)];
    w.programs[p].sideline = oc;
    suspension::after_load(&mut w);
    assert_eq!(served(&w, c), vec![(3, 1, By::Ruling), (3, 3, By::Ruling), (3, 0, By::Ruling)]);
    suspension::after_load(&mut w);
    let d = on(&w, 9, 30);
    assert_eq!(to(&mut w, p, d), vec![on(&w, 9, 12), on(&w, 9, 19)]);
}
