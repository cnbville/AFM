//! Coach life lane CL7 (`world/folk/coach_life.rs`, `docs/design/coach-life.md`,
//! answer 5): AI head coaches and coordinators on your rules. Their stress
//! turns each Sunday on the job, the season, losing, the seat and home; the
//! Friday roll reads the stress they have carried; a man out on his
//! doctor's orders has a stand-in on the sideline and in the booth; the
//! doctor's warning is answered as a man of his age and makeup would; and
//! his drawn family weighs on every move to another state: the carousel's
//! offers, a new head coach's staff following him, your own offers. On the
//! tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::world::World;
use crate::world::coach::{Coach, Employer, Group, Role, Stint};
use crate::world::data::Division;
use crate::world::folk::coach_life::{self, Answer, Strain};
use crate::world::folk::you;
use crate::world::staff::moves;

/// A spring day of the seat's year, on the weekday given.
fn spring(w: &World, day: Weekday) -> Date {
    Date::ymd(w.year, 3, 10).on_or_after(day)
}

/// An FBS program that isn't yours, with a head coach and both
/// coordinators, too far from program `from` (if given) to drive to and in
/// another state.
fn other_fbs(w: &World, from: Option<usize>) -> usize {
    let at = |p: usize| moves::spot(w, Employer::College(p), w.year).expect("a campus has a place");
    let mine = w.seat.and_then(|s| s.program);
    (0..w.programs.len())
        .find(|&p| {
            let g = &w.programs[p];
            Some(p) != mine
                && g.division == Division::FBS
                && g.head_coach.is_some()
                && g.oc.is_some()
                && g.dc.is_some()
                && from.is_none_or(|q| w.programs[q].state != g.state && moves::miles(at(q), at(p)) >= moves::AWAY)
        })
        .expect("an FBS staff")
}

/// AI coaches in a college job who carry the roll: head coaches and
/// coordinators.
fn college_men(w: &World) -> Vec<usize> {
    let me = w.career.as_ref().map(|k| k.coach);
    (0..w.coaches.len())
        .filter(|&c| Some(c) != me)
        .filter(|&c| {
            w.coaches[c].job.is_some_and(|j| {
                matches!(j.employer, Employer::College(_))
                    && matches!(j.role, Role::HeadCoach | Role::OffensiveCoordinator | Role::DefensiveCoordinator)
            })
        })
        .collect()
}

/// A college coach whose household has a child of 16 or 17 at home.
fn with_teen(w: &World) -> usize {
    college_men(w)
        .into_iter()
        .find(|&c| {
            let h = coach_life::household(w, c);
            h.kids.iter().any(|&b| (16..=17).contains(&(w.year - b)) && h.at_home(b, w.year))
        })
        .expect("a coach with a junior or senior at home")
}

/// The pull's sum.
fn sum(p: &[(f64, String)]) -> f64 {
    p.iter().map(|x| x.0).sum()
}

/// Answer 5: an AI coach's stress settles on your rule (the job's weight
/// by level and role, the season, losing) and moves on your week's step:
/// a head coach carries more than his coordinator, and a week of three
/// losses adds at least your 0.06 a loss.
#[test]
fn an_ai_coachs_stress_runs_on_your_rules() {
    let mut w = seat("college");
    let q = other_fbs(&w, None);
    let (h, o) = (w.programs[q].head_coach.unwrap(), w.programs[q].oc.unwrap());
    let d = spring(&w, Weekday::Sun);
    w.today = d;
    // The season's store, no games yet.
    w.college = Some(crate::world::college::new_season(&w));
    coach_life::week(&mut w, d);
    let (sh, so) = (w.coaches[h].strain, w.coaches[o].strain);
    assert!(sh.set && so.set, "both turned");
    assert_eq!(sh.at, Some(Employer::College(q)));
    assert!(sh.stress > so.stress, "the head coach carries more: {} against {}", sh.stress, so.stress);
    // The first week settles where your rule puts a man with no games yet:
    // never under it (only his seat adds), out of season in the spring.
    let floor = you::settles(&w, w.coaches[o].job.unwrap(), false, (0, 0), 0.0, false, false);
    assert!(so.stress >= floor - 1e-6, "{} under your rule's {floor}", so.stress);
    // Three losses in a week.
    let r = &mut w.college.as_mut().unwrap().results[q];
    (r.wins, r.losses) = (0, 3);
    let d2 = d.add(7);
    w.today = d2;
    coach_life::week(&mut w, d2);
    let after = w.coaches[h].strain;
    assert!(after.stress - sh.stress >= 0.18 - 1e-6, "three losses: {} to {}", sh.stress, after.stress);
    assert_eq!(after.seen, (0, 3));
    // His first turn at a new team reads its record as where his results
    // start, not as results.
    let p2 = other_fbs(&w, Some(w.programs[q].state));
    w.coaches[h].job.as_mut().unwrap().employer = Employer::College(p2);
    let d3 = d2.add(7);
    w.today = d3;
    let before = w.coaches[h].strain.stress;
    coach_life::week(&mut w, d3);
    let s = w.coaches[h].strain;
    assert_eq!(s.at, Some(Employer::College(p2)));
    assert!(s.stress <= before + 1e-6, "no phantom losses from the new team's record");
}

/// The stress he has carried is your rule's: the last twelve weeks'
/// readings and today's, averaged.
#[test]
fn the_stress_he_carries_is_the_last_weeks_and_today() {
    let mut s = Strain { set: true, ..Default::default() };
    for k in 0..20 {
        s.stress = k as f32 / 20.0;
        s.keep();
    }
    assert_eq!((s.filled as usize, s.next), (you::BUILT_WEEKS, 20 % you::BUILT_WEEKS as u8));
    let kept: f32 = (8..20).map(|k| k as f32 / 20.0).sum();
    let want = (kept + 0.95) / 13.0;
    assert!((s.carried() - want).abs() < 0.005, "{} against {want}", s.carried());
}

/// Out on his doctor's orders, an AI coach has a stand-in: the college's
/// interim pick runs the games, an NFL club's better-regarded coordinator,
/// and a coordinator's side is called by his head coach. The interim is
/// never a man out himself, and he is back on his day.
#[test]
fn an_ai_coach_out_has_a_stand_in() {
    let mut w = seat("college");
    let q = other_fbs(&w, None);
    let (h, o, dc) = (w.programs[q].head_coach.unwrap(), w.programs[q].oc.unwrap(), w.programs[q].dc.unwrap());
    // A head coach who calls neither side himself.
    w.coaches[h].calls = Default::default();
    let d = spring(&w, Weekday::Mon);
    w.today = d;
    assert_eq!(you::head_for(&w, Employer::College(q), Some(h)), Some(h));
    w.folk.life.out.push((h as u32, d.add(30)));
    assert!(you::away(&w, h) && coach_life::back_on(&w, h) == Some(d.add(30)));
    let stand = crate::world::staff::interim(&w, q);
    assert!(stand.is_some_and(|s| s != h), "a coordinator stands in");
    assert_eq!(you::head_for(&w, Employer::College(q), Some(h)), stand, "he runs the games");
    // The interim's own pick out too: the next man.
    let first = stand.unwrap();
    w.folk.life.out.push((first as u32, d.add(30)));
    assert_ne!(crate::world::staff::interim(&w, q), Some(first), "never a man who is out");
    // A coordinator out: his head coach calls his side.
    w.folk.life.out.clear();
    w.folk.life.out.push((o as u32, d.add(10)));
    assert_eq!(crate::world::season::play_caller(&w, Some(o), Some(h), true), Some(h));
    assert_eq!(crate::world::season::play_caller(&w, Some(dc), Some(h), false), Some(dc), "the other side is his");
    // Back on the day: the daily step lets him go.
    let back = d.add(10);
    w.today = back;
    crate::world::folk::life::day(&mut w, back);
    assert!(!you::away(&w, o) && w.folk.life.out.is_empty());
    // An NFL club's head coach out: a coordinator has the games.
    let t = (0..w.nfl.len()).find(|&t| w.nfl[t].head_coach.is_some() && w.nfl[t].oc.is_some()).unwrap();
    let hc = w.nfl[t].head_coach.unwrap();
    w.folk.life.out.push((hc as u32, back.add(20)));
    let coord = crate::world::folk::takeover::nfl_coordinator(&w, t);
    assert!(coord.is_some_and(|c| c != hc));
    assert_eq!(w.nfl_head(t), coord);
}

/// The doctor's warning: stepping down likelier with age and with people
/// at home, less with ambition; your rule's sizes at 50.
#[test]
fn the_doctors_warning_is_answered_as_a_man_would() {
    let share = |age, ambition, home, a: Answer| {
        (0..2000).filter(|&k| coach_life::answer(age, ambition, home, (k as f64 + 0.5) / 2000.0) == a).count() as f64
            / 2000.0
    };
    let down = |age, ambition, home| share(age, ambition, home, Answer::StepDown);
    assert!(down(64, 10.0, true) > down(44, 10.0, true), "age");
    assert!(down(55, 10.0, true) > down(55, 10.0, false), "the people at home");
    assert!(down(55, 18.0, true) < down(55, 4.0, true), "ambition");
    assert!((down(50, 10.0, true) - (coach_life::STEP_BASE + coach_life::STEP_HOME)).abs() < 0.002);
    let rest = share(50, 10.0, true, Answer::Rest);
    let want = (1.0 - coach_life::STEP_BASE - coach_life::STEP_HOME) * coach_life::REST_SHARE;
    assert!((rest - want).abs() < 0.002, "{rest} against {want}");
    assert!(share(50, 10.0, true, Answer::CoachOn) > 0.25, "some coach on");
}

/// A day on which coach `c`'s warning gets answer `a`, in the spring.
fn day_for(w: &World, c: usize, a: Answer) -> Date {
    let home = coach_life::household(w, c).lives_with(w.year);
    let co = &w.coaches[c];
    let d0 = spring(w, Weekday::Fri);
    (0..400)
        .map(|k| d0.add(k))
        .find(|d| {
            let u = crate::world::folk::roll(w, 0xC0A4 ^ d.0 as u64, c as u64);
            coach_life::answer(co.age, co.personality.ambition, home, u) == a
        })
        .expect("a day for each answer")
}

/// Each answer does what it says: stepping down empties the seat (a search
/// opens, the news has it, a man of 60 or more retires, a younger one sits
/// out the carousel), resting takes the rest of the season (two months in
/// the spring), coaching on brings him back from the hospital and weighs on
/// him. Every answer is serious: it pushes him toward retiring.
#[test]
fn every_answer_to_the_warning_does_what_it_says() {
    for age in [64, 52] {
        let mut w = seat("college");
        w.recording = true;
        let q = other_fbs(&w, None);
        let h = w.programs[q].head_coach.unwrap();
        w.coaches[h].age = age;
        let d = day_for(&w, h, Answer::StepDown);
        w.today = d;
        coach_life::episode(&mut w, h, d, 2);
        assert!(w.coaches[h].job.is_none(), "{age}: he left the job");
        assert_ne!(w.programs[q].head_coach, Some(h));
        assert_eq!(w.coaches[h].history.last().map(|s| s.ended), Some(you::STEPPED_AWAY));
        assert!(w.head_search_open(q), "a search opens");
        assert!(w.news.iter().any(|n| n.text.contains("for health reasons")), "the news has it");
        assert_eq!(w.coaches[h].retired, age >= crate::world::staff::STEP_AWAY_RETIRES);
        assert!(coach_life::back_on(&w, h).is_none());
        if age < 60 {
            let o = crate::world::staff::Opening {
                employer: Employer::College(other_fbs(&w, None)),
                role: Role::HeadCoach,
                prestige: 0.5,
            };
            assert!(crate::world::staff::weigh_offer(&mut w, h, o).is_none(), "he sits out the carousel");
        }
    }
    // Rest: the rest of the season, two months in the spring.
    let mut w = seat("college");
    let q = other_fbs(&w, None);
    let h = w.programs[q].head_coach.unwrap();
    let d = day_for(&w, h, Answer::Rest);
    w.today = d;
    coach_life::episode(&mut w, h, d, 2);
    assert_eq!(w.coaches[h].job.map(|j| j.employer), Some(Employer::College(q)));
    assert_eq!(coach_life::back_on(&w, h), Some(d.add(56)));
    assert!(crate::world::folk::life::on_leave(&w, h).is_some());
    assert_eq!(crate::world::folk::life::retire_push(&w, h), 0.6, "serious");
    // Coach on: out of the hospital in five days, carrying more.
    let mut w = seat("college");
    let q = other_fbs(&w, None);
    let h = w.programs[q].head_coach.unwrap();
    let d = day_for(&w, h, Answer::CoachOn);
    w.today = d;
    let before = w.coaches[h].strain.stress;
    coach_life::episode(&mut w, h, d, 2);
    assert_eq!(coach_life::back_on(&w, h), Some(d.add(coach_life::HOSPITAL_DAYS)));
    assert!(w.coaches[h].strain.stress > before);
    assert_eq!(crate::world::folk::life::retire_push(&w, h), 0.6, "serious");
}

/// Topic 13's roll on your rules: over a year of Fridays, about as many
/// episodes as the men's risks add up to (age, the stress the job carries,
/// temper), none of them yours.
#[test]
fn the_roll_runs_at_the_rate_your_rules_give() {
    let mut w = seat("college");
    let me = w.career.as_ref().map(|k| k.coach);
    let men: Vec<usize> = (0..w.coaches.len())
        .filter(|&c| Some(c) != me)
        .filter(|&c| {
            w.coaches[c].job.is_some_and(|j| {
                matches!(j.role, Role::HeadCoach | Role::OffensiveCoordinator | Role::DefensiveCoordinator)
            })
        })
        .collect();
    let want: f64 = men
        .iter()
        .map(|&c| {
            let co = &w.coaches[c];
            let j = co.job.unwrap();
            let carried = (you::job_weight(&w, j.employer) * you::role_share(j.role)) as f64;
            you::health_risk(co.age as f64, carried) + 0.002 * (co.personality.temper - 10.0).max(0.0) / 10.0
        })
        .sum();
    let had = w.folk.life.health.len();
    let f0 = spring(&w, Weekday::Fri);
    for k in 0..52 {
        let f = f0.add(7 * k);
        w.today = f;
        coach_life::health_week(&mut w, f);
    }
    let got = (w.folk.life.health.len() - had) as f64;
    eprintln!("{} men: {got} episodes in a year, {want:.1} expected", men.len());
    assert!(got >= 0.5 * want - 4.0 && got <= 1.6 * want + 4.0, "{got} episodes against {want:.1}");
    assert!(w.folk.life.health.iter().all(|e| Some(e.coach) != me), "never yours");
}

/// His household: his drawn family and the moves his stints made, on your
/// household's rules (a move costs 0.2, 0.15 more with a teenager at home;
/// each year in one place gives 0.06 back).
#[test]
fn his_household_remembers_his_moves() {
    let mut w = seat("college");
    let c = with_teen(&w);
    let y = w.year;
    let j = w.coaches[c].job.unwrap();
    let Employer::College(now) = j.employer else { unreachable!() };
    let here = w.programs[now].state;
    let a = other_fbs(&w, Some(now));
    // He came from another state a year ago, after two seasons there.
    w.coaches[c].home_state = Some(w.programs[a].state);
    w.coaches[c].history = vec![Stint {
        employer: Employer::College(a),
        role: Role::PositionCoach(Group::DB),
        from: y - 3,
        to: y - 1,
        wins: 0,
        losses: 0,
        titles: 0,
        ended: "left for another job",
    }];
    w.coaches[c].job.as_mut().unwrap().since = y - 1;
    let h = coach_life::household(&w, c);
    assert_eq!((h.state, h.since, h.moves), (Some(here), y - 1, 1));
    let teen_then = h.kids.iter().any(|&b| (14..=17).contains(&(y - 1 - b)));
    let want = 0.62 + 0.12 - 0.2 - if teen_then { 0.15 } else { 0.0 } + 0.06;
    assert!((h.mood - want).abs() < 1e-4, "{} against {want}", h.mood);
    // A move now: the teenager, and (married) a household not settled.
    let to = Employer::College(other_fbs(&w, Some(now)));
    let pull = coach_life::family_pull(&w, c, to);
    assert!(pull.iter().any(|p| p.0 == -coach_life::TEEN_LAST && p.1.contains("in high school")), "{pull:?}");
    if h.married && h.mood < coach_life::UNSETTLED_MOOD {
        assert!(pull.iter().any(|p| p.0 == -coach_life::UNSETTLED));
    }
    assert!(sum(&pull) < 0.0);
}

/// His family weighs only on a move: none for a job he can drive to, none for
/// another league's club (the family stays home), none out of work; a
/// wife six years in the state has built a life there.
#[test]
fn his_family_weighs_only_on_a_move() {
    let mut w = seat("college");
    let c = with_teen(&w);
    let Employer::College(now) = w.coaches[c].job.unwrap().employer else { unreachable!() };
    // The miles decide, not the state line: a job across town or across the
    // river moves nobody, one across Texas moves them all.
    let p = other_fbs(&w, Some(now));
    let was =
        (now, w.programs[now].state, w.programs[now].city.clone(), w.programs[p].state, w.programs[p].city.clone());
    let put = |w: &mut World, q: usize, code: &str, city: &str| {
        w.programs[q].state = crate::world::geo::state_index(code).unwrap();
        w.programs[q].city = city.into();
    };
    w.coaches[c].history.clear();
    let mut pull_at = |a: (&str, &str), b: (&str, &str)| {
        put(&mut w, now, a.0, a.1);
        put(&mut w, p, b.0, b.1);
        sum(&coach_life::family_pull(&w, c, Employer::College(p)))
    };
    assert_eq!(pull_at(("TX", "Houston"), ("TX", "Katy")), 0.0, "across town");
    assert_eq!(pull_at(("MO", "Kansas City"), ("KS", "Overland Park")), 0.0, "across the state line");
    let far = pull_at(("TX", "Houston"), ("TX", "El Paso"));
    assert!(far <= -coach_life::TEEN_LAST, "across Texas: {far}");
    let half = pull_at(("TX", "Dallas"), ("TX", "Hillsboro"));
    assert!(half < 0.0 && half > far, "a long drive is in between: {half}");
    (w.programs[now].state, w.programs[now].city) = (was.1, was.2);
    (w.programs[p].state, w.programs[p].city) = (was.3, was.4);
    assert!(coach_life::family_pull(&w, c, Employer::Other(0)).is_empty(), "another league");
    w.coaches[c].history.clear();
    w.coaches[c].job.as_mut().unwrap().since = w.year - 6;
    let away = Employer::College(other_fbs(&w, Some(now)));
    let pull = coach_life::family_pull(&w, c, away);
    if coach_life::household(&w, c).married {
        assert!(pull.iter().any(|p| p.0 == -coach_life::ROOTED && p.1.starts_with("his wife has built a life in")));
    }
    w.coaches[c].job = None;
    assert!(coach_life::family_pull(&w, c, away).is_empty(), "out of work, he wants a job");
}

/// Your offer hears his family too, at the size your offers weigh money.
#[test]
fn your_offer_hears_his_family() {
    let w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let c = college_men(&w)
        .into_iter()
        .find(|&c| {
            let h = coach_life::household(&w, c);
            let Some(Employer::College(p)) = w.coaches[c].job.map(|j| j.employer) else { return false };
            p != mine
                && moves::uproots(&w, c, Employer::College(mine)) >= 1.0
                && h.kids.iter().any(|&b| (16..=17).contains(&(w.year - b)) && h.at_home(b, w.year))
        })
        .expect("a coach too far to drive with a teenager at home");
    let t = crate::world::folk::hiring::Terms { salary: 400_000.0, years: 3, promises: 0, clauses: Vec::new() };
    let g = w.coaches[c].came_up;
    let k = crate::world::folk::hiring::weigh(&w, c, Role::PositionCoach(g), &t, 300_000.0);
    let teen = k.parts.iter().find(|p| p.1.contains("in high school")).expect("his teenager is in the weighing");
    assert!((teen.0 + crate::world::folk::hiring::FAMILY_SCALE * coach_life::TEEN_LAST).abs() < 1e-9);
}

/// The stress store loads from a file written before it (unset), is
/// written only once set, and round trips.
#[test]
fn the_strain_saves_and_loads() {
    let mut w = seat("college");
    let q = other_fbs(&w, None);
    let h = w.programs[q].head_coach.unwrap();
    let d = spring(&w, Weekday::Sun);
    w.today = d;
    coach_life::week(&mut w, d);
    let bytes = rmp_serde::to_vec_named(&w.coaches[h]).unwrap();
    let back: Coach = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.strain, w.coaches[h].strain);
    let u = (0..w.coaches.len()).find(|&c| w.coaches[c].work.is_some() && !w.coaches[c].strain.set).unwrap();
    let bytes = rmp_serde::to_vec_named(&w.coaches[u]).unwrap();
    assert!(!bytes.windows(6).any(|x| x == b"strain"), "an unset store isn't written");
    let back: Coach = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.strain, Strain::default());
}

/// What families weigh across the world's college staffs against a move
/// to another state (a measure for the spec, with loose bounds): most men
/// carry something, and the average is a few hundredths of a point.
#[test]
fn the_family_pull_across_the_staffs() {
    let w = seat("college");
    let men = college_men(&w);
    let mut total = 0.0;
    let (mut any, mut teen) = (0, 0);
    for &c in &men {
        let Some(Employer::College(p)) = w.coaches[c].job.map(|j| j.employer) else { continue };
        let to = Employer::College(other_fbs(&w, Some(p)));
        let pull = coach_life::family_pull(&w, c, to);
        total += sum(&pull);
        any += usize::from(!pull.is_empty());
        teen += usize::from(pull.iter().any(|x| x.1.contains("high school")));
    }
    let n = men.len().max(1) as f64;
    let mean = total / n;
    eprintln!(
        "{} men: mean pull {mean:.4}, {:.0}% with any, {:.0}% with a child in or starting high school",
        men.len(),
        100.0 * any as f64 / n,
        100.0 * teen as f64 / n
    );
    assert!((-0.03..=-0.001).contains(&mean), "mean {mean}");
}

/// The offer bar is a smooth fall, not a cliff (the offer bar lane): half
/// at the bar, a lean either side of it, nothing for a clear step down, and
/// a small part near the bar moves the chance a little, never a whole one.
#[test]
fn offer_bar_is_a_smooth_fall() {
    use crate::world::staff::{OFFER_BAR, over_bar};
    assert!((over_bar(OFFER_BAR, OFFER_BAR) - 0.5).abs() < 1e-6);
    assert!((0.04..0.10).contains(&over_bar(0.0, OFFER_BAR)), "a pull of 0: {}", over_bar(0.0, OFFER_BAR));
    assert!(over_bar(-0.17, OFFER_BAR) < 1e-6, "the median step down");
    assert!(over_bar(0.07, OFFER_BAR) > 0.95);
    let mut last = 0.0;
    for k in -200..=200 {
        let x = k as f64 * 0.001;
        let y = over_bar(x, OFFER_BAR);
        assert!(y >= last, "it only rises");
        // A family part of 0.008 moves the fall by at most about a sixth.
        assert!(over_bar(x + 0.008, OFFER_BAR) - y < 0.17, "no cliff at {x}");
        last = y;
    }
}
