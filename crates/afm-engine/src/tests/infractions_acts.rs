//! Acts from people (infractions lane IF2, `docs/design/infractions.md`,
//! IN2): donors who pay by their own makeup in place of the rogue booster
//! roll, the year's acts by staffs, players, clubs and high school coaches,
//! the acts that come with a signing, a transfer, a head start, an agent
//! and a free agent, and the pending changes' yearly vote. Nothing acts for
//! your coach, and nothing here comes out (the knowers are lane IF3).

use crate::calendar::Date;
use crate::calendar::infractions::{Pending, RuleId};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::infractions::acts::{self, lean};
use crate::world::infractions::{self as inf, Gain, Org, Party};
use crate::world::ncaa::RogueBooster;
use crate::world::{Stage, World};

/// The tiny world at a seat, with its programs' donors drawn.
fn with_donors(level: &str) -> World {
    let mut w = super::legacy::seat(level);
    w.recording = true;
    w.options.start_year = w.options.start_year.min(w.year);
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    assert!(!w.capital.donors.is_empty(), "the donors are drawn");
    w
}

/// Every payer the programs have after each of `years` Decembers on day
/// `d` (each on its own keys: another world seed), by donor id.
fn payer_years(w: &mut World, d: Date, years: u32) -> Vec<u32> {
    let none = vec![false; w.programs.len()];
    let (s0, y0, t0) = (w.options.seed, w.year, w.today);
    let mut ids: Vec<u32> = Vec::new();
    for y in 0..years {
        w.options.seed = s0.wrapping_add(1 + y);
        w.year = d.year();
        w.today = d;
        acts::payers(w, &none);
        for p in &w.programs {
            if let Some(id) = p.era.rogue.as_ref().and_then(|r| r.donor) {
                assert!(matches!(p.division, Division::FBS | Division::FCS), "a payer below the FCS");
                ids.push(id);
            }
        }
    }
    (w.options.seed, w.year, w.today) = (s0, y0, t0);
    ids.sort_unstable();
    ids.dedup();
    ids
}

#[test]
fn donors_who_pay_come_by_their_makeup_and_their_era() {
    let mut w = with_donors("college");
    let pool: Vec<(f32, f32)> = w
        .capital
        .donors
        .iter()
        .filter(|d| d.alive() && matches!(w.programs[d.home as usize].division, Division::FBS | Division::FCS))
        .map(|d| (d.honesty, d.meddling))
        .collect();
    let mean = |v: &[(f32, f32)], f: fn(&(f32, f32)) -> f32| v.iter().map(f).sum::<f32>() / v.len().max(1) as f32;
    // Before NIL: donors start paying, the less honest and the meddlers
    // first, and each pays what his capacity allows.
    let ids = payer_years(&mut w, Date::ymd(2015, 12, 6), 40);
    assert!(ids.len() >= 5, "donors pay before NIL ({} payers)", ids.len());
    let payers: Vec<(f32, f32)> =
        ids.iter().filter_map(|&id| w.capital.donor(id)).map(|d| (d.honesty, d.meddling)).collect();
    assert!(mean(&payers, |x| x.0) + 1.0 < mean(&pool, |x| x.0), "payers are less honest than their donors");
    assert!(mean(&payers, |x| x.1) > mean(&pool, |x| x.1) + 0.5, "and meddle more");
    for p in &w.programs {
        if let Some(r) = &p.era.rogue {
            assert!(r.pot >= crate::world::ncaa::booster_price(3) && r.pot <= 300_000.0);
        }
    }
    // NIL: the money goes through the collective; every payer stops and
    // none starts.
    let nil = payer_years(&mut w, Date::ymd(2022, 12, 4), 10);
    assert!(nil.is_empty() && w.programs.iter().all(|p| p.era.rogue.is_none()), "no cash payers in 2021-25");
    // Past the cap and NIL Go, cash comes back.
    let house = payer_years(&mut w, Date::ymd(2027, 12, 5), 40);
    assert!(!house.is_empty(), "cash past the cap");
    // A donor whose payments came out is cut off for good.
    let all: Vec<u32> = ids.iter().chain(&house).copied().collect();
    for &id in &all {
        let j = w.capital.donor(id).unwrap().home as usize;
        let mut a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), Party::Donor(id));
        a.case = Some(0);
        inf::act(&mut w, a);
    }
    for p in &mut w.programs {
        p.era.rogue = None;
    }
    let again = payer_years(&mut w, Date::ymd(2015, 12, 6), 40);
    assert!(again.iter().all(|id| !all.contains(id)), "a disassociated donor never pays again");
}

#[test]
fn the_year_s_acts_come_from_people_and_never_from_you() {
    for level in ["college", "nfl", "hs"] {
        let mut w = super::legacy::seat(level);
        let you = makeup::your_coach(&w);
        let mine = inf::your_org(&w);
        // The world's history already kept its acts; read only these years'.
        w.infractions.acts.clear();
        w.infractions.cases.clear();
        // Twenty Decembers before NIL (high school's few schools a century).
        let (y0, t0) = (w.year, w.today);
        let first = if level == "hs" { 1917 } else { 1997 };
        for y in first..2017 {
            w.year = y;
            w.today = Date::ymd(y, 12, 6);
            acts::year(&mut w);
        }
        (w.year, w.today) = (y0, t0);
        let acts = &w.infractions.acts;
        assert!(!acts.is_empty(), "{level}: the world breaks rules");
        for a in acts {
            assert!(a.by != Party::You && you.is_none_or(|c| a.by != Party::Coach(c)), "{level}: nothing acts for you");
            assert!(a.case.is_none() && a.out.is_none(), "{level}: nothing comes out here");
            let day = a.date.expect("every act has its day");
            assert!(day <= Date::ymd(2016, 12, 6) && day.year() >= first - 1 && a.year == day.year());
            if Some(a.at) == mine {
                // Your own seat's choices stay yours: your club's practice,
                // injury report and cap, your school's practice, your head
                // coach's acts.
                assert!(!matches!(a.rule, RuleId::NflPracticeLimits | RuleId::InjuryReport | RuleId::CapAndContracts));
                assert!(!matches!(a.at, Org::School(_)), "{level}: your school's practice is yours");
                assert!(a.rule != RuleId::OffCampusScouting);
            }
        }
        match level {
            "college" => {
                let mistakes: Vec<&inf::Act> = acts.iter().filter(|a| !a.willful).collect();
                assert!(mistakes.len() * 2 > acts.len(), "Level III mistakes are most of a college year's acts");
                assert!(mistakes.iter().any(|a| a.rule == RuleId::ImpermissibleContact));
                assert!(mistakes.iter().any(|a| matches!(a.by, Party::Aide(_, inf::Aide::Compliance))));
                // A willful act leans on the man's makeup.
                let coaches: Vec<usize> = acts
                    .iter()
                    .filter(|a| a.willful)
                    .filter_map(|a| match a.by {
                        Party::Coach(c) => Some(c),
                        _ => None,
                    })
                    .collect();
                assert!(coaches.len() >= 10, "assistants and head coaches act ({})", coaches.len());
                let l = |c: usize| lean(&makeup::makeup(&w, Them::Coach(c)));
                let acting = coaches.iter().map(|&c| l(c)).sum::<f64>() / coaches.len() as f64;
                let staff: Vec<usize> = w
                    .programs
                    .iter()
                    .filter(|p| matches!(p.division, Division::FBS | Division::FCS | Division::D2 | Division::D3))
                    .flat_map(|p| p.head_coach.into_iter().chain(p.position_coaches.iter().flatten().copied()))
                    .collect();
                let all = staff.iter().map(|&c| l(c)).sum::<f64>() / staff.len() as f64;
                assert!(acting > 1.3 * all, "the men who act lean that way ({acting:.2} against {all:.2})");
            }
            "nfl" => {
                assert!(acts.iter().any(|a| matches!(a.rule, RuleId::NflPracticeLimits | RuleId::InjuryReport)));
                assert!(acts.iter().all(|a| matches!(a.at, Org::Club(_) | Org::Program(_) | Org::School(_))));
            }
            _ => {
                assert!(acts.iter().any(|a| a.rule == RuleId::HsPracticeDates));
            }
        }
    }
}

#[test]
fn a_man_s_makeup_moves_his_lean() {
    let ordinary = Makeup::default();
    assert!((lean(&ordinary) - 1.0).abs() < 1e-9);
    let crooked = Makeup { honesty: 4.0, professionalism: 6.0, greed: 16.0, ambition: 15.0, ..Makeup::default() };
    let straight = Makeup { honesty: 17.0, professionalism: 16.0, greed: 5.0, ambition: 8.0, ..Makeup::default() };
    assert!(lean(&crooked) > 5.0 && lean(&crooked) <= 10.0);
    assert!(lean(&straight) < 0.2);
}

/// Two AI programs with head coaches, and a person to play the kid.
fn two_programs(w: &World) -> (usize, usize) {
    let mine = match Team::seat(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    };
    let v: Vec<usize> = (0..w.programs.len())
        .filter(|&j| Some(j) != mine && w.programs[j].division == Division::FBS && w.programs[j].head_coach.is_some())
        .take(2)
        .collect();
    (v[0], v[1])
}

fn count(w: &World, rule: RuleId) -> usize {
    w.infractions.acts.iter().filter(|a| a.rule == rule).count()
}

#[test]
fn deals_and_head_starts_are_acts_by_their_era() {
    let mut w = super::legacy::seat("college");
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let (j, from) = two_programs(&w);
    let i = w.people.len() - 1;
    let id = w.people[i].player.id;
    // A collective's deal that landed a recruit in 2021-25 is an NIL
    // inducement; before NIL there is none, and your own is yours.
    w.today = Date::ymd(2019, 12, 18);
    acts::signed(&mut w, i, j, 80_000.0);
    assert_eq!(count(&w, RuleId::NilInducement), 0);
    w.today = Date::ymd(2022, 12, 21);
    acts::signed(&mut w, i, mine, 80_000.0);
    assert_eq!(count(&w, RuleId::NilInducement), 0, "your recruits' deals are your choices");
    acts::signed(&mut w, i, j, 80_000.0);
    let a = w.infractions.acts.iter().find(|a| a.rule == RuleId::NilInducement).expect("an NIL inducement");
    assert_eq!(
        (a.by, a.other, a.gained, a.dollars),
        (Party::Collective(j), Some(Party::Player(id)), Gain::Signed, 80_000.0)
    );
    w.today = Date::ymd(2025, 12, 3);
    acts::signed(&mut w, i, j, 80_000.0);
    assert_eq!(count(&w, RuleId::NilInducement), 1, "NIL Go's era has its own rules");
    // C15's head start: a release before the portal broke no rule; from
    // the portal on it is tampering, with the premium an NIL inducement in
    // 2021-25 and pay outside NIL Go after.
    let n = w.infractions.acts.len();
    w.today = Date::ymd(2017, 12, 1);
    acts::head_start(&mut w, Party::You, mine, from, i, 3, 0.0);
    acts::head_start(&mut w, Party::You, mine, from, i, 2, 0.0);
    assert_eq!(w.infractions.acts.len(), n, "his school's permission was the rule before the portal");
    w.today = Date::ymd(2019, 12, 1);
    acts::head_start(&mut w, Party::You, mine, from, i, 2, 0.0);
    let t = w.infractions.acts.last().unwrap();
    assert_eq!(
        (t.rule, t.by, t.against, t.gained),
        (RuleId::Tampering, Party::You, Some(Org::Program(from)), Gain::Moved)
    );
    w.today = Date::ymd(2022, 12, 1);
    let hc = w.programs[j].head_coach.unwrap();
    acts::head_start(&mut w, Party::Coach(hc), j, from, i, 1, 60_000.0);
    let last: Vec<RuleId> = w.infractions.acts.iter().rev().take(2).map(|a| a.rule).collect();
    assert_eq!(last, vec![RuleId::NilInducement, RuleId::Tampering]);
    w.today = Date::ymd(2026, 12, 1);
    acts::head_start(&mut w, Party::You, mine, from, i, 1, 60_000.0);
    let last: Vec<RuleId> = w.infractions.acts.iter().rev().take(2).map(|a| a.rule).collect();
    assert_eq!(last, vec![RuleId::UnclearedDeal, RuleId::Tampering]);
    // A deal NIL Go refused, paid anyway by the program's donor who pays.
    let refused = crate::world::nil_bid::Review { cleared: 10_000.0, moved: 5_000.0, reviewed: true, denied: true };
    w.programs[j].era.rogue = None;
    acts::refused_paid(&mut w, i, j, 50_000.0, &refused, Gain::Signed);
    assert_eq!(count(&w, RuleId::UnclearedDeal), 1, "no payer, nobody pays it");
    w.programs[j].era.rogue = Some(RogueBooster { since: 2025, pot: 1e6, targets: Vec::new(), donor: Some(7) });
    acts::refused_paid(&mut w, i, j, 50_000.0, &refused, Gain::Signed);
    let u = w.infractions.acts.last().unwrap();
    assert_eq!((u.rule, u.by, u.dollars), (RuleId::UnclearedDeal, Party::Donor(7), 35_000.0));
}

#[test]
fn a_transfer_reached_before_he_entered_is_tampering_more_since_the_one_time_rule() {
    let mut w = super::legacy::seat("college");
    let (j, from) = two_programs(&w);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage != Stage::Done).collect();
    for &i in &kids {
        let p = &mut w.people[i];
        p.last_role = Some(crate::player::PlayingTime::Starter);
        p.stars = 4;
    }
    let mut by_era = Vec::new();
    for d in [Date::ymd(2016, 12, 10), Date::ymd(2023, 12, 10)] {
        w.today = d;
        let n = count(&w, RuleId::Tampering);
        for &i in &kids {
            acts::landed(&mut w, i, from, j, None, d.year());
        }
        by_era.push(count(&w, RuleId::Tampering) - n);
    }
    // The same keys in both eras: every man reached in 2016 is reached in
    // 2023, and more besides.
    assert!(by_era[0] > 0 && by_era[1] as f64 > 1.3 * by_era[0] as f64, "tampering by era: {by_era:?}");
    for a in w.infractions.acts.iter().filter(|a| a.rule == RuleId::Tampering) {
        assert_eq!((a.at, a.against, a.gained), (Org::Program(j), Some(Org::Program(from)), Gain::Moved));
        assert!(matches!(a.by, Party::Coach(_)) && a.date.unwrap() < w.today);
    }
    // The engagement period (item 14): talks inside it are legal.
    w.infractions.passed.push((Pending::EngagementPeriod, Date::ymd(2027, 7, 1)));
    w.today = Date::ymd(2028, 12, 10);
    let n = count(&w, RuleId::Tampering);
    for &i in &kids {
        acts::landed(&mut w, i, from, j, None, 2028);
    }
    let engaged = count(&w, RuleId::Tampering) - n;
    assert!(engaged < by_era[1], "fewer acts once the engagement period holds ({engaged} against {})", by_era[1]);
}

#[test]
fn the_pending_changes_come_by_a_yearly_vote_from_2027() {
    let mut w = super::legacy::seat("college");
    let y0 = w.year;
    w.year = 2026;
    acts::votes(&mut w);
    assert!(w.infractions.passed.is_empty(), "nothing before 2027");
    for y in 2027..2070 {
        w.year = y;
        w.today = Date::ymd(y, 7, 1);
        acts::votes(&mut w);
    }
    w.year = y0;
    let passed = &w.infractions.passed;
    assert_eq!(passed.len(), 2, "both pass in time, once each");
    for &(p, d) in passed {
        assert!(inf::passed(&w, p, d) && !inf::passed(&w, p, d.add(-1)));
    }
    assert!(!passed.iter().any(|x| x.0 == Pending::CommissionAgreement), "item 13 is lane IF5's");
    assert!(w.log.rule_changes.iter().any(|t| t.contains("engagement period")));
}

#[test]
fn an_older_file_s_acts_read_as_meant_and_round_trip() {
    let w = super::legacy::seat("college");
    let mut a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(0), Party::Booster(0));
    // A plain act writes none of lane IF2's fields, as an older file has
    // none, and reads back meant and gaining nothing.
    let old = serde_json::to_value(&a).unwrap();
    for k in ["gained", "willful", "against", "goes_on", "through"] {
        assert!(old.get(k).is_none(), "{k} is skipped when plain");
    }
    let back: inf::Act = serde_json::from_value(old).unwrap();
    assert!(back.willful && back.gained == Gain::Nothing && !back.goes_on);
    a.willful = false;
    a.gained = Gain::Hours;
    a.goes_on = true;
    a.through = Some(w.today);
    a.against = Some(Org::School(3));
    a.by = Party::Aide(Org::Club(2), inf::Aide::CapOffice);
    let bytes = rmp_serde::to_vec_named(&a).unwrap();
    assert_eq!(rmp_serde::from_slice::<inf::Act>(&bytes).unwrap(), a);
}
