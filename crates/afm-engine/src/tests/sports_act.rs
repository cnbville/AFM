//! The Protect College Sports Act (`world::sports_act`): nothing moves
//! until it is signed; then one free transfer, a season sat after each
//! later one with the law's exceptions, a retention fund for the men a
//! school has, third-party deals under the cap from 2028, no new head job
//! before your team's season is over, buyouts of new deals capped, aid
//! kept, agents' fees capped and answering for tampering.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::coach::{Contract, Employer, Group, Role};
use crate::world::data::Division;
use crate::world::folk::persona::{Them, manner};
use crate::world::front_office::{college as desk, market, your_deal};
use crate::world::schedule::GameKind;
use crate::world::staff::deals;
use crate::world::{Stage, World, early_entry, ncaa, nil_bid, recruiting, sports_act, staff, stay_read};

/// Your scholarship FBS program and a junior on its roster.
fn junior() -> (World, usize, usize) {
    let mut w = seat("scholarship");
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(20);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(j);
    p.path.push(j);
    p.class_of = year - 2;
    p.college_seasons = 2;
    p.last_role = Some(PlayingTime::Backup);
    p.cal.lean = 0.18;
    p.cal.lean_events = vec![(w.today, "a backup at fall camp", 0.18)];
    w.programs[j].roster.push(i);
    // Your own arrival is a head coach change, which frees everyone.
    w.programs[j].hc_changed = i32::MIN;
    (w, j, i)
}

fn sign(w: &mut World) {
    w.act_signed = Some(w.today);
}

#[test]
fn nothing_is_in_force_until_the_day_it_is_signed() {
    assert!(sports_act::SIGNED.is_none(), "signed: set its date in the docs and in this test");
    let (mut w, j, i) = junior();
    w.people[i].roads.act_transfers = 3;
    let before = (w.programs[j].collective.budget, w.programs[j].collective.school);
    sports_act::settle(&mut w, 2028);
    assert_eq!(before, (w.programs[j].collective.budget, w.programs[j].collective.school));
    assert!(!recruiting::sits_there(&w, &w.people[i], Division::FBS, true));
    sports_act::moved(&mut w, i, Division::FBS);
    assert_eq!(w.people[i].roads.act_transfers, 3, "a move before the law never counts");
    assert_eq!(sports_act::newcomer_budget(&w, j).same_bits(), before.0.same_bits());
    // The day before it is signed is still the old rules.
    w.act_signed = Some(w.today.add(1));
    assert!(!sports_act::in_force(&w));
    assert!(!recruiting::sits_there(&w, &w.people[i], Division::FBS, true));
}

#[test]
fn the_first_move_is_free_and_the_next_sits_a_season() {
    let (mut w, j, i) = junior();
    // Two schools before the law: a clean slate.
    w.people[i].path = vec![j + 1, j + 2, j];
    sign(&mut w);
    let sits = |w: &World, to| recruiting::sits_there(w, &w.people[i], to, true);
    assert!(!sits(&w, Division::FBS));
    sports_act::moved(&mut w, i, Division::FCS);
    // Every four-year school, a junior college never.
    assert!([Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3].iter().all(|&d| sits(&w, d)));
    assert!(!sits(&w, Division::JUCO));
}

/// The NCAA's own year out is weighed before a man moves, as the law's is:
/// before 2021 into the FBS, for a second transfer until April 2024.
#[test]
fn a_year_out_under_the_old_rules_is_known_before_he_moves() {
    let (mut w, _, i) = junior();
    let sits = |w: &World, to| recruiting::would_sit(w, &w.people[i], to);
    let hold = |w: &World, to| sports_act::sit_hold(w, &w.people[i], to, w.today.year());
    w.today = Date::ymd(2015, 12, 10);
    assert!(sits(&w, Division::FBS) && !sits(&w, Division::FCS), "he plays at once a level down");
    assert!(hold(&w, Division::FBS).is_some_and(|x| x < 1.0) && hold(&w, Division::FCS).is_none());
    w.people[i].cal.graduated = true;
    assert!(!sits(&w, Division::FBS) && hold(&w, Division::FBS).is_none(), "a graduate plays at once");
    w.people[i].cal.graduated = false;
    // The one free move of 2021, the first time only.
    w.today = Date::ymd(2021, 12, 10);
    assert!(!sits(&w, Division::FBS));
    let here = w.people[i].college.unwrap();
    let other = w.programs.iter().position(|p| p.division == Division::FBS && p.id != w.programs[here].id).unwrap();
    w.people[i].path = vec![other, here];
    assert!(sits(&w, Division::FBS) && sits(&w, Division::FCS));
    // The vote of April 17, 2024 freed everyone for that fall.
    w.today = Date::ymd(2024, 1, 5);
    assert!(!sits(&w, Division::FBS));
}

#[test]
fn a_graduate_a_lost_head_coach_and_a_junior_college_man_never_sit() {
    let (mut w, j, i) = junior();
    sign(&mut w);
    w.people[i].roads.act_transfers = 1;
    let sits = |w: &World| recruiting::sits_there(w, &w.people[i], Division::FBS, true);
    assert!(sits(&w));
    w.people[i].cal.graduated = true;
    assert!(!sits(&w), "a graduate");
    w.people[i].cal.graduated = false;
    w.programs[j].hc_changed = staff::cycle_year(&w);
    assert!(!sits(&w), "his head coach left");
    // The coach's exit carried him: his free move isn't touched.
    sports_act::moved(&mut w, i, Division::FBS);
    assert_eq!(w.people[i].roads.act_transfers, 1);
    w.programs[j].hc_changed = i32::MIN;
    assert!(sits(&w));
    let id = w.people[i].player.id;
    manner::complain(&mut w, manner::Complaint::Abuse, Them::Player(id));
    assert!(!sits(&w), "a man you abused, by his own complaint");
    let juco = w.programs.iter().position(|p| p.division == Division::JUCO).unwrap();
    w.people[i].college = Some(juco);
    assert!(!sits(&w), "from a junior college");
    sports_act::moved(&mut w, i, Division::FBS);
    assert_eq!(w.people[i].roads.act_transfers, 1, "a junior college move doesn't count");
}

#[test]
fn a_man_who_would_sit_mostly_stays() {
    let (mut w, _, i) = junior();
    sign(&mut w);
    // Something on his mind: a man behind good players with nothing else to
    // weigh has no parts, and `read` stops there, before the law.
    w.people[i].mood = -0.5;
    let label = staff::cycle_year(&w);
    let read = |w: &World| -> Vec<(&'static str, f64)> { stay_read::read(w, &stay_read::Ctx::new(w, label), i) };
    let free = read(&w);
    assert!(free.iter().all(|x| x.0 != stay_read::WOULD_SIT));
    w.people[i].roads.act_transfers = 1;
    let held = read(&w);
    let f = held.iter().find(|x| x.0 == stay_read::WOULD_SIT).expect("he weighs the season he'd sit").1;
    assert!(f < 0.5);
    let product = |v: &[(&'static str, f64)]| v.iter().map(|x| x.1).product::<f64>();
    assert!((product(&held) / product(&free) - f).abs() < 1e-6, "the rest of his read is the same");
}

/// A Power 4 program that shares the House cap, its money for `year`.
fn power(w: &mut World, year: i32, third: f64) -> usize {
    let j = (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            p.division == Division::FBS && p.power_four() && ncaa::shares_revenue(p, year)
        })
        .unwrap();
    let share = ncaa::revenue_share(&w.programs[j], year, 0.0, &w.changes);
    let c = &mut w.programs[j].collective;
    (c.school, c.budget, c.retention) = (share, share + third, 0.0);
    j
}

#[test]
fn the_fund_opens_when_signed_and_deals_count_from_2028() {
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    w.today = Date::ymd(2027, 1, 4);
    let j = power(&mut w, 2026, 20.0e6);
    let share = w.programs[j].collective.school;
    w.act_signed = Some(Date::ymd(2027, 1, 4));
    sports_act::day(&mut w);
    let c = w.programs[j].collective.clone();
    assert!(c.retention > 1.0e6 && c.retention <= 0.75 * 22.5e6 + 1.0, "{c:?}");
    assert!((c.school - share - c.retention).abs() < 1.0, "the fund is the school's own money");
    assert!((c.budget - c.school - 20.0e6).abs() < 1.0, "a booster's money is untouched in 2027");
    // Loading the file again changes nothing.
    sports_act::after_load(&mut w);
    assert_eq!(c.budget.same_bits(), w.programs[j].collective.budget.same_bits());
    // A Group of 5 school shares a small part of the cap: nothing moves.
    assert!(w.programs.iter().all(|p| p.power_four() || p.collective.retention == 0.0));

    // January 1, 2028: everything outside the fund fits football's part of
    // the cap, the fund holds its limit, and the rest is gone.
    w.today = Date::ymd(2028, 1, 1);
    sports_act::day(&mut w);
    let d = w.programs[j].collective.clone();
    let cap = ncaa::FOOTBALL_SHARE * ncaa::revenue_cap(&w.changes, 2028).unwrap();
    let limit = ncaa::FOOTBALL_SHARE * 22.5e6;
    assert!((d.budget - d.retention - cap).abs() < 1.0, "{d:?}");
    assert!(d.retention > c.retention && d.retention <= limit + 1.0);
    assert!(d.budget < c.budget && d.school <= d.budget && d.school >= d.retention);
    // A gift past the cap goes to the fund while it has room, never past.
    w.programs[j].collective.budget += 50.0e6;
    sports_act::gift(&mut w, j);
    let e = &w.programs[j].collective;
    assert!((e.budget - cap - limit).abs() < 1.0, "{e:?}");

    // The fund closes after nine years: a money year past them has the cap
    // alone, and the year they end in still has it.
    for (year, open) in [(2035, true), (2036, false)] {
        power(&mut w, year, 20.0e6);
        sports_act::settle(&mut w, year);
        assert_eq!(w.programs[j].collective.retention > 0.0, open, "{year}");
    }
}

#[test]
fn a_school_under_the_cap_keeps_its_money() {
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    w.today = Date::ymd(2028, 2, 10);
    let j = power(&mut w, 2028, 0.0);
    let before = w.programs[j].collective.budget;
    w.act_signed = Some(Date::ymd(2027, 1, 4));
    sports_act::settle(&mut w, 2028);
    let c = &w.programs[j].collective;
    assert!((c.budget - before - c.retention).abs() < 1.0, "only the fund comes on top");
}

#[test]
fn newcomers_never_take_more_than_the_money_outside_the_fund() {
    let mut w = World::empty(crate::world::WorldOptions { scale: 0.001, ..Default::default() });
    w.today = Date::ymd(2028, 2, 10);
    let j = power(&mut w, 2028, 20.0e6);
    w.act_signed = Some(Date::ymd(2027, 1, 4));
    sports_act::settle(&mut w, 2028);
    let c = w.programs[j].collective.clone();
    let level = nil_bid::level(&w.programs[j]);
    w.nil_book.new_share[level] = 0.2;
    assert_eq!(sports_act::newcomer_budget(&w, j), c.budget, "far from the limit nothing changes");
    w.nil_book.new_share[level] = 0.9;
    assert!((0.9 * sports_act::newcomer_budget(&w, j) - (c.budget - c.retention)).abs() < 1.0);
}

#[test]
fn your_desk_keeps_the_fund_for_the_men_you_had() {
    let (mut w, j, i) = junior();
    // A February with revenue sharing: the coming July's deals.
    w.today = Date::ymd(2026, 2, 10);
    w.people[i].class_of = 2024;
    let c = &mut w.programs[j].collective;
    (c.budget, c.school, c.retention) = (30.0e6, 20.0e6, 0.0);
    let id = w.people[i].player.id;
    // Everything on the roster at nothing, so the pots are clean.
    desk::clear_deals(&mut w).unwrap();
    let b = desk::budget(&w, j);
    assert_eq!(b.for_new.same_bits(), b.left.same_bits(), "without the law one number");
    w.programs[j].collective.retention = 8.0e6;
    let b = desk::budget(&w, j);
    assert!((b.left - b.for_new - 8.0e6).abs() < 1.0, "{b:?}");
    assert!(b.fits(15.0e6) && !b.fits_new(15.0e6));
    assert!(b.short_new().contains("retention fund"));
    // A man you had draws on the fund first: newcomers keep their room
    // until the whole pot is short.
    desk::put_deal(&mut w, id, Some(8.0e6), None).expect("the fund pays him");
    let b = desk::budget(&w, j);
    assert!((b.for_new - (b.yours - 8.0e6)).abs() < 1.0, "{b:?}");
    // A man who came after the season can't be paid from it.
    w.people[i].cal.nil_role = Some((PlayingTime::Backup, 0.0));
    let b = desk::budget(&w, j);
    assert!((b.for_new - (b.yours - 16.0e6)).abs() < 1.0, "{b:?}");
    assert!(desk::put_deal(&mut w, id, Some(b.yours - 1.0e6), None).unwrap_err().contains("retention fund"));
}

/// A college seat on December 5, the regular season behind it, with one
/// bowl still to play on the 28th for every FBS team but the last two.
fn december() -> (World, Vec<usize>) {
    let mut w = seat("scholarship");
    let season = w.dates.season;
    w.today = Date::ymd(season, 12, 5);
    let mut cs = crate::world::college::new_season(&w);
    assert_eq!(cs.year, season);
    let mut game = cs.games.iter().find(|g| g.division == Division::FBS).expect("a schedule").clone();
    let fbs: Vec<usize> = (0..w.programs.len())
        .filter(|&p| w.programs[p].division == Division::FBS && w.programs[p].head_coach.is_some())
        .collect();
    cs.games.clear();
    cs.brackets.clear();
    cs.started = true;
    game.played = None;
    for pair in fbs[..fbs.len() - 2].chunks(2) {
        let mut g = game.clone();
        (g.home, g.away) = (pair[0], *pair.get(1).unwrap_or(&pair[0]));
        (g.date, g.kind) = (Date::ymd(season, 12, 28), GameKind::Bowl(0));
        cs.games.push(g);
    }
    // The last two played their only game in November.
    let mut g = game;
    (g.home, g.away) = (fbs[fbs.len() - 2], fbs[fbs.len() - 1]);
    (g.date, g.kind) = (Date::ymd(season, 11, 28), GameKind::Regular);
    cs.games.push(g);
    w.college = Some(cs);
    (w, fbs)
}

/// Sec. 110: an FBS head coach or coordinator can't be another FBS
/// school's head coach before his own team's season is over, let go in the
/// middle of it or not. Everything else is open to him.
#[test]
fn a_coach_waits_for_his_own_seasons_end() {
    let (mut w, fbs) = december();
    let done = w.programs[*fbs.last().unwrap()].head_coach.unwrap();
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let full = |&p: &usize| p != mine && w.programs[p].head_coach.is_some() && w.programs[p].oc.is_some();
    let two: Vec<usize> = fbs.iter().copied().filter(full).take(2).collect();
    let (a, b) = (two[0], two[1]);
    let (head, oc) = (w.programs[a].head_coach.unwrap(), w.programs[a].oc.unwrap());
    let e = Employer::College(b);
    let held = |w: &World, c, e, r| sports_act::coach_held_until(w, c, e, r);
    assert_eq!(held(&w, head, e, Role::HeadCoach), None, "not before it is signed");
    sign(&mut w);
    let after = Date::ymd(w.dates.season, 12, 29);
    assert_eq!(held(&w, head, e, Role::HeadCoach), Some(after));
    assert_eq!(held(&w, oc, e, Role::HeadCoach), Some(after), "a coordinator is held too");
    // A position coach isn't, unless he led the team as its interim.
    let room = fbs.iter().copied().filter(|&p| p != b && p != mine).take(fbs.len() - 4);
    let (q, man) =
        room.into_iter().find_map(|p| Some((p, w.programs[p].position_coaches[Group::RB as usize]?))).unwrap();
    assert_eq!(held(&w, man, e, Role::HeadCoach), None, "a position coach is free");
    let special = w.programs[a].position_coaches[Group::Specialists as usize].unwrap();
    assert_eq!(held(&w, special, e, Role::HeadCoach), Some(after), "the special teams coordinator isn't");
    w.programs[q].sideline = Some(man);
    assert_eq!(held(&w, man, e, Role::HeadCoach), Some(after), "an interim head coach isn't");
    w.programs[q].sideline = None;
    assert_eq!(held(&w, oc, e, Role::OffensiveCoordinator), None, "an assistant's job isn't covered");
    assert_eq!(held(&w, oc, Employer::College(a), Role::HeadCoach), None, "nor a promotion at home");
    assert_eq!(held(&w, head, Employer::Nfl(0), Role::HeadCoach), None, "nor the NFL");
    let fcs = w.programs.iter().position(|p| p.division == Division::FCS).unwrap();
    assert_eq!(held(&w, head, Employer::College(fcs), Role::HeadCoach), None, "nor a smaller school");
    assert_eq!(held(&w, done, e, Role::HeadCoach), None, "his season is over");
    // Let go in the middle of it, he still served this season.
    staff::leave(&mut w, head, "fired");
    assert_eq!(held(&w, head, e, Role::HeadCoach), Some(after));
    w.today = after;
    assert_eq!(held(&w, head, e, Role::HeadCoach), None);
}

/// A search that settles on such a man keeps the job for him: he coaches
/// his team's bowl, nobody else is called, and the day after it he starts.
#[test]
fn a_search_waits_for_the_man_the_law_holds() {
    let (mut w, fbs) = december();
    w.recording = true;
    sign(&mut w);
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let open: Vec<usize> = fbs.iter().copied().filter(|&p| p != mine).take(30).collect();
    for &p in &open {
        let c = w.programs[p].head_coach.unwrap();
        w.coaches[c].retired = true;
        staff::leave(&mut w, c, "retired");
        let o = staff::Opening { employer: Employer::College(p), role: Role::HeadCoach, prestige: 0.5 };
        staff::schedule_search(&mut w, o);
    }
    let until = Date::ymd(w.dates.season, 12, 29);
    // Every search has decided by the 20th (ten days at the latest).
    for _ in 0..15 {
        w.today = w.today.add(1);
        staff::college_searches_day(&mut w, false);
    }
    let role = Role::HeadCoach;
    let mut waiting: Vec<(usize, usize)> =
        open.iter().filter_map(|&p| Some((p, sports_act::promised_to(&w, Employer::College(p))?))).collect();
    assert!(waiting.len() >= 2, "{} head jobs wait for a man", waiting.len());
    for &(p, c) in &waiting {
        assert!(w.programs[p].head_coach.is_none());
        // Still on his team's staff, or let go by its new head coach.
        let from = w.coaches[c].job.map_or_else(|| w.coaches[c].history.last().unwrap().employer, |j| j.employer);
        assert_ne!(from, Employer::College(p));
        assert!(!staff::searches(&w).iter().any(|s| s.0 == Employer::College(p) && s.1 == role), "no longer open");
        assert!(!staff::empty_seats(&w).contains(&(Employer::College(p), role)));
        let name = &w.coaches[c].name;
        assert!(w.news.iter().any(|n| n.text.starts_with(&format!("{name} agrees to be"))), "no news of {name}");
    }
    // No head coach or coordinator hired since came from another FBS staff.
    let season = w.dates.season;
    for &p in open.iter().filter(|&&p| w.programs[p].head_coach.is_some()) {
        let c = w.programs[p].head_coach.unwrap();
        let from = w.coaches[c].history.last().filter(|s| s.to >= season).map(|s| s.employer);
        // Every FBS team but the last two still has its bowl.
        let led = w.coaches[c]
            .history
            .last()
            .is_some_and(|s| !matches!(s.role, Role::PositionCoach(g) if g != Group::Specialists));
        let early = led && matches!(from, Some(Employer::College(q)) if q != p && fbs[..fbs.len() - 2].contains(&q));
        assert!(!early, "he came early");
    }
    // A head coach who still has his team: he leaves it the day after its
    // bowl, not before.
    let two: Vec<usize> = fbs[12..fbs.len() - 2].iter().copied().filter(|p| !open.contains(p)).take(2).collect();
    let (from, to) = (two[0], two[1]);
    let (him, old) = (w.programs[from].head_coach.unwrap(), w.programs[to].head_coach.unwrap());
    staff::leave(&mut w, old, "retired");
    let e = Employer::College(to);
    staff::schedule_search(&mut w, staff::Opening { employer: e, role, prestige: 0.5 });
    sports_act::agree(&mut w, him, e, None, "a bigger program".into());
    w.today = until.add(-1);
    staff::college_searches_day(&mut w, false);
    assert_eq!((w.programs[from].head_coach, w.programs[to].head_coach), (Some(him), None));
    waiting.push((to, him));
    w.today = until;
    staff::college_searches_day(&mut w, false);
    assert_ne!(w.programs[from].head_coach, Some(him));
    for (p, c) in waiting {
        assert_eq!(w.programs[p].head_coach, Some(c), "the job was his");
        assert_eq!(sports_act::promised_to(&w, Employer::College(p)), None);
    }
}

/// You are held the same way: you sign now, stay with your team, and start
/// the morning after its last game.
#[test]
fn you_finish_your_season_before_the_next_head_job() {
    let (mut w, fbs) = december();
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let q = fbs.iter().copied().find(|&p| p != mine && staff::program_earned(&w, p) > 80.0e6).unwrap();
    let (e, r) = (Employer::College(q), Role::HeadCoach);
    let old = w.programs[q].head_coach.unwrap();
    staff::leave(&mut w, old, "retired");
    assert_eq!(market::starts_on(&w, e, r), None, "without the law you start today");
    sign(&mut w);
    let after = Date::ymd(w.dates.season, 12, 29);
    assert_eq!(market::starts_on(&w, e, r), Some(after));
    assert!(market::start_words(&w, e, r).unwrap().contains("By law"));
    market::offer(&mut w, e, r, 0.5, 0);
    // Your table counts no buyout past the law's year of pay, and a bigger
    // share of the rest costs him nothing more.
    let table = your_deal::table(&w, your_deal::Which::Offer(0)).unwrap();
    let all = your_deal::Package { years: 6, buyout: 1.0, exit: 0.5, ..table.now.clone() };
    let x = your_deal::home::worth(&w, &table, &all);
    assert_eq!(x.sure, all.salary);
    assert_eq!(x.fired, x.leave);
    assert!(x.fired < 1.1 * all.salary, "{} on {}", x.fired, all.salary);
    let price = your_deal::price::Price::of(&w, e, r);
    let less = your_deal::Package { buyout: 0.9, ..all.clone() };
    assert!(price.cost(&all) - price.cost(&less) < 0.02 * all.salary);
    let said = market::accept(&mut w, 0).unwrap();
    assert!(said.contains("By law"), "{said}");
    let me = market::me(&w).unwrap();
    assert_eq!(w.programs[mine].head_coach, Some(me));
    let d = after.add(-1);
    w.today = d;
    market::morning(&mut w, d);
    assert_eq!(w.programs[mine].head_coach, Some(me), "the bowl is yours");
    w.today = after;
    market::morning(&mut w, after);
    assert_eq!(w.programs[q].head_coach, Some(me));
}

/// The House's amendment: one year's pay at most, both ways, on deals
/// signed since, at schools that take in over $80M.
#[test]
fn a_new_deals_buyout_stops_at_a_years_pay() {
    let mut w = seat("scholarship");
    let season = w.dates.season;
    let rich = |w: &World, p: usize| staff::program_earned(w, p) > 80.0e6;
    let pick = |w: &World, big: bool| {
        (0..w.programs.len())
            .find(|&p| {
                let g = &w.programs[p];
                g.division == Division::FBS && !ncaa::opted_out(g) && rich(w, p) == big && g.head_coach.is_some()
            })
            .expect("a rich and a smaller department")
    };
    let (big, small) = (pick(&w, true), pick(&w, false));
    let k = Contract { through: season + 5, salary: 5.0e6, buyout_share: 0.9, exit_share: 0.5, offset: true };
    let heads = [big, small].map(|p| w.programs[p].head_coach.unwrap());
    for c in heads {
        deals::write(&mut w, c, k);
    }
    let owed = heads.map(|c| deals::owed(&w, c));
    let exit = heads.map(|c| deals::exit_owed(&w, c, Role::HeadCoach));
    assert!(owed[0] > 20.0e6 && exit[0] > 10.0e6);
    sign(&mut w);
    sports_act::day(&mut w);
    assert_eq!(heads.map(|c| deals::owed(&w, c)), owed, "deals from before the law stand");
    assert_eq!(heads.map(|c| deals::exit_owed(&w, c, Role::HeadCoach)), exit);
    // A raise on the same deal doesn't make it new; more years do.
    deals::write(&mut w, heads[0], Contract { salary: 5.5e6, ..k });
    assert!(deals::owed(&w, heads[0]) > owed[0]);
    for c in heads {
        deals::write(&mut w, c, Contract { through: season + 6, ..k });
    }
    assert_eq!(deals::owed(&w, heads[0]), 5.0e6);
    assert!((deals::exit_owed(&w, heads[0], Role::HeadCoach) - 5.0e6).abs() < 1.0);
    assert!(deals::owed_share(&w, heads[0]) < 0.2);
    assert!(deals::owed(&w, heads[1]) > owed[1], "a department under $80M keeps its own terms");
    // What he is paid after a firing comes to the same sum.
    let d = w.today;
    staff::leave(&mut w, heads[0], "fired");
    let s = w.finance.severance.iter().rev().find(|s| s.coach == Some(heads[0] as u32)).unwrap();
    assert!((s.yearly * d.days_to(s.until) as f64 / 365.25 - 5.0e6).abs() < 10.0);
}

/// Scholarships, an agent's cut and what tells you the law is here.
#[test]
fn aid_is_kept_everywhere_and_agents_take_less() {
    let (mut w, _, i) = junior();
    let d2 = w.programs.iter().position(|p| p.division == Division::D2).unwrap();
    let d3 = w.programs.iter().position(|p| p.division == Division::D3).unwrap();
    assert!(!sports_act::aid_kept(&w, d2));
    let p = &mut w.people[i];
    (p.nil_income, p.brand) = (500_000.0, 200_000.0);
    let nil = |w: &World| early_entry::facts(w, &w.people[i], 3.0, w.year + 1).nil;
    let before = nil(&w);
    assert!(sports_act::rules(&w).is_empty());
    sign(&mut w);
    assert!(sports_act::aid_kept(&w, d2) && !sports_act::aid_kept(&w, d3), "Division III gives none");
    let ratio = nil(&w) / before;
    assert!(ratio > 1.02 && ratio < 1.1, "a little more to stay for: {ratio}");
    assert_eq!(sports_act::rules(&w).len(), 6);
    sports_act::day(&mut w);
    let told = w.calendar.events.get(&w.today).is_some_and(|v| v.iter().any(|e| e.text.contains("college sports law")));
    assert!(told, "your inbox has it");
}
