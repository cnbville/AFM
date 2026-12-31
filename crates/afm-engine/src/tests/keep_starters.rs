//! A club keeps the starter nobody else can replace
//! (`docs/trials/good-quarterbacks-kept.md`): it reads its own man by what it
//! would be left with without him, writes his deal with a low first year when
//! room is short, and weighs a release by what it saves. The same at every
//! position, for AI clubs and for your staff.

use super::front_office::nfl_world;
use crate::league::Member;
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::pro::{self, DeadWhy, Status, cap_room, market, market::Ideal, money};

/// Your best man at `pos`, with a chart of his club that holds only him and
/// men of the ratings in `behind`.
fn starter(w: &mut World, t: usize, pos: Position, behind: &[f64]) -> usize {
    w.today = w.dates.tag_window_open;
    let i = *w.clubs[t]
        .roster
        .iter()
        .filter(|&&i| w.people[i].player.position == pos && w.people[i].pro.as_ref().unwrap().status == Status::Roster)
        .max_by(|&&a, &&b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()).then(b.cmp(&a)))
        .expect("a man at the position");
    let mut him = Member::background(w.people[i].player.overall(), 27);
    him.id = Some(i as u32);
    let mut chart = vec![him];
    chart.extend(behind.iter().map(|&r| Member::background(r, 26)));
    w.nfl[t].depth[pos.index()] = chart;
    i
}

#[test]
fn a_club_reads_its_own_man_by_the_hole_he_would_leave() {
    let (mut w, t) = nfl_world();
    let i = starter(&mut w, t, Position::QB, &[62.0]);
    let (need, alone) = market::hole_without(&w, t, i, 88.0).expect("he is on its chart");
    assert!(need > 2.9 && alone > 0.9, "nobody behind him: need {need:.2}, share {alone:.2}");
    let (_, walk) = market::worth(&w, t, i);

    let i = starter(&mut w, t, Position::QB, &[88.0]);
    let (_, covered) = market::hole_without(&w, t, i, 88.0).unwrap();
    assert!(covered < 0.01, "a man as good behind him: {covered:.2}");
    let (_, spare) = market::worth(&w, t, i);
    assert!(walk > spare, "his club pays more for the only one it has: {walk:.0} against {spare:.0}");

    let other = (0..w.nfl.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    assert!(market::hole_without(&w, other, i, 88.0).is_none(), "another club reads him as it did");
}

#[test]
fn two_jobs_count_the_man_who_fills_the_second() {
    let (mut w, t) = nfl_world();
    let i = starter(&mut w, t, Position::OT, &[86.0, 60.0]);
    let (_, one_of_two) = market::hole_without(&w, t, i, 86.0).unwrap();
    assert!(one_of_two > 0.9, "only a backup would take his job: {one_of_two:.2}");
    let i = starter(&mut w, t, Position::OT, &[86.0, 86.0]);
    let (_, spare) = market::hole_without(&w, t, i, 86.0).unwrap();
    assert!(spare < 0.01, "a third good tackle is there: {spare:.2}");
    // One of the two jobs is empty even with him: he still fills one.
    let i = starter(&mut w, t, Position::OT, &[]);
    assert_eq!(market::hole_without(&w, t, i, 86.0).unwrap().1, 1.0);
}

#[test]
fn a_low_first_year_moves_the_money_and_keeps_the_deal() {
    let (mut w, t) = nfl_world();
    let i = starter(&mut w, t, Position::QB, &[62.0]);
    let year = w.year;
    let plain = market::Offer {
        team: t,
        apy: money::price_cap(year) * 0.12,
        years: 4,
        gtd: 0.45,
        start: true,
        help: 0.0,
        front: false,
        low: false,
    };
    let low = market::Offer { low: true, ..plain };
    let total = |o: &market::Offer| -> f64 {
        let k = money::build(t, money::Kind::Veteran, year, &market::terms_for(&w, i, o, year));
        k.years.iter().map(|y| y.cap_hit()).sum()
    };
    let (usual, least) = (market::first_hit(&w, i, &plain, year), market::first_hit(&w, i, &low, year));
    assert!(usual < 0.5 * plain.apy, "a long deal counts under half its yearly average in year one: {usual:.0}");
    assert!(least < 0.95 * usual, "and less with the salary at the minimum: {least:.0} against {usual:.0}");
    assert!((total(&low) / total(&plain) - 1.0).abs() < 0.01, "and the deal pays the same");
}

/// A man whose release saves less than he is worth stays, however big his
/// hit: the dead money is spent either way.
#[test]
fn a_release_is_weighed_by_what_it_saves() {
    let (mut w, t) = nfl_world();
    let i = starter(&mut w, t, Position::QB, &[62.0]);
    w.today = w.dates.league_year.date.add(3);
    let (year, d) = (w.year, w.today);
    let (_, walk) = market::worth(&w, t, i);
    let mut deal = |pay: f64, bonus: f64| {
        let mut terms = money::Terms::flat(4, pay);
        terms.bonus_share = bonus;
        w.people[i].pro.as_mut().unwrap().contract = Some(money::build(t, money::Kind::Veteran, year - 1, &terms));
        let k = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap();
        let hit = k.cap_hit(year);
        (hit, hit - k.dead_if_cut(year, d, false).0)
    };
    // His hit is over his worth, but most of it stays on the books.
    let (hit, save) = deal(walk * 1.1, 0.5);
    assert!(hit > walk && save < walk * 0.8, "hit {hit:.0}, saves {save:.0}, worth {walk:.0}");
    assert!(!market::no_taker(&mut w, t, i, d), "he stays");
}

/// A club over the cap whose GM never restructures borrows all the same
/// before it lets go of the starter it can't replace.
#[test]
fn a_club_borrows_before_it_loses_a_man_worth_his_deal() {
    let (mut w, t) = nfl_world();
    let i = starter(&mut w, t, Position::QB, &[62.0]);
    let (year, d) = (w.year, w.today);
    w.clubs[t].office.gm.restructures = 0.0;
    // Nobody else's deal has room in it, and next year's books are nearly
    // full, so only his own deal can bring the club under.
    for j in w.clubs[t].roster.clone() {
        let c = w.people[j].pro.as_mut().unwrap();
        let least = money::minimum(year, c.credited);
        c.contract = Some(money::build(t, money::Kind::Minimum, year - 1, &money::Terms::flat(2, least)));
    }
    // A fair deal, and last year's leftover room gone, so the club stands 2%
    // of the cap over it.
    let cap = money::price_cap(year);
    let (_, walk) = market::worth(&w, t, i);
    let deal = money::build(t, money::Kind::Veteran, year - 1, &money::Terms::flat(4, walk * 0.6));
    w.people[i].pro.as_mut().unwrap().contract = Some(deal);
    w.clubs[t].carryover -= cap_room(&w, t, year) + cap * 0.02;
    assert!(cap_room(&w, t, year) < 0.0, "over the cap");
    let full = cap_room(&w, t, year + 1) - cap * 0.12;
    w.clubs[t].add_dead(year + 1, full, 0, DeadWhy::CapCut);
    market::clear_room(&mut w, t, d, true, 0.0, true, None);
    let c = w.people[i].pro.as_ref().unwrap();
    assert_eq!(
        c.team,
        Some(t),
        "he stays, worth {:.1}% of the cap: {:?}",
        walk / cap * 100.0,
        w.people[i].notes.last()
    );
    assert!(cap_room(&w, t, year) >= 0.0, "and the club is under");
}

/// A star passer of 31 to 34 is his club's franchise quarterback like a
/// younger one, and a club with a top-eight pick is only as far without a
/// quarterback as its need says.
#[test]
fn a_club_with_a_good_passer_is_not_without_a_quarterback() {
    use crate::career::{FRANCHISE_NEED, need_planned};
    let mut club = crate::league::make_league(&mut crate::rng::Rng::new("good-passer")).remove(0);
    let mut need = |rating: f64, age: u32| {
        club.depth[Position::QB.index()] = vec![Member::background(rating, age), Member::background(64.0, 25)];
        need_planned(&club, Position::QB, 81.0, 0)
    };
    assert_eq!(need(92.0, 28), FRANCHISE_NEED);
    assert_eq!(need(92.0, 32), FRANCHISE_NEED);
    assert!(need(92.0, 36) > FRANCHISE_NEED, "from 35 his years are a need");
    let at = |pick: u32, need: f64| crate::world::draft_scale::worth(Position::QB, 86.0, 1, pick, need, 1.0).position;
    assert!((at(1, 0.0) - at(20, 0.0)).abs() < 1e-9, "a club happy with its man pays no more at the top");
    assert!(at(1, 1.0) > 1.2 * at(20, 1.0), "one that isn't takes the best one");
}

/// A club reads the passer it has by how he has played as well as his
/// rating: one who has just led the league is no job to fill, and one good
/// month tells little.
#[test]
fn a_club_drafts_by_how_its_passer_has_played() {
    use crate::world::pro::passers;
    let (mut w, t) = nfl_world();
    let usual = {
        let mut v: Vec<f64> = w.nfl.iter().filter_map(|c| c.weakest_starter(Position::QB)).map(|x| x.0).collect();
        v.sort_by(f64::same_cmp);
        v[v.len() / 2]
    };
    let i = starter(&mut w, t, Position::QB, &[60.0]);
    let him = &mut w.nfl[t].depth[Position::QB.index()][0];
    (him.rating, him.age) = (usual - 2.5, 27);
    // The rest of the league played to nothing over a dropback last season.
    let last = w.year - 1;
    for p in w.people.iter_mut().filter(|p| p.player.position == Position::QB) {
        if let Some(pro) = p.pro.as_mut() {
            let mut s = crate::world::pro::ProSeason { year: last, ..Default::default() };
            s.stats.dropbacks = 500;
            pro.seasons = vec![s];
        }
    }
    let mut need = |dropbacks: u32, epa: f64| {
        let pro = w.people[i].pro.as_mut().unwrap();
        pro.seasons.clear();
        let mut s = crate::world::pro::ProSeason { year: last, ..Default::default() };
        s.stats.dropbacks = dropbacks as _;
        s.stats.pass_epa = epa as _;
        pro.seasons.push(s);
        passers::needs(&w)[t].unwrap()
    };
    let unseen = need(0, 0.0);
    let star = need(600, 150.0);
    let month = need(60, 15.0);
    let poor = need(600, -90.0);
    assert!(star < 0.0 && unseen > 0.5, "a year at the top: {star:.2}, unseen {unseen:.2}");
    assert!(month > star + 0.5 && month < unseen, "one month: {month:.2}");
    assert!(poor > unseen, "a poor year: {poor:.2}");
}

/// A club reads next year's books before it signs a man: with them full it
/// lets another club have him, whatever room it has this year.
#[test]
fn a_club_signs_no_long_deal_next_years_books_cannot_hold() {
    let (mut w, t) = nfl_world();
    w.today = w.dates.league_year.date.add(1);
    let year = w.year;
    let o = (0..w.nfl.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    let i = starter(&mut w, t, Position::OT, &[62.0]);
    w.today = w.dates.league_year.date.add(1);
    w.nfl[o].depth[Position::OT.index()] = vec![Member::background(60.0, 27)];
    w.clubs[o].office.gm.restructures = 0.0;
    w.clubs[o].carryover += money::price_cap(year);
    let ideal = market::ideal(&w, i, w.today);
    assert!(ideal.years >= 2, "a long deal is what he wants");
    let ask = |w: &World| market::make_offer(w, o, i, &ideal, 60, 0.0, year);
    let free = ask(&w).expect("it has a hole and the room");
    let left = cap_room(&w, o, year + 1);
    w.clubs[o].add_dead(year + 1, left, 0, DeadWhy::CapCut);
    let full = ask(&w);
    assert!(full.is_none_or(|x| x.years < 2), "next year is full: {:?} after {:?}", full, free);
    // A deal for this season alone takes nothing of next year's.
    let one = Ideal { years: 1, ..ideal };
    let rent = market::make_offer(&w, o, i, &one, 60, 0.0, year).expect("it can still rent him");
    assert_eq!(rent.years, 1);
}

/// The man in the middle of the league's starters at each position costs what
/// one there really earns, not what an edge rusher at the same rank does; and
/// a Gen 2 career keeps the curve it had.
#[test]
fn a_lower_starter_costs_what_one_at_his_position_earns() {
    let (mut w, _) = nfl_world();
    let year = w.year;
    // The grade of a man at the middle starting place (`market_grade`).
    let middle = 66.0 + 24.0 * 0.36f64.same_powf(1.0 / 1.6);
    let of_top =
        |w: &World, pos: Position, grade: f64| market::going_share(w, year, pos, grade) / market::top5(w, year, pos);
    for (pos, real) in [(Position::WR, 0.13), (Position::IOL, 0.18), (Position::S, 0.20), (Position::TE, 0.47)] {
        let now = of_top(&w, pos, middle);
        assert!((now - real).abs() < 0.01, "{pos}: {now:.2} of the top five, real {real}");
        // Never less for a better man, and the top as it was.
        let steps: Vec<f64> = (60..100).map(|g| of_top(&w, pos, g as f64)).collect();
        assert!(steps.windows(2).all(|x| x[1] >= x[0]), "{pos}: {steps:.2?}");
        assert!((of_top(&w, pos, 90.0) - 1.0).abs() < 1e-9);
    }
    w.career.as_mut().unwrap().open_development = true;
    let old = of_top(&w, Position::WR, middle);
    assert!((old - 0.36).abs() < 0.03, "a Gen 2 career: {old:.2}");
}

/// While only the 51 biggest hits count, a man who comes in among them pushes
/// the 51st off the count, and a deal costs the room that much less.
#[test]
fn an_offer_costs_the_room_it_takes_on_the_rule_of_51() {
    let (mut w, t) = nfl_world();
    let o = (0..w.nfl.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    let i = starter(&mut w, t, Position::OT, &[62.0]);
    w.today = w.dates.league_year.date.add(1);
    let year = w.year;
    let hit = money::price_cap(year) * 0.02;
    let off = market::pushed_off(&w, o, i, hit, year);
    let taken = pro::payroll_after(&w, o, year, &[], &[hit]) - pro::payroll(&w, o, year);
    assert!((hit - off - taken).abs() < 1.0, "{hit} less {off} is the {taken} the books take");
    w.career.as_mut().unwrap().open_development = true;
    assert_eq!(market::pushed_off(&w, o, i, hit, year), 0.0, "a Gen 2 career reads the whole hit");
}

/// In March, as in the summer, a club out of room restructures for a man who
/// would start: his good deal isn't put off to May.
#[test]
fn a_club_restructures_for_a_starter_in_the_first_days_of_free_agency() {
    let (mut w, t) = nfl_world();
    let o = (0..w.nfl.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    let star = starter(&mut w, o, Position::QB, &[62.0]);
    let i = starter(&mut w, t, Position::OT, &[62.0]);
    w.today = w.dates.league_year.date.add(1);
    let (year, d) = (w.year, w.today);
    let cap = money::price_cap(year);
    w.nfl[o].depth[Position::OT.index()] = vec![Member::background(72.0, 27), Member::background(60.0, 27)];
    w.clubs[o].office.gm.restructures = 0.6;
    let (_, walk) = market::worth(&w, o, star);
    let deal = money::build(o, money::Kind::Veteran, year - 1, &money::Terms::flat(4, walk * 0.6));
    w.people[star].pro.as_mut().unwrap().contract = Some(deal);
    // Next year's books are open; this year's are full.
    let next = cap_room(&w, o, year + 1);
    if next < cap * 0.5 {
        w.clubs[o].dead.clear();
    }
    w.clubs[o].carryover -= cap_room(&w, o, year) - cap * 0.02;
    let ideal = market::ideal(&w, i, d);
    let offer = market::make_offer(&w, o, i, &ideal, 60, 0.0, year).expect("a club with a hole finds the room");
    let hit = market::first_hit(&w, i, &offer, year);
    assert!(hit > cap_room(&w, o, year), "more than it has: {:.1}% of the cap", hit / cap * 100.0);
    pro::release_with(&mut w, i, d, "a test", false, false, DeadWhy::Released);
    pro::late::close(&mut w, i, &offer, d, "a test");
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(o));
    assert!(cap_room(&w, o, year) >= 0.0, "and it is under the cap the same day");
    // Your own club's restructures are yours to make.
    assert!(!pro::late::stretches(&w, t, year));
}

/// The desk's table shows the deal as it will be signed: this year's salary
/// turned into bonus, the bonus counted from today, and the room it needs
/// read in this league year.
#[test]
fn your_extension_is_read_in_the_year_you_sign_it() {
    use crate::world::front_office::nfl::{self, Proposal, TalkKind};
    let (mut w, t) = nfl_world();
    let i = starter(&mut w, t, Position::QB, &[62.0]);
    w.today = w.dates.june_1;
    let year = w.year;
    let cap = money::price_cap(year);
    let old = money::build(t, money::Kind::Veteran, year, &money::Terms::flat(1, 0.05 * cap));
    w.people[i].pro.as_mut().unwrap().contract = Some(old);
    let p = Proposal {
        years: 4,
        apy: 0.08 * cap,
        gtd: 0.5,
        bonus: 0.2,
        void_years: 0,
        incentives: 0.0,
        no_trade: false,
        start: false,
        ramp: 0.06,
        low_first: true,
        option_bonus: false,
    };
    let k = nfl::as_signed(&w, t, i, &p, TalkKind::Extension);
    let now = k.year(year).unwrap();
    let turned = 0.05 * cap - money::minimum(year, 7);
    assert!((now.base - money::minimum(year, 7)).abs() < 1.0);
    assert!((now.bonus_paid - turned - p.total() * p.bonus).abs() < 1.0);
    assert!((now.proration - now.bonus_paid / 5.0).abs() < 1.0);
    assert!((k.apy() - p.apy).abs() < 1.0 && k.last_year() == year + 4);
    let (hit, _) = nfl::year_one(&w, t, i, &p, TalkKind::Extension).expect("a capped year");
    assert_eq!(hit, now.cap_hit());
    // Without it his salary stays and only the new bonus is spread.
    let k = nfl::as_signed(&w, t, i, &Proposal { low_first: false, ..p }, TalkKind::Extension);
    assert!((k.cap_hit(year) - 0.05 * cap - p.total() * p.bonus / 5.0).abs() < 1.0);
}
