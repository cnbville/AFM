//! The infractions rule book (lane IF0, `docs/design/infractions.md`, IN1):
//! every rule is whole and sourced, each era reads its own book, and the
//! NCAA's process changes on its real days. The book changes no result, so
//! there is nothing to play here.

use crate::calendar::Date;
use crate::calendar::infractions::{self as book, Body, Grade, Pending, RuleId, Weight, day, rule};

fn on(y: i32, m: u32, d: u32) -> Date {
    Date::ymd(y, m, d)
}

#[test]
fn every_rule_is_whole_sourced_and_once() {
    let mut ids: Vec<RuleId> = book::RULES.iter().map(|r| r.id).collect();
    let n = ids.len();
    ids.sort_by_key(|i| format!("{i:?}"));
    ids.dedup();
    assert_eq!(ids.len(), n, "a rule id twice");
    for r in book::RULES {
        assert!(!r.name.is_empty() && !r.what.is_empty() && !r.cite.is_empty(), "{:?} has no words", r.id);
        assert!(!r.source.is_empty() && !r.costs.is_empty(), "{:?} has no source or cost", r.id);
        assert!(r.binds != 0, "{:?} binds nobody", r.id);
        assert!(!r.up.is_empty(), "{:?} has nothing that moves it up", r.id);
        if let Some(u) = r.until {
            assert!(day(r.from) < day(u), "{:?} ends before it starts", r.id);
        }
        if let Some(u) = r.unenforced_from {
            assert!(r.in_force(day(u)), "{:?} stops being enforced outside its era", r.id);
        }
        assert_eq!(rule(r.id).id, r.id);
    }
    // Each body holds rules in December 2026, and every pending change
    // names a rule it would change.
    for b in Body::ALL {
        assert!(book::in_force(b, on(2026, 12, 9)).count() > 0, "{b:?} has no rules");
    }
    for p in Pending::ALL {
        assert!(book::RULES.iter().any(|r| r.pending.contains(&p)), "{p:?} changes no rule");
    }
    assert_eq!(Pending::ALL.map(Pending::item), [13, 14, 15]);
}

#[test]
fn each_era_reads_its_own_scale() {
    let pay = rule(RuleId::RecruitInducement);
    assert_eq!(pay.grade(on(1995, 9, 1)), Grade::Major);
    assert_eq!(pay.grade(on(2013, 7, 31)), Grade::Major);
    assert_eq!(pay.grade(on(2013, 8, 1)), Grade::LevelI);
    let call = rule(RuleId::ImpermissibleContact);
    assert_eq!(call.grade(on(2010, 1, 1)), Grade::Secondary);
    assert_eq!(call.grade(on(2020, 1, 1)), Grade::LevelIII);
    assert_eq!(book::grade(Body::Ncaa, Weight::Middle, on(2020, 1, 1)), Grade::LevelII);
    assert_eq!(rule(RuleId::UndueInfluence).grade(on(2026, 1, 1)), Grade::State);
    assert_eq!(rule(RuleId::NflTampering).grade(on(2026, 1, 1)), Grade::Policy);
    assert_eq!(rule(RuleId::CapEvasion).grade(on(2026, 1, 1)), Grade::Commission);
}

#[test]
fn rules_start_and_stop_on_their_real_days() {
    // NIL as an inducement: a violation from July 2021, not enforced after
    // the February 2024 injunction, the Commission's matter from July 2025.
    let nil = rule(RuleId::NilInducement);
    assert!(!nil.in_force(on(2021, 6, 30)));
    assert!(nil.enforced(on(2022, 5, 1)));
    assert!(nil.in_force(on(2024, 3, 1)) && !nil.enforced(on(2024, 3, 1)));
    assert!(!nil.in_force(on(2025, 7, 1)));
    let cap = rule(RuleId::CapEvasion);
    assert!(!cap.in_force(on(2025, 6, 30)) && cap.enforced(on(2025, 7, 1)));
    // The ghost transfer penalty from February 25, 2026.
    let ghost = rule(RuleId::GhostTransfer);
    assert!(!ghost.in_force(on(2026, 2, 24)) && ghost.in_force(on(2026, 2, 25)));
    // Head coach responsibility's presumption with the levels.
    assert!(!rule(RuleId::HeadCoachResponsibility).in_force(on(2013, 7, 31)));
    // The NFL: the cap from 1994, the CBA's practice limits from 2011.
    assert!(!rule(RuleId::CapAndContracts).in_force(on(1993, 12, 1)));
    assert!(rule(RuleId::NflPracticeLimits).in_force(on(2011, 9, 1)));
    // The hidden history's first year holds the rules that always held.
    assert!(rule(RuleId::RecruitInducement).in_force(on(1996, 1, 1)));
    assert!(!book::in_force(Body::Commission, on(2024, 1, 1)).any(|_| true));
}

#[test]
fn the_process_changes_on_its_days() {
    let p = book::process(on(2012, 1, 1));
    assert!(!p.levels && !p.negotiated && !p.commission && p.limit_years == 4);
    let p = book::process(on(2020, 1, 1));
    assert!(p.levels && p.classes && p.negotiated && p.selection_step && !p.show_cause_follows);
    let p = book::process(on(2024, 9, 1));
    assert!(p.show_cause_follows && p.suspension_between_games && p.cooperation_lifts_ban && !p.house_conversions);
    let p = book::process(on(2026, 12, 9));
    assert!(p.house_conversions && p.commission && !p.selection_step && p.resolutions_guide && p.neutral_administrator);
    let days = book::era_days();
    assert!(days.windows(2).all(|w| w[0] < w[1]));
    assert!(days.contains(&book::LEVELS_FROM) && days.contains(&(2026, 2, 25)) && days.contains(&(2024, 2, 23)));
}

#[test]
fn every_rule_reads_in_plain_words() {
    // The Compliance page shows these lines as they stand.
    for r in book::RULES {
        for t in [r.what, r.costs] {
            assert!(!t.contains('`') && !t.contains("::") && !t.contains("built"), "{:?}: {t}", r.id);
        }
        // A world's schools have a history of their own, so a real case is
        // no example there.
        if matches!(r.body, Body::Ncaa | Body::Commission) {
            for t in [r.what, r.costs] {
                for name in ["Michigan", "Ohio State", "Tennessee", "Florida", "Dakota", "USC", "SMU"] {
                    assert!(!t.contains(name), "{:?} names {name}: {t}", r.id);
                }
            }
        }
    }
}
