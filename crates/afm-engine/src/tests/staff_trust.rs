//! An assistant's trust in his head coach (people gap 7, `staff/trust.rs`):
//! it counts when he weighs another job at every level, when he's asked to
//! sign for longer and when you call him to come with you, and a better
//! job still usually wins.

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::folk::persona::terms::{Give, Offer, Weighed};
use crate::world::folk::persona::{Them, office};
use crate::world::folk::{Team, coach_key, facts, hiring};
use crate::world::staff::{self, Opening, holder, trust};

const OC: Role = Role::OffensiveCoordinator;

fn set(w: &mut World, c: usize, t: f32) {
    w.folk.mine.set_trust(coach_key(c), t);
}

/// Your seat with an offensive coordinator settled in it, a typical man
/// with no other pull on him.
fn staffed(level: &str) -> (World, usize, usize) {
    let mut w = seat(level);
    let you = w.career.as_ref().unwrap().coach;
    let team = Team::seat(&w).unwrap();
    let e = team.employer();
    let c = holder(&w, e, OC).unwrap_or_else(|| {
        let c = (0..w.coaches.len())
            .find(|&c| c != you && !w.coaches[c].retired && w.coaches[c].job.is_none_or(|j| j.role == OC))
            .unwrap();
        if w.coaches[c].job.is_some() {
            staff::leave(&mut w, c, "left for another job");
        }
        staff::hire(&mut w, c, e, OC);
        c
    });
    let year = w.year;
    let co = &mut w.coaches[c];
    co.age = 42;
    co.home_state = None;
    co.personality.ambition = 10.0;
    co.personality.loyalty = 10.0;
    co.job.as_mut().unwrap().since = year - 3;
    (w, c, you)
}

/// Another job at his own level.
fn elsewhere(w: &World, c: usize, role: Role) -> Opening {
    let mine = w.coaches[c].job.unwrap().employer;
    let e = match mine {
        Employer::College(p) => {
            let d = w.programs[p].division;
            let near = |q: usize| (w.programs[q].prestige - w.programs[p].prestige).abs();
            let q = (0..w.programs.len())
                .filter(|&q| q != p && w.programs[q].division == d && w.programs[q].head_coach.is_some())
                .min_by(|&a, &b| near(a).total_cmp(&near(b)))
                .unwrap();
            Employer::College(q)
        }
        Employer::Nfl(t) => {
            let o = (0..w.nfl.len())
                .find(|&o| o != t && w.nfl[o].head_coach.is_some() && crate::world::franchise::active_in(w, o, w.year));
            Employer::Nfl(o.unwrap())
        }
        Employer::HighSchool(s) => {
            let near = |q: usize| (w.high_schools[q].prestige - w.high_schools[s].prestige).abs();
            let q = (0..w.high_schools.len())
                .filter(|&q| q != s && w.high_schools[q].coach.is_some())
                .min_by(|&a, &b| near(a).total_cmp(&near(b)))
                .unwrap();
            Employer::HighSchool(q)
        }
        Employer::Other(_) => unreachable!(),
    };
    Opening { employer: e, role, prestige: staff::employer_prestige(w, e) }
}

/// How often he says yes to `o` at trust `t` in you.
fn yes(w: &mut World, c: usize, o: Opening, t: f32) -> f64 {
    set(w, c, t);
    (0..2000).filter(|_| staff::weigh_offer(w, c, o).is_some()).count() as f64 / 2000.0
}

#[test]
fn trust_in_you_keeps_your_men_at_every_level_and_a_head_job_still_wins() {
    for level in ["college", "nfl", "hs"] {
        let (mut w, c, _) = staffed(level);
        let side = elsewhere(&w, c, OC);
        let (deep, typical, gone) = (yes(&mut w, c, side, 0.95), yes(&mut w, c, side, 0.6), yes(&mut w, c, side, 0.1));
        assert!(deep <= typical && typical < gone, "{level}: a like job {deep} {typical} {gone}");
        assert!(gone > 1.5 * deep, "{level}: {deep} against {gone}");
        let mut head = elsewhere(&w, c, Role::HeadCoach);
        // A high school head job has no first-head-job part of its own (only
        // a rung over a coordinator's), and this seat is one of the strongest
        // schools: so there his school is made a typical one and the better
        // job is the head job at the strongest.
        if let Employer::HighSchool(s) = w.coaches[c].job.unwrap().employer {
            w.high_schools[s].prestige = 0.4;
            let q = (0..w.high_schools.len())
                .filter(|&q| q != s && w.high_schools[q].coach.is_some())
                .max_by(|&a, &b| w.high_schools[a].prestige.total_cmp(&w.high_schools[b].prestige).then(b.cmp(&a)));
            let e = Employer::HighSchool(q.unwrap());
            head = Opening { employer: e, role: Role::HeadCoach, prestige: staff::employer_prestige(&w, e) };
        }
        let (deep, gone) = (yes(&mut w, c, head, 0.95), yes(&mut w, c, head, 0.1));
        assert!(deep > 0.65 * gone, "{level}: a head job {deep} against {gone}");
        assert!(deep > 0.3, "{level}: a head job is hard to turn down: {deep}");
    }
}

#[test]
fn he_says_why_he_listened_and_a_loaded_save_reads_the_same() {
    let (mut w, c, you) = staffed("college");
    let to = elsewhere(&w, c, OC).employer;
    set(&mut w, c, 0.1);
    let p = trust::pull(&w, c, to);
    assert!(p[0].0 > 0.03 && p[0].1.contains("head coach"), "{p:?}");
    assert!(trust::pull(&w, c, w.coaches[c].job.unwrap().employer).is_empty(), "a job on his own staff leaves nobody");
    let f = std::env::temp_dir().join(format!("afm-staff-trust-{}.afmworld", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f);
    std::fs::remove_file(&f).ok();
    let r = r.unwrap();
    assert_eq!(trust::in_head(&r, c, you), trust::in_head(&w, c, you));
    assert_eq!(trust::pull(&r, c, to), p);
    // The AI staffs' too: read from the records, the same after a load.
    let ai: Vec<(usize, usize)> =
        (0..w.coaches.len()).filter_map(|c| trust::his_head(&w, c).filter(|&h| h != you).map(|h| (c, h))).collect();
    assert!(ai.len() > 500);
    let mean = ai.iter().map(|&(c, h)| trust::in_head(&w, c, h)).sum::<f64>() / ai.len() as f64;
    assert!((0.45..=0.7).contains(&mean), "{mean}");
    for &(c, h) in ai.iter().take(200) {
        assert_eq!(trust::in_head(&r, c, h), trust::in_head(&w, c, h));
    }
}

#[test]
fn a_man_who_stopped_trusting_you_wants_money_for_more_years() {
    let (mut w, c, _) = staffed("scholarship");
    crate::world::folk::staffing::ensure(&mut w);
    let years = Offer { gives: vec![Give::Years(2)], ..Default::default() };
    set(&mut w, c, 0.7);
    assert!(matches!(office::deals::weigh(&w, Them::Coach(c), &years), Some(Weighed::Yes)));
    // Where he stops signing depends on the man; just past it he names a
    // number, and with none left he won't.
    let k = (0..60)
        .find_map(|x| {
            set(&mut w, c, 0.6 - 0.01 * x as f32);
            match office::deals::weigh(&w, Them::Coach(c), &years) {
                Some(Weighed::Counter(k)) => Some(k),
                _ => None,
            }
        })
        .expect("he names what it would take");
    let now = hiring::pay_now(&w, c);
    let n = k.gives.iter().find_map(|g| if let Give::Money(n) = g { Some(*n) } else { None }).unwrap();
    assert!(n > now && n <= 1.5 * now + 1.0, "{n} on {now}");
    let better = Offer { gives: vec![Give::Money(n), Give::Years(2)], ..Default::default() };
    assert!(matches!(office::deals::weigh(&w, Them::Coach(c), &better), Some(Weighed::Yes)));
    // A raise with no years on it is his either way.
    let raise = Offer { gives: vec![Give::Money(n)], ..Default::default() };
    assert!(matches!(office::deals::weigh(&w, Them::Coach(c), &raise), Some(Weighed::Yes)));
    set(&mut w, c, 0.0);
    assert!(matches!(office::deals::weigh(&w, Them::Coach(c), &years), Some(Weighed::No)));
}

#[test]
fn his_deal_runs_out_and_he_signs_for_one_year_only() {
    for (t, usual) in [(0.8, true), (0.05, false)] {
        let (mut w, c, _) = staffed("nfl");
        crate::world::folk::staffing::ensure(&mut w);
        set(&mut w, c, t);
        let year = w.year;
        w.folk.staff.renewed = year - 1;
        w.folk.staff.deals.iter_mut().find(|d| d.coach == c).unwrap().through = year - 1;
        let d = w.dates.signing_day;
        crate::world::folk::staffing::day(&mut w, d);
        let through = w.folk.staff.deal(c).unwrap().through;
        assert_eq!(through > year, usual, "trust {t}: through {through} in {year}");
    }
}

#[test]
fn a_man_who_worked_for_you_follows_or_remembers() {
    let (mut w, c, you) = staffed("college");
    assert!(trust::years_under(&w, c, you) >= 0.0);
    // He coached under you for years, and works elsewhere now.
    let to = elsewhere(&w, c, OC).employer;
    let here = Team::seat(&w).unwrap().employer();
    let year = w.year;
    w.coaches[you].job.as_mut().unwrap().since = year - 3;
    if let Some(h) = holder(&w, to, OC) {
        staff::leave(&mut w, h, "let go");
    }
    staff::leave(&mut w, c, "left for another job");
    let s = w.coaches[c].history.last_mut().unwrap();
    assert_eq!(s.employer, here);
    s.to = year;
    staff::hire(&mut w, c, to, OC);
    assert!(trust::years_under(&w, c, you) >= 2.0);
    let ask = hiring::ask(&w, c, OC);
    let t = hiring::Terms { salary: ask, years: 2, ..Default::default() };
    let now = hiring::pay_now(&w, c);
    let score = |w: &mut World, t0: f32| {
        set(w, c, t0);
        hiring::weigh(w, c, OC, &t, now)
    };
    let (up, down) = (score(&mut w, 0.95), score(&mut w, 0.1));
    assert!(up.score > down.score + 0.5, "{} against {}", up.score, down.score);
    assert!(up.parts.iter().any(|p| p.1.contains("believed in you")));
    assert!(down.parts.iter().any(|p| p.1.contains("how it went")));
    // A stranger weighs none of it.
    let x = facts::assistants(
        &w,
        Team::College(match to {
            Employer::College(q) => q,
            _ => unreachable!(),
        }),
    )
    .into_iter()
    .find(|x| x.0 != c)
    .unwrap()
    .0;
    let k = hiring::weigh(&w, x, OC, &t, now);
    assert!(!k.parts.iter().any(|p| p.1.contains("worked for you")));
}
