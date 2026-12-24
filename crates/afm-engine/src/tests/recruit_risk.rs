//! AI staffs weigh a recruit's injuries and trouble (`world/recruit_risk.rs`).

use crate::calendar::{Date, Weekday};
use crate::game::sim::InjuryKind;
use crate::player::{DevelopmentEvent as Ev, Level, PlayingTime};
use crate::world::data::Division;
use crate::world::recruit_risk as risk;
use crate::world::{Stage, World};

use super::legacy;

/// A college seat, a class of high school seniors, and one of them with a
/// clean record.
fn world() -> (World, usize) {
    let mut w = legacy::seat("scholarship");
    w.add_class_aged(17);
    let i = (0..w.people.len())
        .rfind(|&i| w.people[i].stage == Stage::HighSchool && risk::record(&w, &w.people[i]).is_none())
        .unwrap();
    w.people[i].stars = 3;
    (w, i)
}

fn fbs(w: &World) -> Vec<usize> {
    let mine = w.seat.and_then(|s| s.program);
    (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS && Some(j) != mine).collect()
}

fn tears(w: &mut World, i: usize) {
    let (id, today) = (w.people[i].player.id, w.today);
    w.training.log_hurt(id, InjuryKind::Acl, 270, today);
}

/// Two seasons on his record, `ev` in the `ago`-th from the last.
fn row(w: &mut World, i: usize, ev: Ev, ago: usize) {
    let p = &mut w.people[i];
    p.player.history.clear();
    for k in (0..2).rev() {
        let mut h = super::class_label::row(Level::HS, PlayingTime::Starter);
        h.age = p.player.age - k as u32;
        if k == ago {
            h.events.add(ev);
        }
        p.player.history.push(h);
    }
}

/// The share of FBS staffs each test reads, over many men with the same
/// record.
fn share(w: &World, i: usize, touch: bool, past: impl Fn(f64) -> bool) -> f64 {
    let r = risk::record(w, &w.people[i]).expect("a record");
    let all = fbs(w);
    let mut n = 0;
    for &j in &all {
        let s = risk::stance(w, j);
        n += (0..200).filter(|&k| past(risk::worry(s, 9_000 + k, &r, touch))).count();
    }
    n as f64 / (200 * all.len()) as f64
}

/// Tranquill kept eight of nine offers after his first torn ACL; Roberson
/// lost an open one after his second, from a staff that would have kept its
/// word to a commitment.
#[test]
fn a_first_torn_knee_costs_few_offers_and_a_second_many() {
    let (mut w, i) = world();
    tears(&mut w, i);
    let (open, five, commit) = (
        share(&w, i, true, |v| risk::out(v, 3)),
        share(&w, i, true, |v| risk::out(v, 5)),
        share(&w, i, true, |v| risk::breaks(v, 3)),
    );
    assert!((0.06..0.20).contains(&open), "open offers pulled {open:.3}");
    assert!(five < open / 2.0, "a five-star loses fewer: {five:.3}");
    assert!(commit < 0.05, "commitments are kept: {commit:.3}");
    row(&mut w, i, Ev::MajorInjury, 1);
    let (again, word) = (share(&w, i, true, |v| risk::out(v, 3)), share(&w, i, true, |v| risk::breaks(v, 3)));
    assert!((0.4..0.7).contains(&again), "after a second {again:.3}");
    assert!(word > commit && word < again / 1.5, "their word still counts: {word:.3}");
}

/// An arrest costs more than a fight at school, and a staff that isn't in
/// touch with his people hears less of either.
#[test]
fn a_staff_acts_on_what_it_has_heard() {
    let (mut w, i) = world();
    row(&mut w, i, Ev::Suspended, 0);
    let age = w.people[i].player.history.last().unwrap().age;
    let mut read = |kind: &str| {
        w.people[i].notes.clear();
        w.people[i].note(format!("Off-field trouble at {age}: {kind}."));
        (share(&w, i, true, |v| risk::out(v, 3)), share(&w, i, false, |v| v > 0.0))
    };
    let (arrest, arrest_far) = read("an arrest");
    let (fight, fight_far) = read("a fight at school");
    assert!((0.2..0.5).contains(&arrest) && fight < 0.15, "arrest {arrest:.3}, fight {fight:.3}");
    assert!((0.5..0.8).contains(&arrest_far) && fight_far < 0.25, "from afar {arrest_far:.3} {fight_far:.3}");
    // Failing grades are the board's academic read already.
    w.people[i].notes.clear();
    w.people[i].note(format!("Off-field trouble at {age}: failing grades."));
    assert!(risk::record(&w, &w.people[i]).is_none());
}

/// A matter counts whether or not it cost him a game (an arrest in July),
/// and a second in one year counts beside the first.
#[test]
fn trouble_counts_without_a_suspension() {
    let (mut w, i) = world();
    row(&mut w, i, Ev::Breakout, 1);
    let age = w.people[i].player.history.last().unwrap().age;
    assert!(risk::record(&w, &w.people[i]).is_none());
    let hit = |w: &mut World| {
        w.people[i].note(format!("Off-field trouble at {age}: an arrest."));
        share(w, i, true, |v| risk::out(v, 3))
    };
    let (one, two) = (hit(&mut w), hit(&mut w));
    assert!((0.2..0.5).contains(&one), "one arrest {one:.3}");
    assert!(two > one + 0.2, "two arrests {two:.3}");
}

/// Staffs differ, and a strict one with a big name minds trouble more than
/// a junior college.
#[test]
fn staffs_take_different_risks() {
    let (w, _) = world();
    let s: Vec<_> = fbs(&w).into_iter().map(|j| risk::stance(&w, j)).collect();
    let (lo, hi) = s.iter().fold((9.0f64, 0.0f64), |a, x| (a.0.min(x.trouble), a.1.max(x.trouble)));
    assert!(hi / lo > 2.0, "{lo:.2} to {hi:.2}");
    let mean = |d: Division| {
        let v: Vec<f64> = (0..w.programs.len())
            .filter(|&j| w.programs[j].division == d)
            .map(|j| risk::stance(&w, j).trouble)
            .collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    assert!(mean(Division::JUCO) < 0.8 * mean(Division::FBS));
}

/// On Monday the staffs that balk pull their offers, his story says why,
/// the same staffs stay off him the week after, and yours is never pulled
/// for you.
#[test]
fn monday_pulls_the_offers_of_the_staffs_that_balk() {
    let (mut w, i) = world();
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let mut from = fbs(&w);
    from.push(mine);
    row(&mut w, i, Ev::MajorInjury, 1);
    tears(&mut w, i);
    w.people[i].cal.offers = from.clone();
    let mon = (0..7).map(|k| w.today.add(k)).find(|d| d.weekday() == Weekday::Mon).unwrap();
    risk::monday(&mut w, mon.add(1));
    assert_eq!(w.people[i].cal.offers.len(), from.len(), "only on Mondays");
    risk::monday(&mut w, mon);
    let left = w.people[i].cal.offers.clone();
    assert!(left.contains(&mine) && left.len() < from.len() && left.len() > 5, "{} of {}", left.len(), from.len());
    assert_eq!(w.log.offers_pulled as usize, from.len() - left.len());
    let note = w.people[i].notes.last().unwrap().clone();
    assert!(note.contains("pulled their offers after his torn ACL"), "{note}");
    risk::monday(&mut w, mon.add(7));
    assert_eq!(w.people[i].cal.offers, left, "a staff's mind is made up once");
}

/// A commitment ended by his school reopens him and is no flip; your own
/// commitment stays.
#[test]
fn a_commitment_ends_only_at_a_school_past_its_line() {
    let (mut w, i) = world();
    row(&mut w, i, Ev::MajorInjury, 1);
    tears(&mut w, i);
    let mon = (0..7).map(|k| w.today.add(k)).find(|d| d.weekday() == Weekday::Mon).unwrap();
    let r = risk::record(&w, &w.people[i]).unwrap();
    let id = w.people[i].player.id;
    let breaks = |w: &World, j: usize| risk::breaks(risk::worry(risk::stance(w, j), id, &r, true), 3);
    let all = fbs(&w);
    let goes = *all.iter().find(|&&j| breaks(&w, j)).expect("one staff ends it");
    let keeps = *all.iter().find(|&&j| !breaks(&w, j)).unwrap();
    let mine = w.seat.and_then(|s| s.program).unwrap();
    for (j, kept) in [(keeps, true), (mine, true), (goes, false)] {
        w.people[i].cal.commit = Some((j, mon.add(-30), false));
        w.people[i].cal.offers = vec![j];
        risk::monday(&mut w, mon);
        assert_eq!(w.people[i].cal.commit.is_some(), kept, "{}", w.program_name(j));
    }
    assert!(w.people[i].cal.offers.is_empty());
    assert_eq!((w.log.commits_dropped, w.log.decommits), (1, 1));
    assert!(w.people[i].notes.last().unwrap().contains("ended his commitment after his torn ACL"));
}

/// The market pays less for a torn knee, and least for a man who misses the
/// season the money is for.
#[test]
fn a_torn_knee_costs_money() {
    let (mut w, i) = world();
    let j = fbs(&w)[0];
    assert_eq!(risk::bid_share(&w, j, &w.people[i]), 1.0, "a clean record costs nothing");
    let id = w.people[i].player.id;
    let year = w.today.year();
    w.people[i].stage = Stage::College;
    let mean = |w: &World| {
        let all = fbs(w);
        all.iter().map(|&j| risk::bid_share(w, j, &w.people[i])).sum::<f64>() / all.len() as f64
    };
    w.today = Date::ymd(year, 1, 5);
    w.training.log_hurt(id, InjuryKind::Acl, 200, Date::ymd(year - 1, 10, 10));
    let heals = mean(&w);
    w.training.log_hurt(id, InjuryKind::Acl, 330, Date::ymd(year, 1, 4));
    let misses = mean(&w);
    assert!((0.6..0.92).contains(&heals), "{heals:.2}");
    assert!(misses < heals * 0.6, "{misses:.2} against {heals:.2}");
}
