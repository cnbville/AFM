//! A pay cut a man agrees to in a talk is on his deal (2026-12-30): what he
//! makes and what the cap counts come down, checks he has stay his, and he
//! says no when his money is safe. A yes used to change nothing.

use super::persona_negotiate::nfl_world;
use crate::calendar::Date;
use crate::world::World;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::ear::{Act, Turn};
use crate::world::folk::persona::negotiate::{self, BACK, Facet, PASS, SIGN, contract, pay_cut as talk};
use crate::world::folk::persona::terms::{DealKind, Give, Offer, Request, Weighed};
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::pro::pay_cut::{self, Answer, Cut, No};
use crate::world::pro::{Status, market, money, pay};

/// A veteran on your 53 on the last year of a deal nobody else would match,
/// $10M of salary with nothing guaranteed, in March; with an agent when
/// `agent`.
fn overpaid(agent: bool, gtd: f64) -> (World, usize, usize) {
    let (mut w, t) = nfl_world();
    w.today = Date::ymd(w.year, 3, 25);
    let i = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
        .filter(|&i| contract::has_agent(&w, i) == agent)
        .min_by(|&a, &b| {
            let m = |i| crate::world::front_office::nfl::market_read(&w, i).0;
            crate::same::Same::same_cmp(&m(a), &m(b))
        })
        .expect("a man on the 53");
    let year = w.year;
    let c = w.people[i].pro.as_mut().unwrap();
    (c.credited, c.accrued) = (8, 8);
    let mut k = money::build(t, money::Kind::Veteran, year - 1, &money::Terms::flat(2, 10.0e6));
    for y in &mut k.years {
        y.guaranteed = y.base * gtd;
    }
    k.paid = Default::default();
    c.contract = Some(k);
    c.season_mut(year);
    (w, t, i)
}

fn deal(w: &World, i: usize) -> &money::Contract {
    w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap()
}

#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0, "{a:.2} is not {b:.2}");
}

#[test]
fn a_man_nobody_would_match_takes_less_and_his_deal_says_so() {
    let (mut w, t, i) = overpaid(true, 0.0);
    let year = w.year;
    let r = pay_cut::read(&w, i, 0.0).unwrap();
    near(r.now, 10.0e6);
    assert!(r.no.is_none(), "{r:?}");
    assert!(r.lowest < 7.0e6 && r.named > r.lowest && r.named < r.now, "{r:?}");
    // With no number he names his, and it is a yes said back to him.
    let Answer::Names(x, sure) = pay_cut::answer(&w, i, &Cut::default(), 0.0) else { panic!() };
    let cut = Cut { pay: Some(x), guaranteed: sure, ..Cut::default() };
    assert_eq!(pay_cut::answer(&w, i, &cut, 0.0), Answer::Yes);
    // A number that insults him, and one that is no cut.
    let low = Cut { pay: Some(r.floor), ..Cut::default() };
    assert!(matches!(pay_cut::answer(&w, i, &low, 0.0), Answer::Lowball | Answer::Names(..)));
    let up = Cut { pay: Some(11.0e6), ..Cut::default() };
    assert!(matches!(pay_cut::answer(&w, i, &up, 0.0), Answer::Cant(_)));
    // Written: his pay, his cap number, and what is made sure.
    let hit = deal(&w, i).cap_hit(year);
    let room = crate::world::pro::payroll(&w, t, year);
    let saved = pay_cut::apply(&mut w, i, &cut).unwrap();
    near(deal(&w, i).year(year).unwrap().pay(), x);
    near(saved, 10.0e6 - x);
    near(deal(&w, i).cap_hit(year), hit - saved);
    near(crate::world::pro::payroll(&w, t, year), room - saved);
    near(deal(&w, i).guaranteed_in(year, w.today), sure);
    assert!(w.people[i].notes.iter().any(|n| n.starts_with("Took a pay cut at")), "his page says so");
}

#[test]
fn money_he_can_earn_back_counts_toward_his_number() {
    let (mut w, _, i) = overpaid(true, 0.0);
    let r = pay_cut::read(&w, i, 0.0).unwrap();
    // Under his number, made whole by incentives at half their worth.
    let pay = r.lowest - 0.5e6;
    let bare = Cut { pay: Some(pay), guaranteed: pay, ..Cut::default() };
    assert_ne!(pay_cut::answer(&w, i, &bare, 0.0), Answer::Yes);
    let back = Cut { incentives: 1.2e6, ..bare };
    assert_eq!(pay_cut::answer(&w, i, &back, 0.0), Answer::Yes);
    pay_cut::apply(&mut w, i, &back).unwrap();
    let k = deal(&w, i);
    let clauses: f64 = k.clauses.iter().filter(|c| c.year == w.year).map(|c| c.pays).sum();
    near(k.year(w.year).unwrap().nltbe + clauses, 1.2e6);
}

#[test]
fn guaranteed_money_is_not_given_back() {
    let (w, _, i) = overpaid(true, 1.0);
    let Answer::No(no) = pay_cut::answer(&w, i, &Cut::default(), 0.0) else { panic!() };
    assert!(matches!(no, No::Guaranteed(_)), "{no:?}");
}

#[test]
fn checks_he_has_stay_his() {
    let (mut w, _, i) = overpaid(true, 0.0);
    let year = w.year;
    w.today = w.dates.nfl_weeks[8].add(2);
    let d = w.today;
    pay::settle(&mut w, i, d);
    let r = pay_cut::read(&w, i, 0.0).unwrap();
    near(r.had, 5.0e6);
    let cut = Cut { pay: Some(r.lowest), guaranteed: r.lowest, ..Cut::default() };
    if r.no.is_none() {
        assert_eq!(pay_cut::answer(&w, i, &cut, 0.0), Answer::Yes);
    }
    let to = (r.had + r.floor) / 2.0;
    assert!(
        pay_cut::apply(&mut w, i, &Cut { pay: Some(to), ..Cut::default() }).is_err(),
        "under what he has and the minimum"
    );
    let to = 7.0e6;
    pay_cut::apply(&mut w, i, &Cut { pay: Some(to), ..Cut::default() }).unwrap();
    let end = w.dates.nfl_weeks[17].add(2);
    pay::settle(&mut w, i, end);
    near(w.people[i].pro.as_ref().unwrap().seasons.iter().find(|s| s.year == year).unwrap().pay, to);
}

/// A one-on-one with your pro.
fn meeting(w: &mut World, i: usize) -> Scene {
    let id = w.people[i].player.id;
    let mut s = Scene::new(Kind::OneOnOne, w.today, "A word");
    s.a = id as u64;
    s.who = vec![Who::Player(id)];
    let sid = scene::add(w, s);
    w.folk.scenes.iter().find(|s| s.id == sid).unwrap().clone()
}

#[test]
fn every_way_of_asking_is_one_offer_on_his_deal() {
    let (mut w, _, i) = overpaid(true, 0.0);
    let s = meeting(&mut w, i);
    let him = Them::Player(w.people[i].player.id);
    let read = |acts: Vec<Act>| {
        let v = talk::read_acts(&w, &s, him, acts);
        assert_eq!(v.len(), 1, "{v:?}");
        let Act::Offer(o) = v[0].clone() else { panic!("{v:?}") };
        assert_eq!(o.kind, DealKind::PayCut);
        o
    };
    let money = |o: &Offer| o.gives.iter().find_map(|g| if let Give::Money(x) = g { Some(*x) } else { None });
    let offer = |kind, x| Act::Offer(Offer { kind, gives: vec![Give::Money(x)], ..Offer::default() });
    assert_eq!(money(&read(vec![Act::Request(Request::PayCut)])), None);
    assert_eq!(money(&read(vec![offer(DealKind::PayCut, -3.0e6)])), Some(7.0e6));
    assert_eq!(money(&read(vec![offer(DealKind::PayCut, -0.25)])), Some(7.5e6));
    assert_eq!(money(&read(vec![offer(DealKind::PayCut, 6.0)])), Some(6.0e6));
    // A "restructure" to less than he makes is a pay cut; the same with more
    // years, or a plain one, is not.
    assert_eq!(money(&read(vec![offer(DealKind::Restructure, 6.0e6)])), Some(6.0e6));
    let plain = Act::Offer(Offer { kind: DealKind::Restructure, ..Offer::default() });
    assert_eq!(talk::read_acts(&w, &s, him, vec![plain.clone()]), vec![plain]);
    // Your number said twice, as the ask and as a counter, is one offer; a
    // lower deal belongs to the cut only once a cut is the talk.
    let words = Act::Offer(Offer { words: "How about 6 million?".into(), ..Offer::default() });
    assert_eq!(money(&read(vec![offer(DealKind::PayCut, 6.0e6), words.clone()])), Some(6.0e6));
    assert_eq!(money(&read(vec![Act::Request(Request::PayCut), offer(DealKind::Contract, 6.0e6)])), Some(6.0e6));
    for a in [words, offer(DealKind::Contract, 6.0e6)] {
        assert_eq!(talk::read_acts(&w, &s, him, vec![a.clone()]), vec![a]);
    }
    // A start for it rides on the same offer.
    let role = Give::Role(crate::player::PlayingTime::Starter as u8);
    let back = Offer { gives: vec![role.clone()], back: vec![Request::PayCut], ..Offer::default() };
    let o = read(vec![Act::Offer(back), Act::Request(Request::PayCut)]);
    assert!(o.gives.contains(&role) && o.back.is_empty(), "{o:?}");
}

#[test]
fn his_agent_calls_back_with_a_number_you_can_take() {
    let (mut w, _, i) = overpaid(true, 0.0);
    let year = w.year;
    let o = Offer { kind: DealKind::PayCut, ..Offer::default() };
    let wd = contract::through_agent(&w, i, &o);
    let Weighed::Later(by) = wd else { panic!("{wd:?}") };
    let turn = Turn { weighed: vec![(o, wd)], ..Turn::default() };
    negotiate::applied(&mut w, Facet::Pro { i }, 0, &turn, &[]);
    w.today = by;
    negotiate::day::day(&mut w);
    let s = w.folk.scenes.iter().find(|s| s.kind == Kind::Negotiation && s.b == BACK).expect("he calls").clone();
    assert!(s.lines.iter().any(|l| l.text.contains("He'd come down to")), "{:?}", s.lines);
    assert!(s.picks.iter().any(|p| p.code == SIGN) && s.picks.iter().any(|p| p.code == PASS));
    near(deal(&w, i).year(year).unwrap().pay(), 10.0e6);
    scene::answer(&mut w, s.id, SIGN).unwrap();
    let now = deal(&w, i).year(year).unwrap().pay();
    assert!(now < 9.9e6, "his deal changed: {now}");
    assert!(w.folk.live.persona.ready.is_empty());
}

#[test]
fn a_man_you_dont_pay_has_nothing_to_cut() {
    let (mut w, t, _) = overpaid(true, 0.0);
    let o = (0..w.clubs.len()).find(|&o| o != t && !w.clubs[o].roster.is_empty()).unwrap();
    let i = w.clubs[o].roster[0];
    let s = meeting(&mut w, i);
    let him = Them::Player(w.people[i].player.id);
    let ask = vec![Act::Request(Request::PayCut)];
    assert_eq!(talk::read_acts(&w, &s, him, ask.clone()), ask, "it stays an ask, and he says no");
}

#[test]
fn what_another_club_would_pay_is_never_past_what_he_asks() {
    let (w, t) = nfl_world();
    let mut read = 0;
    for &i in &w.clubs[t].roster {
        let Some(c) = w.people[i].pro.as_ref() else { continue };
        let id = market::ideal(&w, i, w.today);
        let bids = market::agent_read(&w, i, t, &id, w.year);
        // A club's offer stops at his number, a few percent over as the
        // market climbs; before, his side heard of each club's ceiling.
        let top = (id.apy * 1.03).max(money::minimum(w.year, c.credited));
        assert!(bids <= top + 1.0, "{bids:.0} past {top:.0}");
        // His agent talks him up, no further than the least honest one.
        let said = pay_cut::quoted(&w, i, bids);
        assert!(said >= bids - 25_000.0 && said <= bids * (1.0 + pay_cut::TALK_UP) + 25_000.0, "{said:.0} {bids:.0}");
        read += 1;
    }
    assert!(read > 30, "{read}");
}
