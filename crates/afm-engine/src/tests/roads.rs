//! Resigning, retiring and the roads out of a job (coaching careers gap 6,
//! `staff::roads`).

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::{Coach, Contract, Employer, Post, Road, Role};
use crate::world::front_office::market;
use crate::world::staff::roads::{self, Choice, Moment};
use crate::world::staff::{Scope, carousel, deals, leave};

fn me(w: &World) -> usize {
    market::me(w).unwrap()
}

/// You resign from a college head job: the job opens and is searched, your
/// record says you resigned, nothing puts you back on its sideline, and the
/// school doesn't call you again for it.
#[test]
fn you_resign_and_the_job_opens() {
    let mut w = seat("college");
    let c = me(&w);
    let job = w.coaches[c].job.unwrap();
    let Employer::College(p) = job.employer else { panic!("a college seat") };
    assert_eq!(roads::moment(&w, crate::world::folk::Team::College(p)), Moment::Offseason);
    let standing = w.coaches[c].reputation;
    let said = roads::resign(&mut w).unwrap();
    assert!(said.starts_with("You resigned at"), "{said}");
    assert!(w.coaches[c].job.is_none() && w.programs[p].head_coach != Some(c));
    assert_ne!(w.programs[p].sideline, Some(c));
    assert_eq!(w.coaches[c].history.last().unwrap().ended, roads::RESIGNED);
    assert_eq!(w.coaches[c].reputation, standing, "nothing to pay before the season");
    let searched = crate::world::staff::searches(&w);
    assert!(searched.iter().any(|s| s.0 == job.employer && s.1 == Role::HeadCoach));
    assert!(!market::candidate(&w, job.employer, Role::HeadCoach), "you turned that job down yourself");
    let r = w.career.as_ref().unwrap().desk.reveals.last().unwrap();
    assert!(r.kind == "fired" && r.name.starts_with("You resigned at") && r.quiet);
    assert!(roads::resign(&mut w).is_err(), "no job to resign from");
}

/// Your college deal follows you out the door: the cost you see before you
/// resign is the one that stands after it.
#[test]
fn your_deal_still_costs_your_next_team_after_you_resign() {
    let mut w = seat("college");
    let c = me(&w);
    let through = w.year + 3;
    w.coaches[c].contract = Some(Contract { exit_share: 0.12, ..Contract::new(through, 5.0e6, 0.7) });
    let before = deals::leaving(&w, c).unwrap();
    let said = deals::exit_words(&w, &before);
    assert!(said.contains("your new team pays") && said.contains("million today"), "{said}");
    roads::resign(&mut w).unwrap();
    assert_eq!(deals::exit_words(&w, deals::standing_exit(&w, c).unwrap()), said);
}

/// Leaving with games left costs your standing and your name, takes the
/// season's games with you, and leaves an interim who never is you.
#[test]
fn leaving_in_season_costs_your_name() {
    let mut w = seat("college");
    // Who led each game is kept once the world plays its days (`world::led`).
    w.recording = true;
    let c = me(&w);
    let Employer::College(p) = w.coaches[c].job.unwrap().employer else { panic!("a college seat") };
    // Mid-October, three wins and four losses in: the results are set by
    // hand, since a world this small has no teams to play them.
    let mut cs = crate::world::college::new_season(&w);
    cs.started = true;
    cs.results[p].wins = 3;
    cs.results[p].losses = 4;
    cs.results[p].expected = 3.5;
    w.college = Some(cs);
    w.today = w.dates.fall_camp.add(75);
    assert_eq!(roads::moment(&w, crate::world::folk::Team::College(p)), Moment::Season);
    let t = w.college.as_ref().unwrap().results[p].clone();
    let (name, before) = (w.coaches[c].name_value(), w.coaches[c].wins);
    let mut stays = w.coaches[c].clone();
    roads::resign(&mut w).unwrap();
    let last = w.coaches[c].history.last().unwrap();
    assert_eq!(last.wins, before + t.wins, "the season's games are yours");
    let side = w.programs[p].sideline.expect("an interim");
    assert_ne!(side, c);
    assert_eq!(w.programs[p].fired_interim.map(|f| f.coach), Some(side), "judged on his own games");
    // The same day without the season's cost: only the record moves him.
    let shown = {
        let seen = crate::world::staff::employer_seen(&w, Employer::College(p));
        stays.season_reputation(t.vs_expectation(), 0.0, true, seen);
        stays.reputation
    };
    assert!(w.coaches[c].reputation < shown, "{} against {shown}", w.coaches[c].reputation);
    assert!(name.is_finite() && w.coaches[c].name_value() >= 1.0);
}

/// Retiring ends the calls until you come back, from a job or without one,
/// and the Halls read you as a coach whose days are done.
#[test]
fn you_retire_and_can_come_back() {
    let mut w = seat("college");
    let c = me(&w);
    roads::retire(&mut w).unwrap();
    assert!(!w.coaches[c].retired, "the world keeps you whole");
    assert!(w.coaches[c].done() && roads::sitting_out(&w, c));
    assert_eq!(roads::words(&w, c).as_deref(), Some("Retired"));
    assert_eq!(w.career.as_ref().unwrap().desk.reveals.last().unwrap().kind, "retired");
    assert!(roads::retire(&mut w).is_err());
    let open = market::openings(&w);
    assert!(open.iter().all(|o| !market::candidate(&w, o.employer, o.role)));
    if let Some(o) = open.first() {
        assert!(market::apply(&mut w, o.employer, o.role).is_err());
    }
    // A year on, nobody has called and nothing has ended it for you.
    for _ in 0..40 {
        w.advance_day();
    }
    assert!(w.coaches[c].done() && w.career.as_ref().unwrap().market.offers.is_empty());
    roads::choose(&mut w, Choice::Look).unwrap();
    assert!(!w.coaches[c].done() && !roads::sitting_out(&w, c));
}

/// Each road out of work: television by your name, a year out that ends on
/// its own day, an analyst post whose head coach comes to know you; and a
/// save keeps the road.
#[test]
fn every_road_out_of_work() {
    let mut w = seat("college");
    let c = me(&w);
    assert!(roads::choose(&mut w, Choice::YearOut).is_err(), "you have a job");
    roads::resign(&mut w).unwrap();
    // Television: he still takes calls.
    w.coaches[c].renown = 13.0;
    roads::choose(&mut w, Choice::Television).unwrap();
    assert_eq!(roads::words(&w, c).as_deref(), Some("On national television"));
    assert!(roads::on_air(&w, c) && !roads::sitting_out(&w, c));
    roads::fade(&mut w, c);
    assert_eq!(w.coaches[c].renown, 13.0, "a national desk keeps your name");
    roads::choose(&mut w, Choice::Look).unwrap();
    roads::fade(&mut w, c);
    assert!(w.coaches[c].renown < 13.0, "out of sight it fades");
    // An analyst post.
    let posts = roads::analyst_posts(&w);
    let Some(post) = posts.first().cloned() else { panic!("somebody has a post for you") };
    roads::choose(&mut w, Choice::Analyst(post.program)).unwrap();
    let j = w.coaches[c].junior_now().unwrap();
    assert_eq!((j.employer, j.post), (Employer::College(post.program), Post::Analyst));
    assert!(roads::of(&w, c).is_none(), "one road at a time");
    let hc = w.programs[post.program].head_coach.unwrap();
    // The head coach gets to know you by the month, not the day you start.
    let known = |w: &World| market::known_by(w, hc).unwrap_or(0.0);
    let before = known(&w);
    while w.today.day() != 1 {
        w.today = w.today.add(1);
    }
    roads::day(&mut w);
    let month = known(&w);
    assert!(before < month && month < 0.2 + before, "{before} to {month}");
    w.today = w.today.add(1);
    roads::day(&mut w);
    assert_eq!(known(&w), month);
    // A year out: no calls until its day, then the inbox says so.
    roads::choose(&mut w, Choice::YearOut).unwrap();
    assert!(w.coaches[c].junior_now().is_none());
    assert!(roads::sitting_out(&w, c));
    let bytes = rmp_serde::to_vec_named(&w.coaches[c]).unwrap();
    let back: Coach = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.away, w.coaches[c].away);
    let ends = roads::back_on(&w);
    w.today = ends.add(-1);
    roads::day(&mut w);
    assert!(roads::sitting_out(&w, c));
    w.today = ends;
    roads::day(&mut w);
    assert!(roads::of(&w, c).is_none());
    assert!(w.career.as_ref().unwrap().market.log.last().unwrap().1.contains("year out is over"));
}

/// A file from before the roads loads with none, and a coach on none is
/// written as he always was.
#[test]
fn a_coach_on_no_road_keeps_the_old_file_shape() {
    let w = seat("college");
    let c = w.coaches[me(&w)].clone();
    assert!(c.away.is_none());
    let bytes = rmp_serde::to_vec_named(&c).unwrap();
    assert!(!bytes.windows(4).any(|x| x == b"away"));
    let back: Coach = crate::save::from_bytes(&bytes).unwrap();
    assert!(back.away.is_none());
}

/// AI head coaches fired by FBS programs and NFL clubs: about a third take
/// the next season off as the real ones do, an older man and a power
/// program's man more often, and no search calls one who has.
#[test]
fn fired_ai_head_coaches_take_the_season_off() {
    let mut w = seat("college");
    let you = me(&w);
    let heads: Vec<(usize, Employer)> = w
        .coaches
        .iter()
        .filter(|c| c.id != you)
        .filter_map(|c| c.job.filter(|j| j.role == Role::HeadCoach).map(|j| (c.id, j.employer)))
        .filter(|x| roads::out_chance(&w, x.0, x.1).is_some())
        .collect();
    assert!(heads.len() > 100, "{}", heads.len());
    let mean = |w: &World, f: &dyn Fn(Employer) -> bool| {
        let v: Vec<f64> = heads.iter().filter(|x| f(x.1)).map(|x| roads::out_chance(w, x.0, x.1).unwrap()).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    let power = |e: Employer| matches!(e, Employer::College(p) if w.programs[p].power_conference(w.year));
    let five = |e: Employer| matches!(e, Employer::College(p) if !w.programs[p].power_conference(w.year));
    assert!(mean(&w, &power) > mean(&w, &five) + 0.1);
    let ages: Vec<u32> = heads.iter().map(|x| w.coaches[x.0].age).collect();
    let at = |w: &mut World, age: u32| {
        heads.iter().for_each(|x| w.coaches[x.0].age = age);
        mean(w, &|_| true)
    };
    assert!(at(&mut w, 40) + 0.15 < at(&mut w, 62));
    for (x, age) in heads.iter().zip(ages) {
        w.coaches[x.0].age = age;
    }
    // Every third of them fired today: some sit out, and those are nobody's
    // candidate this cycle.
    let mut out = Vec::new();
    for &(c, _) in heads.iter().step_by(3) {
        leave(&mut w, c, "fired");
        if w.coaches[c].away.is_some() {
            assert!(roads::sitting_out(&w, c));
            out.push(c);
        }
    }
    let share = out.len() as f64 / heads.iter().step_by(3).count() as f64;
    assert!((0.2..0.55).contains(&share), "{share:.2}");
    let cycle = crate::world::staff::cycle_year(&w);
    let more = out.iter().filter(|&&c| w.coaches[c].away.unwrap().back > cycle + 1).count();
    assert!(more > 0 && more < out.len(), "some stay out longer than a season: {more} of {}", out.len());
    carousel(&mut w, Scope::College);
    assert!(out.iter().all(|&c| w.coaches[c].job.is_none()), "nobody hires a man taking the year off");
}

/// A high school head coach who resigns still teaches at the school.
#[test]
fn a_high_school_coach_who_resigns_still_teaches() {
    let mut w = seat("hs");
    let c = me(&w);
    let Employer::HighSchool(s) = w.coaches[c].job.unwrap().employer else { panic!("a high school seat") };
    roads::resign(&mut w).unwrap();
    assert_eq!(w.career.as_ref().unwrap().market.teaching_at, Some(s));
    assert!(w.high_schools[s].coach.is_some_and(|x| x != c), "the school has its next coach");
    assert!(!matches!(roads::of(&w, c).map(|a| a.road), Some(Road::Retired)));
}
