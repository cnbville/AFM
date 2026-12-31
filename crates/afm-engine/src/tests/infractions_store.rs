//! One store for infractions (lane IF1, `docs/design/infractions.md`, "What
//! it replaces"): every built piece that touches a rule keeps its acts and
//! cases in `world::infractions`, and the world plays as it did before.
//!
//! How "the same" is held: each test drives a piece the way the game does
//! and checks the world against the rule the piece had before the store,
//! restated here (the rogue boosters' penalties by the money found, the
//! four-year limit, C15's lawsuit, C19's talk with an agent, the
//! repeat practice case). When the lane was built the same drives were
//! printed on main and on the branch, 1,677 lines on two seeds and the
//! three seats, and matched line for line. A file from before the store
//! loads into it and plays on the same way. Lane IF2 changes who pays (a
//! donor by his makeup in place of the yearly roll) and keeps the year's
//! other acts beside the payments; the cases and their penalties are as
//! before. Lane IF3 finds a payment through the men who know of it: the
//! NCAA's case opens on a lead that holds up, so here the big payers'
//! payments get one (the knowers' own tests are `infractions_knowers`).

use crate::calendar::Date;
use crate::calendar::infractions::{Body, RuleId};
use crate::tests::legacy::seat;
use crate::training::rules::{Block, Tier};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::backchannel;
use crate::world::folk::scene::{Kind, Pick, Scene};
use crate::world::infractions::knowers;
use crate::world::infractions::{self as inf, Channel, Forum, Org, Part, Party, Penalty};
use crate::world::ncaa::{self, RogueBooster};
use crate::world::{Stage, World, WorldOptions};

/// Turns the world's last pros into first-year players at college `j` (the
/// empty world has no college players).
fn college_kids(w: &mut World, j: usize, n: usize) -> Vec<usize> {
    let pool: Vec<usize> = (0..w.people.len()).rev().filter(|&i| w.people[i].stage == Stage::Pro).take(n).collect();
    for &i in &pool {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(j);
        p.path = vec![j];
        w.programs[j].roster.push(i);
    }
    pool
}

fn scene(w: &World, b: u64, a: u32, c: i64, f: [f32; 4]) -> Scene {
    let mut s = Scene::new(Kind::Backchannel, w.today, "test");
    s.a = a as u64;
    s.b = b;
    s.c = c;
    s.f = f;
    s.team = Team::seat(w);
    s
}

/// The college desks run `days` days on (lane IF5).
fn desks(w: &mut World, days: i32) {
    for _ in 0..days {
        w.today = w.today.add(1);
        inf::case::day(w);
    }
}

/// A lead on a payment, told by the booster who paid, that the NCAA's look
/// holds up (each look is keyed to its lead).
fn held(w: &mut World, act: u32) {
    let by = w.infractions.acts[act as usize].by;
    loop {
        knowers::lead(w, act, Channel::Knower, Some((by, Part::Did)));
        let n = w.infractions.leads.len() - 1;
        if knowers::taken_up(w, n, &w.infractions.leads[n]) {
            return;
        }
    }
}

/// Three signing days with rogue boosters paying at most FBS programs, from
/// a few thousand dollars to millions, each followed by the NCAA's step;
/// the big payers' payments have a lead that holds up.
fn booster_years(seed: u32) -> World {
    let mut w = World::empty(WorldOptions { seed, scale: 0.02, history_years: 0, ..Default::default() });
    w.recording = true;
    for round in 0..3 {
        let year = w.year;
        for j in 0..w.programs.len() {
            if w.programs[j].division != Division::FBS || (j + round) % 4 == 3 {
                continue;
            }
            let kids = college_kids(&mut w, j, 3);
            let big = if j % 3 == 0 { 8.0 } else { 0.1 };
            let targets =
                kids.iter().enumerate().map(|(k, &i)| (i, big * 150_000.0 * (1 + (j + k) % 7) as f64)).collect();
            w.programs[j].era.rogue = Some(RogueBooster { since: year - 2, pot: 1e6, targets, donor: None });
        }
        let kept = w.infractions.acts.len();
        ncaa::after_signing(&mut w);
        for k in kept..w.infractions.acts.len() {
            if matches!(w.infractions.acts[k].at, Org::Program(j) if j % 3 == 0) {
                held(&mut w, k as u32);
            }
        }
        let before = w.infractions.cases.len();
        ncaa::enforcement(&mut w);
        assert_eq!(w.infractions.cases.len(), before, "the December step opens no case (lane IF5)");
        // The college desk takes the leads up and runs each case to its end
        // (lane IF5: at most 20 months of investigation, 8 to the path, 13
        // on it).
        desks(&mut w, 1_300);
        for c in &w.infractions.cases[before..] {
            let Org::Program(j) = c.at else { panic!("a booster case away from a program") };
            assert_eq!(c.forum, Forum::Rules(Body::Ncaa));
            assert_eq!((c.channel, c.how.as_str()), (Channel::Knower, "the booster who paid told the NCAA"));
            let s = c.steps.as_ref().expect("a desk's case");
            if s.stage == inf::case::Stage::Closed {
                assert!(!c.ruled && c.acts.is_empty(), "closed with nothing proven");
                continue;
            }
            assert_eq!(s.stage, inf::case::Stage::Decided);
            assert!(c.ruled && c.decided.is_some() && s.probation.is_some());
            assert!(c.penalties.contains(&Penalty::Disassociation));
            for &a in &c.acts {
                let x = &w.infractions.acts[a as usize];
                assert!(x.rule == RuleId::RecruitInducement && x.at == c.at && x.case.is_some());
                assert!(x.out.is_some());
            }
            if let Some((coach, y, _)) = c.show_cause() {
                assert!(w.coaches[coach].show_cause.is_some_and(|u| u >= c.year + y as i32 - 1));
            }
            // A scholarship cut before July 2025, a fine of their cost after.
            if c.scholarships() > 0 {
                assert!(c.decided.unwrap() < Date::ymd(2025, 7, 1) && w.programs[j].era.cut_until >= c.year);
            }
            assert!(w.programs[j].era.rogue.is_none());
        }
        w.year += 1;
    }
    w
}

#[test]
fn a_booster_s_payments_are_acts_and_his_case_lands_as_before() {
    for seed in [523, 524] {
        let w = booster_years(seed);
        let cases = w.infractions.cases.len();
        assert!(cases > 20, "seed {seed}: the big payers are found ({cases} cases)");
        let decided = w.infractions.cases.iter().filter(|c| c.ruled).count();
        assert!(decided * 2 > cases, "seed {seed}: most are proven ({decided} of {cases})");
        // Every payment to a kid who signed is an act, found or not; those
        // nobody told of stay hidden. (Lane IF2 keeps the year's other
        // acts beside them; every case holds a booster's payments alone.)
        let acts = &w.infractions.acts;
        let paid: Vec<&inf::Act> = acts.iter().filter(|a| matches!(a.by, Party::Booster(_))).collect();
        assert!(paid.iter().all(|a| a.rule == RuleId::RecruitInducement && a.gained == inf::Gain::Signed));
        assert!(paid.iter().any(|a| a.case.is_none()), "some payments are never found");
        assert!(acts.iter().filter(|a| a.case.is_some()).all(|a| matches!(a.by, Party::Booster(_))));
        // A program found twice: the second case holds only what was paid
        // after the first was opened.
        let twice = (0..w.programs.len()).find(|&j| inf::booster_cases(&w, j).count() > 1);
        if let Some(j) = twice {
            let years: Vec<i32> = inf::booster_cases(&w, j).map(|c| c.year).collect();
            let second = inf::booster_cases(&w, j).nth(1).unwrap();
            assert!(second.acts.iter().all(|&a| acts[a as usize].year > years[0]));
        }
        // The news and each kid's note say what the case found.
        let news = w.news.iter().filter(|n| n.kind == crate::world::news::NewsKind::NcaaPenalty).count();
        assert_eq!(news, decided);
    }
}

#[test]
fn c15_tampering_and_ghost_transfers_are_acts_with_what_came_of_them() {
    let mut w = seat("college");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let mut kids: Vec<(usize, usize)> = Vec::new();
    for p in (0..w.programs.len()).filter(|&p| p != j).take(20) {
        for i in college_kids(&mut w, p, 2) {
            kids.push((p, i));
        }
    }
    // A standing on the 1-20 scale (the test coach's 60 is off it).
    let me = w.career.as_ref().unwrap().coach;
    w.coaches[me].reputation = 15.0;
    let rep0 = w.your_coach().unwrap().reputation;
    // The world's own acts from its history stay beside yours (lane IF2).
    let before = w.infractions.acts.len();
    for (k, &(p, i)) in kids.iter().enumerate() {
        let code = if k < 20 { 152 } else { 153 };
        let mut s = scene(&w, 15, w.people[i].player.id, p as i64, [0.0, 3.0, 0.0, 0.0]);
        if k >= 30 {
            // Past the ghost transfer rule of February 25, 2026.
            s.date = Date::ymd(2026, 11, 1);
        }
        backchannel::answer(&mut w, &mut s, code, &Pick::default());
    }
    let acts: Vec<_> = w.infractions.acts.numbered().filter(|x| x.0 as usize >= before).map(|x| x.1).collect();
    let tamper = acts.iter().filter(|a| a.rule == RuleId::Tampering).count();
    let ghosts = acts.iter().filter(|a| a.rule == RuleId::GhostTransfer).count();
    assert_eq!((tamper, ghosts), (20, 20));
    assert!(acts.iter().all(|a| a.at == Org::Program(j) && a.by == Party::You));
    // Who hears of it is the knowers' since lane IF6 (`backchannel::came_out`
    // when one tells his school): nothing leaks the day you call, so nobody
    // sues yet.
    let leaks = acts.iter().filter(|a| a.rule == RuleId::Tampering && a.out.is_some()).count();
    let suits = w.infractions.cases.iter().filter(|c| c.forum == Forum::Court && c.yours).count();
    assert_eq!((leaks, suits), (0, 0));
    // A ghost transfer on the portal's record comes out at once: half a
    // season and a fine. One before the rule waits on its knowers.
    let found: Vec<&inf::Case> =
        w.infractions.cases.iter().filter(|c| c.rule(&w) == Some(RuleId::GhostTransfer)).collect();
    let suspended =
        found.iter().filter(|c| c.penalties.iter().any(|p| matches!(p, Penalty::Suspension { .. }))).count();
    assert_eq!(suspended, 10, "every ghost transfer on the portal's record comes out (lane IF3)");
    assert_eq!(found.len(), suspended, "a ghost transfer before the rule waits on its knowers (lane IF6)");
    let hidden = acts.iter().filter(|a| a.rule == RuleId::GhostTransfer && a.case.is_none() && a.out.is_none());
    assert_eq!(hidden.count(), 10);
    assert!(found.iter().all(|c| c.yours && c.forum == Forum::Rules(Body::Ncaa)));
    // No flat cost to your standing: a case costs what it finds.
    assert_eq!(w.your_coach().unwrap().reputation, rep0);
    assert_eq!(inf::suspension::of_season(&w, 2027).len(), suspended);
}

/// C15's paid exits: only the premium a collective puts on his NIL deal
/// before the portal breaks a rule, NIL used to land a transfer until July
/// 2025 and a deal NIL Go never cleared after; a buyout paid to his school,
/// a first call and a release before 2018 break none. Yours and the AI's
/// alike, kept hidden. When the lane was built the same drive (every kind
/// and answer on four days, then the AI's sales in four winters) was
/// printed on main and on the branch, the store's acts left out, and
/// matched line for line.
#[test]
fn c15_a_paid_exit_is_an_act_where_its_era_s_rules_make_it_one() {
    let mut w = seat("college");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    w.programs[j].collective.budget = 60_000_000.0;
    w.programs[j].collective.school = 30_000_000.0;
    let small: Vec<usize> = (0..w.programs.len())
        .filter(|&p| p != j && !matches!(w.programs[p].division, Division::FBS | Division::JUCO))
        .take(24)
        .collect();
    let mut kids: Vec<(usize, usize)> = Vec::new();
    for p in small {
        for i in college_kids(&mut w, p, 2) {
            kids.push((p, i));
        }
    }
    // Your deals: each kind on a day of its era, the premium on each side
    // of July 1, 2025.
    let deals = [
        (3u8, Date::ymd(2016, 12, 5)),
        (2, Date::ymd(2019, 12, 2)),
        (1, Date::ymd(2022, 11, 28)),
        (1, Date::ymd(2025, 12, 1)),
        (0, Date::ymd(2025, 12, 1)),
    ];
    // Only what the picks make counts: a world's history can hold acts,
    // cases and sales of its own.
    let (acts0, cases0, sold0) = (w.infractions.acts.len(), w.infractions.cases.len(), w.folk.backchannel.sold.len());
    let budget0 = w.programs[j].collective.budget;
    for (k, &(kind, d)) in deals.iter().enumerate() {
        let (p, i) = kids[k];
        w.today = d;
        let cost = if kind <= 1 { 120_000.0 } else { 0.0 };
        let mut s = scene(&w, 15, w.people[i].player.id, p as i64, [cost, kind as f32, 0.0, 0.0]);
        backchannel::answer(&mut w, &mut s, 151, &Pick::default());
    }
    let acts: Vec<_> = w.infractions.acts.numbered().filter(|x| x.0 as usize >= acts0).map(|x| x.1).collect();
    assert_eq!(acts.iter().map(|a| a.rule).collect::<Vec<_>>(), [RuleId::NilInducement, RuleId::UnclearedDeal]);
    for (a, k) in acts.iter().zip([2, 3]) {
        let id = w.people[kids[k].1].player.id;
        assert_eq!((a.at, a.by, a.other), (Org::Program(j), Party::You, Some(Party::Player(id))));
        assert_eq!((a.dollars, a.out, a.case, a.head), (120_000.0, None, None, w.programs[j].head_coach));
        assert_eq!(a.there.first(), Some(&Party::Collective(j)));
    }
    // Every deal still bought its head start; nothing came out.
    assert_eq!(w.folk.backchannel.sold.len(), sold0 + deals.len());
    // The two premiums are paid from the collective today; the buyout is the
    // school's, held in its revenue sharing money until he signs.
    assert_eq!(w.programs[j].collective.budget, budget0 - 2.0 * 120_000.0);
    assert_eq!(w.programs[j].collective.school, 30_000_000.0);
    let owed: Vec<f64> = w.folk.backchannel.sold[sold0..].iter().map(|s| s.owed).collect();
    assert_eq!(owed, [0.0, 0.0, 0.0, 0.0, 120_000.0]);
    assert_eq!(backchannel::held_buyouts(&w, j), 120_000.0);
    assert_eq!(w.infractions.cases.len(), cases0);
    // The AI's sales in four winters: only the premium years keep acts, by
    // the buyer's head coach (its collective with the job open).
    let movers: Vec<usize> = kids[deals.len()..].iter().map(|x| x.1).collect();
    // Every buyer can afford its premium (one with an empty pot buys none).
    for q in &mut w.programs {
        q.collective.budget = q.collective.school + 5.0e6;
    }
    for label in [2017, 2019, 2023] {
        let before = (w.infractions.acts.len(), w.folk.backchannel.sold.len());
        w.today = Date::ymd(label, 12, 4);
        backchannel::ai_head_starts(&mut w, &movers, label);
        let sold = &w.folk.backchannel.sold[before.1..];
        let acts: Vec<_> = w.infractions.acts.numbered().filter(|x| x.0 as usize >= before.0).map(|x| x.1).collect();
        if label < 2021 {
            assert!(acts.is_empty(), "a favor or a release breaks no rule ({label})");
            continue;
        }
        assert!(!sold.is_empty() && acts.len() == sold.len(), "every premium sale is an act");
        for (a, s) in acts.iter().zip(sold) {
            let by = w.programs[s.to].head_coach.map_or(Party::Collective(s.to), Party::Coach);
            assert_eq!((a.rule, a.at, a.by), (RuleId::NilInducement, Org::Program(s.to), by));
            assert_eq!((a.other, a.out), (Some(Party::Player(s.player)), None));
            assert!(a.dollars >= 40_000.0);
            assert!(a.by == Party::Collective(s.to) || a.there.contains(&Party::Collective(s.to)));
        }
    }
    assert_eq!(w.infractions.cases.len(), cases0);
}

#[test]
fn c18_a_steered_transfer_is_undue_influence_on_the_knowers() {
    let mut w = seat("hs");
    let Some(Team::High(h)) = Team::seat(&w) else { panic!("a high school seat") };
    let rule = w.states[w.high_schools[h].state].transfer;
    let kids: Vec<usize> = (0..w.people.len()).rev().filter(|&i| w.people[i].stage == Stage::Pro).take(12).collect();
    for (k, &i) in kids.iter().enumerate() {
        let p = &mut w.people[i];
        p.stage = Stage::HighSchool;
        p.hs = (h + 1 + k) % w.high_schools.len();
    }
    for &i in &kids {
        let from = w.people[i].hs;
        let first = w.people[i].hs_transfers == 0;
        let mut s = scene(&w, 18, w.people[i].player.id, 0, [0.0; 4]);
        backchannel::answer(&mut w, &mut s, 181, &Pick::default());
        // He sits by the state's normal rule; what else it costs is the
        // association's to say, weeks later (lane IF7).
        assert_eq!(w.people[i].sit_out, if rule.free_once && first { 0.0 } else { rule.sit_out });
        let a = w.infractions.acts.iter().rev().find(|a| a.rule == RuleId::UndueInfluence).expect("an act");
        assert_eq!((a.by, a.at, a.against), (Party::You, Org::School(h), Some(Org::School(from))));
        assert_eq!((a.other, a.out), (Some(Party::Player(w.people[i].player.id)), None));
        assert!(a.there.iter().any(|x| matches!(x, Party::Contact(_))), "the trainer knows");
        assert!(knowers::live(a, w.today), "yours is read by the month like anyone's");
    }
    assert_eq!(w.infractions.acts.iter().filter(|a| a.rule == RuleId::UndueInfluence).count(), kids.len());
    assert!(w.infractions.cases.is_empty(), "no ruling the day he comes");
}

#[test]
fn c19_talking_terms_early_is_tampering_on_the_knowers() {
    let mut w = seat("nfl");
    let Some(Team::Nfl(t)) = Team::seat(&w) else { panic!("an NFL seat") };
    let pros: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(12).collect();
    for &i in &pros {
        let mut s = scene(&w, 19, w.people[i].player.id, 0, [0.0; 4]);
        backchannel::answer(&mut w, &mut s, 191, &Pick::default());
        let a = w.infractions.acts.last().expect("an act");
        assert_eq!((a.rule, a.by, a.at), (RuleId::NflTampering, Party::You, Org::Club(t)));
        assert_eq!((a.other, a.out), (Some(Party::Player(w.people[i].player.id)), None));
        assert!(a.there.iter().any(|x| matches!(x, Party::Contact(_))), "the agent knows");
        assert!(a.against != Some(Org::Club(t)), "your own man isn't tampering against you");
        assert!(knowers::live(a, w.today), "yours is read by the month like anyone's");
    }
    assert!(w.infractions.cases.is_empty(), "no roll the day you talk");
    // June 1 rules on nothing by itself any more.
    let june = Date::ymd(w.today.year(), 6, 1);
    backchannel::day(&mut w, june);
    assert!(w.market.picks.forfeited.is_empty());
}

#[test]
fn a_second_practice_case_is_a_repeat_case_in_any_seat() {
    let mut w = seat("college");
    let d = w.today;
    assert_eq!(inf::your_practice_cases(&w).count(), 0);
    let (first, _) = crate::training::offseason::penalty(Tier::College, Block::Camp, 0);
    inf::keep_practice(
        &mut w,
        RuleId::CountableHours,
        d,
        vec!["over the 20 hours".into()],
        Channel::Office,
        "a player's parent called the compliance office".into(),
        first.clone(),
        vec![Penalty::Practices { block: Block::Camp, season: 2037, lost: 3 }],
    );
    let n = inf::your_practice_cases(&w).count();
    assert_eq!(n, 1);
    let (again, lost) = crate::training::offseason::penalty(Tier::College, Block::Camp, n);
    assert!(again.contains("Level II violation") && lost == 6 && first.contains("Level III"));
    let c = inf::your_practice_cases(&w).next().unwrap();
    assert_eq!((c.forum, c.opened, c.channel), (Forum::Rules(Body::Ncaa), Some(d), Channel::Office));
    assert_eq!(w.infractions.acts[c.acts[0] as usize].what, vec!["over the 20 hours".to_string()]);
}

/// A file from before the store: the built pieces' own lists, as they were
/// written, move into it on load and play on the same way.
#[test]
fn an_older_file_moves_into_the_store() {
    let mut w = seat("college");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let year = w.year;
    // The old shapes read from a file's named fields.
    let mut old = serde_json::to_value(ncaa::ProgramEra::default()).unwrap();
    old["paid"] = serde_json::json!([
        {"year": year - 5, "player": 7, "amount": 9.0e6, "head_coach": null, "position_coach": null},
        {"year": year - 1, "player": 8, "amount": 1.0e9, "head_coach": null, "position_coach": null}
    ]);
    old["cases"] = serde_json::json!([{"year": year - 8, "money": 200000.0, "players": 2, "scholarships": 13,
        "postseason_years": 1, "show_cause": null}]);
    let era: ncaa::ProgramEra = serde_json::from_value(old).expect("an old program record reads");
    assert_eq!((era.old_paid.len(), era.old_cases.len()), (2, 1));
    w.programs[j].era.old_paid = era.old_paid;
    w.programs[j].era.old_cases = era.old_cases;
    let bc: backchannel::Backchannel = serde_json::from_value(serde_json::json!({
        "suspended": [[j, w.dates.season, null]],
        "cases": [[3, year]]
    }))
    .expect("an old backchannel reads");
    w.folk.backchannel.old_suspended = bc.old_suspended;
    w.folk.backchannel.old_cases = bc.old_cases;
    w.training.old_cases.push(crate::training::seat::Case {
        date: w.today,
        week: w.today,
        what: vec!["two-a-days".into()],
        how: "a former graduate assistant told the NCAA".into(),
        penalty: "practice time".into(),
    });
    inf::ensure(&mut w);
    assert!(w.programs[j].era.old_paid.is_empty() && w.training.old_cases.is_empty());
    assert_eq!(inf::booster_cases(&w, j).count(), 1);
    let old = inf::booster_cases(&w, j).next().unwrap();
    assert_eq!((old.scholarships(), old.postseason_years(), old.dollars(&w)), (13, 1, 200_000.0));
    assert_eq!(inf::your_practice_cases(&w).count(), 1);
    assert_eq!(inf::suspension::of_season(&w, w.dates.season).len(), 1);
    // Both old payments move into the store, hidden.
    let hidden: Vec<f64> =
        inf::hidden(&w, Org::Program(j), RuleId::RecruitInducement).map(|(_, a)| a.dollars).collect();
    assert_eq!(hidden, vec![9.0e6, 1.0e9]);
    // An older file's undated payment comes out like any other (lane IF3).
    // The case pulls on the thread (lane IF5): the same booster's payment
    // past the four-year limit comes in too, a willful pattern that runs
    // into the limit's window.
    let big = inf::hidden(&w, Org::Program(j), RuleId::RecruitInducement).map(|(k, _)| k).nth(1).unwrap();
    held(&mut w, big);
    inf::case::day(&mut w);
    let case = inf::booster_cases(&w, j).nth(1).expect("the NCAA takes it up");
    assert_eq!(case.dollars(&w), 1.0e9 + 9.0e6);
    // The leak goes to the league's desk (lane IF8), which looks into it.
    let leak = w.infractions.cases.iter().position(|c| c.at == Org::Club(3)).expect("the leak's case") as u32;
    assert!(w.infractions.open.contains(&leak) && w.infractions.cases[leak as usize].steps.is_some());
    desks(&mut w, 61);
    assert!(!w.infractions.open.contains(&leak) || w.infractions.cases[leak as usize].ruled, "ruled or closed");
    // Nothing old is written again, and the store round-trips.
    let bytes = rmp_serde::to_vec_named(&w.programs[j].era).unwrap();
    let back: ncaa::ProgramEra = crate::save::from_bytes(&bytes).unwrap();
    assert!(back.old_paid.is_empty() && back.old_cases.is_empty());
    let bytes = rmp_serde::to_vec_named(&w.infractions).unwrap();
    assert_eq!(crate::save::from_bytes::<inf::Infractions>(&bytes).unwrap(), w.infractions);
}

/// The acts nothing can reach are let go each New Year (`inf::store`): the
/// ones kept keep their numbers, what went is counted, and a file with gaps
/// reads back the same.
#[test]
fn acts_nothing_can_reach_are_let_go_and_the_rest_keep_their_numbers() {
    let mut w = seat("college");
    w.infractions = Default::default();
    let j = (0..w.programs.len()).find(|&p| w.programs[p].division == Division::FBS).unwrap();
    let h = w.programs[j].head_coach.unwrap();
    let mut idle = (0..w.coaches.len()).filter(|&c| w.coaches[c].job.is_none());
    let (gone, other) = (idle.next().expect("a coach out of work"), idle.next().expect("a second one"));
    let old = Date::ymd(w.today.year() - 12, 9, 1);
    let mut keep = |by: Party, willful: bool, day: Date| {
        let mut a = inf::Act::new(&w, RuleId::RecruitInducement, Org::Program(j), by);
        (a.willful, a.date, a.year) = (willful, Some(day), day.year());
        inf::act(&mut w, a)
    };
    let slip = keep(Party::Coach(h), false, old);
    let left = keep(Party::Coach(gone), true, old);
    let still_there = keep(Party::Coach(h), true, old);
    let yours = keep(Party::You, true, old);
    let named = keep(Party::Coach(gone), true, old);
    let recent = keep(Party::Coach(other), true, Date::ymd(old.year() + 10, 9, 1));
    knowers::lead(&mut w, named, Channel::Knower, None);
    let hidden = w.infractions.acts[recent as usize].clone();
    let size = w.infractions.acts.len();
    // A load lets nothing go: a world saved and opened again carries on as
    // one that never stopped. Only a file from before the clearing does, once.
    let held = w.infractions.acts.held();
    inf::store::after_load(&mut w);
    assert_eq!(w.infractions.acts.held(), held);
    let before: inf::Infractions = serde_json::from_str("{}").unwrap();
    assert!(before.uncleared && !inf::Infractions::new().uncleared);
    w.infractions.uncleared = before.uncleared;
    inf::store::after_load(&mut w);
    assert!(!w.infractions.uncleared);
    let kept: Vec<u32> = w.infractions.acts.numbered().map(|x| x.0).collect();
    assert_eq!(kept, [still_there, yours, named, recent], "let go: the slip {slip} and the man who left {left}");
    assert_eq!(w.infractions.acts.len(), size, "the next act's number doesn't move");
    assert_eq!(w.infractions.acts[recent as usize], hidden);
    let count: u32 = w.infractions.gone.iter().map(|g| g.n).sum();
    assert_eq!(count, 2);
    assert_eq!(w.infractions.gone.iter().filter(|g| g.willful && g.place == inf::store::Place::DivisionOne).count(), 1);
    inf::store::sweep(&mut w);
    assert_eq!(w.infractions.acts.held(), 4, "a second look lets nothing more go");
    let text = serde_json::to_string(&w.infractions.acts).unwrap();
    assert!(text.starts_with("[null,null,{"));
    let back: inf::store::Acts = serde_json::from_str(&text).unwrap();
    assert_eq!(back, w.infractions.acts);
}

/// The buyout an AI program agreed to for a kid comes due once, the day he
/// signs with it.
#[test]
fn an_agreed_buyout_comes_due_once_and_only_where_he_signs() {
    let mut w = seat("college");
    let Some(Team::College(j)) = Team::seat(&w) else { panic!("a college seat") };
    let from = (0..w.programs.len()).find(|&p| p != j && w.programs[p].division == Division::FCS).unwrap();
    let i = college_kids(&mut w, from, 1)[0];
    let id = w.people[i].player.id;
    let label = w.today.year();
    w.folk.backchannel.sold.push(backchannel::Sold {
        player: id,
        from,
        to: j,
        label,
        bond: 0.0,
        ghost: false,
        owed: 90_000.0,
    });
    let elsewhere = (0..w.programs.len()).find(|&p| p != j && p != from).unwrap();
    assert_eq!(backchannel::buyout_due(&mut w, id, elsewhere), 0.0);
    assert_eq!(backchannel::buyout_due(&mut w, id, j), 90_000.0);
    assert_eq!(backchannel::buyout_due(&mut w, id, j), 0.0);
}
