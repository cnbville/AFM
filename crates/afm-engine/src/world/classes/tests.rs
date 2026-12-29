//! A class he skips costs him in his term's grades, on every team, and one
//! he is there for costs nothing; a man's usual attendance isn't charged
//! again, so the average term and the spread of terms stay where they were;
//! and the adviser and the team rules only name men who really skipped. On
//! the tiny seat worlds, so the quick check runs it.

use super::*;
use crate::calendar::Weekday;
use crate::tests::legacy::seat;
use crate::training::attend::Miss;
use crate::world::folk::Team;
use crate::world::folk::building::{self, Cause, Eye};
use crate::world::folk::life::{Event, Happening};

/// `n` new second-year men at college `j`, at a 3.0 level.
fn men(w: &mut World, j: usize, n: usize) -> Vec<usize> {
    let season = grades::academic_season(w);
    let before = w.people.len();
    while w.people.len() < before + n {
        w.add_class_aged(19);
    }
    let new: Vec<usize> = (before..before + n).collect();
    for &i in &new {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.class_of = season - 1;
        q.bg.gpa = 3.0;
        q.mood = 0.0;
        w.programs[j].roster.push(i);
    }
    new
}

fn mine(w: &World) -> usize {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    j
}

/// A seat world on the day before a fall term.
fn fall() -> (World, usize, Date) {
    let mut w = seat("college");
    let j = mine(&w);
    let first =
        (0..90).map(|k| Date::ymd(w.year, 8, 1).add(k)).find(|&d| grades::term_on(d).is_some()).expect("a fall term");
    w.today = first;
    (w, j, first.on_or_before(Weekday::Mon))
}

/// Every Monday of the fall term from `monday`.
fn term(w: &mut World, monday: Date) {
    let mut d = monday;
    while (0..5).any(|k| grades::term_on(d.add(k)).is_some()) {
        week(w, d);
        d = d.add(7);
    }
}

/// Their grades for the fall term, taken off their transcripts again so the
/// same men can have the term a second way on the same luck.
fn finals(w: &mut World, who: &[usize]) -> Vec<f64> {
    grades::fall_term(w);
    who.iter().map(|&i| f64::from(w.people[i].cal.term.take().expect("a term").gpa)).collect()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn spread(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / v.len() as f64).sqrt()
}

/// The same men on the same luck, with and without the record: the class as
/// a whole has the same grades, and the men who skipped have the worse ones.
#[test]
fn his_usual_attendance_is_paid_for_once() {
    let (mut w, j, monday) = fall();
    let team = men(&mut w, j, 3000);
    let old = finals(&mut w, &team);
    term(&mut w, monday);
    let rec: Vec<Going> = team.iter().map(|&i| w.people[i].cal.going.expect("a record")).collect();
    let new = finals(&mut w, &team);
    let share = mean(&rec.iter().map(|g| g.share()).collect::<Vec<_>>());
    let many = rec.iter().filter(|g| g.share() >= 0.15).count() as f64 / rec.len() as f64;
    let low = |v: &[f64]| v.iter().filter(|x| **x < 2.0).count() as f64 / v.len() as f64;
    let (a, b) = (rec.iter().map(Going::share), new.iter());
    let (ma, mb) = (share, mean(&new));
    let cov = a.zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum::<f64>() / new.len() as f64;
    let corr = cov / spread(&rec.iter().map(Going::share).collect::<Vec<_>>()) / spread(&new);
    println!(
        "{} men: {:.1}% of days skipped, {:.1}% of men 15% or more; GPA {:.3} to {:.3}, spread {:.3} to {:.3}, under 2.0 {:.2}% to {:.2}%; attendance and grades {corr:.2}",
        team.len(),
        100.0 * share,
        100.0 * many,
        mean(&old),
        mean(&new),
        spread(&old),
        spread(&new),
        100.0 * low(&old),
        100.0 * low(&new)
    );
    assert!((0.04..0.10).contains(&share), "{share}");
    assert!((mean(&old) - mean(&new)).abs() < 0.02);
    assert!((spread(&old) - spread(&new)).abs() < 0.03);
    assert!((low(&old) - low(&new)).abs() < 0.012);
    assert!(corr < -0.15, "{corr}");
}

/// Ten days of class more, the same man on the same luck: a lower term, by
/// what the studies give, and nothing for days that are usual for him.
#[test]
fn a_skipped_class_costs_him() {
    let (mut w, j, monday) = fall();
    let team = men(&mut w, j, 300);
    term(&mut w, monday);
    let seed = grades::term_seed(&w, w.year, TermKind::Fall);
    let sup = grades::supports(&w);
    let mut play = |over: f32| {
        for &i in &team {
            w.people[i].cal.going.as_mut().unwrap().over = over;
        }
        finals(&mut w, &team)
    };
    let (there, cut) = (play(0.0), play(10.0));
    let (mut lost, mut off) = (0, Vec::new());
    for (&i, (a, b)) in team.iter().zip(there.into_iter().zip(cut)) {
        let p = &w.people[i];
        if grades::lost(p, grades::support_for(&sup, j, p), false, seed) {
            // The term he stopped going has its own price, charged once.
            assert_eq!(a, b);
            lost += 1;
        } else {
            assert!(b <= a, "{a} {b}");
            off.push(a - b);
        }
    }
    println!("ten days skipped cost {:.3} of a grade point ({lost} men had stopped going)", mean(&off));
    assert!((0.12..0.28).contains(&mean(&off)), "{}", mean(&off));
}

/// Trouble at home keeps men from class, and costs them, on your team and
/// on another alike.
#[test]
fn it_costs_the_same_on_every_team() {
    let (mut w, me, monday) = fall();
    let other = (0..w.programs.len()).find(|&x| x != me && w.programs[x].division == w.programs[me].division);
    let other = other.expect("another college");
    let teams = [men(&mut w, me, 400), men(&mut w, other, 400)];
    let all = teams.concat();
    let mut play = |ill: bool| {
        for &i in all.iter().filter(|_| ill) {
            let id = w.people[i].player.id;
            w.folk.life.events.push(Happening { id, event: Event::ParentIll, date: monday, told: false });
        }
        term(&mut w, monday);
        let gpa = finals(&mut w, &all);
        let missed: Vec<f64> = all.iter().map(|&i| w.people[i].cal.going.take().unwrap().missed.into()).collect();
        (missed, gpa)
    };
    let (well, ill) = (play(false), play(true));
    let off = [0..teams[0].len(), teams[0].len()..all.len()].map(|t| {
        let (a, b) = (mean(&well.0[t.clone()]), mean(&ill.0[t.clone()]));
        assert!(b > 1.5 * a, "{a} {b}");
        mean(&well.1[t.clone()]) - mean(&ill.1[t])
    });
    println!("a parent ill at the start of the term costs {off:.3?}");
    assert!(off.iter().all(|x| (0.05..0.35).contains(x)), "{off:?}");
    assert!((off[0] - off[1]).abs() < 0.06, "{off:?}");
}

/// The adviser names a class only for a man who skipped it, your staff's
/// class report and every other team's too, and the days are his record's.
#[test]
fn nobody_is_told_of_a_class_he_was_at() {
    let (mut w, j, monday) = fall();
    let team = men(&mut w, j, 90);
    w.programs[j].support.academic.name = "Dana Reed".into();
    w.programs[j].support.academic.rating = 14;
    for &i in team.iter().take(30) {
        let id = w.people[i].player.id;
        w.folk.life.events.push(Happening { id, event: Event::Homesick, date: monday, told: false });
    }
    let about = |s: &str| ["class", "study hall"].iter().any(|x| s.contains(x)) && !s.contains("behind in");
    let (mut seen, mut skipped, mut home) = (0, 0, 0);
    for k in 0..12 {
        let d = monday.add(7 * k);
        w.today = d;
        week(&mut w, d);
        for day in (0..7).map(|x| d.add(x)) {
            w.today = day;
            w.played = 0;
            skipped += team.iter().filter(|&&i| cut_on(&w.people[i], day).is_some()).count();
            let moments = (0..6).filter_map(|s| building::at(&w, s)).flat_map(|h| h.moments);
            for m in moments.filter(|m| about(&m.sign)) {
                let cut = cut_on(&w.people[m.who], day).expect("he was there");
                assert_eq!(m.eye, Eye::Adviser);
                assert!(m.school());
                let said = building::sayings(Cause::Skipped(Miss::School(cut)), Eye::Adviser)[0];
                assert!(m.sign.contains(said.0) && m.did == said.1, "{cut:?}: {} / {}", m.sign, m.did);
                seen += 1;
                home += usize::from(m.cause == Cause::Life(Event::Homesick));
            }
        }
    }
    println!("{skipped} days cut in 12 weeks by 90 men, {seen} came to you, {home} from the homesick");
    assert!(seen > 3 && seen < skipped, "{seen} of {skipped}");
}

/// The week's masks, last week's too, and nothing when school is out.
#[test]
fn the_record_is_the_week_he_had() {
    let (mut w, j, monday) = fall();
    let i = men(&mut w, j, 1)[0];
    let d = monday.add(14);
    week(&mut w, d);
    let g = w.people[i].cal.going.unwrap();
    assert_eq!((g.days, g.monday), (5, d));
    // The same Monday rolled again changes nothing.
    week(&mut w, d);
    assert_eq!(w.people[i].cal.going, Some(g));
    let set = Going { class: [0b00111, 0b00001], hall: [0b00001, 0], ..g };
    w.people[i].cal.going = Some(set);
    let p = &w.people[i];
    let on = |k: i32| cut_on(p, d.add(k));
    assert_eq!([on(0), on(1), on(2), on(3)], [Some(Cut::Both), Some(Cut::Class), Some(Cut::Week), None]);
    assert_eq!((on(5), on(-1), on(7)), (None, None, None));
    assert_eq!((lately_cut(p, d), lately_cut(p, d.add(4)), lately_cut(p, d.add(9))), (2, 4, 0));
    let near = |x: (f64, f64), a: f64, b: f64| (x.0 - a).abs() < 1e-9 && (x.1 - b).abs() < 1e-9;
    let one = 1.0 / (USUAL * 5.0);
    assert!(near(against_usual(p, d), 3.0 * one, one));
    assert!(near(against_usual(p, d.add(-7)), one, 0.0));
    assert!(near(against_usual(p, d.add(7)), 0.0, 0.0));
    // Out of term nobody has class to skip.
    let off = Date::ymd(w.year, 7, 6).on_or_after(Weekday::Mon);
    w.people[i].cal.going = None;
    week(&mut w, off);
    assert_eq!(w.people[i].cal.going, None);
}

/// It saves with him, and a save from before it opens with none.
#[test]
fn it_saves_with_him() {
    let (mut w, j, monday) = fall();
    let i = men(&mut w, j, 1)[0];
    week(&mut w, monday.add(7));
    let p = &w.people[i];
    let back: Person = rmp_serde::from_slice(&rmp_serde::to_vec_named(p).unwrap()).unwrap();
    assert!(p.cal.going.is_some());
    assert_eq!(back.cal.going, p.cal.going);
    let mut v = serde_json::to_value(p).unwrap();
    fn drop_going(v: &mut serde_json::Value) -> usize {
        let Some(o) = v.as_object_mut() else { return 0 };
        usize::from(o.remove("going").is_some()) + o.values_mut().map(drop_going).sum::<usize>()
    }
    assert_eq!(drop_going(&mut v), 1);
    let old: Person = serde_json::from_value(v).unwrap();
    assert_eq!(old.cal.going, None);
    // Such a man's term is read as it was before.
    let was = Class::of(&old, w.year, TermKind::Fall, 75.0);
    assert_eq!(was, Class::NONE);
}

/// Under team rules a missed class or study hall comes from the record of
/// the week before; everything else as before, and high schools too.
#[test]
fn the_class_report_reads_the_record() {
    use crate::calendar::Level;
    use crate::world::folk::rules::{RuleKind, which};
    let (mut w, j, monday) = fall();
    let i = men(&mut w, j, 1)[0];
    week(&mut w, monday.add(7));
    let book = [(RuleKind::Class, 2u8), (RuleKind::StudyHall, 2), (RuleKind::Curfew, 2)];
    let d = monday.add(14);
    let mut kinds = |class: u8, hall: u8, level: Level| {
        let g = w.people[i].cal.going.unwrap();
        w.people[i].cal.going = Some(Going { class: [class, 0], hall: [hall, 0], ..g });
        (0..100).filter_map(|k| which(&w.people[i], level, &book, d, k as f32 / 100.0)).collect::<Vec<_>>()
    };
    let of = |v: &[RuleKind], k: RuleKind| v.iter().filter(|x| **x == k).count();
    let there = kinds(0, 0, Level::College);
    assert_eq!(of(&there, RuleKind::Curfew), 100);
    let cut = kinds(0b11, 0, Level::College);
    assert!(of(&cut, RuleKind::Class) > 80 && of(&cut, RuleKind::StudyHall) == 0, "{cut:?}");
    let hall = kinds(0, 0b1, Level::College);
    assert!(of(&hall, RuleKind::StudyHall) > 60 && of(&hall, RuleKind::Class) == 0);
    let high = kinds(0, 0, Level::HighSchool);
    assert!([RuleKind::Class, RuleKind::StudyHall, RuleKind::Curfew].iter().all(|k| of(&high, *k) >= 33));
    // Only class in the book, and he was there: nothing broken.
    assert_eq!(which(&w.people[i], Level::College, &book[..2], d.add(70), 0.5), None);
}
