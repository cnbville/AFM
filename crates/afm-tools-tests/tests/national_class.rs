//! Simulates one full US high school class (250,000 freshmen) from age 14 to
//! the end of every pro career, and checks the outcomes against real-world
//! rates. Bands are wide enough to be seed-stable but tight enough to fail if
//! the model drifts into fantasy. (Ported from the TypeScript model's tests.)

use std::sync::LazyLock;

use afm_engine::career::{
    CohortOptions, CohortResult, CollegeLevel, PortalOutcome, TransferReason, draft_round, simulate_cohort,
};
use afm_engine::player::{Level, PlayingTime};
use afm_engine::positions::Position;
use afm_tools::stats::{Summary, last_ages, mean, median, summarize};

static CLASS: LazyLock<(CohortResult, Summary)> = LazyLock::new(|| {
    let result = simulate_cohort(CohortOptions::new(250_000, "national-class"));
    let s = summarize(&result);
    (result, s)
});

/// The ages quarterbacks' and backs' careers of 4+ seasons end at.
struct Ends {
    qb: Vec<f64>,
    rb: Vec<f64>,
}

fn ends(class: &CohortResult) -> Ends {
    Ends { qb: last_ages(&class.records, Position::QB), rb: last_ages(&class.records, Position::RB) }
}

/// 31 more classes, for what one class can't show.
static MORE: LazyLock<Vec<(Summary, Ends)>> = LazyLock::new(|| {
    (1..32)
        .map(|k| {
            let class = simulate_cohort(CohortOptions::new(250_000, format!("reach-{k}").as_str()));
            (summarize(&class), ends(&class))
        })
        .collect()
});

/// The mean over all 32 classes.
fn mean_of(read: impl Fn(&Summary) -> f64) -> f64 {
    (read(s()) + MORE.iter().map(|(more, _)| read(more)).sum::<f64>()) / (MORE.len() + 1) as f64
}

fn s() -> &'static Summary {
    &CLASS.1
}
fn result() -> &'static CohortResult {
    &CLASS.0
}

#[test]
fn develops_high_schoolers_steadily() {
    let s = s();
    assert!(s.hs.freshman_overall.mean > 15.0 && s.hs.freshman_overall.mean < 32.0);
    assert!(s.hs.senior_overall.mean > s.hs.freshman_overall.mean + 5.0);
    // Five-star seniors are far ahead of their class but not yet pro-ready.
    assert!(s.hs.five_star_senior_overall > s.hs.senior_overall.p99);
    assert!(s.hs.five_star_senior_overall < s.draft.rookie_overall.median);
}

#[test]
fn gives_four_and_five_stars_only_to_players_who_dominate_high_school() {
    let r = &s().recruiting;
    // Five stars need a top-100 senior film; with athlete-first positions the
    // 100th senior on film can rate 85 among seniors (seen on this class).
    assert!(r.five_star_senior_min >= 85, "{r:?}");
    // Almost none of the top 500-odd seniors goes unranked or ends up below FCS,
    // and few of the national top 100 miss out on four stars: those 90+ among
    // seniors below four stars read 4 to 15 a class over eleven classes on main
    // of 2026-12-22 (mean 8.4; seed4 15, this class 11) and 4 to 15 with the
    // rooms in the later position looks (mean 7.9; this class 15), so the bar
    // sits past the classes' own spread.
    assert!(r.top_seniors_unranked <= 2);
    assert!((r.top_seniors_at_d2_or_none as f64) < r.top_seniors as f64 * 0.03);
    assert!(r.top100_seniors_below_four_stars < 20, "{r:?}");
    assert_eq!(r.blue_chip_specialists, 0);
}

#[test]
fn still_lets_staffs_sign_unranked_players_they_like_on_film() {
    // Film line C gives two stars to most of the top 6,500 seniors, so fewer signees are unranked.
    assert!(s().recruiting.unranked_signed_fbs_or_fcs > 40);
    assert!(s().recruiting.level80_seniors_with_no_offer < 40);
}

#[test]
fn judges_each_player_against_his_own_position() {
    let r = &s().recruiting;
    // Quarterbacks mature late but are as likely as anyone to be among the best
    // seniors, read among the top 500 or so (some 30 quarterbacks a class): over
    // eight classes 0.75 to 1.26 on main of 2026-12-22, where among the top 120
    // (some 7) one class read 0.31 and another 1.69.
    assert!(r.qb_top_senior_ratio > 0.6 && r.qb_top_senior_ratio < 1.6);
    assert!(r.blue_chip_qbs > 8);
    assert!(r.five_star_positions >= 6);
}

#[test]
fn has_off_field_and_academic_trouble_in_college_at_believable_rates() {
    let t = &s().trouble;
    assert!(t.per_college_season > 0.015 && t.per_college_season < 0.05);
    // Some dismissed players leave the game, the rest start over a level down.
    assert!(t.left_football > 0);
    assert!(s().small_schools.transfer_routes.get("FBS>FCS").copied().unwrap_or(0) > 0);
    // A second suspension at the same school is a dismissal.
    assert_eq!(t.suspended_twice_at_one_school, 0);
}

#[test]
fn drafts_recruits_at_realistic_rates_by_star_rating() {
    let r = &s().draft_rate_by_stars;
    // A class has about 33 five-stars, so one of them moves the rate 3
    // points: 0.70 to 0.88 over eight classes, 0.79 on average, before and
    // after update 3 lane 1's bodies (it asked under 0.85).
    assert!(r.five > 0.4 && r.five < 0.9, "{r:?}");
    assert!(r.four > 0.12 && r.four < 0.4);
    assert!(r.three > 0.02 && r.three < 0.1);
    assert!(r.two < r.three);
    assert!(r.unranked < r.two);
}

#[test]
fn still_finds_a_share_of_draftees_among_low_rated_and_small_school_players() {
    let d = &s().drafted_share_by_stars;
    assert!(d.five > 0.03 && d.five < 0.15, "{d:?}");
    assert!(d.four > 0.2 && d.four < 0.45);
    // Seeds give 0.10-0.14 (about 30 of 250 picks), so the floor leaves room for seed noise.
    assert!(d.low_or_unrated > 0.08 && d.low_or_unrated < 0.4, "{d:?}");
}

#[test]
fn rarely_drafts_d2_players_and_never_before_day_3() {
    let sm = &s().small_schools;
    assert!(s().drafted_share_by_stars.from_d2 < 0.04);
    if sm.d2_drafted > 0 {
        assert!(sm.d2_earliest_round.unwrap() >= 4);
    }
    assert!(sm.d2_udfa > sm.d2_drafted);
    // Two to thirteen FCS men a class, so one class can't show the share: over
    // the 32 it is 3.0% on the old boards and 2.9% on the boards' demand by
    // position (2026-12-22).
    let fcs = mean_of(|s| s.drafted_share_by_stars.from_fcs);
    println!("drafted from the FCS: {:.1}%", 100.0 * fcs);
    assert!((0.02..0.12).contains(&fcs), "drafted from the FCS: {:.1}%", 100.0 * fcs);
    // Standouts move up through the transfer portal instead.
    assert!(sm.players_moved_up > 100);
    assert!(sm.drafted_after_moving_up > 0);
}

#[test]
fn drafts_imperfectly_without_wild_first_round_reaches() {
    // Real drafts take 1-3 first-rounders a year from outside the consensus
    // top 50. One class swings from 0 to 8 by seed (measured 2026-10-21 on
    // six seeds), so the band is read on the average of fifteen classes:
    // five gave 5.4 with the safety and linebacker leanings and 3.4 without,
    // where fifteen gave 4.2 and 4.1 (2026-11-08). Most of that was the
    // count (minor bug 341): the consensus ranked grades alone, so a
    // quarterback or edge every real board has higher counted as a reach,
    // and specialists sat on the board. Ranked as public boards rank, by
    // grade and position value without specialists, fifteen classes give
    // 2.5 with the draft unchanged, so the band is now the real one.
    // Sixteen classes still left the mean about 0.5 wide: the speed lane
    // (2026-11-17) read 3.2 on them where main read 2.2, while forty fresh
    // classes gave 1.9 and 2.0. Thirty-two classes halve the noise.
    let mean = mean_of(|s| s.draft.first_rounders_outside_top50 as f64);
    println!("first-rounders from outside the top 50: {mean:.1} a class");
    assert!((1.0..=3.0).contains(&mean), "first-rounders from outside the top 50: {mean:.1} a class");
}

#[test]
fn makes_a_99_level_rating_as_rare_as_ea_college_football_does() {
    let l = &s().level_ratings;
    // EA rated nobody 99 at launch in College Football 25 or 26 and one player in 27.
    assert!(l.hs_seniors99 <= 2, "{l:?}");
    assert!(l.college_seasons99 <= 2);
    // About ten players a season at 95+, and about a hundred at 90+.
    assert!(l.hs_seniors95plus > 3 && l.hs_seniors95plus < 25);
    assert!(l.hs_seniors90plus > 50 && l.hs_seniors90plus < 200);
    assert!(l.college_seasons95plus > 5 && l.college_seasons95plus < 35);
    assert!(l.college_seasons90plus > 70 && l.college_seasons90plus < 160);
    // A typical FBS player rates in the low 70s, as on an EA roster.
    assert!(l.fbs_season_median > 65.0 && l.fbs_season_median < 78.0);
    assert!(l.five_star_senior_median > 85.0);
    assert!(l.five_star_senior_median > l.four_star_senior_median);
}

#[test]
fn produces_realistic_pro_careers() {
    let c = &s().nfl.career_length;
    assert!(c.all_signed > 2.5 && c.all_signed < 5.5, "{c:?}");
    assert!(c.drafted > 4.0 && c.drafted < 8.5);
    assert!(c.first_round > c.round7 + 3.0);
    assert!(c.udfa < c.drafted);
    // Kickers and punters last longer, but they age too. (George Blanda kicked at 48.)
    assert!(s().nfl.specialists.oldest_season <= 48);
    assert!(s().nfl.specialists.seasons_at_38_plus < 0.15);
}

#[test]
fn peaks_at_realistic_ages_by_position() {
    let p = &s().nfl.median_peak_age;
    assert!(p.all_but_kp >= 25.0 && p.all_but_kp <= 28.0, "{p:?}");
    assert!(p.qb >= 28.0);
    assert!(p.qb > p.rb);
    // One class holds few backs with four pro seasons, so their median swings by a
    // year between seeds: it is read on all 32, as the reaches are. The class's
    // seasons carry the age he turns in them, one more than the screens show
    // (`calendar/born.rs`). A back's quickness holds through 26, so his best year
    // comes by then, and about a year before everyone else's.
    let shown = |read: fn(&Summary) -> f64| mean_of(read) - 1.0;
    let rb = shown(|s| s.nfl.median_peak_age.rb);
    let all = shown(|s| s.nfl.median_peak_age.all_but_kp);
    println!("best season, by the age on screen: backs {rb:.2}, everyone but kickers {all:.2}");
    assert!(rb <= 26.0 && rb < all - 0.75, "backs {rb:.2}, everyone {all:.2}");
}

#[test]
fn keeps_elite_pros_rare() {
    let o = &s().nfl.season_overall;
    assert!(o.mean > 68.0 && o.mean < 80.0, "{o:?}");
    // A class holds only a handful of 90+ pros, so this share swings between
    // seeds: over 32 classes 9 round to none on main and 7 with the draft
    // boards' demand by position (2026-12-22), with means of 0.4% and 0.5%.
    // So it is read on all 32, as the reaches are.
    let elite = mean_of(|s| s.nfl.season_overall.share90plus);
    println!("pro seasons at 90 or better: {:.2}%", 100.0 * elite);
    assert!((0.001..0.02).contains(&elite), "pro seasons at 90 or better: {:.2}%", 100.0 * elite);
    let m = s().draft.rookie_overall.median;
    assert!(m > 62.0 && m < 76.0);
}

#[test]
fn treats_potential_as_dynamic_not_fixed_at_birth() {
    let p = &s().potential;
    assert!(p.initial_vs_exit_correlation_drafted > 0.3 && p.initial_vs_exit_correlation_drafted < 0.85, "{p:?}");
    assert!(p.drafted_rose_by8_plus_since14 > 0.3);
    assert!(p.collegians_fell_by8_plus_since14 > 0.005);
    assert!(p.young_regression_share > 0.003 && p.young_regression_share < 0.15);
    // A falling rating is never labelled a breakout, and by their mid-30s veterans have no upside left.
    assert_eq!(p.falling_breakouts, 0);
    // (The TypeScript model gave 0.61-1.06 over six seeds; the Rust engine 0.63-1.27 over nine.)
    // The split ceiling opens room in college and early pro years that a
    // veteran's slow-growing technique skills are still closing: on four
    // classes (`calibrate`, AFM_PROG=off against on, 2026-11-15) 0.83-1.13
    // off and 1.23-1.57 on, 1.57 on this class's seed.
    assert!(s().nfl.veteran_potential_gap < 1.75);
}

#[test]
fn moves_players_up_across_and_down_through_the_portal_and_some_find_no_school() {
    let records = &result().records;
    for o in [PortalOutcome::Up, PortalOutcome::Sideways, PortalOutcome::Down, PortalOutcome::None] {
        assert!(records.iter().any(|r| r.portal.iter().any(|p| p.outcome == o)), "{o:?}");
    }
    // A lesser dismissal can mean a fresh start at a smaller FBS program.
    assert!(records.iter().any(|r| r.transfers.iter().any(|t| t.reason == TransferReason::DismissedLesser
        && t.from == CollegeLevel::FBS
        && t.to == CollegeLevel::FBS)));
}

#[test]
fn gives_early_picks_time_and_sends_cut_players_to_the_practice_squad_or_free_agency() {
    let res = result();
    let early: Vec<_> =
        res.records.iter().filter(|r| r.draft_pick.is_some_and(|p| draft_round(p, res.draft_slots) <= 2)).collect();
    let off_early = early
        .iter()
        .filter(|r| {
            r.player
                .history
                .iter()
                .filter(|h| h.level == Level::NFL)
                .take(2)
                .any(|h| h.playing_time == PlayingTime::Unsigned)
        })
        .count();
    assert!(off_early <= 3);
    assert!(res.records.iter().any(|r| r.practice_squad_seasons > 0 && r.nfl_seasons > 0));
    // Released players can sign with another team.
    assert!(res.records.iter().filter(|r| r.pro_teams.len() >= 3).count() > 20);
}

#[test]
fn drafts_kickers_and_punters_off_their_own_board_late() {
    let res = result();
    let specialists: Vec<_> =
        res.records.iter().filter(|r| r.draft_pick.is_some() && r.player.position.is_specialist()).collect();
    assert!(!specialists.is_empty() && specialists.len() < 12);
    for r in specialists {
        assert!(draft_round(r.draft_pick.unwrap(), res.draft_slots) >= 4);
    }
}

#[test]
fn ends_running_back_careers_sooner_than_quarterback_careers() {
    // Real NFL careers of 4+ seasons that ended in 2000-2020 (nflverse,
    // `nfl_careers.json`): the last season comes at a median 31.1 for
    // quarterbacks and 28.9 for backs. A class has about ten such
    // quarterbacks, whose median runs from 28 to 32 from class to class
    // (12 classes, 2026-12-28), at times under the backs', so all 32
    // classes are read together: about 300 quarterbacks and 600 backs.
    let mut all = ends(result());
    for (_, more) in MORE.iter() {
        all.qb.extend(&more.qb);
        all.rb.extend(&more.rb);
    }
    let (rb, qb) = (mean(&all.rb), mean(&all.qb));
    assert!(rb + 0.3 < qb, "backs' careers end at {rb:.2} on average, quarterbacks' at {qb:.2}");
    let (rb, qb) = (median(&all.rb), median(&all.qb));
    assert!(
        (qb - 31.1).abs() <= 2.0 && (rb - 28.9).abs() <= 2.0,
        "quarterbacks {qb} (real 31.1), backs {rb} (real 28.9)"
    );
}

#[test]
fn is_reproducible_from_a_seed() {
    let a = summarize(&simulate_cohort(CohortOptions::new(3000, "repeat")));
    let b = summarize(&simulate_cohort(CohortOptions::new(3000, "repeat")));
    assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap());
}

#[test]
fn gives_the_same_class_on_one_core_as_on_many() {
    let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let a = one.install(|| summarize(&simulate_cohort(CohortOptions::new(5000, "threads"))));
    let b = summarize(&simulate_cohort(CohortOptions::new(5000, "threads")));
    assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap());
}

#[test]
fn places_athletes_in_real_position_shares() {
    // Athlete first (topic 5.2): nobody is born at a position, yet coaches
    // filling rosters by fit and need give the real high school shares, and
    // the draft comes out near the real position mix (2000-2025).
    let records = &result().records;
    let n = records.len() as f64;
    let total: f64 = Position::ALL.iter().map(|p| p.profile().share).sum();
    let real = afm_tools::stats::real_draft_shares();
    let drafted: Vec<_> = records.iter().filter(|r| r.draft_pick.is_some()).collect();
    for pos in Position::ALL {
        let hs = records.iter().filter(|r| r.player.position_history[0].1 == pos).count() as f64 / n;
        let target = pos.profile().share / total;
        if target == 0.0 {
            // Long snappers are found at the snapping camps, never placed as freshmen.
            assert_eq!(hs, 0.0, "{pos}: {hs:.3} of freshmen, none expected");
            continue;
        }
        assert!(hs > 0.6 * target && hs < 1.4 * target, "{pos}: {hs:.3} of freshmen, roster share {target:.3}");
        if !pos.is_specialist() {
            let d = drafted.iter().filter(|r| r.player.position == pos).count() as f64 / drafted.len() as f64;
            let r = real[pos.index()];
            // Quarterbacks (2026-12-06): a class drafts only about a dozen,
            // so one class's share swings with two or three of them; over 11
            // classes main drew 6.2% (4.3% to 8.2%) and the learning aptitude
            // split 6.4% (4.7% to 9.3% on this class), real 5.0%. Tackles had
            // the wider band too until every position look weighed the room
            // (2026-12-22): 14.9% of picks over 12 classes before, 10.8%
            // after (8.6% to 12.5%), real 8.1%; guards and centers 11.4%
            // (8.6% to 14.0%), real 8.2%.
            let top = if pos == Position::QB { 2.0 } else { 1.8 };
            assert!(d > 0.45 * r && d < top * r, "{pos}: {d:.3} of picks, real {r:.3}");
        }
    }
    // Positions change: growth, college staffs and pro scouts move players.
    assert!(records.iter().filter(|r| r.player.position_history.len() > 1).count() as f64 > 0.05 * n);
}

#[test]
fn gives_drafted_players_their_positions_real_bodies() {
    let records = &result().records;
    for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
        let bodies: Vec<_> = records
            .iter()
            .filter(|r| r.draft_pick.is_some() && r.player.position == pos)
            .map(|r| afm_engine::body::body_now(&r.player))
            .collect();
        let (hm, _, wm, _) = afm_engine::body::combine_size(pos);
        let h = bodies.iter().map(|b| b.height).sum::<f64>() / bodies.len() as f64;
        let w = bodies.iter().map(|b| b.weight).sum::<f64>() / bodies.len() as f64;
        assert!((h - hm).abs() < 2.0, "{pos}: drafted height {h:.1}, combine {hm:.1}");
        assert!((w - wm).abs() < 20.0, "{pos}: drafted weight {w:.0}, combine {wm:.0}");
    }
}
