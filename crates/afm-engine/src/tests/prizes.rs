//! Coaches' awards in college and high school and the player awards below
//! the FBS (`world/prizes.rs`): who wins, on which day, and what it does
//! for him.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::positions::Position;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::prizes::{self, Prize, Who};
use crate::world::records::BookLine;
use crate::world::{World, college, hs_year};

/// A college season played, every team between 4-8 and 8-4, nothing on
/// record for the season before.
fn season() -> World {
    let mut w = seat("college");
    w.recording = true;
    let mut cs = college::new_season(&w);
    cs.started = true;
    cs.on_engine = true;
    for (p, r) in cs.results.iter_mut().enumerate() {
        r.wins = 4 + (p % 5) as u32;
        r.losses = 12 - r.wins;
        r.conf_wins = r.wins * 2 / 3;
        r.conf_losses = 8 - r.conf_wins;
    }
    w.college = Some(cs);
    w
}

fn result(w: &mut World, p: usize, wins: u32) {
    let r = &mut w.college.as_mut().unwrap().results[p];
    (r.wins, r.losses) = (wins, 12 - wins);
    (r.conf_wins, r.conf_losses) = if wins >= 8 { (8, 0) } else { (0, 8) };
}

/// A division's programs with a head coach.
fn teams(w: &World, d: Division) -> Vec<usize> {
    w.programs.iter().filter(|p| p.division == d && p.head_coach.is_some()).map(|p| p.id).collect()
}

/// Plays November to mid-February's noons.
fn winter(w: &mut World) {
    let y = w.dates.clone();
    let mut d = Date::ymd(y.season, 11, 1);
    while d < Date::ymd(y.season + 1, 2, 20) {
        w.today = d;
        prizes::day(w, d, &y);
        d = d.add(1);
    }
}

fn won(w: &World, p: Prize) -> Vec<&prizes::Won> {
    w.prizes.won.iter().filter(|x| x.prize == p).collect()
}

#[test]
fn every_level_names_its_coach_of_the_year_on_the_real_days() {
    let mut w = season();
    winter(&mut w);
    let y = w.dates.clone();
    let second = Date::nth_weekday(y.season, 12, Weekday::Sat, 2);
    let day = |p: Prize| won(&w, p).iter().map(|x| x.day).collect::<Vec<_>>();
    assert_eq!(day(Prize::ApCoach), [second.add(3)]);
    assert_eq!(day(Prize::AfcaCoach), vec![second.add(2); 5], "one a four-year division");
    assert_eq!(day(Prize::EddieRobinson), [second.add(-9)]);
    assert_eq!(day(Prize::JucoCoach).len(), 1);
    assert_eq!(day(Prize::AfcaAssistant).len(), 5);
    // The 2025 Broyles Award came out on Thursday, 12 February 2026.
    assert_eq!(day(Prize::Broyles), [Date::nth_weekday(y.season + 1, 2, Weekday::Thu, 2)]);
    // Every league of four teams or more has one, and he led a team in it.
    let mut leagues = std::collections::BTreeMap::<(Division, &str), usize>::new();
    for p in w.programs.iter().filter(|p| p.conference != "Independent" && p.head_coach.is_some()) {
        *leagues.entry((p.division, &p.conference)).or_default() += 1;
    }
    let voted = won(&w, Prize::LeagueCoach);
    assert_eq!(voted.len(), leagues.values().filter(|n| **n >= 4).count());
    for x in voted {
        let (Who::Coach(c), Employer::College(p)) = (x.who, x.at) else { panic!("{x:?}") };
        assert_eq!(w.programs[p].head_coach, Some(c as usize));
        assert_eq!(x.name, w.coaches[c as usize].name);
        assert!(prizes::words(&w, x).ends_with("Coach of the Year"));
    }
}

/// The Broyles winner is an assistant, and nobody's head coach.
#[test]
fn assistants_awards_go_to_assistants() {
    let mut w = season();
    winter(&mut w);
    for x in won(&w, Prize::Broyles).into_iter().chain(won(&w, Prize::AfcaAssistant)) {
        let Who::Coach(c) = x.who else { panic!() };
        assert!(!matches!(w.coaches[c as usize].job.unwrap().role, Role::HeadCoach), "{x:?}");
    }
    // Each school puts up one man.
    let named_on = Date::nth_weekday(w.dates.season, 12, Weekday::Sat, 2).add(-4);
    let said = w.calendar.on(named_on).iter().find(|e| e.text.starts_with("Broyles Award finalists")).unwrap();
    let schools: std::collections::BTreeSet<_> = w.programs.iter().map(|p| w.program_name(p.id)).collect();
    let named = schools.iter().filter(|s| said.text.contains(&format!("({s})"))).count();
    assert_eq!(named, said.text.matches('(').count().min(5), "{}", said.text);
}

/// The vote reads the season: the one coach at 12-0 in a division where
/// every other team is 5-7 wins the FCS's far more often than any of them
/// (a chance draw would give him one vote in 120). Real voters don't take
/// the best case every time either (`coach_awards.py`).
#[test]
fn the_vote_follows_the_season_played() {
    let mut w = season();
    let fcs = teams(&w, Division::FCS);
    for &p in &fcs {
        result(&mut w, p, 5);
    }
    let best = fcs[fcs.len() / 2];
    result(&mut w, best, 12);
    let mut hits = std::collections::BTreeMap::<usize, u32>::new();
    let base = w.options.seed;
    for k in 0..20 {
        w.options.seed = base + k * 7919;
        w.prizes = Default::default();
        winter(&mut w);
        let Employer::College(p) = won(&w, Prize::EddieRobinson)[0].at else { panic!() };
        *hits.entry(p).or_default() += 1;
    }
    let his = hits.remove(&best).unwrap_or(0);
    assert!(his >= 6 && hits.values().all(|n| *n <= 2), "{his} of 20, then {hits:?}");
}

/// The national votes come after December's hires: a school's new man
/// doesn't win for the season the man before him led.
#[test]
fn a_december_hire_wins_nothing_for_the_season_before_him() {
    let mut w = season();
    let fbs = teams(&w, Division::FBS);
    for &p in &fbs {
        result(&mut w, p, 1);
    }
    let (best, other) = (fbs[1], fbs[2]);
    result(&mut w, best, 12);
    let old = w.programs[best].head_coach.unwrap();
    college::record_regular_season(&mut w);
    // The hire of the week after, from a school that lost its games.
    let new = w.programs[other].head_coach.take().unwrap();
    w.programs[best].head_coach = Some(new);
    winter(&mut w);
    for p in [Prize::ApCoach, Prize::AfcaCoach] {
        let x = won(&w, p).into_iter().find(|x| x.class == Division::FBS as u8).unwrap();
        assert_eq!((x.at, x.who), (Employer::College(best), Who::Coach(old as u32)), "{p:?}");
    }
}

/// Few real coaches win their league's vote with a losing record (one of
/// 207 since 2003).
#[test]
fn a_losing_season_seldom_wins_the_league() {
    let mut w = season();
    let base = w.options.seed;
    let (mut votes, mut losing) = (0, 0);
    for k in 0..8 {
        w.options.seed = base + k * 7919;
        w.prizes = Default::default();
        winter(&mut w);
        for x in won(&w, Prize::LeagueCoach) {
            let Employer::College(p) = x.at else { panic!() };
            let r = &w.college.as_ref().unwrap().results[p];
            votes += 1;
            losing += usize::from(r.wins < r.losses);
        }
    }
    assert!(votes > 40 && losing * 10 < votes, "{losing} of {votes}");
}

/// An award lifts a coach's standing and name; a national one more than a
/// league's, and nearly nothing for a man already at the top.
#[test]
fn an_award_lifts_his_standing() {
    let w = season();
    let p = teams(&w, Division::FBS)[0];
    let c = w.programs[p].head_coach.unwrap();
    let seen = crate::world::staff::employer_seen(&w, Employer::College(p));
    let lift = |from: f64, worth: f64| {
        let mut x = w.coaches[c].clone();
        x.reputation = from;
        x.renown = from;
        x.award_reputation(worth, 0.5, seen);
        (x.reputation - from, x.renown - from)
    };
    let (league, nation, top) = (lift(11.0, 1.0), lift(11.0, 2.0), lift(19.5, 2.0));
    assert!(league.0 > 0.5 && league.0 < 1.5 && league.1 > 0.0, "{league:?}");
    assert!(nation.0 > league.0 && nation.1 > league.1);
    assert!(top.0 < 0.3 && top.1 < 0.3, "{top:?}");
    // The winter's winner stands higher than he did before it.
    let mut w = w;
    let before: Vec<f64> = w.coaches.iter().map(|c| c.reputation).collect();
    winter(&mut w);
    let Who::Coach(ap) = won(&w, Prize::ApCoach)[0].who else { panic!() };
    assert!(w.coaches[ap as usize].reputation > before[ap as usize]);
}

/// Division II's best passer of the season wins the Harlon Hill, whatever
/// he was in camp; the trophy goes in the honors book, on its own day.
#[test]
fn a_lower_division_trophy_goes_to_the_best_season() {
    let mut w = season();
    let small: Vec<usize> = teams(&w, Division::D2).into_iter().take(8).collect();
    // Eight FBS rooms stand in for eight Division II ones.
    let rooms: Vec<Vec<usize>> =
        teams(&w, Division::FBS).iter().take(8).map(|&p| w.programs[p].roster.clone()).collect();
    let mut star = None;
    for (k, (&p, room)) in small.iter().zip(&rooms).enumerate() {
        let mut passers = 0;
        for &i in room {
            let (id, pos) = (w.people[i].player.id, w.people[i].player.position);
            w.people[i].college = Some(p);
            let mut b = BookLine { program: p, pos: Some(pos), games: 11, opp_strength: 0.0, ..Default::default() };
            match pos {
                Position::QB if passers == 0 => {
                    passers = 1;
                    let big = k == 3;
                    b.line.snaps_off = 700;
                    b.line.att = 380;
                    b.line.cmp = if big { 270 } else { 215 };
                    b.line.pass_yds = if big { 4400.0 } else { 2500.0 };
                    b.line.pass_td = if big { 48 } else { 18 };
                    b.line.int = if big { 4 } else { 11 };
                    if big {
                        star = Some(id);
                    }
                }
                Position::EDGE | Position::LB | Position::CB => {
                    b.line.snaps_def = 500;
                    b.line.tackles = 40;
                }
                _ => continue,
            }
            w.college.as_mut().unwrap().book.insert(id, b);
        }
        result(&mut w, p, if k == 3 { 10 } else { 6 });
    }
    winter(&mut w);
    let star = star.unwrap();
    let awards: Vec<&str> = w.stats.honors[&star].awards.iter().map(|a| a.1).collect();
    assert_eq!(awards, ["Harlon Hill Trophy"]);
    assert_eq!(prizes::trophy_share("Harlon Hill Trophy"), 0.25);
    assert_eq!(prizes::trophy_share("Heisman Trophy"), 1.0);
    let second = Date::nth_weekday(w.dates.season, 12, Weekday::Sat, 2);
    let said = |d: Date, what: &str| w.calendar.on(d).iter().any(|e| e.text.contains(what));
    assert!(said(second.add(-4), "Position award finalists: Harlon Hill Trophy"));
    assert!(said(second.add(6), "wins the Harlon Hill Trophy"));
    // The league's own award is his too, and stays out of the honors book.
    assert!(prizes::of_player(&w, star).any(|x| x.prize == Prize::LeagueOffense) || small.len() < 4);
}

/// A high school state names a coach of the year in each class with enough
/// schools, and the nation one of them before Christmas.
#[test]
fn high_school_coaches_win_awards_too() {
    let mut w = seat("hs");
    w.recording = true;
    // One state, one class, every school of the small world.
    let s = w.high_schools[0].state;
    for h in 0..w.high_schools.len() {
        w.high_schools[h].state = s;
        w.high_schools[h].classification = 0;
    }
    let mut hs = hs_year::new_season(&w);
    for (h, r) in hs.results.iter_mut().enumerate() {
        (r.wins, r.losses) = if h == 1 { (14, 0) } else { (5, 6) };
        r.state_title = h == 1;
    }
    w.hs_season = Some(hs);
    let y = w.dates.clone();
    prizes::state_coaches(&mut w, s, Date::ymd(y.season, 12, 15));
    let state = won(&w, Prize::StateCoach);
    assert_eq!(state.len(), 1);
    assert_eq!(state[0].at, Employer::HighSchool(1), "{state:?}");
    let words = prizes::words(&w, state[0]);
    assert!(words.ends_with("Coach of the Year") && !words.contains("  "), "{words}");
    // Four states' winners make a national field.
    let one = state[0].clone();
    for h in [2, 3, 4] {
        let c = w.high_schools[h].coach.unwrap_or(0) as u32;
        w.prizes.won.push(prizes::Won { at: Employer::HighSchool(h), who: Who::Coach(c), ..one.clone() });
    }
    winter(&mut w);
    let nation = won(&w, Prize::HsCoach);
    assert_eq!(nation.len(), 1);
    assert_eq!((nation[0].day, nation[0].at), (Date::ymd(y.season, 12, 23), Employer::HighSchool(1)));
}

/// A save from before the awards opens with an empty book, and the book
/// comes back from a file as it was.
#[test]
fn the_book_is_kept_and_an_old_save_has_none() {
    let old: prizes::PrizeBook = serde_json::from_str("{\"won\":[]}").unwrap();
    assert!(old.won.is_empty());
    let mut w = season();
    // Stop between the Broyles vote and its winner: the vote is kept.
    let y = w.dates.clone();
    let mut d = Date::ymd(y.season, 11, 1);
    while d < Date::ymd(y.season, 12, 31) {
        prizes::day(&mut w, d, &y);
        d = d.add(1);
    }
    assert!(won(&w, Prize::Broyles).is_empty());
    let text = serde_json::to_string(&w.prizes).unwrap();
    w.prizes = serde_json::from_str(&text).unwrap();
    w.college = None;
    let feb = Date::nth_weekday(y.season + 1, 2, Weekday::Thu, 2);
    prizes::day(&mut w, feb, &y);
    assert_eq!(won(&w, Prize::Broyles).len(), 1);
}
