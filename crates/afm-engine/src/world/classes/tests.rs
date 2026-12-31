//! A class he skips costs him in his term's grades, on every team, and one
//! he is there for costs nothing; a man's usual attendance isn't charged
//! again, so the average term and the spread of terms stay where they were;
//! and the adviser and the team rules only name men who really skipped. On
//! the tiny seat worlds, so the quick check runs it.

mod credit;
mod school;
mod summers;

use super::*;
use crate::calendar::Weekday;
use crate::player::PlayingTime;
use crate::tests::legacy::seat;
use crate::training::attend::Miss;
use crate::training::word;
use crate::world::folk::Team;
use crate::world::folk::building::{self, Cause, Eye};
use crate::world::folk::life::{Event, Happening};
use crate::world::folk::persona::asks::Effort;
use crate::world::folk::rules::RuleKind;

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
/// The program is the typical one: its class rule is between firm and strict
/// (`heed::COLLEGE`), so the term runs once under each.
#[test]
fn his_usual_attendance_is_paid_for_once() {
    let (mut w, j, monday) = fall();
    let team = men(&mut w, j, 3000);
    let old = finals(&mut w, &team);
    let (mut rec, mut new): (Vec<Going>, Vec<f64>) = Default::default();
    for strict in [2, 3] {
        for &i in &team {
            w.people[i].cal.going = None;
        }
        w.folk.rules.set_rule(RuleKind::Class, strict);
        term(&mut w, monday);
        rec.extend(team.iter().map(|&i| w.people[i].cal.going.expect("a record")));
        new.extend(finals(&mut w, &team));
    }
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
    let off = grades::session(w.year, grades::SESSIONS - 1).1.on_or_after(Weekday::Mon);
    assert!(grades::session_on(off).is_none() && (0..5).all(|k| grades::term_on(off.add(k)).is_none()));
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
    let back: Person = crate::save::from_bytes(&rmp_serde::to_vec_named(p).unwrap()).unwrap();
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
/// the week before, in college and in high school; everything else as before.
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
    assert_eq!(of(&high, RuleKind::Curfew), 100);
    assert!(of(&kinds(0b11, 0, Level::HighSchool), RuleKind::Class) > 80);
    // Only class in the book, and he was there: nothing broken.
    assert_eq!(which(&w.people[i], Level::College, &book[..2], d.add(70), 0.5), None);
}

/// Skipped days of a team over a fall term on the same luck, after `set`.
fn skips(w: &mut World, who: &[usize], monday: Date, set: impl Fn(&mut World)) -> f64 {
    for &i in who {
        w.people[i].cal.going = None;
    }
    set(w);
    term(w, monday);
    let n: u32 = who.iter().map(|&i| u32::from(w.people[i].cal.going.unwrap().missed)).sum();
    f64::from(n) / who.len() as f64
}

/// A strict class rule keeps men in class and none lets them drift, on your
/// team and on another alike; it is read against the typical program's.
#[test]
fn a_strict_rule_gets_them_to_class() {
    let (mut w, me, monday) = fall();
    let mine = men(&mut w, me, 1500);
    let own: Vec<f64> = [0u8, 1, 2, 3]
        .map(|s| {
            skips(&mut w, &mine, monday, |w| {
                w.folk.rules.set_rule(RuleKind::Class, s);
            })
        })
        .to_vec();
    println!("days skipped a term with your class rule off, lenient, firm, strict: {own:.2?}");
    assert!(own.windows(2).all(|x| x[1] < x[0]), "{own:?}");
    assert!((0.35..0.7).contains(&(own[3] / own[0])), "{own:?}");
    // Another program under a loose coach and under a strict one.
    let other = (0..w.programs.len())
        .find(|&x| x != me && w.programs[x].division == w.programs[me].division && w.programs[x].head_coach.is_some())
        .expect("another college with a head coach");
    let theirs = men(&mut w, other, 1500);
    let c = w.programs[other].head_coach.unwrap();
    let ai = [4.0, 17.0].map(|d| {
        skips(&mut w, &theirs, monday, |w| {
            w.coaches[c].ability.discipline =
                crate::world::ten::sizes::from_measured(crate::world::ten::Attr::Discipline, d);
        })
    });
    println!("under a loose and a strict coach elsewhere: {ai:.2?}");
    assert!((0.35..0.7).contains(&(ai[1] / ai[0])), "{ai:?}");
}

/// The same warning brings a man who listens to his coach back to class and
/// hardly moves one who doesn't; sitting moves a starter most of all; it
/// wears off, and the second talk with nothing behind it is worth less.
#[test]
fn a_warning_works_on_the_man_who_listens() {
    let (mut w, me, monday) = fall();
    let you = heed::ruler(&w).expect("your coach");
    let team = men(&mut w, me, 1);
    let i = team[0];
    let id = w.people[i].player.id;
    let mut left = |coachable: f64, trust: f32, role: PlayingTime, answers: &[(i32, u8)], day: i32| {
        w.today = monday;
        let p = &mut w.people[i];
        p.cal.going = None;
        p.player.personality.coachability = coachable;
        (p.trust, p.trust_in, p.last_role) = (trust, you as u32, Some(role));
        let firm = heed::Firm::all(&w);
        let at = |w: &World, d: i32| heed::pull(w, &firm, &w.people[i], monday.add(d)).0;
        let before = at(&w, day);
        for &(d, hard) in answers {
            w.today = monday.add(d);
            heed::told(&mut w, id, hard, you);
        }
        (at(&w, day) - before).same_exp()
    };
    use PlayingTime::{Backup, Starter};
    let talk = left(10.0, 0.55, Backup, &[(0, 0)], 0);
    let (hears, deaf) = (left(16.0, 0.85, Backup, &[(0, 0)], 0), left(4.0, 0.2, Backup, &[(0, 0)], 0));
    println!("skipped days left after a talk: usual {talk:.2}, listens {hears:.2}, has stopped listening {deaf:.2}");
    assert!(hears < talk - 0.1 && talk < deaf - 0.1 && deaf < 1.0);
    assert!((0.5..0.72).contains(&talk), "{talk}");
    let (star, bench) = (left(4.0, 0.2, Starter, &[(0, 3)], 0), left(4.0, 0.2, Backup, &[(0, 3)], 0));
    println!("after sitting a game, stopped listening: starter {star:.2}, backup {bench:.2}");
    assert!(star < bench - 0.1 && bench < deaf);
    let (later, gone) = (left(10.0, 0.55, Backup, &[(0, 0)], 30), left(10.0, 0.55, Backup, &[(0, 0)], 61));
    assert!(talk < later && later < 1.0 && (gone - 1.0).abs() < 1e-9, "{later} {gone}");
    let again = left(10.0, 0.55, Backup, &[(0, 0), (30, 0)], 30);
    let twice = left(10.0, 0.55, Backup, &[(0, 0), (0, 0)], 0);
    assert!(again > talk + 0.05 && (twice - talk).abs() < 1e-9, "{again} {twice}");
    // A talk doesn't take the edge off a benching.
    let sat = left(10.0, 0.55, Starter, &[(0, 3)], 7);
    assert_eq!(sat, left(10.0, 0.55, Starter, &[(0, 3), (7, 0)], 7));
}

/// It is nothing to him once he, or the coach who said it, is elsewhere,
/// and it goes with him into the spring and through a save.
#[test]
fn a_warning_stays_with_the_school_that_gave_it() {
    let (mut w, me, monday) = fall();
    let you = heed::ruler(&w).unwrap();
    let i = men(&mut w, me, 1)[0];
    let id = w.people[i].player.id;
    w.today = monday.add(98);
    week(&mut w, monday.add(98));
    heed::told(&mut w, id, 1, you);
    let firm = heed::Firm::all(&w);
    let spring = (0..60)
        .map(|k| w.today.add(k))
        .find(|&d| d.weekday() == Weekday::Mon && grades::term_on(d).is_some_and(|t| t.1 == TermKind::Spring));
    let spring = spring.expect("a spring term");
    let plain = heed::pull(&w, &firm, &w.people[i], w.today.add(300)).0;
    assert!(heed::pull(&w, &firm, &w.people[i], spring).0 < plain);
    week(&mut w, spring);
    let g = w.people[i].cal.going.unwrap();
    assert_eq!((g.kind, g.told.map(|t| (t.hard, t.days))), (TermKind::Spring, Some((1, 0))));
    let back: Person = crate::save::from_bytes(&rmp_serde::to_vec_named(&w.people[i]).unwrap()).unwrap();
    assert_eq!(back.cal.going, Some(g));
    // A save from before it: no word, no pull.
    let mut v = serde_json::to_value(g).unwrap();
    v.as_object_mut().unwrap().retain(|k, _| k != "told" && k != "pull");
    let old: Going = serde_json::from_value(v).unwrap();
    assert_eq!((old.told, old.pull, old.days), (None, 0.0, g.days));
    let other = (0..w.programs.len()).find(|&x| x != me).unwrap();
    w.people[i].college = Some(other);
    let (now, never) = (heed::pull(&w, &firm, &w.people[i], spring).0, {
        w.people[i].cal.going.as_mut().unwrap().told = None;
        heed::pull(&w, &firm, &w.people[i], spring).0
    });
    assert_eq!(now, never);
}

/// Your ruling on a skipped class, and the talk's warning, reach him; a
/// ruling on another rule doesn't. His page says how he has gone since.
#[test]
fn your_ruling_reaches_his_attendance() {
    use crate::world::folk::rules;
    use crate::world::folk::scene;
    let (mut w, me, monday) = fall();
    let i = men(&mut w, me, 1)[0];
    let id = w.people[i].player.id;
    week(&mut w, monday.add(7));
    w.today = monday.add(7);
    let mut rule = |kind: RuleKind| {
        w.people[i].cal.going.as_mut().unwrap().told = None;
        rules::file_case(&mut w, Team::College(me), i, kind, monday.add(7));
        let sid = w.folk.cases.last().unwrap().scene;
        scene::open(&mut w, sid).unwrap();
        scene::answer(&mut w, sid, 502).unwrap();
        w.people[i].cal.going.unwrap().told
    };
    assert_eq!(rule(RuleKind::Curfew), None);
    let t = rule(RuleKind::Class).expect("the ruling is on his record");
    assert_eq!((t.on, t.hard, t.by as usize), (monday.add(7), 1, heed::ruler(&w).unwrap()));
    assert_eq!(w.people[i].player.id, id);
    let g = Going { days: 30, missed: 6, told: Some(heed::Told { days: 20, missed: 5, ..t }), ..Going::default() };
    assert!(g.words().starts_with("skipped 6 of 30 days of class, 1 of 10 since he was punished on "), "{}", g.words());
}

/// Their word on `on` to you, all of them, on the day before the term's
/// second Monday, and the fall term with your staff's sheet on it: days
/// skipped, term GPA and how each word ended (kept, half kept, not).
fn sworn(w: &mut World, who: &[usize], monday: Date, on: &[word::On], how: Effort) -> (f64, f64, Vec<[usize; 3]>) {
    for &i in who {
        w.people[i].cal.going = None;
    }
    w.training.words.clear();
    week(w, monday);
    w.today = monday.add(4);
    let ids: Vec<u32> = who.iter().map(|&i| w.people[i].player.id).collect();
    for &on in on {
        for &id in &ids {
            word::give(w, id, on, how).expect("your man");
        }
    }
    let mut d = monday.add(7);
    loop {
        w.today = d;
        word::monday(w, d);
        if grades::term_on(d).is_none() {
            break;
        }
        week(w, d);
        d = d.add(7);
    }
    let skipped = mean(&who.iter().map(|&i| w.people[i].cal.going.unwrap().share()).collect::<Vec<_>>());
    let ended = on
        .iter()
        .map(|&on| {
            let mut n = [0; 3];
            for x in w.training.words.iter().filter(|x| x.on == on) {
                match (x.end.map(|e| e.0), x.pace()) {
                    (Some(word::End::Kept), _) | (None, word::Pace::Keeping) => n[0] += 1,
                    (Some(word::End::Partly), _) | (None, word::Pace::Slipping) => n[1] += 1,
                    _ => n[2] += 1,
                }
            }
            n
        })
        .collect();
    let gpa = mean(&finals(w, who));
    (skipped, gpa, ended)
}

fn makeup_of(w: &mut World, who: &[usize], x: f64) {
    for &i in who {
        let q = &mut w.people[i].player.personality;
        for t in Trait::ALL {
            q.traits.set(t, 10.0);
        }
        q.traits.set(Trait::Professionalism, x);
        (q.work_ethic, q.coachability) = (x, 10.0);
    }
}

/// The gap of 2026-12-29: he agreed to go to class and nothing changed. His
/// word gets him there as far as he is a man who keeps it, and his grades
/// follow only through the days he went. The men you'd ask are the ones who
/// skip a lot, so they are read alone too.
#[test]
fn his_word_gets_him_to_class() {
    let (mut w, j, monday) = fall();
    let team = men(&mut w, j, 600);
    let mut fell = Vec::new();
    for (x, how) in [(15.0, Effort::Owns), (10.0, Effort::Does), (5.0, Effort::Motions)] {
        makeup_of(&mut w, &team, x);
        let (a, ga, _) = sworn(&mut w, &team, monday, &[], how);
        let share = |w: &World| team.iter().map(|&i| w.people[i].cal.going.unwrap().share()).collect::<Vec<_>>();
        let plain = share(&w);
        let (b, gb, ended) = sworn(&mut w, &team, monday, &[word::On::Class], how);
        let gave = share(&w);
        let cutters: Vec<usize> = (0..team.len()).filter(|&k| plain[k] >= 0.12 && plain[k] < 0.5).collect();
        let of = |v: &[f64]| mean(&cutters.iter().map(|&k| v[k]).collect::<Vec<_>>());
        let kept = cutters
            .iter()
            .filter(|&&k| {
                let id = w.people[team[k]].player.id;
                w.training.words.iter().any(|x| x.id == id && matches!(x.end, Some((word::End::Kept, ..))))
            })
            .count();
        println!(
            "work ethic {x}: skips {:.1}% to {:.1}%, GPA {ga:.3} to {gb:.3}, {:?}; {} who skip a lot {:.1}% to {:.1}%, {kept} kept it",
            100.0 * a,
            100.0 * b,
            ended[0],
            cutters.len(),
            100.0 * of(&plain),
            100.0 * of(&gave)
        );
        assert!(b < a && gb >= ga, "{x}: {a} {b} {ga} {gb}");
        assert!(gb - ga < 0.12, "only the days he went pay him");
        fell.push((1.0 - b / a, kept as f64 / cutters.len() as f64));
    }
    assert!((0.25..0.5).contains(&fell[1].0), "a usual man skips about a third less over the term: {fell:?}");
    assert!(fell[0].0 > fell[1].0 && fell[1].0 > fell[2].0 + 0.1, "the man keeps it, not the word: {fell:?}");
    assert!(fell[1].1 > fell[2].1 && fell[2].1 < 0.2, "{fell:?}");
}

/// A warning and his own word are one thing said twice: the stronger counts.
#[test]
fn his_word_and_a_warning_are_not_paid_twice() {
    let (mut w, j, monday) = fall();
    let i = men(&mut w, j, 1)[0];
    makeup_of(&mut w, &[i], 10.0);
    let id = w.people[i].player.id;
    let me = w.career.as_ref().map(|c| c.coach).unwrap();
    let firm = heed::Firm::all(&w);
    week(&mut w, monday);
    let pull = |w: &World| heed::pull(w, &firm, &w.people[i], monday.add(7));
    let plain = pull(&w);
    heed::told(&mut w, id, 0, me);
    let warned = pull(&w);
    w.people[i].cal.going.as_mut().unwrap().told = None;
    word::give(&mut w, id, word::On::Class, Effort::Owns).unwrap();
    let gave = pull(&w);
    heed::told(&mut w, id, 0, me);
    let both = pull(&w);
    assert!(warned.0 < plain.0 && gave.0 < plain.0);
    assert!((both.0 - warned.0.min(gave.0)).abs() < 1e-9, "{plain:?} {warned:?} {gave:?} {both:?}");
    // His word is on class: study hall only hears the warning.
    assert_eq!((gave.1, both.1), (plain.1, warned.1));
}

/// A tutor helps with the work: this term's grades, more for a man who is
/// behind, and never how often he is in class.
#[test]
fn a_tutor_lifts_the_term_and_not_the_days() {
    let (mut w, j, monday) = fall();
    let team = men(&mut w, j, 600);
    let mut lifts = Vec::new();
    for level in [3.4, 2.4] {
        makeup_of(&mut w, &team, 10.0);
        team.iter().for_each(|&i| w.people[i].bg.gpa = level);
        let (a, ga, _) = sworn(&mut w, &team, monday, &[], Effort::Does);
        team.iter().for_each(|&i| w.people[i].bg.gpa = level);
        let (b, gb, ended) = sworn(&mut w, &team, monday, &[word::On::Tutor], Effort::Does);
        println!("level {level}: GPA {ga:.3} to {gb:.3}, {:?}", ended[0]);
        assert_eq!(a, b, "his days of class are his own");
        assert!(ended[0].iter().all(|&n| n > 10), "some keep it and some don't: {ended:?}");
        lifts.push(gb - ga);
    }
    assert!(lifts[0] > 0.03 && lifts[1] > lifts[0] && lifts[1] < 0.2, "{lifts:?}");
    // The help is the term's: his level and the next term start without it.
    assert_eq!(w.people[team[0]].bg.gpa, 2.4);
    // A man held out of practice for grades has his tutoring already.
    let i = team[0];
    let id = w.people[i].player.id;
    w.folk.rules.held.push((id, monday));
    sworn(&mut w, &team[..1], monday, &[word::On::Tutor], Effort::Owns);
    assert_eq!(w.people[i].cal.going.unwrap().help, 0.0);
}

/// Study hall: on his record where he owes it, his own nights where he
/// doesn't.
#[test]
fn study_hall_is_his_record_or_his_own_time() {
    let (mut w, j, monday) = fall();
    let i = men(&mut w, j, 1)[0];
    makeup_of(&mut w, &[i], 10.0);
    // Under the line: he owes it.
    w.people[i].bg.gpa = 1.6;
    let id = w.people[i].player.id;
    week(&mut w, monday);
    assert!(w.people[i].cal.going.unwrap().owes);
    w.today = monday.add(2);
    let said = word::give(&mut w, id, word::On::Hall, Effort::Does).unwrap();
    assert!(said.contains("every night he's due there"), "{said}");
    week(&mut w, monday.add(7));
    let g = w.people[i].cal.going.as_mut().unwrap();
    (g.hall[0], g.help) = (0b00101, 0.0);
    word::monday(&mut w, monday.add(14));
    let x = &w.training.words[0];
    assert_eq!(x.weeks.len(), 1, "the week he said it was rolled before: {x:?}");
    assert_eq!((x.weeks[0].done, x.weeks[0].due), (3, 5));
    assert_eq!(w.people[i].cal.going.unwrap().help, 0.0, "a night he owes is already in his level");
    // A 3.0 man owes none: his own nights, a little each.
    w.training.words.clear();
    w.people[i].cal.going.as_mut().unwrap().owes = false;
    let said = word::give(&mut w, id, word::On::Hall, Effort::Owns).unwrap();
    assert!(said.contains("3 times a week"), "{said}");
}

/// His word waits through a break, and one with no school left in it holds
/// nobody.
#[test]
fn a_break_is_no_broken_word() {
    let (mut w, j, _) = fall();
    let i = men(&mut w, j, 1)[0];
    let id = w.people[i].player.id;
    let last = Date::nth_weekday(w.year, 12, Weekday::Mon, 2);
    w.today = last.add(1);
    word::give(&mut w, id, word::On::Class, Effort::Does).unwrap();
    let until = w.training.words[0].until;
    for k in 1..4 {
        word::monday(&mut w, last.add(7 * k));
    }
    let x = &w.training.words[0];
    assert!(x.weeks.is_empty() && x.end.is_none(), "{x:?}");
    assert_eq!(x.until, until.add(21));
}

/// A save from before his word on class reads as it did.
#[test]
fn an_older_record_loads() {
    let g = Going { season: 2025, days: 30, missed: 4, help: 0.1, owes: true, ..Going::default() };
    let mut v = serde_json::to_value(g).unwrap();
    v.as_object_mut().unwrap().retain(|k, _| k != "help" && k != "owes");
    let old: Going = serde_json::from_value(v).unwrap();
    assert_eq!(old, Going { help: 0.0, owes: false, ..g });
}

/// A summer school from its first Monday to fall camp's grades, his word on
/// it given in May: how many signed up for each session, the hours and the
/// grade points the summer put on their transcripts, and how each word ended.
fn summer_of(w: &mut World, who: &[usize], how: Option<Effort>) -> ([usize; 2], f64, f64, [usize; 3]) {
    let year = w.year;
    w.training.words.clear();
    let term = grades::Term {
        season: (year - 1) as i16,
        kind: TermKind::Spring,
        took: 15,
        passed: 15,
        year: 27,
        total: 54,
        first: 1,
        ..Default::default()
    };
    for &i in who {
        let q = &mut w.people[i];
        (q.class_of, q.cal.spring_ineligible, q.cal.going) = (year - 2, false, None);
        let level = q.bg.gpa as f32;
        q.cal.term = Some(grades::Term { gpa: level, cum: level, tried: 57, ..term });
    }
    w.today = Date::ymd(year, 5, 20);
    for id in who.iter().map(|&i| w.people[i].player.id).collect::<Vec<_>>() {
        if let Some(how) = how {
            word::give(w, id, word::On::Summer, how).expect("your man");
        }
    }
    let mut d = grades::session(year, 0).0;
    while d <= grades::session(year, 1).1.add(7) {
        w.today = d;
        word::monday(w, d);
        week(w, d);
        d = d.add(7);
    }
    let mut signed = [0; 2];
    for g in who.iter().filter_map(|&i| w.people[i].cal.going) {
        (0..2).for_each(|k| signed[k] += usize::from(g.sessions & (1 << k) != 0));
    }
    w.today = d.add(2);
    grades::summer(w);
    let of = |f: &dyn Fn(&grades::Term) -> f64| {
        mean(&who.iter().map(|&i| f(&w.people[i].cal.term.unwrap())).collect::<Vec<_>>())
    };
    let (hours, cum) = (of(&|t| f64::from(t.total) - 54.0), of(&|t| f64::from(t.cum)));
    let mut ended = [0; 3];
    for x in &w.training.words {
        ended[match x.end.expect("over with the grades in").0 {
            word::End::Kept => 0,
            word::End::Partly => 1,
            _ => 2,
        }] += 1;
    }
    (signed, hours, cum, ended)
}

/// The gap of 2026-12-30: a man who agreed to summer school earned nothing.
/// He takes a class in each session he signs up for, as far as he is a man
/// who keeps his word, and the hours and grades are on his transcript; the
/// men who gave no word are as they were.
#[test]
fn his_word_on_summer_school_earns_credits() {
    let mut w = seat("college");
    let j = mine(&w);
    let team = men(&mut w, j, 600);
    let mut hours = Vec::new();
    for (x, how) in [(15.0, Effort::Owns), (10.0, Effort::Does), (5.0, Effort::Motions)] {
        makeup_of(&mut w, &team, x);
        // With no word some go on their own (`summer`), with his word more.
        let none = summer_of(&mut w, &team, None);
        assert!(team.iter().any(|&i| w.people[i].cal.term.unwrap().kind == TermKind::Spring));
        let (signed, h, cum, ended) = summer_of(&mut w, &team, Some(how));
        println!("work ethic {x}: signed {signed:?} of 600, {h:.2} hours, GPA {:.3} to {cum:.3}, {ended:?}", none.2);
        println!("  on their own: signed {:?}, {:.2} hours", none.0, none.1);
        assert!(cum > none.2 - 0.02 && h > none.1 && signed[0] > none.0[0] && signed[1] > none.0[1]);
        hours.push(h);
        for &i in &team {
            let (t, g) = (w.people[i].cal.term.unwrap(), w.people[i].cal.going.unwrap());
            let n = g.sessions.count_ones() as u8;
            assert_eq!(t.kind == TermKind::Summer, n > 0);
            assert_eq!(g.days, 20 * n);
            if n > 0 {
                assert_eq!((t.took, t.total), (3 * n, 54 + u16::from(t.passed)));
                assert_eq!(t.year, 27, "the fall and spring hours are their own");
            }
        }
    }
    assert!(hours[0] > 5.7 && hours[1] > 5.0 && hours[2] < 4.0 && hours[2] > 0.5, "{hours:?}");
}

/// Agreed once the first session is on, only the second is left; after both
/// it is next year's; a man in his last year has none left.
#[test]
fn summer_school_is_the_sessions_still_to_come() {
    let mut w = seat("college");
    let j = mine(&w);
    let i = men(&mut w, j, 1)[0];
    let id = w.people[i].player.id;
    let year = w.year;
    w.people[i].class_of = year - 2;
    // Nothing of his own to go for.
    w.people[i].cal.term = Some(grades::Term {
        season: (year - 1) as i16,
        kind: TermKind::Fall,
        total: 120,
        first: 1,
        cum: 3.0,
        ..Default::default()
    });
    w.people[i].walk_on = true;
    w.people[i].bg.money = 0.0;
    let (one, two) = (grades::session(year, 0), grades::session(year, 1));
    assert_eq!(one.1.days_to(two.0), 3);
    assert!(two.1.add(3) < w.dates.fall_camp, "the last sheet is in before the grades");
    for (d, y, k) in
        [(one.0.add(-1), year, 0), (one.0, year, 1), (two.0, year + 1, 0), (Date::ymd(year, 10, 1), year + 1, 0)]
    {
        assert_eq!(grades::next_summer(d), (y, k), "{d:?}");
    }
    w.today = one.0.add(3);
    let said = word::give(&mut w, id, word::On::Summer, Effort::Owns).unwrap();
    assert!(said.contains("1 class for 3 hours"), "{said}");
    week(&mut w, one.0.add(7));
    assert!(w.people[i].cal.going.is_none(), "the first session went on without him");
    week(&mut w, two.0);
    let g = w.people[i].cal.going.unwrap();
    assert!(g.sessions & 1 == 0 && (g.days == 5) == (g.sessions == 2), "{g:?}");
    // His university suspended him: he can't sign up and nobody blames him.
    w.training.words.clear();
    w.people[i].cal.going = None;
    w.people[i].cal.term = Some(grades::Term { short: grades::SHORT_SUSPENDED, ..Default::default() });
    w.today = Date::ymd(year, 5, 20);
    word::give(&mut w, id, word::On::Summer, Effort::Owns).unwrap();
    week(&mut w, one.0);
    word::monday(&mut w, one.0.add(7));
    assert_eq!(w.people[i].cal.going.unwrap().sessions, 0);
    assert_eq!((w.training.words[0].weeks[0].due, w.training.words[0].pace()), (0, word::Pace::New));
}

/// A man who can't be made eligible by a summer still banks its hours, and
/// one it can clear takes what he needs and more.
#[test]
fn a_man_out_for_the_fall_still_earns_the_hours() {
    let mut w = seat("college");
    let j = mine(&w);
    let i = men(&mut w, j, 1)[0];
    let season = w.year - 1;
    let short = |w: &mut World, short: u8, total: u16| {
        let q = &mut w.people[i];
        q.class_of = season - 1;
        q.cal.spring_ineligible = true;
        q.cal.term = Some(grades::Term {
            season: season as i16,
            kind: TermKind::Spring,
            took: 15,
            passed: 15,
            year: 24,
            total,
            first: 1,
            cum: 3.0,
            tried: 57,
            short,
            ..Default::default()
        });
        q.cal.going =
            Some(Going { season: season as i16, kind: TermKind::Summer, days: 40, sessions: 0b11, ..Going::default() });
        grades::summer(w);
        (w.people[i].cal.term.unwrap(), w.people[i].cal.spring_ineligible)
    };
    let (t, out) = short(&mut w, grades::SHORT_TERM, 54);
    assert_eq!((t.kind, t.took, out), (TermKind::Summer, 6, true));
    assert_eq!(t.short & grades::SHORT_TERM, grades::SHORT_TERM);
    let (t, _) = short(&mut w, grades::SHORT_PACE, 39);
    assert_eq!((t.kind, t.took), (TermKind::Summer, 9), "the hours he was short");
}

/// A summer class before his first fall leaves him a first-term man.
#[test]
fn a_summer_before_his_first_fall_is_no_first_term() {
    let mut w = seat("college");
    let j = mine(&w);
    let i = men(&mut w, j, 1)[0];
    let year = w.year;
    let q = &mut w.people[i];
    q.class_of = year;
    q.cal.term = None;
    q.cal.going =
        Some(Going { season: (year - 1) as i16, kind: TermKind::Summer, days: 40, sessions: 3, ..Going::default() });
    grades::summer(&mut w);
    let t = w.people[i].cal.term.unwrap();
    assert_eq!((t.kind, t.first, t.took), (TermKind::Summer, 1, 6));
    assert_eq!(t.total, u16::from(t.passed));
    w.today = Date::ymd(year, 9, 1);
    assert!(grades::first_term(&w, &w.people[i]));
}

/// A usual returning Division I scholarship man at a typical school, with
/// nothing to catch up on.
fn usual() -> summer::Case {
    summer::Case { classes: 0, must: None, pays: 1.0, money: 0.45, works: 0.0, school: 0.0, support: 0.5, home: 0.0 }
}

/// The seat world's college is Air Force, whose cadets have no summers of
/// their own: the same team as an ordinary school with athletic aid.
fn ordinary(w: &mut World, j: usize) {
    w.programs[j].real_name = "Utah State".into();
    assert_eq!(crate::world::ncaa::aid(&w.programs[j], w.year - 1), crate::world::ncaa::Aid::Athletic);
}

/// Who takes summer classes on his own comes from him and his situation:
/// each reason moves it the way it does in real life, none decides it alone.
#[test]
fn summer_school_is_his_own_choice() {
    type Change<'a> = &'a dyn Fn(&mut summer::Case);
    let base = usual();
    let at = |f: Change| {
        let mut c = base;
        f(&mut c);
        c.chance()
    };
    let paid = base.chance();
    println!("usual man {paid:.3}");
    let up: [(&str, Change); 7] = [
        ("a class behind", &|c| c.classes = 1),
        ("two behind", &|c| c.classes = 2),
        ("must for the workouts", &|c| (c.classes, c.must) = (2, Some(summer::Why::Workouts))),
        ("new on campus", &|c| c.must = Some(summer::Why::New)),
        ("works hard", &|c| c.works = 1.5),
        ("good in school", &|c| c.school = 1.5),
        ("well advised", &|c| c.support = 0.9),
    ];
    for (what, f) in up {
        println!("{what} {:.3}", at(f));
        assert!(at(f) > paid + 0.02 && at(f) < 0.95, "{what}");
    }
    assert!(at(&|c| c.home = -0.2) < paid, "his mother is ill");
    // A walk-on pays himself: what his family has decides, and it means
    // nothing to a man whose school pays.
    let own = |money: f64| at(&|c| (c.pays, c.money) = (0.0, money));
    println!("walk-on: poor {:.3}, typical {:.3}, rich {:.3}", own(0.1), own(0.45), own(0.9));
    assert!(own(0.1) < own(0.45) && own(0.45) < paid && own(0.9) > own(0.45));
    assert_eq!(at(&|c| c.money = 0.1), at(&|c| c.money = 0.9));
}

/// The rule on required summer workouts reads his record: 30 hours and a 2.2
/// GPA after his first year let him join them without a class, since 2014
/// and only in Division I; a cadet's summer is the academy's, and a man
/// short for the fall takes what he needs instead.
#[test]
fn the_summer_workouts_ask_for_school_or_a_record() {
    let mut w = seat("college");
    let j = mine(&w);
    ordinary(&mut w, j);
    let team = men(&mut w, j, 400);
    let year = w.year;
    // The share who sign up for the first session, on their own, with
    // `total` hours and a GPA after a year here.
    let share = |w: &mut World, d: crate::world::data::Division, y: i32, total: u16, cum: f32, new: bool| {
        w.programs[j].division = d;
        for &i in &team {
            let q = &mut w.people[i];
            (q.class_of, q.walk_on, q.cal.going, q.cal.spring_ineligible) = (y - 1, false, None, false);
            q.college_staff = if new { vec![] } else { vec![(y - 1, j, None, None)] };
            q.cal.term = Some(grades::Term {
                season: (y - 1) as i16,
                kind: TermKind::Spring,
                gpa: cum,
                cum,
                took: 15,
                passed: 15,
                year: total.min(30) as u8,
                total,
                tried: 30,
                first: 1,
                ..Default::default()
            });
        }
        w.today = grades::session(y, 0).0;
        let d = w.today;
        week(w, d);
        week(w, d.add(28));
        let went = team.iter().filter_map(|&i| w.people[i].cal.going).filter(|g| g.sessions > 0);
        let why = went.clone().map(|g| g.why).next();
        (went.count() as f64 / team.len() as f64, why)
    };
    use crate::world::data::Division::{D2, FBS};
    let clear = share(&mut w, FBS, year, 30, 3.0, false);
    let short = share(&mut w, FBS, year, 27, 3.0, false);
    let low = share(&mut w, FBS, year, 30, 2.1, false);
    let new = share(&mut w, FBS, year, 30, 3.0, true);
    let d2 = share(&mut w, D2, year, 27, 3.0, false);
    println!("30 hours {clear:?}, 27 {short:?}, a 2.1 GPA {low:?}, new {new:?}, Division II with 27 {d2:?}");
    assert_eq!((short.1, new.1), (Some(summer::Why::Workouts), Some(summer::Why::New)));
    assert_eq!((clear.1, d2.1), (Some(summer::Why::Ahead), Some(summer::Why::Degree)));
    assert!(short.0 > clear.0 + 0.2 && low.0 > clear.0 + 0.1 && new.0 > clear.0 + 0.1 && d2.0 < short.0 - 0.15);
    // Before the rule a class behind is only a class behind.
    let before = share(&mut w, FBS, 2013, 27, 3.0, false);
    assert!(before.0 < short.0 - 0.15 && before.1 == Some(summer::Why::Degree), "{before:?}");
    // A cadet.
    let name = std::mem::replace(&mut w.programs[j].real_name, "Navy".into());
    assert_eq!(share(&mut w, FBS, year, 27, 3.0, false).0, 0.0);
    w.programs[j].real_name = name;
    // Short for the fall: what he needs, not what he'd like (`grades::summer`).
    for &i in &team {
        let q = &mut w.people[i];
        (q.cal.going, q.cal.spring_ineligible) = (None, true);
        let t = q.cal.term.as_mut().unwrap();
        (t.season, t.short) = ((year - 1) as i16, grades::SHORT_PACE);
    }
    w.programs[j].division = FBS;
    week(&mut w, grades::session(year, 0).0);
    assert!(team.iter().all(|&i| w.people[i].cal.going.is_none()));
}

/// The same men go at the same rate on your team and on another, and a save
/// from before the choice opens.
#[test]
fn every_team_takes_summer_classes() {
    let mut w = seat("college");
    let j = mine(&w);
    ordinary(&mut w, j);
    let aid = |k: usize| crate::world::ncaa::aid(&w.programs[k], w.year - 1);
    let like = |k: usize| k != j && w.programs[k].division == w.programs[j].division && aid(k) == aid(j);
    let other = (0..w.programs.len()).find(|&k| like(k)).unwrap();
    let mut went = Vec::new();
    for k in [j, other] {
        let team = men(&mut w, k, 600);
        for &i in &team {
            w.people[i].bg.money = 0.45;
        }
        let (signed, hours, ..) = summer_of(&mut w, &team, None);
        println!("{}: {signed:?} of 600, {hours:.2} hours", w.programs[k].real_name);
        went.push(hours);
        let i = *team.iter().find(|&&i| w.people[i].cal.going.is_some_and(|g| g.sessions > 0)).unwrap();
        let mut v = serde_json::to_value(w.people[i].cal.going).unwrap();
        assert!(v.as_object_mut().unwrap().remove("why").is_some());
        let old: Going = serde_json::from_value(v).unwrap();
        assert_eq!(old.why, summer::Why::Word);
    }
    assert!((went[0] - went[1]).abs() < 0.8 && went[0] > 0.5, "{went:?}");
}
