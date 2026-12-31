//! His own hours: what they are worth, what moves them and what your talks
//! do. All on small generated worlds, never a user's save.

use super::*;
use crate::same::Same;
use crate::tests::legacy;
use crate::world::folk::life::Happening;

fn man(parts: &[(Cause, f64)], asked: f64) -> Own {
    let mut own = Own { typical: typical(Tier::College), parts: [0.0; CAUSES], asked, sworn: 0.0, spot: None };
    for &(c, v) in parts {
        own.parts[c as usize] = v;
    }
    own
}

#[test]
fn twice_the_hours_teach_two_fifths_more() {
    assert!((worth(2f64.same_ln()) - 2f64.sqrt()).abs() < 1e-9);
    assert!((worth(0.5f64.same_ln()) - 0.5f64.sqrt()).abs() < 1e-9);
    // Nobody lives in the film room, and nobody does nothing at all.
    assert_eq!(worth(5.0), worth(MOST.same_ln()));
    assert_eq!(worth(-9.0), worth(LEAST.same_ln()));
    assert_eq!(man(&[], 0.0).hours(), 5.0);
    assert_eq!(man(&[], 0.0).worth(), 1.0);
    assert_eq!(man(&[(Cause::Drive, 3.0)], 2.0).hours(), 15.0);
}

#[test]
fn the_reasons_add_up_to_his_hours() {
    let cases: [&[(Cause, f64)]; 4] = [
        &[(Cause::Drive, 0.5), (Cause::Fight, 0.2), (Cause::Mood, -0.1)],
        &[(Cause::Drive, -0.4), (Cause::Job, 0.1)],
        &[(Cause::Drive, 0.3), (Cause::Mood, -0.3)],
        &[],
    ];
    for parts in cases {
        let own = man(parts, 1.0);
        let moved: f64 = Cause::ALL.iter().map(|&c| own.moved(c)).sum();
        assert!((own.typical + moved + own.asked - own.hours()).abs() < 1e-9, "{parts:?}");
        for &(c, v) in parts {
            assert!(own.moved(c) * v > 0.0, "{c:?} pulls the wrong way");
        }
    }
}

#[test]
fn the_fight_for_a_job_brings_hours_and_a_long_line_takes_them() {
    let w = legacy::seat("nfl");
    let i = w.training_team().unwrap().roster[0];
    let hours = |starts, gap, rival| {
        let spot = Some(Spot { starts, gap, rival, ..Default::default() });
        read(&w.people[i], Tier::Pro, (w.year, w.today), Life { spot, ..Default::default() }).hours()
    };
    let near = Some(0);
    assert!(hours(true, 1.0, near) > hours(true, 15.0, near));
    assert!(hours(false, 1.0, near) > hours(false, 15.0, near));
    assert!(hours(true, 1.0, near) > hours(false, 1.0, near));
    // With nobody behind him there is no fight.
    assert!(hours(true, 0.0, None) < hours(true, 1.0, near));
}

/// Stuck on the bench, the usual man lets go and a fighter works more, and
/// his page says which.
#[test]
fn a_fighter_stuck_on_the_bench_works_more() {
    let mut w = legacy::seat("nfl");
    let i = w.training_team().unwrap().roster[0];
    let mut buried = |over: f64| {
        let a = Attr::Competitiveness;
        w.people[i].player.attributes.set(a, trait_norm(Level::NFL, a) + over);
        let spot = Some(Spot { starts: false, gap: 12.0, rival: Some(0), ..Default::default() });
        let own = read(&w.people[i], Tier::Pro, (w.year, w.today), Life { spot, ..Default::default() });
        let part = own.moved(Cause::Buried);
        (part, reasons(&w, i, &own).into_iter().find(|r| r.hours == part).unwrap().words)
    };
    let (usual, fighter) = (buried(0.0), buried(15.0));
    assert!(usual.0 < -0.5 && !usual.1.contains("can't stand"), "{usual:?}");
    assert!(fighter.0 > 0.5 && fighter.1.contains("can't stand"), "{fighter:?}");
}

/// The same two boys: hardly apart at home, far apart at college, and a
/// fifth apart as pros (`own_hours_put_a_fifth_between_two_typical_pros`).
/// Who will work at college shows in nobody's forecast of a boy.
#[test]
fn his_habits_show_once_he_leaves_home() {
    let man = |work_ethic: f64| {
        let who = crate::player::ProspectOptions { id: Some(1), ..Default::default() };
        let mut p = crate::player::generate_prospect(&mut crate::rng::Rng::new("habits"), who).personality;
        p.work_ethic = work_ethic;
        p
    };
    let (lazy, driven) = (man(6.5), man(13.5));
    let apart = |l| usual_worth(&driven, l) / usual_worth(&lazy, l) - 1.0;
    let (school, college, pro) = (apart(Level::HS), apart(Level::FBS), apart(Level::NFL));
    assert!(school < 0.12 && (0.25..0.45).contains(&pro) && college > 0.5, "{school:.2} {college:.2} {pro:.2}");
    let seen = foreseen(&driven, Level::HS, Level::FBS) / foreseen(&lazy, Level::HS, Level::FBS) - 1.0;
    assert!((seen - school).abs() < 0.01, "{seen:.2} of {school:.2}");
    // The usual man of a level works as its usual man there.
    assert_eq!(usual_there(Level::FCS, Level::FCS), 1.0);
    assert!(usual_there(Level::FBS, Level::NFL) < 0.9);
}

#[test]
fn every_spot_is_lined_up_by_rating() {
    let mut w = legacy::seat("nfl");
    w.start_open_development();
    let roster = w.training_team().unwrap().roster;
    let league = spots(&w, usual(&w));
    w.career.as_mut().unwrap().rooms = Some(league.1);
    let (league, ours) = (league.0, team_spots(&w, &roster));
    let mut qbs: Vec<usize> = roster.iter().copied().filter(|&i| w.people[i].player.position == Position::QB).collect();
    qbs.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()));
    assert!(qbs.len() >= 2);
    let (first, second) = (ours[&qbs[0]], ours[&qbs[1]]);
    assert!(first.starts && !second.starts);
    assert_eq!((first.rival, second.rival), (Some(qbs[1] as u32), Some(qbs[0] as u32)));
    assert_eq!(first.gap, second.gap);
    // The league's read and the team's own are the same read.
    for i in roster {
        assert_eq!(league[i], ours.get(&i).copied());
    }
}

/// Cain's yes of 2026-12-24: about a fifth between two typical players.
#[test]
fn own_hours_put_a_fifth_between_two_typical_pros() {
    let w = legacy::seat("nfl");
    let pros: Vec<f64> =
        everyone(&w).into_iter().flatten().filter(|o| o.typical == typical(Tier::Pro)).map(|o| o.worth()).collect();
    assert!(pros.len() > 1000, "{}", pros.len());
    let n = pros.len() as f64;
    let mean = pros.iter().sum::<f64>() / n;
    let sd = (pros.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n).sqrt();
    assert!((0.95..1.08).contains(&mean), "{mean}");
    assert!((0.15..0.25).contains(&(sd / mean)), "{sd} around {mean}");
}

/// The ones who worked are the ones who made it, so the higher the level the
/// harder its usual man works. His hours count beside those men's: a league
/// of hard workers learns no faster than another, and the man the rest of
/// his league has caught up with learns less than he did.
#[test]
fn a_man_works_beside_his_own_level() {
    let mut w = legacy::seat("nfl");
    let pros: Vec<usize> =
        (0..w.people.len()).filter(|&i| level(&w.people[i], &w.programs) == Some(Level::NFL)).collect();
    let league = |w: &World| {
        let all = everyone(w);
        let his = |i: usize| all[i].unwrap().worth();
        (pros.iter().map(|&i| his(i)).sum::<f64>() / pros.len() as f64, his(pros[0]))
    };
    let (before, usual_then) = (league(&w), usual(&w)[Level::NFL as usize]);
    for &i in &pros[1..] {
        w.people[i].player.personality.work_ethic += 3.0;
    }
    let (after, usual_now) = (league(&w), usual(&w)[Level::NFL as usize]);
    assert!((after.0 - before.0).abs() < 0.02, "{before:?} to {after:?}");
    assert!(after.1 < before.1 - 0.05, "{before:?} to {after:?}");
    assert!((usual_now - usual_then - 0.26).abs() < 0.01, "{usual_then} to {usual_now}");
}

/// A fighter is one beside the men he plays with. What the men who dress
/// have is above most of a roster, and read on it whole levels let their
/// work go behind a starter (their usual man lost a third of his hours).
#[test]
fn a_fighter_is_one_beside_the_men_around_him() {
    let mut w = legacy::seat("nfl");
    let a = Attr::Competitiveness;
    let pros: Vec<usize> =
        (0..w.people.len()).filter(|&i| level(&w.people[i], &w.programs) == Some(Level::NFL)).collect();
    let buried = |w: &World| {
        let all = everyone(w);
        let parts: Vec<f64> = pros
            .iter()
            .map(|&i| all[i].unwrap())
            .filter(|o| !o.spot.unwrap().starts)
            .map(|o| o.parts[Cause::Buried as usize])
            .collect();
        parts.iter().sum::<f64>() / parts.len() as f64
    };
    let before = buried(&w);
    for &i in &pros {
        let had = w.people[i].player.attributes.get(a);
        w.people[i].player.attributes.set(a, had - 8.0);
    }
    let after = buried(&w);
    assert!((after - before).abs() < 0.01, "{before} to {after}");
    // The usual man still loses a little heart, not a third of his work.
    assert!((-0.25..0.0).contains(&before), "{before}");
}

#[test]
fn your_talk_moves_his_hours_and_wears_off() {
    let mut w = legacy::seat("nfl");
    let i = w.training_team().unwrap().roster[0];
    let id = w.people[i].player.id;
    // A standard career keeps its fixed work ethic.
    assert_eq!(moved_by_talk(&mut w, id, 0.3), None);
    assert!(w.training.urged.is_empty());
    w.career.as_mut().unwrap().open_development = true;
    let talk = |w: &World| (seat::hours_of(w, i).unwrap().parts[Cause::Talk as usize] * 1000.0).round() / 1000.0;
    let before = seat::hours_of(&w, i).unwrap().hours();
    let said = moved_by_talk(&mut w, id, 0.3).unwrap();
    assert!(said.contains(&w.people[i].name) && said.contains("up from"), "{said}");
    let after = seat::hours_of(&w, i).unwrap();
    assert!(after.hours() > before);
    assert_eq!(seat::team_hours(&w)[&i], after);
    assert!(reasons(&w, i, &after).iter().any(|r| r.words.starts_with("Your talk with him on ")));
    // The same thing said again that day counts once, at its strongest.
    moved_by_talk(&mut w, id, 0.2);
    assert_eq!(talk(&w), 0.3);
    moved_by_talk(&mut w, id, 0.35);
    assert_eq!(talk(&w), 0.35);
    // Half of it is left after five weeks, and nothing after ten.
    let day = w.today;
    w.today = day.add(35);
    assert_eq!(talk(&w), 0.175);
    w.today = day.add(70);
    assert_eq!(talk(&w), 0.0);
    // A word that puts him off it takes hours, as far as a man can go.
    for k in 1..4 {
        w.today = day.add(70 + k);
        moved_by_talk(&mut w, id, -0.3);
    }
    assert_eq!(talk(&w), -0.4);
}

#[test]
fn what_goes_on_at_home_takes_his_hours_for_three_months() {
    let mut w = legacy::seat("nfl");
    w.career.as_mut().unwrap().open_development = true;
    let i = w.training_team().unwrap().roster[0];
    let id = w.people[i].player.id;
    w.folk.life.events.retain(|h| h.id != id);
    let day = w.today;
    let home = |w: &World| seat::hours_of(w, i).unwrap();
    let before = home(&w);
    assert_eq!(before.parts[Cause::Home as usize], 0.0);
    w.folk.life.events.push(Happening { id, event: Event::ParentIll, date: day, told: false });
    let after = home(&w);
    assert!(after.hours() < before.hours());
    // You see that something is up, and what it is once he told you.
    let words = |w: &World| {
        let own = home(w);
        reasons(w, i, &own).into_iter().find(|r| r.hours == own.moved(Cause::Home)).unwrap().words
    };
    assert_eq!(words(&w), "Something is going on that he hasn't told you about.");
    w.folk.life.events.last_mut().unwrap().told = true;
    assert_eq!(words(&w), format!("He {}.", Event::ParentIll.words()));
    w.today = day.add(90);
    assert_eq!(home(&w).parts[Cause::Home as usize], 0.0);
}

/// At college what a man does on his own counts most as a freshman and least
/// at the end (`PAYS`); at home, in the NFL and for the usual man it counts
/// as it stands. A true freshman is 19 while his first year plays, so the
/// table's years are the ones it says.
#[test]
fn extra_work_teaches_most_in_the_first_college_years() {
    let worker = worth(2f64.same_ln());
    let by_year: Vec<f64> = (19..=23).map(|age| pays(worker, age, Level::FBS)).collect();
    assert!(by_year[0] > worker && by_year[1] > worker && by_year[2] < worker, "{by_year:.2?} of {worker:.2}");
    assert!(by_year.windows(2).all(|x| x[0] >= x[1]) && by_year[4] > 1.0, "{by_year:.2?}");
    for age in 14..=23 {
        assert_eq!((pays(worker, age, Level::HS), pays(worker, age, Level::NFL)), (worker, worker));
        assert_eq!(pays(1.0, age, Level::FCS), 1.0);
    }
    // The slacker catches up a little for the same reason.
    assert!(pays(0.7, 19, Level::FBS) < 0.7 && pays(0.7, 22, Level::FBS) > 0.9);

    let class = crate::career::simulate_cohort(crate::career::CohortOptions::new(2_000, "first year").open());
    let mut men = 0;
    for r in &class.records {
        let first = r.player.history.iter().find(|s| s.level.is_college());
        if let Some(first) = first {
            // His season's row keeps his age as the year opened.
            assert_eq!(first.age + 1, 19, "his first college year");
            men += 1;
        }
    }
    assert!(men > 50, "{men} went on to college");
}
