//! What happens to a deal NIL Go refused (`infractions::refused`): the staff
//! that goes around the cap, the donor who won't take the no, the player at
//! the neutral arbiter, your own meeting, and a school that takes the
//! Commission's finding to the arbiter.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, RuleId};
use crate::same::Same;
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::scene::{self, Kind, PickKind};
use crate::world::infractions::case::{self, Path, Stage};
use crate::world::infractions::commission_seat::REFUSED;
use crate::world::infractions::refused::{self, Refused, stands_chance, who_would};
use crate::world::infractions::{self as inf, Aide, Channel, Forum, Gain, Org, Party, Penalty, knowers};
use crate::world::ncaa::RogueBooster;
use crate::world::nil_bid::{DealKind, NilDeal, Review};
use crate::world::{Stage as Life, World};

/// July 1, 2026: the money year pays.
fn july() -> Date {
    Date::ymd(2026, 7, 1)
}

/// Your college, its donors drawn, with `n` of the world's last pros on the
/// rosters of yours and of another power school's.
fn world(n: usize) -> (World, usize, usize) {
    let mut w = super::legacy::seat("scholarship");
    w.recording = true;
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    case::day(&mut w);
    w.today = july();
    let Some(Team::College(mine)) = Team::seat(&w) else { panic!("a college seat") };
    let other =
        who_would(&w).iter().find(|x| x.program != mine && x.chance > 0.0).expect("a school at the cap").program;
    let men: Vec<usize> = (0..w.people.len()).rev().filter(|&i| w.people[i].stage == Life::Pro).take(2 * n).collect();
    for (k, i) in men.into_iter().enumerate() {
        let j = if k < n { mine } else { other };
        let p = &mut w.people[i];
        p.stage = Life::College;
        p.college = Some(j);
        p.path = vec![j];
        w.programs[j].roster.push(i);
    }
    // Only the tests' own donors pay.
    w.capital.donors.iter_mut().for_each(|d| d.honesty = 20.0);
    w.programs.iter_mut().for_each(|p| p.era.rogue = None);
    (w, mine, other)
}

fn refuse(w: &mut World, i: usize, j: usize, asked: f64, cleared: f64, now: bool) {
    let r = Review { cleared, moved: 0.0, reviewed: true, denied: true };
    refused::keep(w, i, j, asked, &r, Gain::Paid, now);
}

fn acts(w: &World, rule: RuleId, j: usize) -> Vec<&inf::Act> {
    w.infractions.acts.iter().filter(|a| a.rule == rule && a.at == Org::Program(j)).collect()
}

/// A world seed on which `j`'s head coach is a man who does it, or isn't.
fn temper(w: &mut World, j: usize, hides: bool) {
    let from = w.options.seed;
    for k in 0..4000 {
        w.options.seed = from.wrapping_add(k);
        if who_would(w).iter().any(|x| x.program == j && x.hides == hides) {
            return;
        }
    }
    panic!("no such temperament in 4,000 seeds");
}

#[test]
fn a_staff_that_goes_around_the_cap_pays_what_nil_go_refused() {
    let (mut w, _, j) = world(12);
    let men = w.programs[j].roster.clone();
    for (n, &i) in men.iter().enumerate() {
        w.people[i].cal.nil_deal = Some(NilDeal { year: 2027, amount: 200_000.0, kind: DealKind::Keep, through: 0 });
        refuse(&mut w, i, j, 150_000.0 + n as f64, 100_000.0, false);
    }
    let waiting = w.infractions.refused.clone();
    // Most don't, and then nobody is paid a dollar more.
    temper(&mut w, j, false);
    refused::day(&mut w);
    assert!(acts(&w, RuleId::CapEvasion, j).is_empty());
    assert!(men.iter().all(|&i| w.people[i].cal.nil_deal.unwrap().amount == 200_000.0));
    // One who does, does it for his biggest men, and they get the money.
    w.infractions.refused = waiting;
    temper(&mut w, j, true);
    refused::day(&mut w);
    let v = acts(&w, RuleId::CapEvasion, j);
    assert!(!v.is_empty() && v.len() < men.len(), "{} of {} men", v.len(), men.len());
    let (n, head) = (v.len(), w.programs[j].head_coach.unwrap());
    let at: Vec<u32> =
        v.iter().map(|&a| w.infractions.acts.iter().position(|x| std::ptr::eq(x, a)).unwrap() as u32).collect();
    let paid: Vec<u32> = v.iter().map(|a| if let Some(Party::Player(id)) = a.other { id } else { 0 }).collect();
    for a in &v {
        assert_eq!(a.by, Party::Aide(Org::Program(j), Aide::Recruiting));
        assert!(knowers::knowers(a).iter().any(|k| k.0 == Party::Coach(head)), "his head coach decided it");
        assert!(a.dollars > 50_000.0 && a.willful);
    }
    for &i in &men {
        let p = &w.people[i];
        assert_eq!(p.cal.nil_deal.unwrap().amount > 200_000.0, paid.contains(&p.player.id));
    }
    // The year's men are spent: the next refusals wait for next year.
    for &i in &men {
        refuse(&mut w, i, j, 150_000.0, 100_000.0, false);
    }
    refused::day(&mut w);
    assert_eq!(acts(&w, RuleId::CapEvasion, j).len(), n);
    // It is the Commission's, and it takes the school most of a year.
    for k in 0..200 {
        knowers::lead(&mut w, at[k % n], Channel::Paper, None);
        case::day(&mut w);
        if let Some(c) = w.infractions.cases.iter().find(|c| c.forum == Forum::Rules(Body::Commission)) {
            let next = c.steps.as_ref().unwrap().next;
            assert!(c.opened.unwrap().days_to(next) >= 240);
            return;
        }
    }
    panic!("no lead was taken up");
}

#[test]
fn who_goes_around_the_cap_reads_the_coach_his_seat_and_what_it_cost_last_time() {
    let (mut w, _, j) = world(1);
    let chance = |w: &World| who_would(w).iter().find(|x| x.program == j).unwrap().chance;
    let c = w.programs[j].head_coach.unwrap();
    let mut by: Vec<(f64, f64)> = Vec::new();
    let heads: Vec<usize> = w.programs.iter().filter_map(|p| p.head_coach).take(60).collect();
    for h in heads {
        w.programs[j].head_coach = Some(h);
        by.push((
            inf::acts::lean(&crate::world::folk::persona::makeup::makeup(
                &w,
                crate::world::folk::persona::Them::Coach(h),
            )),
            chance(&w),
        ));
    }
    by.sort_by(|a, b| a.0.same_cmp(&b.0));
    assert!(by[59].1 > 2.0 * by[0].1, "an honest man {:.3}, a crooked one {:.3}", by[0].1, by[59].1);
    w.programs[j].head_coach = Some(c);
    let before = chance(&w);
    let mut x = inf::Case::new(&w, Forum::Rules(Body::Commission), Org::Program(j), Channel::Paper);
    x.ruled = true;
    x.decided = Some(july().add(-100));
    w.infractions.cases.push(x);
    assert!(chance(&w) < 0.3 * before, "just ruled on, it keeps its head down");
    // A service academy pays nobody, so it has no cap to go around.
    let none = (0..w.programs.len())
        .find(|&k| w.programs[k].division == Division::FBS && crate::world::ncaa::service_academy(&w.programs[k]));
    assert_eq!(who_would(&w).iter().find(|x| Some(x.program) == none).unwrap().chance, 0.0);
}

#[test]
fn a_donor_pays_behind_your_back_and_only_what_he_has() {
    let (mut w, mine, _) = world(4);
    let men = w.programs[mine].roster.clone();
    let id = w.capital.donors.iter().find(|d| d.alive() && d.home as usize == mine).unwrap().id;
    // Under what is worth a meeting: nobody asks you.
    for &i in men.iter().rev().take(3) {
        refuse(&mut w, i, mine, 17_000.0, 9_000.0, true);
    }
    let waiting = w.infractions.refused.clone();
    refused::day(&mut w);
    assert!(acts(&w, RuleId::UnclearedDeal, mine).is_empty(), "no donor of yours is the kind");
    w.infractions.refused = waiting;
    w.programs[mine].era.rogue =
        Some(RogueBooster { since: 2025, pot: 20_000.0, targets: Vec::new(), donor: Some(id) });
    refused::day(&mut w);
    let v = acts(&w, RuleId::UnclearedDeal, mine);
    assert_eq!(v.len(), 2, "8,000 twice is all he has");
    assert!(
        v.iter().all(|a| a.by == Party::Donor(id) && a.dollars == 8_000.0 && a.head == w.programs[mine].head_coach)
    );
    assert!(!v.iter().any(|a| a.knew.iter().any(|k| k.who == Party::You)), "nobody told you");
    assert!(acts(&w, RuleId::CapEvasion, mine).is_empty(), "nothing goes around the cap for you");
}

/// July 1 leaves 30,000 refused to each of `men`, and your director brings
/// you the list; the store starts from `base`.
fn brought(w: &mut World, base: &inf::Infractions, mine: usize, men: &[usize]) -> u32 {
    w.infractions = base.clone();
    w.today = july();
    for &i in men {
        w.people[i].nil_income = 60_000.0;
        refuse(w, i, mine, 90_000.0, 60_000.0, true);
    }
    refused::day(w);
    let its = |s: &&scene::Scene| s.kind == Kind::Compliance && s.b == REFUSED && !s.done;
    let sid = w.folk.scenes.iter().find(its).map(|s| s.id).expect("your director brings you the refused deals");
    let s = scene::open(w, sid).unwrap();
    let codes: Vec<(u32, bool)> = s.picks.iter().map(|p| (p.code, p.kind == PickKind::Final)).collect();
    assert_eq!(codes, vec![(941, false), (942, true), (943, true)]);
    assert!(s.picks[2].hint.contains("evading the cap"), "{}", s.picks[2].hint);
    sid
}

#[test]
fn your_refused_deals_are_your_call() {
    let (mut w, mine, _) = world(3);
    let men: Vec<usize> = w.programs[mine].roster.iter().rev().take(3).copied().collect();
    let (base, from) = (w.infractions.clone(), w.options.seed);
    // Left alone, nothing breaks a rule.
    let sid = brought(&mut w, &base, mine, &men);
    scene::answer(&mut w, sid, 941).unwrap();
    assert!(w.infractions.refused.yours.is_empty() && acts(&w, RuleId::CapEvasion, mine).is_empty());
    // The marketing partner: your own act on every man, and they are paid.
    let sid = brought(&mut w, &base, mine, &men);
    scene::answer(&mut w, sid, 943).unwrap();
    let v = acts(&w, RuleId::CapEvasion, mine);
    assert_eq!(v.len(), 3);
    assert!(v.iter().all(|a| a.by == Party::You && a.dollars == 30_000.0));
    assert!(men.iter().all(|&i| w.people[i].nil_income == 90_000.0));
    // The arbiter: 45 days, then each deal stands or doesn't.
    let (mut won, mut lost) = (0, 0);
    for k in 0..12 {
        let sid = brought(&mut w, &base, mine, &men);
        scene::answer(&mut w, sid, 942).unwrap();
        assert_eq!(w.infractions.refused.appeals.len(), 3);
        assert!(w.infractions.refused.appeals.iter().all(|a| a.backed && a.due == july().add(45)));
        w.options.seed = from.wrapping_add(k);
        w.today = july().add(44);
        refused::day(&mut w);
        assert_eq!(w.infractions.refused.appeals.len(), 3, "not yet");
        w.today = july().add(45);
        refused::day(&mut w);
        assert!(w.infractions.refused.appeals.is_empty());
        for &i in &men {
            let paid = w.people[i].nil_income;
            assert!(paid == 60_000.0 || paid == 90_000.0, "{} got {paid}", w.people[i].name);
            if paid > 60_000.0 { won += 1 } else { lost += 1 }
        }
        assert!(acts(&w, RuleId::CapEvasion, mine).is_empty() && acts(&w, RuleId::UnclearedDeal, mine).is_empty());
    }
    assert!(won > 5 && lost > 5, "{won} stood, {lost} fell");
    // The nearer his range, the likelier it stands.
    let deal = |asked: f64| Refused {
        player: w.people[men[0]].player.id,
        program: mine,
        asked,
        cleared: 60_000.0,
        unpaid: asked - 60_000.0,
        gained: Gain::Paid,
        now: true,
    };
    assert!(stands_chance(&deal(65_000.0)) > 0.55 && stands_chance(&deal(300_000.0)) < 0.05);
}

/// An appeal has the Commission reading the school's other deals. Old breaks
/// were let go at a New Year (`inf::store::sweep`), so the ones it finds are
/// named by their own numbers, not by their places in the list.
#[test]
fn an_appeal_finds_the_schools_hidden_deals_once_old_ones_are_let_go() {
    let (mut w, mine, _) = world(1);
    let men = [*w.programs[mine].roster.last().unwrap()];
    w.infractions = Default::default();
    w.today = july();
    let mut hide = |year: i32| {
        let mut a = inf::Act::new(&w, RuleId::CapEvasion, Org::Program(mine), Party::Collective(mine));
        (a.willful, a.date, a.year) = (false, Some(Date::ymd(year, 7, 1)), year);
        inf::act(&mut w, a)
    };
    let old: Vec<u32> = (0..20).map(|_| hide(2014)).collect();
    let fresh: Vec<u32> = (0..10).map(|_| hide(2026)).collect();
    inf::store::sweep(&mut w);
    assert!(old.iter().all(|&k| w.infractions.acts.get(k as usize).is_none()), "the old ones are let go");
    let (base, from) = (w.infractions.clone(), w.options.seed);
    let mut found = 0;
    for k in 0..12 {
        w.options.seed = from.wrapping_add(k);
        let sid = brought(&mut w, &base, mine, &men);
        let before = w.infractions.leads.len();
        scene::answer(&mut w, sid, 942).unwrap();
        for l in &w.infractions.leads[before..] {
            assert!(fresh.contains(&l.act), "act {} of the school's hidden ones {fresh:?}", l.act);
            found += 1;
        }
    }
    assert!((4..40).contains(&found), "{found} of 120 hidden deals seen, about one in eight");
}

#[test]
fn a_school_takes_a_thin_finding_to_the_arbiter_and_never_a_warning() {
    let (mut w, _, j) = world(2);
    let id = w.people[*w.programs[j].roster.last().unwrap()].player.id;
    let run = |w: &mut World, rule: RuleId| {
        let mut a = inf::Act::new(w, rule, Org::Program(j), Party::Collective(j));
        a.dollars = 90_000.0;
        a.other = Some(Party::Player(id));
        let k = inf::act(w, a);
        for _ in 0..200 {
            knowers::lead(w, k, Channel::Rival, None);
            case::day(w);
            if w.infractions.acts[k as usize].case.is_some() {
                break;
            }
        }
        // One thin lead behind it, whatever it took to have one taken up.
        w.infractions.leads.truncate(1);
        w.infractions.read = Some(1);
        w.infractions.leads[0].act = k;
        let c = w.infractions.acts[k as usize].case.expect("a case");
        while w.infractions.open.contains(&c) {
            w.today = w.today.add(1);
            case::day(w);
        }
        let x = &w.infractions.cases[c as usize];
        let s = x.steps.as_ref().unwrap();
        (s.path, s.stage, x.penalties.clone(), s.notice.map(|d| d.days_to(s.next)))
    };
    let (mut cleared, mut stood) = (0, 0);
    let (base, from) = (w.infractions.clone(), w.options.seed);
    let fresh = |w: &mut World, k: u32| {
        w.infractions = base.clone();
        w.today = july();
        w.options.seed = from.wrapping_add(k);
    };
    for k in 0..60 {
        fresh(&mut w, k);
        let (path, stage, penalties, days) = run(&mut w, RuleId::CapEvasion);
        if path == Some(Path::Arbiter) {
            assert_eq!(days, Some(45));
            match stage {
                Stage::Closed => cleared += 1,
                _ => {
                    stood += 1;
                    assert!(penalties.contains(&Penalty::Referral), "{penalties:?}");
                }
            }
        }
        fresh(&mut w, k);
        let (path, ..) = run(&mut w, RuleId::UnclearedDeal);
        assert_ne!(path, Some(Path::Arbiter), "a warning letter costs nothing to fight over");
    }
    assert!(cleared > 0 && stood > 0, "{cleared} cleared, {stood} stood");
}
