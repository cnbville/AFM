//! The infractions measure (lane IF0): the real targets parse with every
//! figure the report reads, the book prints every body, and a world's
//! built cases and acts (lane IF2) are counted where they are kept. Sizes are the tool's job
//! (`cargo run --release --bin infractions_check`), not this test's; the
//! world here is an empty one, so no history is played.

use afm_engine::calendar::Date;
use afm_engine::calendar::infractions::{Body, RuleId};
use afm_engine::world::data::Division;
use afm_engine::world::infractions as store;
use afm_engine::world::{World, WorldOptions};
use afm_tools::infractions as inf;

#[test]
fn the_real_targets_hold_what_the_report_reads() {
    let r = inf::real();
    for key in ["source", "years", "status", "holes"] {
        assert!(r[key].is_string(), "infractions.json has no {key}");
    }
    let text = inf::real_text(&r);
    assert!(!text.contains("NaN"), "a figure the report reads is missing:\n{text}");
    assert!(text.contains("348 leads") && text.contains("30 Division I decisions"));
}

#[test]
fn the_book_prints_every_body_and_era() {
    let text = inf::book_text(Date::ymd(2026, 12, 9));
    for body in ["NCAA", "College Sports Commission", "State association", "NFL league office"] {
        assert!(text.contains(&format!("## {body}")), "{body} missing");
    }
    assert!(text.contains("A ghost transfer (Level II)"));
    let old = inf::book_text(Date::ymd(2005, 9, 1));
    assert!(old.contains("Paying a recruit (major)") && old.contains("## College Sports Commission (0 rules)"));
    let eras = inf::eras_text();
    assert!(eras.contains("2013-08-01") && eras.contains("NIL as a recruiting inducement no longer enforced"));
}

#[test]
fn a_world_s_built_cases_are_counted() {
    let mut w = World::empty(WorldOptions { seed: 467, scale: 0.02, history_years: 0, ..Default::default() });
    let j = w.programs.iter().position(|p| p.division == Division::FBS).expect("an FBS program");
    let year = w.year;
    let acts: Vec<u32> = [120_000.0, 80_000.0]
        .iter()
        .map(|&d| {
            let mut a =
                store::Act::new(&w, RuleId::RecruitInducement, store::Org::Program(j), store::Party::Booster(j));
            a.dollars = d;
            store::act(&mut w, a)
        })
        .collect();
    let case =
        store::Case::new(&w, store::Forum::Rules(Body::Ncaa), store::Org::Program(j), store::Channel::Enforcement)
            .ruled(
                &w,
                vec![
                    store::Penalty::Scholarships { total: 13, a_season: 5, until: year + 3 },
                    store::Penalty::Postseason { years: 1, until: year + 1 },
                ],
            );
    store::open(&mut w, case, &acts);
    // Lane IF2: a compliance aide's slip, a mistake nobody has found.
    let at = store::Org::Program(j);
    let mut slip =
        store::Act::new(&w, RuleId::ImpermissibleContact, at, store::Party::Aide(at, store::Aide::Compliance));
    slip.willful = false;
    let slip = store::act(&mut w, slip);
    // Lane IF3: the slip came out to the compliance office.
    store::knowers::lead(
        &mut w,
        slip,
        store::Channel::Office,
        Some((store::Party::Aide(at, store::Aide::Compliance), store::Part::Did)),
    );
    let m = inf::measure(&w);
    assert_eq!(m.cases.len(), 1);
    assert_eq!((m.cases[0].program, m.cases[0].scholarships, m.cases[0].yours), (j, 13, false));
    assert_eq!((m.cases[0].money, m.cases[0].postseason_years), (200_000.0, 1));
    assert_eq!((m.acts, m.acts_out, m.all_cases), (3, 3, 1));
    assert_eq!((m.leads, m.leads_by_channel[2], m.tellers[0]), (1, 1, 1));
    assert!(m.knowers_per_act >= 1.0);
    assert!(m.fbs > 0 && m.practice_cases == 0 && m.sold == 0);
    assert_eq!((m.willful, m.mistakes, m.mistakes_d1, m.going), (2, 1, 1, 0));
    assert_eq!(m.by_rule.iter().map(|r| r.1).sum::<usize>(), 3);
    let who = |name: &str| m.by_who[inf::WHO.iter().position(|&n| n == name).unwrap()];
    assert_eq!((who("boosters (older files)"), who("staff aides"), who("you")), (2, 1, 0));
    assert_eq!(m.by_era.iter().sum::<usize>(), 3);
    assert!(m.passed.is_empty());
    let text = inf::world_text(&m, &inf::real());
    assert!(text.contains("the House era") && !text.contains("NaN"), "{text}");
    assert!(text.contains("Acts people chose") && text.contains("staff aides 1"), "{text}");
    assert!(text.contains("Who knew and who told") && text.contains("the compliance office 1"), "{text}");
    // Lane IF4: the school reported its office's slip right away.
    assert_eq!((m.office_told, m.reported, m.kept, m.self_reported, m.to_body), (1, 1, 0, 1, 1));
    assert!(text.contains("## The compliance offices (lane IF4)") && text.contains("reported 1, sat on 0"), "{text}");
    // Lane IF5: a case written before the desks has no steps, so the desks'
    // rows count none of it.
    assert_eq!(m.stages.iter().sum::<usize>(), 0);
    assert!(text.contains("## The college case (lane IF5)"), "{text}");
}
