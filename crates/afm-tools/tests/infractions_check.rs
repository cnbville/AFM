//! The infractions measure (lane IF0): the real targets parse with every
//! figure the report reads, the book prints every body, and a world's
//! built cases are counted where they are kept. Sizes are the tool's job
//! (`cargo run --release --bin infractions_check`), not this test's; the
//! world here is an empty one, so no history is played.

use afm_engine::calendar::Date;
use afm_engine::world::data::Division;
use afm_engine::world::ncaa::Case;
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
    w.programs[j].era.cases.push(Case {
        year,
        money: 200_000.0,
        players: 2,
        scholarships: 13,
        postseason_years: 1,
        show_cause: None,
    });
    let m = inf::measure(&w);
    assert_eq!(m.cases.len(), 1);
    assert_eq!((m.cases[0].program, m.cases[0].scholarships, m.cases[0].yours), (j, 13, false));
    assert!(m.fbs > 0 && m.practice_cases == 0 && m.sold == 0);
    let text = inf::world_text(&m, &inf::real());
    assert!(text.contains("the House era") && !text.contains("NaN"), "{text}");
}
