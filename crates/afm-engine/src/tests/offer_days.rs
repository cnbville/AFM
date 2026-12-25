//! AI schools' offers and commitments on real days (thread "Make AI
//! schools offer on real days"): the weekly offers to underclassmen climb
//! between the old passes and match them on the passes' own days, the
//! recruiting weeks of the class signing next run every seventh day and on
//! the services' days, and a summer committer's own day falls inside his
//! window. A small college's class comes together over months, behind
//! Division I's (`small_college`): a few in the fall, more once Division I
//! has signed, the rest on February's signing day and in the spring.

use crate::calendar::anchors::{early_signing, signing_day, small_college_end, summer_enrollment};
use crate::calendar::{Date, Weekday, YearDates, date_text};
use crate::world::data::Division;
use crate::world::recruiting::{
    self, EARLY_OFFER_PASSES, SignStage, commit_day, early_want, first_wave, visited_leader,
};
use crate::world::scouting::services::decision_day;
use crate::world::small_college::Word;
use crate::world::{CommitTiming, Stage, Visit, World, WorldOptions, clock, hs_year, small_college};

#[test]
fn early_offers_climb_week_by_week() {
    let season = 2024;
    let jd = YearDates::new(season).junior_days.0;
    // The class of 2026 is offered from January 2024 to its junior days.
    let class_of = season + 2;
    assert!(early_want(season, jd, class_of, Date::ymd(2024, 1, 8)).is_none(), "before the first pass");
    let jan = early_want(season, jd, class_of, Date::ymd(2024, 1, 15)).unwrap();
    assert!(jan.2, "a pass's day is a services' look");
    assert!((jan.0 - EARLY_OFFER_PASSES[0].0).abs() < 1e-9 && (jan.1 - EARLY_OFFER_PASSES[0].1).abs() < 1e-9);
    let jun = early_want(season, jd, class_of, Date::ymd(2024, 6, 15)).unwrap();
    assert!((jun.0 - EARLY_OFFER_PASSES[1].0).abs() < 1e-9);
    // Mondays between the passes climb, and aren't looks.
    let mut d = Date::ymd(2024, 1, 16);
    let mut last = jan.0;
    let mut mondays = 0;
    while d < Date::ymd(2024, 6, 15) {
        if let Some((most, _, look)) = early_want(season, jd, class_of, d) {
            assert!(!look && most >= last && most <= jun.0, "{} {most}", date_text(d));
            last = most;
            mondays += 1;
        }
        d = d.add(1);
    }
    assert!((20..=22).contains(&mondays), "{mondays}");
    // Nothing goes out from the class's first wave on.
    assert!(early_want(season, jd, season + 1, first_wave(season + 1)).is_none());
}

#[test]
fn recruiting_weeks_and_services_days() {
    let y = YearDates::new(2025);
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 3, 20)), Some(0));
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 3, 27)), Some(0));
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 3, 21)), None);
    // The services' days run whether or not they fall on the week.
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 4, 30)), Some(1));
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 6, 15)), Some(2));
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 10, 31)), Some(4));
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 3, 13)), None);
    assert_eq!(clock::recruiting_week(&y, Date::ymd(2025, 12, 4)), None);
    let mut n = 0;
    let mut d = Date::ymd(2025, 3, 1);
    while d < Date::ymd(2025, 12, 31) {
        n += clock::recruiting_week(&y, d).is_some() as u32;
        d = d.add(1);
    }
    assert_eq!(n, 41, "37 weeks and four services' days off the week");
}

#[test]
fn a_summer_committer_decides_on_his_own_day() {
    let mut w = World::empty(WorldOptions { seed: 7, scale: 0.001, history_years: 0, ..Default::default() });
    w.add_class_aged(17);
    let spans = [40, 45, 68, 58, 30];
    let mut days = std::collections::HashSet::new();
    let mut p = w.people.iter().find(|p| p.stage == crate::world::Stage::HighSchool).unwrap().clone();
    for id in 0..400u32 {
        p.player.id = id;
        let wave = (id % 5) as u8;
        p.cal.commit_timing = Some(CommitTiming::Summer(wave));
        let d = commit_day(7, &p).unwrap();
        let (m, day) = clock::COMMIT_WAVES[wave as usize];
        let start = Date::ymd(p.class_of - 1, m, day);
        let july4 = Date::ymd(p.class_of - 1, 7, 4);
        assert!(d == july4 || (d > start && start.days_to(d) <= spans[wave as usize]), "wave {wave}: {}", date_text(d));
        days.insert(d.0);
    }
    assert!(days.len() > 150, "his own day, not a wave's: {}", days.len());
    p.cal.commit_timing = Some(CommitTiming::Early);
    assert!(commit_day(7, &p).is_none());
}

#[test]
fn an_official_to_the_leader_ends_the_wait() {
    let mut w = World::empty(WorldOptions { seed: 7, scale: 0.001, history_years: 0, ..Default::default() });
    w.add_class_aged(17);
    let mut p = w.people.iter().find(|p| p.stage == crate::world::Stage::HighSchool).unwrap().clone();
    p.cal.visits.clear();
    let race = [(3usize, 0.5), (8usize, 0.45)];
    let d = Date::ymd(2026, 6, 5);
    assert!(!visited_leader(&p, &race), "no visits");
    p.cal.visits.push((3, d, Visit::Unofficial));
    p.cal.visits.push((8, d, Visit::Official));
    assert!(!visited_leader(&p, &race), "an unofficial to the leader, an official to the next");
    p.cal.visits.push((3, d, Visit::Official));
    assert!(visited_leader(&p, &race));
    assert!(!visited_leader(&p, &[]), "no race");
}

#[test]
fn a_small_college_hears_from_its_class_over_months() {
    let options = WorldOptions { seed: 7, scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() };
    let mut w = World::empty(options);
    w.add_class_aged(17);
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool).unwrap();
    let season = w.people[i].class_of - 1;
    let (end, february) = (small_college_end(season), signing_day(season));
    assert_eq!((end.weekday(), end), (Weekday::Sat, YearDates::new(season).d2_regular_end));
    let winter = early_signing(season).unwrap().add(3);
    let mut p = w.people[i].clone();
    let mut days = std::collections::HashSet::new();
    for id in 0..400u32 {
        p.player.id = id;
        let mut on = |t: CommitTiming, to: Division| {
            p.cal.commit_timing = Some(t);
            small_college::word(7, &p, to)
        };
        // The earliest deciders in its season, the next once it is over, the
        // big middle once Division I has signed.
        for (wave, from, to) in [
            (0, Date::ymd(season, 9, 1), end),
            (1, end.add(1), Date::ymd(season, 11, 30)),
            (2, winter, Date::ymd(season + 1, 1, 31)),
        ] {
            let Word::Own(d) = on(CommitTiming::Summer(wave), Division::NAIA) else {
                panic!("{wave}: a day of his own")
            };
            assert!(d >= from && d <= to, "{wave}: {}", date_text(d));
            days.insert(d.0);
        }
        for wave in [3, 4] {
            assert_eq!(on(CommitTiming::Summer(wave), Division::D3), Word::SigningDay(february));
        }
        // The late ones wait for the price at a private college, and fewer
        // of them at a Division II school.
        assert_eq!(on(CommitTiming::Early, Division::D2), Word::SigningDay(february));
        for (t, to) in [
            (CommitTiming::Early, Division::D3),
            (CommitTiming::Early, Division::NAIA),
            (CommitTiming::Late, Division::D2),
            (CommitTiming::Late, Division::D3),
        ] {
            let Word::Spring(d) = on(t, to) else { panic!("{t:?} at {to:?}: the spring") };
            assert_eq!(d.weekday(), Weekday::Wed);
            assert!(d > february && d <= summer_enrollment(season + 1), "{}", date_text(d));
            days.insert(d.0);
        }
    }
    assert!(days.len() > 140, "days of their own: {}", days.len());

    // His own plan for the day he decides follows who is after him.
    let find = |d: Division| w.programs.iter().position(|x| x.division == d).unwrap();
    let (d2, naia, fcs) = (find(Division::D2), find(Division::NAIA), find(Division::FCS));
    let set = |w: &mut World, t: CommitTiming, offers: &[usize]| {
        w.people[i].cal.commit_timing = Some(t);
        w.people[i].cal.offers = offers.to_vec();
        w.people[i].cal.early_offers.clear();
    };
    for (t, offers, to) in [
        (CommitTiming::Summer(1), &[d2][..], Division::D2),
        (CommitTiming::Early, &[naia, d2][..], Division::D2),
        (CommitTiming::Early, &[naia][..], Division::NAIA),
    ] {
        set(&mut w, t, offers);
        assert_eq!(decision_day(&w, i), Some(small_college::word(7, &w.people[i], to).day()), "{t:?}");
    }
    // One Division I offer, or none at all, and his own day stands.
    for offers in [&[d2, fcs][..], &[][..]] {
        set(&mut w, CommitTiming::Summer(2), offers);
        assert_eq!(decision_day(&w, i), commit_day(7, &w.people[i]), "{offers:?}");
    }
}

/// Every high schooler left decides on `t`'s day.
fn all_decide(w: &mut World, t: CommitTiming) {
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        p.cal.commit_timing = Some(t);
    }
}

#[test]
fn no_small_college_is_promised_a_class_in_june() {
    let mut w = super::legacy::seat("scholarship");
    w.add_class_aged(17);
    all_decide(&mut w, CommitTiming::Summer(0));
    let class = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).max().unwrap();
    let season = class - 1;
    let mut to = |d: Date, stage: SignStage| {
        w.today = d;
        w.announcements.clear();
        recruiting::signing_stage(&mut w, stage, season);
        let mut n = [0; 2];
        for a in &w.announcements {
            n[small_college::late(w.programs[a.3].division) as usize] += 1;
        }
        n
    };
    let june = to(Date::ymd(season, 6, 18), SignStage::Summer(2));
    assert!(june[0] > 0, "Division I has its commitments: {june:?}");
    // Once its season is over the earliest deciders have all come round.
    let november = to(small_college_end(season).add(1), SignStage::Summer(4));
    assert!(november[1] > 10 * june[1], "a small college waited for them: {june:?}, {november:?}");
}

#[test]
fn a_small_class_fills_from_december_to_june() {
    let mut w = super::legacy::seat("scholarship");
    for _ in 0..3 {
        w.add_class_aged(17);
    }
    let class = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).max().unwrap();
    let season = class - 1;
    let small = |w: &World, j: usize| small_college::late(w.programs[j].division);
    let signed = |w: &World| -> Vec<(usize, usize, Date)> {
        let to = |(i, p): (usize, &crate::world::Person)| p.cal.signed.map(|s| (i, s.program, s.date));
        w.people.iter().enumerate().filter(|x| x.1.stage == Stage::HighSchool).filter_map(to).collect()
    };
    // Division I signs in December; a small college's recruits only tell it
    // then when they'll give their word.
    all_decide(&mut w, CommitTiming::Summer(2));
    let december = early_signing(season).unwrap();
    w.today = december;
    w.announcements.clear();
    recruiting::signing_stage(&mut w, SignStage::Early, season);
    assert!(!signed(&w).is_empty() && signed(&w).iter().all(|s| !small(&w, s.1)));
    assert!(!w.announcements.is_empty());
    for a in &w.announcements {
        assert!(small(&w, a.3) && a.0 >= december.add(3) && a.0 <= Date::ymd(season + 1, 1, 31), "{}", date_text(a.0));
    }
    // A day of their own each, and the word he gives says when it was.
    let (first, last) = (w.announcements.iter().map(|a| a.0).min(), w.announcements.iter().map(|a| a.0).max());
    assert!(first.unwrap().days_to(last.unwrap()) > 20, "spread over the winter");
    let words: Vec<_> = std::mem::take(&mut w.announcements);
    let mut played = hs_year::new_season(&w);
    for state in played.states.iter_mut() {
        (state.developed, state.done) = (true, true);
    }
    w.hs_season = Some(played);
    recruiting::commit_now(&mut w, words[0].1, words[0].3, words[0].0, words[0].4);
    let line = w.people[words[0].1].notes.last().unwrap().clone();
    assert!(line.contains("after his senior season"), "{line}");
    w.people[words[0].1].cal.commit = None;

    // In February the late deciders keep a small college's place open.
    all_decide(&mut w, CommitTiming::Late);
    let before = signed(&w).len();
    let february = signing_day(season);
    w.today = february;
    recruiting::signing_stage(&mut w, SignStage::Final, season);
    assert!(signed(&w).len() > before, "the others sign");
    assert!(signed(&w).iter().all(|s| !small(&w, s.1)), "nobody answers a small college that day");
    let open: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].cal.late && small_college::answers_in_spring(&w, &w.people[i]))
        .collect();
    assert!(open.len() >= 5, "{}", open.len());
    // Then each answers on his own Wednesday, and nearly all find a place.
    while w.today < summer_enrollment(class) {
        w.today = w.today.add(1);
        recruiting::late_signing_day(&mut w);
    }
    let day = |i: usize| w.people[i].cal.signed.map(|s| s.date);
    let on_his: usize = open
        .iter()
        .filter(|&&i| day(i) == Some(recruiting::late_day(w.options.seed, &w.people[i], w.people[i].class_of)))
        .count();
    let ever = open.iter().filter(|&&i| day(i).is_some()).count();
    assert!(on_his * 4 >= open.len() * 3 && ever * 4 >= open.len() * 3, "{on_his} and {ever} of {}", open.len());
}
