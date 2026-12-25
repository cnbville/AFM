//! Coaches' pay and buyouts as money (coaching career gap 2,
//! `staff::deals`): one store for every coach, the assistants on the books,
//! what a firing and an early exit cost and who pays, the offset, and an
//! older file's deals carried over.

use crate::calendar::Date;
use crate::world::coach::{Contract, Employer, Group, Role};
use crate::world::data::Division;
use crate::world::finance::{self, college, data, nfl};
use crate::world::folk::hiring::pay_now;
use crate::world::folk::staffing::{self, Deal};
use crate::world::staff::{deals, fire_cost, hire, leave, pay, salary};
use crate::world::{World, WorldOptions};

fn tiny() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    finance::ensure(&mut w);
    staffing::ensure(&mut w);
    w
}

/// Two power conference programs with full staffs.
fn powers(w: &World) -> (usize, usize) {
    let mut v = (0..w.programs.len()).filter(|&p| {
        let x = &w.programs[p];
        x.division == Division::FBS && x.power_conference(w.year) && x.head_coach.is_some() && x.oc.is_some()
    });
    (v.next().expect("a power program"), v.next().expect("a second one"))
}

fn line(w: &World, p: usize, k: usize) -> f64 {
    w.finance.college[p].now.l[k] as f64
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.001 * a.abs().max(b.abs()).max(1_000.0)
}

/// The books' month on the first of `m`.
fn first_of(w: &mut World, y: i32, m: u32) {
    w.today = Date::ymd(y, m, 1);
    finance::day(w, w.today);
}

#[test]
fn every_coach_on_a_staff_is_on_the_books() {
    let mut w = tiny();
    let (p, _) = powers(&w);
    let prog = &w.programs[p];
    let men: Vec<usize> = [prog.head_coach, prog.oc, prog.dc]
        .into_iter()
        .chain(prog.position_coaches.iter().copied())
        .flatten()
        .collect();
    assert!(men.len() > 5);
    let pay: f64 = men.iter().map(|&c| deals::of(&w, c).expect("every man has a deal").salary).sum();
    assert_eq!(pay, deals::payroll(&w, Employer::College(p)));
    let year = w.finance.college[p].budget.year;
    college::open_year(&mut w, p, year);
    assert!(near(w.finance.college[p].budget.l[college::COACHES] as f64, pay));
    // A coordinator's raise is on the line the next month, not next July.
    let y = w.year;
    first_of(&mut w, y, 3);
    let one = line(&w, p, college::COACHES);
    assert!(near(one, pay / 12.0), "{one} against {}", pay / 12.0);
    let oc = w.programs[p].oc.unwrap();
    let was = pay_now(&w, oc);
    pay::set(&mut w, oc, was + 6.0e6);
    first_of(&mut w, y, 4);
    assert!(near(line(&w, p, college::COACHES) - one, (pay + 6.0e6) / 12.0));
}

#[test]
fn an_nfl_coordinator_over_the_usual_pay_shows_on_the_clubs_line() {
    let mut w = tiny();
    let t = (0..w.nfl.len()).find(|&t| w.nfl[t].oc.is_some() && w.nfl[t].head_coach.is_some()).unwrap();
    let year = w.year;
    nfl::open_year(&mut w, t, year);
    let before = w.finance.nfl[t].budget.l[nfl::COACHES] as f64;
    let oc = w.nfl[t].oc.unwrap();
    let k = *deals::of(&w, oc).expect("a coordinator's deal");
    assert_eq!(k.buyout_share, 1.0, "an NFL deal is guaranteed in full");
    pay::set(&mut w, oc, k.salary + 2.0e6);
    nfl::open_year(&mut w, t, year);
    let more = w.finance.nfl[t].budget.l[nfl::COACHES] as f64 - before;
    assert!(near(more, 2.0e6), "{more}");
}

#[test]
fn a_fired_coach_is_paid_by_the_month_and_a_new_job_comes_off_it() {
    let mut w = tiny();
    let (p, q) = powers(&w);
    let y = w.year;
    let c = w.programs[p].head_coach.unwrap();
    w.today = Date::ymd(y, 12, 1);
    w.coaches[c].contract = Some(Contract::new(y + 3, 6.0e6, 0.5));
    // Three seasons and two months at half pay.
    let owed = deals::owed(&w, c);
    assert!(near(owed, 3.0e6 * deals::years_left(&Contract::new(y + 3, 1.0, 1.0), w.today)));
    assert!((9.3e6..9.7e6).contains(&owed), "{owed}");
    leave(&mut w, c, "fired");
    assert_eq!(line(&w, p, college::BUYOUTS), 0.0, "nothing lands in one lump");
    let s = w.finance.severance[0];
    assert!(near(deals::left(&w, &s), owed));
    first_of(&mut w, y + 1, 1);
    let month = line(&w, p, college::BUYOUTS);
    assert!(near(month, 3.0e6 / 12.0), "{month}");
    // He reads what's left of it, and what a job at a pay would do to it.
    let s = *deals::still_owed(&w, c).next().unwrap();
    let says = |x: String, part: &str| assert!(x.contains(part), "{x}");
    says(deals::owed_words(&w, &s), "$3 million a year until");
    says(deals::owed_words(&w, &s), "less what your next job pays you");
    says(deals::beside_words(&w, &s, 1.0e6), "they'd still pay you $2 million a year");
    says(deals::beside_words(&w, &s, 4.0e6), "they'd pay nothing");
    // A coordinator's job at $1 million takes a third off it.
    let old = w.programs[q].oc.unwrap();
    leave(&mut w, old, "retired");
    hire(&mut w, c, Employer::College(q), Role::OffensiveCoordinator);
    pay::set(&mut w, c, 1.0e6);
    first_of(&mut w, y + 1, 2);
    assert!(near(line(&w, p, college::BUYOUTS) - month, 2.0e6 / 12.0));
    says(deals::owed_words(&w, &s), "you $2 million a year");
    // Without an offset it wouldn't have.
    w.finance.severance[0].offset = false;
    assert_eq!(deals::yearly_now(&w, &w.finance.severance[0]), 3.0e6);
    let s = w.finance.severance[0];
    says(deals::owed_words(&w, &s), "you $3 million a year");
    says(deals::beside_words(&w, &s, 4.0e6), "you $3 million a year");
    // Next year's budget already holds it, and it ends with the deal.
    assert!(near(deals::scheduled(&w, Employer::College(p), w.today), 3.0e6));
    first_of(&mut w, y + 4, 2);
    assert!(w.finance.severance.is_empty());
}

#[test]
fn a_man_fired_for_cause_or_whose_deal_ran_out_is_owed_nothing() {
    let mut w = tiny();
    let (p, _) = powers(&w);
    let (c, y) = (w.programs[p].head_coach.unwrap(), w.year);
    for why in ["fired for cause", "not retained when his contract ran out", "resigned", "retired", "promoted"] {
        hire(&mut w, c, Employer::College(p), Role::HeadCoach);
        w.coaches[c].contract = Some(Contract::new(y + 4, 6.0e6, 0.7));
        leave(&mut w, c, why);
        assert!(w.finance.severance.is_empty() && w.finance.exits.is_empty(), "{why}");
        assert!(deals::of(&w, c).is_none());
    }
    // An assistant a new staff lets go is owed his.
    let dc = w.programs[p].dc.unwrap();
    leave(&mut w, dc, "let go by the new staff");
    assert_eq!(w.finance.severance.len(), 1);
}

#[test]
fn a_new_school_pays_the_old_one_for_a_coach_who_leaves_early() {
    let mut w = tiny();
    let (p, q) = powers(&w);
    let y = w.year;
    w.today = Date::ymd(y, 12, 1);
    let c = w.programs[p].oc.unwrap();
    let deal = Contract { exit_share: 0.2, ..Contract::new(y + 2, 2.0e6, 0.5) };
    w.coaches[c].contract = Some(deal);
    let owed = deals::exit_owed(&w, c, Role::OffensiveCoordinator);
    assert!((0.8e6..0.9e6).contains(&owed), "{owed}");
    assert_eq!(deals::exit_owed(&w, c, Role::HeadCoach), 0.0, "waived for a head job");
    let seat = w.programs[q].oc.unwrap();
    leave(&mut w, seat, "retired");
    leave(&mut w, c, "left for another job");
    hire(&mut w, c, Employer::College(q), Role::OffensiveCoordinator);
    let paid = owed;
    assert!(near(line(&w, q, college::BUYOUTS), paid), "the new school pays");
    assert!(near(line(&w, p, college::BUYOUTS), -paid), "the old school gets it");
    // The man who retired to open the seat may still owe his, had he a deal.
    assert!(deals::standing_exit(&w, c).is_none() && w.finance.severance.is_empty(), "settled the day he moved");
    // For a head job nobody pays.
    w.coaches[c].contract = Some(deal);
    let before = line(&w, p, college::BUYOUTS);
    let head = w.programs[p].head_coach.unwrap();
    leave(&mut w, head, "retired");
    leave(&mut w, c, "left for another job");
    hire(&mut w, c, Employer::College(p), Role::HeadCoach);
    assert_eq!(line(&w, p, college::BUYOUTS), before);
}

/// Every way of leaving before the next job, on the same deal: a coach of
/// `p` with exit terms, out on 1 December.
fn walked(w: &mut World, p: usize, why: &'static str) -> usize {
    let y = w.year;
    w.today = Date::ymd(y, 12, 1);
    let c = w.programs[p].oc.unwrap();
    w.coaches[c].contract = Some(Contract { exit_share: 0.2, ..Contract::new(y + 3, 2.0e6, 0.5) });
    leave(w, c, why);
    c
}

/// An empty coordinator's desk at `q`, and the man in it.
fn takes_oc(w: &mut World, q: usize, c: usize) {
    if let Some(old) = w.programs[q].oc {
        leave(w, old, "fired for cause");
    }
    hire(w, c, Employer::College(q), Role::OffensiveCoordinator);
}

#[test]
fn a_coach_who_resigns_first_still_costs_his_next_team() {
    let role = Role::OffensiveCoordinator;
    for why in ["resigned", "retired", "stepped away for health reasons", "stepped away for his family"] {
        let mut w = tiny();
        let (p, q) = powers(&w);
        let y = w.year;
        let c = walked(&mut w, p, why);
        let first = deals::exit_now(&w, deals::standing_exit(&w, c).expect(why));
        assert!(first > 0.0);
        // Four months on he coaches again: the rest of the deal is shorter.
        w.today = Date::ymd(y + 1, 4, 1);
        deals::day(&mut w);
        let owed = deals::exit_for(&w, c, Employer::College(q), role);
        assert!(
            near(owed, 2.0e6 * 0.2 * w.today.days_to(deals::ends(y + 3)) as f64 / 365.25) && owed < first,
            "{owed}"
        );
        assert!(deals::moving_cost(&w, c, Employer::College(q), role) > 0.0, "a search weighs it");
        takes_oc(&mut w, q, c);
        assert!(near(line(&w, q, college::BUYOUTS), owed), "his new school pays: {why}");
        assert!(near(line(&w, p, college::BUYOUTS), -owed), "his old school gets it: {why}");
        assert!(deals::standing_exit(&w, c).is_none(), "settled once");
    }
}

#[test]
fn the_exit_money_ends_after_a_year_or_with_the_deal() {
    let mut w = tiny();
    let (p, q) = powers(&w);
    let y = w.year;
    let c = walked(&mut w, p, "resigned");
    w.today = Date::ymd(y + 1, 11, 30);
    deals::day(&mut w);
    assert!(deals::standing_exit(&w, c).is_some(), "the last day of the year");
    w.today = Date::ymd(y + 1, 12, 1);
    assert_eq!(deals::exit_for(&w, c, Employer::College(q), Role::OffensiveCoordinator), 0.0);
    deals::day(&mut w);
    assert!(w.finance.exits.is_empty());
    takes_oc(&mut w, q, c);
    assert_eq!(line(&w, q, college::BUYOUTS), 0.0);
    // A deal with two months left: over with it.
    w.today = Date::ymd(y + 1, 12, 1);
    w.coaches[c].contract = Some(Contract { exit_share: 0.2, ..Contract::new(y + 1, 2.0e6, 0.5) });
    leave(&mut w, c, "resigned");
    assert_eq!(deals::standing_exit(&w, c).unwrap().due, deals::ends(y + 1));
}

#[test]
fn the_exit_money_waits_through_a_job_that_doesnt_settle_it() {
    let mut w = tiny();
    let (p, q) = powers(&w);
    let c = walked(&mut w, p, "resigned");
    let role = Role::OffensiveCoordinator;
    let owed = deals::exit_for(&w, c, Employer::College(q), role);
    // Nothing for his old school, for a head job, or at a high school.
    assert_eq!(deals::exit_for(&w, c, Employer::College(p), role), 0.0);
    assert_eq!(deals::exit_for(&w, c, Employer::College(q), Role::HeadCoach), 0.0);
    assert_eq!(deals::exit_for(&w, c, Employer::HighSchool(0), role), 0.0);
    hire(&mut w, c, Employer::HighSchool(0), role);
    leave(&mut w, c, "resigned");
    assert!(near(deals::exit_for(&w, c, Employer::College(q), role), owed), "a high school job doesn't clear it");
    // A man fired owes nothing.
    let head = w.programs[q].head_coach.unwrap();
    w.coaches[head].contract = Some(Contract { exit_share: 0.2, ..Contract::new(w.year + 3, 6.0e6, 0.5) });
    leave(&mut w, head, "fired");
    assert!(deals::standing_exit(&w, head).is_none());
    // An older file's entry, which kept only the sum, reads and is over.
    let mut old = serde_json::to_value(w.finance.exits[0]).unwrap();
    let o = old.as_object_mut().unwrap();
    for k in ["yearly", "until", "due"] {
        o.remove(k);
    }
    o.insert("owed".into(), 1.0e6.into());
    w.finance.exits = vec![serde_json::from_value(old).unwrap()];
    assert_eq!(deals::exit_for(&w, c, Employer::College(q), role), 0.0);
    deals::day(&mut w);
    assert!(w.finance.exits.is_empty());
}

#[test]
fn a_search_pays_a_man_less_by_what_his_buyout_costs_it() {
    let mut w = tiny();
    let (p, q) = powers(&w);
    let y = w.year;
    let c = w.programs[p].oc.unwrap();
    let e = Employer::College(q);
    let role = Role::OffensiveCoordinator;
    let top = pay::cap(&w, e, role);
    // At the top of what the school can pay, so the buyout has nowhere to go.
    w.coaches[c].contract = Some(Contract::new(y + 3, top, 0.5));
    let free = pay::offer(&w, c, e, role, 0);
    assert!(near(free, top), "{free} {top}");
    w.coaches[c].contract.as_mut().unwrap().exit_share = 0.2;
    let cost = deals::moving_cost(&w, c, e, role);
    assert!(cost > 0.0);
    let tied = pay::offer(&w, c, e, role, 0);
    assert!(near(free - tied, cost), "{free} {tied} {cost}");
}

#[test]
fn an_older_files_deals_move_onto_the_coaches() {
    let mut w = tiny();
    let (p, _) = powers(&w);
    let y = w.year;
    let (oc, rb) = (w.programs[p].oc.unwrap(), w.programs[p].position_coaches[Group::RB as usize].unwrap());
    let head = w.programs[p].head_coach.unwrap();
    // As an older build wrote them: assistants' deals on a list of their
    // own, nothing on the men, and head coaches' without exit terms.
    for c in [oc, rb] {
        w.coaches[c].contract = None;
    }
    w.coaches[head].contract = Some(Contract::new(y + 4, 6.0e6, 0.7));
    w.folk.staff.old_deals = vec![
        Deal { coach: oc, salary: 1.5e6, through: y + 2, buyout: 0.5 },
        Deal { coach: rb, salary: 4.0e5, through: y, buyout: 0.0 },
    ];
    w.finance.one_store = false;
    staffing::ensure(&mut w);
    let k = deals::of(&w, oc).unwrap();
    assert_eq!((k.salary, k.through, k.buyout_share), (1.5e6, y + 2, 0.5));
    assert!(k.exit_share > 0.0 && k.offset);
    let k = deals::of(&w, rb).unwrap();
    assert_eq!((k.salary, k.through, k.buyout_share), (4.0e5, y, 1.0));
    let k = deals::of(&w, head).unwrap();
    assert_eq!((k.salary, k.buyout_share), (6.0e6, 0.7));
    assert!(k.exit_share > 0.0);
    assert!(w.folk.staff.old_deals.is_empty() && w.finance.one_store);
    let pay = deals::payroll(&w, Employer::College(p));
    assert!(near(w.finance.college[p].budget.l[college::COACHES] as f64, pay));
}

#[test]
fn an_old_contract_reads_without_the_new_terms_and_a_new_one_round_trips() {
    let old: Contract = serde_json::from_str(r#"{"through":2030,"salary":5000000.0,"buyout_share":0.7}"#).unwrap();
    assert!(old.exit_share == 0.0 && old.offset);
    let new = Contract { exit_share: 0.12, offset: false, ..old };
    let back: Contract = serde_json::from_str(&serde_json::to_string(&new).unwrap()).unwrap();
    assert!(back.exit_share == 0.12 && !back.offset);
    // A staff book as an older build wrote it.
    let staff: staffing::Staffs = serde_json::from_str(
        r#"{"deals":[{"coach":7,"salary":90000.0,"through":2027,"buyout":0.0}],"owed":[[2026,133000.0]]}"#,
    )
    .unwrap();
    assert_eq!((staff.old_deals.len(), staff.old_owed.len()), (1, 1));
}

#[test]
fn a_boss_weighs_the_buyout_the_books_will_pay() {
    let mut w = tiny();
    let (p, _) = powers(&w);
    let y = w.year;
    w.today = Date::ymd(y, 12, 1);
    let c = w.programs[p].head_coach.unwrap();
    let k = Contract { offset: false, ..Contract::new(y + 2, pay_now(&w, c), 0.7) };
    w.coaches[c].contract = Some(k);
    // The job's line has moved with coaches' pay since 2024.
    let line_now = salary(&w, Employer::College(p), Role::HeadCoach);
    w.year = 2024;
    let line_2024 = salary(&w, Employer::College(p), Role::HeadCoach);
    w.year = y;
    assert!(near(line_now, line_2024 * data::coach_index(y)), "{line_now} {line_2024}");
    let (read, _) = fire_cost(&w, p, c, y);
    leave(&mut w, c, "fired");
    for m in 1..=12 {
        first_of(&mut w, y + 1, m);
    }
    let owed = w.finance.severance.iter().find(|s| s.coach == Some(c as u32)).map_or(0.0, |s| deals::left(&w, s));
    // The rest of the deal after a year's twelve payments.
    assert!((read - owed - k.salary * 0.7).abs() < 0.02 * read, "{read} {owed}");
}

#[test]
fn a_file_in_2024_dollars_moves_into_its_years_dollars_once() {
    let mut w = tiny();
    w.year = 2035;
    let (p, _) = powers(&w);
    let x = data::coach_index(w.year);
    assert!(w.finance.year_money && x > 1.2);
    let c = w.programs[p].head_coach.unwrap();
    let oc = w.programs[p].oc.unwrap();
    let now = pay_now(&w, c);
    leave(&mut w, oc, "fired");
    let owed = w.finance.severance[0].yearly;
    // As the build before wrote it.
    w.finance.year_money = false;
    w.coaches[c].contract.as_mut().unwrap().salary = now / x;
    w.finance.severance[0].yearly = owed / x;
    for _ in 0..2 {
        deals::into_year_money(&mut w);
        assert!(near(pay_now(&w, c), now));
        assert!(near(w.finance.severance[0].yearly, owed));
    }
    // A file from before the change says nothing of it.
    let old: finance::Finance = serde_json::from_str("{}").unwrap();
    assert!(!old.year_money);
}

/// A deal at a power conference school steps up each July, past the coach's
/// first season there; nobody else's does.
#[test]
fn a_power_schools_deals_step_up_each_july() {
    let mut w = tiny();
    let (p, q) = powers(&w);
    let small = (0..w.programs.len())
        .find(|&s| {
            let x = &w.programs[s];
            x.division == Division::FBS && !x.power_conference(w.year) && x.head_coach.is_some()
        })
        .expect("a Group of 5 program");
    let year = w.year;
    let mut sign = |s: usize, since: i32| {
        let c = w.programs[s].head_coach.unwrap();
        let job = w.coaches[c].job.as_mut().unwrap();
        (job.since, job.first) = (since, since);
        w.coaches[c].contract.as_mut().unwrap().salary = 5.0e6;
        w.coaches[c].contract.as_mut().unwrap().through = year + 3;
        c
    };
    let (old, new, other) = (sign(p, year - 3), sign(q, year), sign(small, year - 3));
    deals::step_up(&mut w);
    let pay = |c: usize| w.coaches[c].contract.unwrap().salary;
    assert_eq!(pay(old), 5_175_000.0);
    assert_eq!(pay(new), 5.0e6, "his first season is at the deal he signed");
    assert_eq!(pay(other), 5.0e6);
}
