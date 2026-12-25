//! The program's bar measure (lane PB0): the bar replayed in Rust gives
//! `program_bar.py`'s own numbers on every real path, the playoff's rounds
//! land on the right rungs in every era, the world's firing tables have the
//! real tables' shape, and an empty world prints. Sizes are the tool's job
//! (`cargo run --release --bin bar_check`), not this test's; no world is
//! played here.

use afm_engine::world::{World, WorldOptions};
use afm_tools::bar::{self, Bar, FbsSeason, FireRow, Out, Post};

#[test]
fn the_rust_replay_matches_the_real_script() {
    let real = bar::real_bar();
    let names: Vec<String> = real["paths"].as_object().unwrap().keys().cloned().collect();
    assert!(names.len() >= 8, "program_bar.json holds the real paths");
    for name in names {
        let rows = bar::replay_real(&real, &name);
        assert!(rows.len() >= 3, "{name}: its FBS seasons 2010-2025");
        for (year, rec, got, theirs) in rows {
            for (what, a, b) in [
                ("mark", got.mark, theirs.mark),
                ("bar before", got.bar_before, theirs.bar_before),
                ("heat", got.heat, theirs.heat),
                ("bank after", got.bank_after, theirs.bank_after),
            ] {
                assert!((a - b).abs() < 0.02, "{name} {year} {rec}: {what} {a:.3} against the script's {b:.3}");
            }
        }
    }
    let text = bar::real_text();
    assert!(text.contains("**Clemson**") && text.contains("national title"));
}

#[test]
fn the_bar_rises_fast_and_falls_slow_and_the_bank_pays_first() {
    let mut b = Bar::default();
    b.warm(2.0);
    let up = b.season(4.0);
    assert_eq!((up.bar_before, up.heat, up.bank_after), (2.0, 0.0, 2.0));
    assert!((b.bar.unwrap() - 2.8).abs() < 1e-9, "40% of the way up");
    // A season 1.0 under: the bank of 2 covers it all and keeps two thirds of the rest.
    let down = b.season(1.8);
    assert!(down.heat.abs() < 1e-9 && (down.bank_after - 2.0 / 3.0).abs() < 1e-9);
    assert!((b.bar.unwrap() - 2.6).abs() < 1e-9, "20% of the way down");
    // An empty bank: the shortfall is all heat.
    let mut cold = Bar { bar: Some(3.0), bank: 0.0 };
    assert!((cold.season(1.0).heat - 2.0).abs() < 1e-9);
}

#[test]
fn playoff_rounds_land_on_their_rungs_in_every_era() {
    // Four teams: one round before the title game, the semifinal.
    assert_eq!(bar::stage_of(1, 1), 3);
    // Twelve: the first round is the playoff, the second the quarterfinal.
    assert_eq!([bar::stage_of(1, 3), bar::stage_of(2, 3), bar::stage_of(3, 3)], [0, 2, 3]);
    // Twenty-four: a second round before the quarterfinal.
    assert_eq!([1, 2, 3, 4].map(|r| bar::stage_of(r, 4)), [0, 1, 2, 3]);
    let season = |year: i32, w: u32, stage: Option<u8>, champion: bool| FbsSeason {
        program: 0,
        year,
        w,
        l: 13 - w,
        power: true,
        conference_title: true,
        national_title: false,
        post: Some(Post { bowl: true, title_game: true, stage, champion }),
        coach: None,
    };
    // A twelve-team bye that lost its quarterfinal.
    let bye = season(2025, 11, Some(2), false).reached();
    assert!(bye.contains(&"quarterfinal") && !bye.contains(&"second round") && !bye.contains(&"semifinal"));
    // A four-team semifinal loser reaches no quarterfinal (there was none).
    let semi = season(2016, 12, Some(3), false).reached();
    assert!(semi.contains(&"semifinal") && !semi.contains(&"quarterfinal"));
    let champ = season(2028, 13, Some(4), true).reached();
    assert_eq!(champ.last(), Some(&"national title"));
    assert!(champ.contains(&"second round") && champ.contains(&"final"));
    // No log: no postseason rung, but the titles the world file keeps.
    let plain = FbsSeason { post: None, national_title: true, ..season(2020, 13, None, false) };
    assert!(!plain.reached().contains(&"bowl") && plain.reached().contains(&"national title"));
}

#[test]
fn the_world_s_reasons_read_as_the_real_tables_read_wikipedia() {
    for (why, out) in [
        ("fired", Some(Out::Forced)),
        ("fired during the season", Some(Out::Forced)),
        ("fired for cause", Some(Out::Forced)),
        ("not retained when his contract ran out", Some(Out::Forced)),
        ("left for another job", Some(Out::Left)),
        ("retired", Some(Out::Retired)),
        ("walked away on top", Some(Out::Retired)),
        ("resigned", Some(Out::Resigned)),
        ("stepped away for his family", Some(Out::Resigned)),
        ("not kept on after his interim spell", None),
    ] {
        assert_eq!(bar::out_of(why), out, "{why}");
    }
}

#[test]
fn the_world_s_tables_have_the_real_tables_shape() {
    let row = |wp: f64, bar: f64, out: Option<Out>| FireRow {
        year: 2020,
        program: 0,
        power: wp > 0.5,
        w: (wp * 12.0) as u32,
        l: 12 - (wp * 12.0) as u32,
        wp,
        bar,
        bowl_bar: Some(0.8),
        bowl: Some(wp > 0.5),
        prev_wp: Some(0.5),
        tenure: Some(3),
        banked: Some(0.0),
        out,
        in_season: false,
    };
    let rows = vec![row(0.2, 0.6, Some(Out::Forced)), row(0.7, 0.5, None), row(0.45, 0.7, Some(Out::Left))];
    let world = bar::fire_tables(&rows);
    let real = bar::real_firings();
    fn same(path: &str, real: &serde_json::Value, world: &serde_json::Value) {
        let Some(m) = real.as_object() else { return };
        if m.contains_key("seasons") {
            assert!(world["seasons"].is_u64(), "the world has no {path}");
            return;
        }
        for (k, v) in m {
            same(&format!("{path}/{k}"), v, &world[k]);
        }
    }
    for key in [
        "by_tier_and_record",
        "by_tier_and_gap",
        "by_bar_and_record",
        "by_tenure",
        "goodwill",
        "progress",
        "bowl_vs_bar",
    ] {
        same(key, &real[key], &world[key]);
    }
    assert_eq!(world["counts"]["forced"], 1);
    assert_eq!(world["by_tier_and_record"]["group_of_5"]["0.00-0.25"]["forced"], 1);
    let text = bar::fire_text(&rows, &real);
    assert!(text.contains("| forced out | 1 (33.3%) | 188 (9.4%) |"), "{text}");
}

#[test]
fn an_empty_world_prints() {
    let w = World::empty(WorldOptions { seed: 677, scale: 0.02, history_years: 0, ..Default::default() });
    let text = bar::world_text(&w, None);
    assert!(text.contains("## The FBS ladder") && text.contains("## The NFL ladder"));
}

#[test]
fn the_real_firings_below_the_fbs_read_whole() {
    let real = bar::real_lower();
    for (div, lo, hi) in [("fcs", 0.05, 0.1), ("d2", 0.02, 0.08), ("naia", 0.01, 0.06), ("d3", 0.005, 0.04)] {
        let d = &real["divisions"][div];
        let share = d["forced_share"].as_f64().unwrap();
        assert!((lo..hi).contains(&share), "{div}: {share}");
        let (i, a) = (d["in_season_share"].as_f64().unwrap(), d["after_share"].as_f64().unwrap());
        assert!((i + a - share).abs() < 0.001, "{div}: in season and after add up");
        assert!(d["listed_share"].as_f64().unwrap() > 0.1, "{div}: the pages read are whole");
    }
    let w = World::empty(WorldOptions { seed: 677, scale: 0.02, history_years: 0, ..Default::default() });
    let text = bar::forced_text(&w);
    assert!(text.contains("| In season | After it | Real |"), "{text}");
}

#[test]
fn the_real_changes_below_the_fbs_read_whole() {
    let real = bar::real_changes();
    for div in ["fcs", "d2", "naia", "d3"] {
        let d = &real["divisions"][div];
        let share = d["change_share"].as_f64().unwrap();
        assert!((0.1..0.25).contains(&share), "{div}: {share}");
        let whys: f64 = d["why"].as_object().unwrap().values().map(|v| v["share"].as_f64().unwrap()).sum();
        assert!((whys - share).abs() < 0.002, "{div}: the whys add up");
        let left = d["why"]["hired elsewhere"]["share"].as_f64().unwrap();
        assert!((0.02..0.1).contains(&left), "{div}: {left}");
    }
    let w = World::empty(WorldOptions { seed: 677, scale: 0.02, history_years: 0, ..Default::default() });
    let text = bar::changes_text(&w);
    assert!(
        text.contains("| Left for another job |") && text.contains("Where each new head coach came from"),
        "{text}"
    );
}
