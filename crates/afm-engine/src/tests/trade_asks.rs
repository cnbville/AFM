//! NFL trade requests (`pro::asks`): what makes a man ask, what his club
//! says, what the league knows, how a request ends, and your own answer.

use super::legacy::seat;
use crate::calendar::Weekday;
use crate::player::Trait;
use crate::world::World;
use crate::world::front_office::{deals, index_of};
use crate::world::pro::asks::{self, Ask, Reason, Said};
use crate::world::pro::money::Kind;
use crate::world::pro::trades::Window;
use crate::world::pro::{ProCareer, ProSeason, bargain};

/// A new world's NFL at the first Tuesday two weeks into the league year,
/// every man with a season behind him at his club and no deal signed this
/// year.
fn world() -> World {
    let mut w = seat("nfl");
    let mut d = w.dates.league_year.date.add(14);
    while d.weekday() != Weekday::Tue {
        d = d.add(1);
    }
    w.today = d;
    let year = w.year;
    for p in w.people.iter_mut() {
        let Some(c) = p.pro.as_mut() else { continue };
        let team = c.team;
        c.seasons.push(ProSeason { year: year - 1, team, games: 17, starts: 17, ..Default::default() });
        if let Some(k) = c.contract.as_mut() {
            k.signed = k.signed.min(year - 1);
        }
    }
    w
}

fn mine(w: &World) -> usize {
    w.seat.and_then(|s| s.nfl_team).unwrap()
}

fn other(w: &World) -> usize {
    let me = mine(w);
    crate::world::franchise::active_teams_in(w, w.year).into_iter().find(|&t| t != me).unwrap()
}

/// A starting receiver of club `t`: his spot has a line behind it.
fn starter(w: &World, t: usize) -> usize {
    w.clubs[t].depth[crate::positions::Position::WR.index()][0]
}

/// Puts a request of his on file, as he'd have made it today.
fn asked(w: &mut World, i: usize, why: Reason) {
    let d = w.today;
    asks::open(w, i, d, why, false);
}

fn ask(w: &World, i: usize) -> Option<Ask> {
    w.people[i].pro.as_ref().and_then(|c| c.open_ask())
}

#[test]
fn each_reason_reads_what_the_world_keeps_and_his_mood_weighs_on_it() {
    let mut w = world();
    let t = other(&w);
    let i = starter(&w, t);
    let pos = w.people[i].player.position;
    let read = |w: &World| asks::case(w, t, i, &asks::club_read(w, t));
    // A calm man with the job he expects has no case for a bigger role.
    w.people[i].mood = 0.0;
    w.people[i].trust = 0.8;
    w.people[i].pro.as_mut().unwrap().trust = 0.8;
    let calm = read(&w);
    assert_eq!(calm.strengths[Reason::Role as usize], 0.0, "{calm:?}");
    assert_eq!(calm.strengths[Reason::Coach as usize], 0.0, "{calm:?}");
    // Benched: the last man at his spot.
    w.clubs[t].depth[pos.index()].retain(|&j| j != i);
    w.clubs[t].depth[pos.index()].push(i);
    let benched = read(&w);
    assert!(benched.strengths[Reason::Role as usize] > 0.3, "{benched:?}");
    assert!(benched.push > calm.push);
    // Hurt, the bench is no slight.
    w.people[i].pro.as_mut().unwrap().out_weeks = 4;
    assert_eq!(read(&w).strengths[Reason::Role as usize], 0.0);
    w.people[i].pro.as_mut().unwrap().out_weeks = 0;
    // The same case in a bad mood pushes harder, in a loyal man less.
    w.people[i].mood = -0.8;
    let low = read(&w);
    assert!(low.push > benched.push);
    assert_eq!(low.strengths, benched.strengths, "his mood weighs, it isn't a reason of its own");
    w.people[i].player.personality.traits.set(Trait::Loyalty, 20.0);
    assert!(read(&w).push < low.push);
    // No trust left in the head coach, though the club still has his.
    w.people[i].trust = 0.05;
    let lost = read(&w);
    assert_eq!(lost.strengths[Reason::Coach as usize], 1.0, "{lost:?}");
}

#[test]
fn a_man_with_a_case_asks_and_a_quiet_ask_costs_no_price() {
    let mut w = world();
    let t = other(&w);
    let i = starter(&w, t);
    let pos = w.people[i].player.position;
    w.clubs[t].depth[pos.index()].retain(|&j| j != i);
    w.clubs[t].depth[pos.index()].push(i);
    let p = &mut w.people[i];
    p.mood = -1.0;
    p.trust = 0.05;
    p.pro.as_mut().unwrap().trust = 0.1;
    p.player.personality.traits.set(Trait::Loyalty, 1.0);
    // He asks within the spring, once.
    let mut n = 0;
    while ask(&w, i).is_none() && n < 60 {
        let d = w.today;
        asks::week(&mut w, d);
        n += 1;
        w.today = w.today.add(1);
    }
    let a = ask(&w, i).expect("he asks out");
    assert_eq!(a.said, Said::Waiting);
    // Kept between him and the club, it takes nothing off his price; once
    // the league knows, it does (TF9).
    let c = w.people[i].pro.as_mut().unwrap();
    c.ask.as_mut().unwrap().public = false;
    let quiet = bargain::reservation(&w, t, i);
    assert!(!bargain::leverage(&w, t, i).1.contains(&"He asked to be traded"));
    w.people[i].pro.as_mut().unwrap().ask.as_mut().unwrap().public = true;
    assert!(bargain::leverage(&w, t, i).1.contains(&"He asked to be traded"));
    let loud = bargain::reservation(&w, t, i);
    assert!(quiet <= 0.0 || loud < quiet, "{quiet} -> {loud}");
}

#[test]
fn clubs_answer_and_an_agent_with_permission_finds_the_trade() {
    let mut w = world();
    // Every AI club's best receiver wants a bigger role.
    let me = mine(&w);
    let men: Vec<usize> = crate::world::franchise::active_teams_in(&w, w.year)
        .into_iter()
        .filter(|&t| t != me)
        .map(|t| starter(&w, t))
        .collect();
    let day = w.today;
    for &i in &men {
        asked(&mut w, i, Reason::Role);
    }
    assert!(men.iter().all(|&i| !w.people[i].pro.as_ref().unwrap().may_go()), "nobody shops him before the answer");
    w.today = day.add(7);
    asks::week(&mut w, day.add(7));
    // Every club has answered, or he let it go himself.
    assert!(men.iter().all(|&i| ask(&w, i).is_none_or(|a| a.said != Said::Waiting)));
    // With permission, his agent calls every club until a trade is made.
    for &i in &men {
        if ask(&w, i).is_none() {
            asked(&mut w, i, Reason::Role);
        }
        w.people[i].pro.as_mut().unwrap().ask.as_mut().unwrap().said = Said::Seek;
    }
    let homes: Vec<Option<usize>> = men.iter().map(|&i| w.people[i].pro.as_ref().unwrap().team).collect();
    for k in 0..6 {
        let d = day.add(14 + 7 * k);
        w.today = d;
        asks::shop(&mut w, d, Window::Offseason);
    }
    let moved: Vec<usize> =
        (0..men.len()).filter(|&k| w.people[men[k]].pro.as_ref().unwrap().team != homes[k]).collect();
    assert!(!moved.is_empty(), "no trade in six weeks of calls for {} men", men.len());
    for k in moved {
        let c = w.people[men[k]].pro.as_ref().unwrap();
        assert!(!c.wants_out && c.ask.is_none(), "his new club starts clean");
    }
    assert!(w.market.year_mut(w.year).asks_traded > 0);
}

#[test]
fn your_own_player_waits_for_your_word() {
    let mut w = world();
    let t = mine(&w);
    let i = starter(&w, t);
    let id = w.people[i].player.id;
    assert!(asks::answer(&mut w, id, true).is_err(), "he hasn't asked");
    asked(&mut w, i, Reason::Losing);
    let comes = |w: &World| {
        crate::world::folk::persona::coming::comes(w)
            .into_iter()
            .find(|a| a.about == id && a.why == crate::world::folk::persona::coming::Come::TradeRequest)
    };
    let a = comes(&w).expect("he comes to you");
    assert!(a.urgent && a.words.contains("win"), "he says why: {}", a.words);
    // The talk's words know it too: a new contract isn't what he's after.
    let promise = |w: &World| {
        let sheet = crate::world::folk::claims::player(w, i);
        let p = sheet.points.iter().find(|p| p.kind.key() == "wants_out").expect("on his mind").clone();
        crate::world::folk::talk_points::moves(w, i, &p).iter().any(|o| o.m == crate::world::folk::talks::Move::Promise)
    };
    assert!(!promise(&w));
    w.people[i].pro.as_mut().unwrap().ask.as_mut().unwrap().why = Reason::Pay;
    assert!(promise(&w));
    w.people[i].pro.as_mut().unwrap().ask.as_mut().unwrap().why = Reason::Losing;
    // Nobody answers for you, and he can't be called on before you do.
    let day = w.today;
    asks::week(&mut w, day.add(7));
    assert_eq!(ask(&w, i).map(|a| a.said), Some(Said::Waiting));
    // Let his agent look: the price falls, he may go, and he has his answer.
    let before = w.people[i].pro.as_ref().unwrap().trust;
    asks::answer(&mut w, id, true).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(c.may_go() && c.shopped() && c.trust >= before);
    assert!(comes(&w).is_none());
    assert!(asks::answer(&mut w, id, true).is_err());
    // A change of mind costs his trust in the club.
    let before = w.people[i].pro.as_ref().unwrap().trust;
    asks::answer(&mut w, id, false).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(!c.may_go() && c.trust < before);
    // A month on he comes back if he still wants out.
    assert!(comes(&w).is_none());
    w.today = day.add(31);
    assert!(comes(&w).is_some());
    // Moved to another club, nothing is left to ask.
    let to = other(&w);
    deals::move_player(&mut w, i, t, to, day.add(31), false);
    assert!(ask(&w, i).is_none() && !w.people[i].pro.as_ref().unwrap().wants_out);
}

#[test]
fn two_weeks_of_silence_are_a_no() {
    let mut w = world();
    let t = mine(&w);
    let i = starter(&w, t);
    let id = w.people[i].player.id;
    // Nothing fades: he has every reason to go.
    w.people[i].mood = -1.0;
    w.people[i].trust = 0.0;
    w.people[i].pro.as_mut().unwrap().trust = 0.0;
    asked(&mut w, i, Reason::Coach);
    let day = w.today;
    asks::week(&mut w, day.add(14));
    assert_eq!(ask(&w, i).map(|a| a.said), Some(Said::No));
    assert_eq!(index_of(&w, id), Some(i));
}

#[test]
fn an_old_file_reads_and_a_new_one_keeps_the_ask() {
    let mut w = world();
    let i = starter(&w, other(&w));
    let mut old = serde_json::to_value(w.people[i].pro.as_ref().unwrap()).unwrap();
    assert!(old.get("ask").is_none(), "nothing written for a man who never asked");
    old["wants_out"] = true.into();
    let c: ProCareer = serde_json::from_value(old).unwrap();
    // A request from before the reasons were kept still counts everywhere.
    assert!(c.wants_out && c.open_ask().is_none() && c.shopped() && c.may_go());
    asked(&mut w, i, Reason::Home);
    let c = w.people[i].pro.as_ref().unwrap();
    let bytes = rmp_serde::to_vec_named(c).unwrap();
    let back: ProCareer = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.ask, c.ask);
}

#[test]
fn a_man_who_signed_this_year_does_not_ask_and_a_tagged_man_can() {
    // As in every trade, a deal signed this league year can't be moved, so
    // asking out of it would lead nowhere; a tag isn't his choice.
    for (kind, asks_out) in [(Kind::Veteran, false), (Kind::Franchise, true)] {
        let mut w = world();
        let t = other(&w);
        let i = starter(&w, t);
        let pos = w.people[i].player.position;
        w.clubs[t].depth[pos.index()].retain(|&j| j != i);
        w.clubs[t].depth[pos.index()].push(i);
        let year = w.year;
        let p = &mut w.people[i];
        p.mood = -1.0;
        p.trust = 0.05;
        p.player.personality.traits.set(Trait::Loyalty, 1.0);
        let c = p.pro.as_mut().unwrap();
        c.trust = 0.1;
        let k = c.contract.as_mut().unwrap();
        (k.signed, k.kind) = (year, kind);
        for _ in 0..60 {
            let d = w.today;
            asks::week(&mut w, d);
            w.today = w.today.add(1);
        }
        assert_eq!(ask(&w, i).is_some(), asks_out, "{kind:?}");
    }
}

#[test]
fn a_deal_no_club_wants_ends_in_his_release() {
    let mut w = world();
    let t = other(&w);
    let i = starter(&w, t);
    let (year, day) = (w.year, w.today);
    w.clubs[t].office.owner.pet = None;
    // Paid half a cap a year, far past what the best receiver in the league is
    // worth to any club, with nothing left guaranteed.
    let cap = w.rules.salary_cap.unwrap();
    let k = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
    for y in k.years.iter_mut().filter(|y| y.year >= year) {
        (y.base, y.guaranteed, y.injury, y.proration) = (0.5 * cap, 0.0, 0.0, 0.0);
    }
    assert!(k.last_year() >= year);
    let team = |w: &World| w.people[i].pro.as_ref().unwrap().team;
    // Every reason to go stays, so he doesn't take it back.
    w.people[i].mood = -1.0;
    w.people[i].trust = 0.0;
    asked(&mut w, i, Reason::Coach);
    w.people[i].pro.as_mut().unwrap().ask.as_mut().unwrap().said = Said::Seek;
    assert!(asks::calls(&w, day, t, i).best.is_none(), "no club takes that deal");
    w.today = day.add(7);
    asks::week(&mut w, day.add(7));
    assert_eq!(team(&w), Some(t), "his agent gets his weeks first");
    w.today = day.add(28);
    asks::week(&mut w, day.add(28));
    assert_eq!(team(&w), None, "released");
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(!c.wants_out && c.ask.is_none());
    assert_eq!(w.market.year_mut(year).asks_released, 1);
}
