//! Your front office (lane 10): your choices go through the market's own
//! code, the rules hold for you as for the AI, and what you hand to your
//! staff is decided the AI's way.

use crate::attributes::Attr;
use crate::positions::Position;
use crate::same::Same;
use crate::world::front_office::{self as fo, Duty, Owner, deals, nfl, roster};
use crate::world::pro::{self, Status, money};
use crate::world::seat::{Job, You};
use crate::world::{Stage, World, WorldOptions};

/// A tiny world in the 2025 league year with you as an NFL head coach and
/// general manager.
pub(super) fn nfl_world() -> (World, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    assert_eq!(w.year, 2025);
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    let you: You = serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "ability": crate::world::ten::Ability::all(12.0), "contacts": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
    }))
    .unwrap();
    w.start_career(&you, Job::Nfl(t), 7);
    (w, t)
}

/// Your players whose deals end before this league year.
fn expiring(w: &World, t: usize, ufa: bool) -> Vec<usize> {
    let year = w.year;
    w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&i| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.contract.as_ref().is_some_and(|k| k.team == t && k.last_year() < year)
                && (!ufa || c.accrued >= money::ufa_seasons(year))
        })
        .collect()
}

/// Gives a player a deal that ended last season, so he is expiring.
fn make_expiring(w: &mut World, t: usize, i: usize, accrued: u32) {
    let year = w.year;
    let apy = 6.0e6;
    let c = w.people[i].pro.as_mut().unwrap();
    c.accrued = accrued;
    c.contract = Some(money::build(t, money::Kind::Veteran, year - 3, &money::Terms::flat(3, apy)));
}

#[test]
fn only_your_club_and_only_what_you_keep_is_yours() {
    let (mut w, t) = nfl_world();
    assert_eq!(fo::club(&w), Some(t));
    assert!(fo::yours(&w, t, Duty::Contracts) && fo::yours(&w, t, Duty::Tags) && fo::yours(&w, t, Duty::Trades));
    // The cap manager, the waiver desk, the squad and NIL start with your staff.
    assert!(!fo::yours(&w, t, Duty::Cap) && !fo::yours(&w, t, Duty::Waivers));
    let other = (0..w.clubs.len()).find(|&o| o != t).unwrap();
    assert!(!fo::yours(&w, other, Duty::Contracts));
    w.front_office.set_owner(Duty::Trades, Owner::Staff);
    assert!(!fo::yours(&w, t, Duty::Trades));
}

#[test]
fn your_offer_is_weighed_by_the_markets_own_score() {
    // Before the league year your expiring veteran hears your offer. A
    // lowball gets the agent's ask back (above what you offered); his ask
    // itself signs him, on the deal you wrote.
    let (mut w, t) = nfl_world();
    w.today = w.dates.tag_window_open;
    // A mid-priced veteran whose deal just ran out: worth well over the
    // minimum, with a number that fits under the cap.
    let i = *w.clubs[t]
        .roster
        .iter()
        .filter(|&&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
        .find(|&&i| (4.0e6..15.0e6).contains(&nfl::market_read(&w, i).0))
        .unwrap();
    make_expiring(&mut w, t, i, 5);
    let id = w.people[i].player.id;
    assert_eq!(nfl::negotiable(&w, i), Some(nfl::TalkKind::ReSign));
    let min = money::minimum(w.year, w.people[i].pro.as_ref().unwrap().credited);
    let low = nfl::Proposal {
        years: 2,
        apy: min,
        gtd: 0.0,
        bonus: 0.0,
        void_years: 0,
        incentives: 0.0,
        no_trade: false,
        start: false,
        ramp: 0.06,
        low_first: false,
        option_bonus: false,
    };
    let a = nfl::propose(&mut w, id, low).unwrap();
    assert!(a.verdict != nfl::Verdict::Signed, "a minimum offer signed: {}", a.text);
    let ask = a.ask.expect("the agent names his number");
    assert!(ask.apy >= min, "the ask {} under the minimum", ask.apy);
    let a = nfl::propose(&mut w, id, ask).unwrap();
    assert_eq!(a.verdict, nfl::Verdict::Signed, "his own ask didn't sign: {}", a.text);
    let k = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap();
    assert!(k.team == t && k.last_year() >= w.year && (k.apy() - ask.apy).abs() < 0.02 * ask.apy, "the deal changed");
}

#[test]
fn the_agents_number_moves_with_what_his_client_wants_besides_money() {
    // Talk facts item 25 (Cain's yes, 2026-11-13): the want his agent names
    // moves the agent's number by how well your club meets it, and his own
    // number still signs him.
    let (mut w, t) = nfl_world();
    w.today = w.dates.tag_window_open;
    // The veteran whose want moves his number the most.
    let moves =
        |w: &World, i: usize| (nfl::want_factor(w, i, t, nfl::TalkKind::ReSign) - 1.0).abs() * nfl::market_read(w, i).0;
    let i = *w.clubs[t]
        .roster
        .iter()
        .filter(|&&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
        .filter(|&&i| (4.0e6..15.0e6).contains(&nfl::market_read(&w, i).0))
        .max_by(|&&a, &&b| moves(&w, a).same_cmp(&moves(&w, b)))
        .unwrap();
    make_expiring(&mut w, t, i, 5);
    let f = nfl::want_factor(&w, i, t, nfl::TalkKind::ReSign);
    assert!((1.0 - nfl::WANT_ASK..=1.0 + nfl::WANT_ASK).contains(&f), "{f}");
    let id = w.people[i].player.id;
    let min = money::minimum(w.year, w.people[i].pro.as_ref().unwrap().credited);
    let low = nfl::Proposal {
        years: 2,
        apy: min,
        gtd: 0.0,
        bonus: 0.0,
        void_years: 0,
        incentives: 0.0,
        no_trade: false,
        start: false,
        ramp: 0.06,
        low_first: false,
        option_bonus: false,
    };
    let ideal = pro::market::ideal(&w, i, w.today);
    let greed = pro::market::goals(&w, i).greed;
    // Your Negotiation comes off the number he opens at.
    let price = crate::world::ten::sizes::price(nfl::negotiating(&w));
    let plain = ideal.apy * (1.02 + 0.06 * greed) * price;
    let moved = (plain * f).max(min);
    // Agents talk in round numbers: a quarter million, or $25,000 under $2M.
    assert!((moved - plain).abs() > 130_000.0, "a want that moves his number past the rounding: {f}");
    // The number he opens at, before a round of haggling.
    let opens = nfl::asking(&w, id).unwrap().apy;
    if f > 1.0 {
        assert!((opens - moved).abs() <= 125_001.0, "the ask {opens}, the number with his want {moved}");
        assert!(opens > plain, "a club that misses his want hears more: {opens} against {plain}");
    } else {
        // He gives up only as much as still signs him.
        assert!(opens >= moved - 125_001.0 && opens <= plain + 125_001.0, "{opens} not in {moved}..{plain}");
    }
    let a = nfl::propose(&mut w, id, low).unwrap();
    let ask = a.ask.expect("the agent names his number");
    assert!(ask.apy <= opens, "your number never makes his bigger: {} from {opens}", ask.apy);
    let a = nfl::propose(&mut w, id, ask).unwrap();
    assert_eq!(a.verdict, nfl::Verdict::Signed, "his own ask didn't sign: {}", a.text);
}

#[test]
fn a_want_only_moves_the_number_within_its_span() {
    let (w, t) = nfl_world();
    let year = w.year;
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&o| crate::world::franchise::active_in(&w, o, year)).collect();
    let (mut seen, mut neutral) = (0, 0);
    for &i in w.clubs[t].roster.iter() {
        let Some(want) = crate::world::folk::claims::rooms::top_want(&w, i, false) else {
            assert!(nfl::want_fit(&w, i, t, nfl::TalkKind::FreeAgent).is_none());
            assert_eq!(nfl::want_factor(&w, i, t, nfl::TalkKind::FreeAgent), 1.0, "nothing but the money");
            neutral += 1;
            continue;
        };
        seen += 1;
        for &o in &clubs {
            let (fit, strength) = nfl::want_fit(&w, i, o, nfl::TalkKind::FreeAgent).unwrap();
            let f = nfl::want_factor(&w, i, o, nfl::TalkKind::FreeAgent);
            assert!((-1.0..=1.0).contains(&fit) && (0.5..=1.0).contains(&strength), "{fit} {strength}");
            assert!((1.0 - nfl::WANT_ASK - 1e-9..=1.0 + nfl::WANT_ASK + 1e-9).contains(&f), "{f}");
            assert_eq!(f < 1.0, fit > 0.0, "a club that meets the want hears less");
            assert_eq!(f > 1.0, fit < 0.0, "a club that misses it hears more");
            use crate::world::folk::claims::rooms::Want;
            match want {
                Want::Security => assert_eq!(f, 1.0, "security is in the ask's guarantee already"),
                Want::Home => assert!(f <= 1.0, "far from home costs nothing extra"),
                Want::City => {
                    // The more a city pulls, the less the agent asks there.
                    let pull = pro::market::city_pull(&w, o, year);
                    for &q in &clubs {
                        if pro::market::city_pull(&w, q, year) > pull + 1e-9 {
                            assert!(nfl::want_factor(&w, i, q, nfl::TalkKind::FreeAgent) < f);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    assert!(seen > 0 && neutral > 0, "{seen} with a want, {neutral} with none");
}

#[test]
fn one_tag_a_club_a_year_at_the_tags_price() {
    let (mut w, t) = nfl_world();
    w.today = w.dates.tag_window_open;
    let mut list = expiring(&w, t, true);
    while list.len() < 2 {
        let i = *w.clubs[t].roster.iter().find(|i| !list.contains(i)).unwrap();
        make_expiring(&mut w, t, i, 5);
        list.push(i);
    }
    let (a, b) = (list[0], list[1]);
    let (price, _, _) = nfl::tag_prices(&w, a);
    let ida = w.people[a].player.id;
    nfl::tag(&mut w, ida, "franchise").unwrap();
    let k = w.people[a].pro.as_ref().unwrap().contract.as_ref().unwrap();
    assert_eq!(k.kind, money::Kind::Franchise);
    assert!((k.cap_hit(w.year) - price).abs() < 1.0, "the tag counts {} not {}", k.cap_hit(w.year), price);
    // From 2011 a club tags one player a year, of either kind.
    let idb = w.people[b].player.id;
    assert!(nfl::tag(&mut w, idb, "transition").is_err());
    // After the deadline nobody is tagged.
    w.today = w.dates.tag_deadline.date.add(1);
    assert!(nfl::tag(&mut w, idb, "franchise").is_err());
}

#[test]
fn a_trade_needs_the_other_gm_to_gain_on_his_own_chart() {
    let (mut w, t) = nfl_world();
    w.today = w.dates.league_year.date.add(2);
    assert!(deals::window_open(&w));
    let o = (0..w.clubs.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    let mine = deals::picks_of(&w, t);
    let theirs = deals::picks_of(&w, o);
    let first = *mine.iter().find(|p| p.round == 1).unwrap();
    let last = *mine.iter().filter(|p| p.year == first.year).max_by_key(|p| p.round).unwrap();
    let their_first = *theirs.iter().find(|p| p.round == 1 && p.year == first.year).unwrap();
    let their_last = *theirs.iter().filter(|p| p.year == first.year).max_by_key(|p| p.round).unwrap();
    let side = |picks: Vec<deals::Pick>| deals::Side { players: vec![], picks };
    // Your first for their last: he takes it.
    let good = deals::Proposal { other: o, give: side(vec![first]), get: side(vec![their_last]), conditional: None };
    assert!(deals::evaluate(&w, &good).unwrap().accept);
    // Your last for their first: no, and nothing small closes it.
    let bad = deals::Proposal { other: o, give: side(vec![last]), get: side(vec![their_first]), conditional: None };
    let a = deals::evaluate(&w, &bad).unwrap();
    assert!(!a.accept, "{}", a.text);
    // A pick you don't own can't be offered.
    let not_mine =
        deals::Proposal { other: o, give: side(vec![their_last]), get: side(vec![their_first]), conditional: None };
    assert!(deals::evaluate(&w, &not_mine).is_err());
    // Made, the picks change hands.
    let a = deals::propose(&mut w, &good).unwrap();
    assert!(a.accept);
    assert_eq!(w.market.picks.owner_of(first.year, first.round, first.orig), o);
    assert_eq!(w.market.picks.owner_of(their_last.year, their_last.round, their_last.orig), t);
    // After the deadline the clubs only shake hands: the picks change hands
    // with the new league year, and until then they are promised.
    w.today = w.dates.trade_deadline.date.add(1);
    let later = |w: &World, t: usize| deals::picks_of(w, t).into_iter().find(|p| p.year > w.year + 1).unwrap();
    let mine = deals::picks_of(&w, t).into_iter().find(|p| p.round == 1 && p.orig == t).unwrap();
    let swap = deals::Proposal { other: o, give: side(vec![mine]), get: side(vec![later(&w, o)]), conditional: None };
    if deals::propose(&mut w, &swap).unwrap().accept {
        assert_eq!(w.market.handshakes.len(), 1);
        assert_eq!(w.market.picks.owner_of(mine.year, mine.round, mine.orig), t);
        assert!(!deals::picks_of(&w, t).contains(&mine));
        assert!(deals::evaluate(&w, &swap).is_err());
    }
}

#[test]
fn your_cut_plan_stands_and_the_staff_fills_the_rest() {
    // Your plan cuts the staff's best player and keeps its worst; every
    // other place goes the staff's way, and the roster lands on the limit.
    let (mut w, t) = nfl_world();
    w.rules.nfl_roster = 40;
    let (ranked, _, _) = roster::staff_cut(&w, t);
    assert!(ranked.len() > 41, "the club has {} to cut from", ranked.len());
    let best = ranked[0].0;
    let worst = ranked.last().unwrap().0;
    let (best_id, worst_id) = (w.people[best].player.id, w.people[worst].player.id);
    roster::set_plan(&mut w, best_id, Some(roster::Cut::Release)).unwrap();
    roster::set_plan(&mut w, worst_id, Some(roster::Cut::Keep)).unwrap();
    let d = w.today;
    pro::cutdown(&mut w, d);
    let st = |w: &World, i: usize| w.people[i].pro.as_ref().map(|c| (c.team, c.status));
    assert_ne!(st(&w, best).and_then(|x| x.0), Some(t), "your cut stayed");
    let (team, status) = st(&w, worst).unwrap();
    assert!(team == Some(t) && matches!(status, Status::Roster | Status::Reserve), "your keep went");
    assert_eq!(roster::count(&w, t, Status::Roster) + roster::count(&w, t, Status::Reserve), 40);
}

#[test]
fn a_released_player_leaves_his_bonus_on_your_cap() {
    let (mut w, t) = nfl_world();
    let i = *w.clubs[t]
        .roster
        .iter()
        .find(|&&i| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.status == Status::Roster && c.contract.as_ref().is_some_and(|k| k.team == t && k.last_year() > w.year)
        })
        .unwrap();
    let year = w.year;
    let before = pro::space(&w, t, year);
    let k = w.people[i].pro.as_ref().unwrap().contract.clone().unwrap();
    let hit = k.cap_hit(year);
    let id = w.people[i].player.id;
    nfl::release(&mut w, id, false).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(c.team != Some(t) || c.status == Status::FreeAgent);
    let after = pro::space(&w, t, year);
    // The room freed is his cap number less what stays as dead money.
    assert!(after - before <= hit + 1.0, "freed {} of a {} cap number", after - before, hit);
    assert!(w.people[i].stage == Stage::Pro);
}

#[test]
fn the_negotiating_window_agrees_terms_but_signs_nothing() {
    // Another club's expiring veteran in the two-day window: even a rich
    // offer stays on the table until the league year opens (real: verbal
    // agreements only, no visits, nothing signed).
    let (mut w, t) = nfl_world();
    let Some(open) = w.dates.tampering_open else { panic!("no window in 2025") };
    w.today = open.date;
    let o = (0..w.clubs.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    let i = *w.clubs[o]
        .roster
        .iter()
        .filter(|&&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
        .find(|&&i| (4.0e6..15.0e6).contains(&nfl::market_read(&w, i).0))
        .unwrap();
    make_expiring(&mut w, o, i, 6);
    let id = w.people[i].player.id;
    assert_eq!(nfl::negotiable(&w, i), Some(nfl::TalkKind::FreeAgent));
    let rich = nfl::Proposal {
        years: 3,
        apy: nfl::market_read(&w, i).1 * 1.5,
        gtd: 0.6,
        bonus: 0.3,
        void_years: 0,
        incentives: 0.0,
        no_trade: false,
        start: true,
        ramp: 0.06,
        low_first: false,
        option_bonus: false,
    };
    let a = nfl::propose(&mut w, id, rich).unwrap();
    assert_ne!(a.verdict, nfl::Verdict::Signed, "{}", a.text);
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(o), "he left his club in the window");
}

#[test]
fn your_cut_plan_stands_with_the_staff_on_the_cutdown() {
    // SC6: a cut you mark with the cutdown at your staff stands, the staff
    // decides the rest, and the duty stays with the staff.
    let (mut w, t) = nfl_world();
    w.rules.nfl_roster = 40;
    w.front_office.set_owner(Duty::Cutdown, Owner::Staff);
    let (ranked, _, _) = roster::staff_cut(&w, t);
    let best = ranked[0].0;
    let best_id = w.people[best].player.id;
    roster::set_plan(&mut w, best_id, Some(roster::Cut::Release)).unwrap();
    assert_eq!(w.front_office.owner(Duty::Cutdown), Owner::Staff, "a move took the duty back");
    let d = w.today;
    pro::cutdown(&mut w, d);
    assert_ne!(w.people[best].pro.as_ref().and_then(|c| c.team), Some(t), "your cut stayed");
    assert_eq!(roster::count(&w, t, Status::Roster) + roster::count(&w, t, Status::Reserve), 40);
}

#[test]
fn injured_reserve_is_your_call_on_the_leagues_rules() {
    // Minor bug 73: your player goes on injured reserve only when you put
    // him there; he sits the minimum, and coming back uses a return.
    let (mut w, t) = nfl_world();
    assert!(fo::yours(&w, t, Duty::InjuredReserve), "injured reserve starts yours");
    let i = *w.clubs[t].roster.iter().find(|&&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster).unwrap();
    let id = w.people[i].player.id;
    assert!(fo::reserve::place(&mut w, id).is_err(), "a healthy player went on reserve");
    w.people[i].pro.as_mut().unwrap().out_weeks = 2;
    fo::reserve::place(&mut w, id).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert_eq!(c.status, Status::Reserve);
    assert_eq!(c.out_weeks, pro::games::ir_minimum(w.year), "he must sit the list's minimum");
    assert!(fo::reserve::activate(&mut w, id).is_err(), "back before he healed");
    w.people[i].pro.as_mut().unwrap().out_weeks = 0;
    // Room on the 53 for him.
    while roster::count(&w, t, Status::Roster) >= w.rules.nfl_roster as usize {
        let j = *w.clubs[t]
            .roster
            .iter()
            .find(|&&j| j != i && w.people[j].pro.as_ref().unwrap().status == Status::Roster)
            .unwrap();
        w.people[j].pro.as_mut().unwrap().status = Status::PracticeSquad;
    }
    let used = w.clubs[t].ir_used;
    fo::reserve::activate(&mut w, id).unwrap();
    assert_eq!(w.people[i].pro.as_ref().unwrap().status, Status::Roster);
    assert_eq!(w.clubs[t].ir_used, used + 1, "a return was used");
}

/// Your club ten days after the final cuts, with one place open on its
/// squad, and a healthy man of its 53 with this many seasons, too poor
/// a player for another club's.
fn in_season(seasons: u32) -> (World, usize, usize) {
    let (mut w, t) = nfl_world();
    w.today = w.dates.cutdown.date.add(10);
    assert!(roster::cuts_made(&w));
    let squad: Vec<usize> = w.clubs[t]
        .roster
        .iter()
        .copied()
        .filter(|&j| w.people[j].pro.as_ref().unwrap().status == Status::PracticeSquad)
        .collect();
    for j in squad {
        w.people[j].pro.as_mut().unwrap().status = Status::Roster;
    }
    let i = *w.clubs[t]
        .roster
        .iter()
        .find(|&&i| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.status == Status::Roster
                && c.out_weeks == 0
                && c.contract.as_ref().is_some_and(|k| k.team == t)
                && !w.people[i].player.position.is_specialist()
        })
        .unwrap();
    for a in Attr::ALL {
        w.people[i].player.attributes.set(a, 45.0);
    }
    assert!(pro::market::wanted(&w, i, t).is_none(), "another club has a place for a poor player");
    let c = w.people[i].pro.as_mut().unwrap();
    (c.accrued, c.credited) = (seasons, seasons);
    (w, t, i)
}

/// Screen gaps read, gap 15: once the final cuts are made there is no cut
/// to plan; a plan once waited for next year's cutdown.
#[test]
fn a_cut_is_planned_only_until_the_cutdown() {
    let (mut w, _, i) = in_season(1);
    let id = w.people[i].player.id;
    assert!(roster::set_plan(&mut w, id, Some(roster::Cut::Release)).is_err());
    assert!(w.front_office.roster.plan.is_empty());
    // One a save filed in season goes at the desk's next day.
    w.front_office.roster.plan.push((id, roster::Cut::Release));
    let d = w.today;
    roster::day(&mut w, d);
    assert!(w.front_office.roster.plan.is_empty(), "the plan waits for next year");
}

#[test]
fn a_man_you_send_down_signs_to_your_squad_once_he_clears_waivers() {
    let (mut w, t, i) = in_season(1);
    let id = w.people[i].player.id;
    assert!(roster::over_waivers(&w, i));
    roster::to_squad(&mut w, id).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(c.on_waivers && c.team.is_none(), "he skipped the wire");
    // Still on the wire the next morning.
    let d = w.today.add(1);
    w.today = d;
    roster::day(&mut w, d);
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, None);
    // No club claimed him.
    w.people[i].pro.as_mut().unwrap().on_waivers = false;
    let d = d.add(1);
    w.today = d;
    roster::day(&mut w, d);
    let c = w.people[i].pro.as_ref().unwrap();
    assert_eq!((c.team, c.status), (Some(t), Status::PracticeSquad));
    assert!(w.front_office.roster.back.is_empty());
    // Let go from the squad he is free at once, never on the wire again.
    assert!(!roster::over_waivers(&w, i));
    nfl::release(&mut w, id, false).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert!(c.team.is_none() && !c.on_waivers);
}

#[test]
fn a_man_another_club_claims_does_not_come_back_to_your_squad() {
    let (mut w, t, i) = in_season(1);
    let id = w.people[i].player.id;
    roster::to_squad(&mut w, id).unwrap();
    let o = if t == 0 { 1 } else { 0 };
    let c = w.people[i].pro.as_mut().unwrap();
    (c.on_waivers, c.team, c.status) = (false, Some(o), Status::Roster);
    let d = w.today.add(2);
    w.today = d;
    roster::day(&mut w, d);
    assert_eq!(w.people[i].pro.as_ref().unwrap().team, Some(o));
    assert!(w.front_office.roster.back.is_empty(), "you still wait for him");
}

#[test]
fn a_veteran_skips_waivers_until_the_trade_deadline() {
    let (mut w, t, i) = in_season(7);
    assert!(!roster::over_waivers(&w, i));
    let id = w.people[i].player.id;
    roster::to_squad(&mut w, id).unwrap();
    let c = w.people[i].pro.as_ref().unwrap();
    assert_eq!((c.team, c.status), (Some(t), Status::PracticeSquad), "he signs the same day");
    let (mut w, _, i) = in_season(7);
    w.today = w.dates.trade_deadline.date.add(1);
    assert!(roster::over_waivers(&w, i));
}

/// A veteran another club would have on its 53 doesn't take your squad's
/// place, sent down or off the street.
#[test]
fn a_man_wanted_on_another_53_turns_your_squad_down() {
    let (mut w, t, _) = in_season(1);
    let men = w.clubs[t].roster.clone();
    let best = men
        .into_iter()
        .filter(|&i| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.status == Status::Roster && c.out_weeks == 0 && c.contract.is_some()
        })
        .max_by(|&a, &b| pro::grade(&w, t, a).same_cmp(&pro::grade(&w, t, b)))
        .unwrap();
    let id = w.people[best].player.id;
    let c = w.people[best].pro.as_mut().unwrap();
    (c.accrued, c.credited) = (6, 6);
    assert!(pro::market::wanted(&w, best, t).is_some(), "no club wants your best man");
    let no = roster::to_squad_words(&w, id).unwrap_err();
    assert!(no.contains("on their 53"), "{no}");
    nfl::release(&mut w, id, false).unwrap();
    assert!(roster::sign_to_squad(&mut w, id).is_err());
}

#[test]
fn a_hurt_man_you_release_in_season_is_owed_a_settlement() {
    let (mut w, t, i) = in_season(2);
    let id = w.people[i].player.id;
    assert!(nfl::settlement_due(&w, i).is_none(), "a healthy man is owed one");
    let year = w.year;
    let c = w.people[i].pro.as_mut().unwrap();
    c.out_weeks = 4;
    // No pay guaranteed, and too young for termination pay: every week he
    // misses is owed.
    c.credited = 2;
    for y in &mut c.contract.as_mut().unwrap().years {
        (y.guaranteed, y.injury) = (0.0, 0.0);
    }
    let base = c.contract.as_ref().unwrap().year(year).unwrap().base;
    // The morning's payroll first: a check is one of the season's weeks.
    let today = w.today;
    pro::pay::day(&mut w, today);
    let (owed, weeks) = nfl::settlement_due(&w, i).unwrap();
    assert_eq!(weeks, 4);
    assert!((owed - base * 4.0 / w.dates.nfl_weeks.len() as f64).abs() < 1.0, "{owed} of {base}");
    assert!(roster::to_squad_words(&w, id).is_err(), "a hurt man went to the squad");
    let dead = w.clubs[t].dead_in(year);
    let now = pro::release::if_cut(&w, i, w.today, true).unwrap().now;
    let text = nfl::release(&mut w, id, false).unwrap();
    assert!(text.contains("settlement"), "{text}");
    assert!((w.clubs[t].dead_in(year) - dead - now - owed).abs() < 1.0, "the books differ from the price shown");
}

/// Minor bug 156: the owner's season goals go on the calendar the day
/// before, so their morning stops Continue, and the end of that day before
/// doesn't hand them to your staff.
#[test]
fn the_owners_goals_meeting_stops_its_morning() {
    use crate::world::folk::{boss, scene};
    let (mut w, _) = nfl_world();
    let pre = w.dates.minicamp.1.add(2);
    w.folk.mine.since = Some(pre.add(-60));
    boss::day(&mut w, pre.add(-1));
    scene::day(&mut w, pre.add(-1));
    let s = w.folk.scenes.iter().find(|s| s.title == "The season's goals").expect("the goals meeting");
    assert!(s.date == pre && !s.done && s.handed.is_none(), "{:?} done {} handed {:?}", s.date, s.done, s.handed);
    assert!(scene::due(&w, pre).is_some());
}

// --- The off-field price (live talks lane 8) --------------------------------------------------

/// A rostered pro of an AI club whose price there is well over the
/// minimum, so a few percent off shows.
fn priced_pro(w: &World, mine: usize) -> (usize, usize) {
    (0..w.clubs.len())
        .filter(|&t| t != mine && crate::world::franchise::active_in(w, t, w.year))
        .flat_map(|t| w.clubs[t].roster.iter().map(move |&i| (t, i)))
        .find(|&(t, i)| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.status == Status::Roster
                && c.contract.is_some()
                && pro::market::worth(w, t, i).1 > 4.0 * money::minimum(w.year, c.credited)
        })
        .expect("a pro priced over the minimum")
}

fn give_case(w: &mut World, i: usize, case: crate::world::people::PastCase) {
    w.people[i].pro.as_mut().unwrap().case = Some(case);
}

#[test]
fn a_recent_case_lowers_a_clubs_price_and_never_its_read() {
    use crate::world::people::{PastCase, Trouble};
    use crate::world::pro::{market, trades};
    let (mut w, mine) = nfl_world();
    let (t, i) = priced_pro(&w, mine);
    let day = w.today;
    let (read, clean) = market::worth(&w, t, i);
    let points = trades::player_price(&w, t, i);
    give_case(&mut w, i, PastCase { kind: Trouble::Domestic, day, games: None, again: false });
    let (read_with, priced) = market::worth(&w, t, i);
    // The read is how he plays: the depth chart and the squad's moves run
    // on it, and a case doesn't touch it.
    assert_eq!(read, read_with, "the case moved the club's read");
    assert!(priced < clean, "the case took nothing off: {priced} against {clean}");
    assert!(priced >= clean * (1.0 - market::CASE_CAP) - 1.0, "more than the cap came off: {priced} of {clean}");
    // What a club would give for him in a trade falls with its price.
    assert!(trades::player_price(&w, t, i) < points, "his trade value didn't fall");
    // Three years on the market has forgotten it.
    w.today = day.add(1095);
    assert_eq!(market::worth(&w, t, i), (read, clean), "an old case still costs him");
}

#[test]
fn the_off_field_price_is_small_capped_and_fades() {
    use crate::world::people::{PastCase, Trouble};
    use crate::world::pro::market;
    let (mut w, mine) = nfl_world();
    assert_eq!(w.year, 2025);
    let (t, i) = priced_pro(&w, mine);
    let day = w.today;
    w.clubs[t].office.gm.risk = 0.5;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
    let cut = |w: &mut World, kind, games, again, rel: f64, days: i32| {
        give_case(w, i, PastCase { kind, day, games, again });
        w.today = day.add(days);
        market::case_cut(w, t, i, rel)
    };
    // By kind, at the last starter's level, at an even-handed GM.
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 72.0, 0), 0.04));
    assert!(near(cut(&mut w, Trouble::Ped, Some(6), false, 72.0, 0), 0.04));
    assert!(near(cut(&mut w, Trouble::Assault, Some(3), false, 72.0, 0), 0.06));
    assert!(near(cut(&mut w, Trouble::Domestic, Some(6), false, 72.0, 0), 0.10));
    // Ended without a suspension: 0.4 of it.
    assert!(near(cut(&mut w, Trouble::Assault, Some(0), false, 72.0, 0), 0.024));
    // Full for a year, half at two, nothing at three.
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 72.0, 365), 0.04));
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 72.0, 730), 0.02));
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 72.0, 1095), 0.0));
    // The better the club thinks he is, the less comes off: all of it at
    // the last starter's level and below, a quarter in the top quarter.
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 60.0, 0), 0.04));
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 78.0, 0), 0.025));
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 84.0, 0), 0.01));
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 95.0, 0), 0.01));
    // A second case while the first was recent: half again.
    assert!(near(cut(&mut w, Trouble::Dui, None, true, 72.0, 0), 0.06));
    // A careful GM takes off a quarter more, a gambler a quarter less.
    w.clubs[t].office.gm.risk = 0.0;
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 72.0, 0), 0.05));
    // The worst of everything stops at the cap.
    assert!(near(cut(&mut w, Trouble::Domestic, Some(6), true, 60.0, 0), market::CASE_CAP));
    w.clubs[t].office.gm.risk = 1.0;
    assert!(near(cut(&mut w, Trouble::Dui, None, false, 72.0, 0), 0.03));
    // A domestic case before the league's 2014 policy weighs as any
    // violent one, whenever he is priced.
    w.clubs[t].office.gm.risk = 0.5;
    give_case(
        &mut w,
        i,
        PastCase { kind: Trouble::Domestic, day: crate::calendar::Date::ymd(2014, 6, 1), games: Some(2), again: false },
    );
    w.today = crate::calendar::Date::ymd(2015, 3, 1);
    assert!(near(market::case_cut(&w, t, i, 72.0), 0.06));
    // No record, no cut.
    w.people[i].pro.as_mut().unwrap().case = None;
    assert_eq!(market::case_cut(&w, t, i, 72.0), 0.0);
}

#[test]
fn a_pros_last_case_stays_on_his_record() {
    use crate::calendar::{Date, Level};
    use crate::world::folk::courts;
    use crate::world::people::{self, Case, PastCase, Trouble};
    let (mut w, mine) = nfl_world();
    let today = w.today;
    // Trouble writes the record the night it happens, with no ruling yet.
    let mut d = today;
    while w.market.cases.len() < 3 {
        d = d.add(1);
        assert!(today.days_to(d) < 400, "no pro found trouble in a year");
        people::pro_arrests_day(&mut w, d);
    }
    for case in w.market.cases.clone() {
        let pc = w.people[case.person].pro.as_ref().unwrap().case.expect("a case without a record");
        assert!(pc.day >= case.opened && pc.games.is_none());
        if pc.day == case.opened {
            assert_eq!(pc.kind, case.kind);
        }
    }
    w.market.cases.clear();
    // The ruling goes onto it: the games, or none.
    let picks: Vec<usize> = (0..w.clubs.len())
        .filter(|&t| t != mine && crate::world::franchise::active_in(&w, t, w.year))
        .flat_map(|t| w.clubs[t].roster.iter().copied().take(2))
        .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.case.is_none() && c.suspended == 0))
        .take(5)
        .collect();
    let (a, b, c, e, f) = (picks[0], picks[1], picks[2], picks[3], picks[4]);
    let open = |kind| PastCase { kind, day: today, games: None, again: false };
    let record = |w: &World, i: usize| w.people[i].pro.as_ref().unwrap().case.unwrap();
    w.today = d;
    give_case(&mut w, a, open(Trouble::Ped));
    give_case(&mut w, b, open(Trouble::Theft));
    w.market.cases.push(Case { person: a, kind: Trouble::Ped, ruling: d, guilty: true, opened: today });
    w.market.cases.push(Case { person: b, kind: Trouble::Theft, ruling: d, guilty: true, opened: today });
    // A ruling on an older case leaves his last case alone.
    let later = PastCase { kind: Trouble::Dui, day: today.add(5), games: None, again: true };
    give_case(&mut w, c, later);
    w.market.cases.push(Case { person: c, kind: Trouble::Ped, ruling: d, guilty: true, opened: today });
    // A case from a save made before records were kept gets one at its
    // ruling, dated that day.
    w.market.cases.push(Case { person: e, kind: Trouble::Ped, ruling: d, guilty: true, opened: Date::default() });
    people::pro_rulings_day(&mut w, d);
    assert!(w.market.cases.is_empty());
    assert_eq!(record(&w, a), PastCase { kind: Trouble::Ped, day: today, games: Some(6), again: false });
    assert_eq!(w.people[a].pro.as_ref().unwrap().suspended, 6);
    assert_eq!(record(&w, b), PastCase { kind: Trouble::Theft, day: today, games: Some(0), again: false });
    assert_eq!(record(&w, c), later);
    assert_eq!(record(&w, e), PastCase { kind: Trouble::Ped, day: d, games: Some(6), again: false });
    // An appeal that cuts the games is written in.
    give_case(&mut w, f, PastCase { kind: Trouble::Assault, day: today, games: Some(4), again: false });
    w.people[f].pro.as_mut().unwrap().suspended = 4;
    w.folk.courts.open.push(courts::Case {
        id: w.people[f].player.id,
        level: Level::Nfl,
        what: Trouble::Assault.words().to_string(),
        opened: d,
        next: d,
        step: courts::Step::Appeal { games: 4 },
        guilty: false,
        outcome: None,
    });
    courts::day(&mut w, d);
    assert_eq!(w.people[f].pro.as_ref().unwrap().suspended, 3);
    assert_eq!(record(&w, f).games, Some(3));
    // A save from before the record loads with none, and its open cases
    // with no opening day.
    let mut old = serde_json::to_value(w.people[a].pro.as_ref().unwrap()).unwrap();
    assert!(old.as_object_mut().unwrap().remove("case").is_some());
    let career: pro::ProCareer = serde_json::from_value(old).unwrap();
    assert!(career.case.is_none());
    let case: Case =
        serde_json::from_value(serde_json::json!({ "person": 1, "kind": "Dui", "ruling": 10, "guilty": true }))
            .unwrap();
    assert_eq!(case.opened, Date::default());
}

#[test]
fn every_clubs_cut_reads_its_coaches_calls() {
    // Staff urgency spec 5: an NFL front office reads its coaches' moves at
    // the cutdown. A man his coaches would release loses `COACHES_RELEASE`
    // (half again where the head coach has the final say); every other man
    // keeps the desk's score. At your club it is your own staff's calls.
    use crate::world::folk::roster_call::{self, Move};
    let (w, you) = nfl_world();
    let (mut released, mut flips, mut men, mut moved_age, mut in_age) = (0usize, 0usize, 0usize, 0.0, 0.0);
    let mut vets = 0;
    for t in (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(&w, t, w.year)) {
        let calls = roster_call::club_calls(&w, t);
        if t == you {
            let mine: Vec<u32> = roster_call::seat_calls(&w).iter().map(|c| c.id).collect();
            assert_eq!(calls.iter().map(|c| c.id).collect::<Vec<_>>(), mine, "your club hears your staff");
        }
        let say = if w.clubs[t].office.power == pro::office::Power::Coach { pro::COACH_SAY } else { 1.0 };
        let word = pro::coaches_word(&w, t, None);
        let desk = pro::desk_scores(&w, t);
        let cut = pro::cut_scores(&w, t);
        assert_eq!(desk.len(), cut.len());
        for &(i, d) in &desk {
            let s = cut.iter().find(|x| x.0 == i).unwrap().1;
            let call = calls.iter().find(|c| c.i == i).map(|c| c.mv);
            let want = if call == Some(Move::MoveOn) { -pro::COACHES_RELEASE * say } else { 0.0 };
            assert!((s - d - want).abs() < 1e-9, "man {i}: desk {d}, cut {s}, call {call:?}");
            assert_eq!(word.contains_key(&i), call == Some(Move::MoveOn));
        }
        released += word.len();
        men += desk.len();
        // The measure: who the coaches' word moves across the line.
        let mut by_desk = desk.clone();
        by_desk.sort_by(|a, b| b.1.same_cmp(&a.1));
        let (a, _, _) = pro::cut_split(&w, t, &by_desk);
        let (b, _, _) = pro::cut_split(&w, t, &cut);
        for &i in a.iter().filter(|i| !b.contains(i)) {
            flips += 1;
            moved_age += w.people[i].player.age as f64;
            assert!(word.contains_key(&i), "only a man his coaches would release loses his place");
            vets += usize::from(w.people[i].pro.as_ref().is_some_and(|c| c.seasons.len() >= 4));
        }
        for &i in b.iter().filter(|i| !a.contains(i)) {
            in_age += w.people[i].player.age as f64;
        }
    }
    eprintln!(
        "coaches' calls at the cutdown: {released} of {men} men called release; {flips} lose their place on the 53 \
         (average age {:.1}, {vets} with 4+ seasons); the men who take them average {:.1}",
        moved_age / flips.max(1) as f64,
        in_age / flips.max(1) as f64
    );
    assert!(released > 0, "no club's coaches would release anyone");
}

#[test]
fn spring_releases_hear_the_coaches() {
    // Staff urgency spec 5 (logic lane L4): before the league year an AI
    // club lets go of the men its coaches would release when the release
    // pays (he is worth little more than his hit as the club hears them,
    // and it saves more than a veteran's minimum), room or no room. It
    // restructures none of them, and at your club the calls stay yours.
    use crate::world::folk::roster_call::{self, Move};
    use std::collections::HashSet;
    let (mut w, you) = nfl_world();
    let year = w.year;
    let d = w.today;
    // Deals as a lived league holds them: signed before this league year
    // (the start of history writes every deal this year, and a deal signed
    // this league year stays until it opens).
    for t in 0..w.clubs.len() {
        for i in w.clubs[t].roster.clone() {
            if let Some(k) = w.people[i].pro.as_mut().and_then(|c| c.contract.as_mut()) {
                k.signed = year - 1;
            }
        }
    }
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(&w, t, year)).collect();
    let (mut want, mut called, mut yours) = (HashSet::new(), HashSet::new(), HashSet::new());
    let cap = money::price_cap(year);
    let (mut age, mut hit, mut saved, mut vets) = (0.0, 0.0, 0.0, 0usize);
    // Every club reads the league as it stood that morning: the marks
    // are its two-deeps, and the clubs before it in the pass thin them.
    let marks = roster_call::LevelMarks::nfl(&w);
    for &t in &clubs {
        let word = pro::coaches_word(&w, t, Some(&marks));
        let calls = roster_call::club_calls_at(&w, t, Some(&marks));
        for &i in word.keys() {
            assert_eq!(
                calls.iter().find(|c| c.i == i).map(|c| c.mv),
                Some(Move::MoveOn),
                "only a release call is heard"
            );
            called.insert(i);
            if t == you {
                yours.insert(i);
            }
        }
        if t == you {
            continue;
        }
        // In February only the 51 biggest hits count: the man who comes
        // into them for a release.
        let next = pro::next_in(&w, t, year);
        for (i, save) in pro::market::plan_cuts(&w, t, d, &word, false) {
            let c = w.people[i].pro.as_ref().unwrap();
            let k = c.contract.as_ref().unwrap();
            let (_, walk) = pro::market::worth_heard(&w, t, i, word[&i]);
            assert!(walk - k.cap_hit(year) < 0.2 * k.cap_hit(year), "man {i}: the desk still wants him");
            let room = pro::market::room_made(save, k.cap_hit(year), next);
            assert!(room > money::minimum(year, 4), "man {i}: his release makes too little room");
            age += w.people[i].player.age as f64;
            hit += k.cap_hit(year) / cap;
            saved += room / cap;
            vets += usize::from(c.credited >= 4);
            want.insert(i);
        }
    }
    let count = |w: &World| w.market.years.iter().find(|m| m.year == year).map_or(0, |m| m.plan_cuts);
    let before = count(&w);
    pro::market::cap_moves(&mut w, d, true);
    assert_eq!((count(&w) - before) as usize, want.len(), "every man the plans let go, and no one else");
    for &i in &want {
        assert!(w.people[i].pro.as_ref().unwrap().team.is_none(), "man {i} is still on his club");
        assert!(w.people[i].notes.iter().any(|n| n.contains("not in his coaches' plans")), "man {i}: no reason");
    }
    for &i in &called {
        assert!(!w.people[i].notes.iter().any(|n| n.starts_with("Restructured at")), "man {i} was restructured");
    }
    // At your club the calls are yours: your cap manager cuts only for room.
    for &i in &yours {
        assert!(!w.people[i].notes.iter().any(|n| n.contains("not in his coaches' plans")));
    }
    assert!(!want.is_empty(), "no club let anyone go for the plans");
    let n = want.len() as f64;
    let m = w.market.years.iter().find(|m| m.year == year).unwrap();
    eprintln!(
        "spring releases on {d}: {} men the coaches would release across {} clubs, {} let go for the plans \
         (average age {:.1}, {vets} with 4+ seasons, cap hit {:.2}% and room made {:.2}% of the cap each); \
         then {} cap casualties and {} restructures",
        called.len(),
        clubs.len(),
        want.len(),
        age / n,
        100.0 * hit / n,
        100.0 * saved / n,
        m.cap_cuts,
        m.restructures
    );
}

#[test]
fn a_spring_restructure_leaves_next_spring_its_room() {
    // A club that must find room before the league year pushes money into
    // next year only as far as next year's books can take it beside what
    // that spring will need: its own spring room, the season's reserve and
    // a minimum deal for each place still open. A GM with the Saints' habit
    // fills the year instead. Without it every club opened each spring
    // short, and one couldn't get under the cap on opening day.
    let run = |habit: f64| {
        let (mut w, you) = nfl_world();
        let (year, d) = (w.year, w.today);
        let extra = money::price_cap(year) * 0.25;
        let (mut pushed, mut over) = (0.0, 0);
        for t in 0..w.clubs.len() {
            if t == you || !crate::world::franchise::active_in(&w, t, year) {
                continue;
            }
            w.clubs[t].office.gm.restructures = habit;
            let limit = pro::market::next_books_limit(&w, t, w.clubs[t].office.gm.restructures);
            let cap = money::price_cap(year + 1);
            if habit >= 1.0 {
                assert!((limit - cap).abs() < 1.0, "the habit leaves nothing free");
            } else {
                assert!(limit <= cap * 0.875 + 1.0, "club {t}: {:.3} of next year's cap", limit / cap);
            }
            let before = pro::payroll(&w, t, year + 1);
            // Only restructures: a cut's June 1 half lands next year too.
            pro::market::clear_room(&mut w, t, d, true, extra, false, None);
            let after = pro::payroll(&w, t, year + 1);
            assert!(after <= limit.max(before) + 1.0, "club {t}: {:.3} of next year's cap", after / cap);
            pushed += after - before;
            over += usize::from(after > before + 1.0);
        }
        (pushed / money::price_cap(year), over)
    };
    let (careful, some) = run(0.0);
    let (saints, more) = run(1.0);
    eprintln!("pushed into next year: {careful:.2} caps by {some} careful clubs, {saints:.2} by {more} with the habit");
    assert!(some > 0, "no careful club borrowed at all");
    assert!(saints > careful, "the habit pushes no more");
}

#[test]
fn the_draft_hears_the_coaches_calls() {
    // Staff urgency spec 5 (logic lane L4): a club's draft needs read its
    // coaches' calls. Each starter's job they would sign or draft a man over,
    // or release him from, adds `COACHES_NEED` to the desk's own need there,
    // a place in the two-deep `COACHES_DEPTH`, half again where the head
    // coach has the final say; Keep and camp bodies add nothing. Each pick
    // at the position answers one call, and the pick's why names the man
    // when the call carried the need. At your club the calls are your staff's.
    use crate::career::need;
    use crate::world::folk::roster_call::{self, Job as CallJob, Move};
    use crate::world::pro::scouts::Board;
    use crate::world::recruiting::{DraftRun, called_need, draft_step, draft_value};
    let (mut w, you) = nfl_world();
    let marks = roster_call::LevelMarks::nfl(&w);
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(&w, t, w.year)).collect();
    let mut heard: Vec<pro::Called> = Vec::new();
    for &t in &clubs {
        let say = if w.clubs[t].office.power == pro::office::Power::Coach { pro::COACH_SAY } else { 1.0 };
        let calls = roster_call::club_calls_at(&w, t, Some(&marks));
        if t == you {
            let mine: Vec<u32> = roster_call::seat_calls(&w).iter().map(|c| c.id).collect();
            assert_eq!(calls.iter().map(|c| c.id).collect::<Vec<_>>(), mine, "your club hears your staff");
        }
        let two_deep = |c: &roster_call::Call| {
            c.job == CallJob::Starter || c.place.0 <= 2 * crate::game::roster::starters(c.spot).max(1)
        };
        let needs = pro::coaches_needs(&w, t, Some(&marks));
        assert_eq!(needs.len(), calls.iter().filter(|c| c.mv != Move::Keep && two_deep(c)).count());
        let call = |c: &pro::Called| calls.iter().find(|x| x.i == c.i && x.spot == c.pos).unwrap();
        for c in &needs {
            let x = call(c);
            assert_ne!(x.mv, Move::Keep, "a man his coaches keep is no need");
            assert!(two_deep(x), "a camp body is no need");
            assert_eq!(c.starter, x.job == CallJob::Starter);
            // As far short of their bar as they read him by his last
            // season, on the desk's step, up to the cap; a backup's share.
            let short = ((x.bar - x.last) / pro::COACHES_STEP).clamp(0.0, pro::COACHES_NEED);
            let share = if c.starter { 1.0 } else { pro::COACHES_DEPTH };
            assert!(x.last < x.bar && (c.need - say * short * share).abs() < 1e-9, "{c:?}");
        }
        // Each position's starters first, the job wanted filled most first,
        // so the club's first pick there is the man over him.
        for p in needs.windows(2) {
            let (a, b) = (&p[0], &p[1]);
            assert!(a.pos.index() <= b.pos.index());
            if a.pos == b.pos {
                assert!(a.starter >= b.starter);
                if a.starter == b.starter {
                    assert!(a.need > b.need || (a.need == b.need && call(a).now <= call(b).now));
                }
            }
        }
        heard.extend(needs);
    }
    let starters = heard.iter().filter(|c| c.starter).count();
    assert!(starters > 0, "no club's coaches want a starter's job filled");
    // An AI club's starter's job its coaches carry the need for, the
    // first call at that club and position.
    let (t, pos) = heard
        .iter()
        .filter(|c| c.club != you && c.starter && !c.pos.is_specialist() && c.need >= need(&w.nfl[c.club], c.pos))
        .max_by(|a, b| (a.need + need(&w.nfl[a.club], a.pos)).same_cmp(&(b.need + need(&w.nfl[b.club], b.pos))))
        .map(|c| (c.club, c.pos))
        .expect("an AI club's starter's job carried by its coaches");
    let c = heard.iter().find(|c| c.club == t && c.pos == pos).unwrap().clone();
    assert!(c.starter, "a starter's job comes first at its position");
    let i = (0..w.people.len())
        .find(|&i| w.people[i].player.position == pos && !w.clubs[t].roster.contains(&i))
        .expect("a man to draft");
    let mut boards = vec![Board::default(); w.clubs.len()];
    boards[t].grade.insert(i, 70.0);
    let year = w.year;
    let run = |round: u32, called: &[pro::Called]| DraftRun {
        year,
        board: vec![(t, round)],
        pool: vec![(i, 70.0)],
        boards: boards.clone(),
        next: 1,
        called: called.to_vec(),
        ..Default::default()
    };
    assert_eq!(called_need(&w, &run(4, &heard), t, pos), Some(&c), "the first call there is the starter's");
    // Its need there rises by the job's points times the GM's own lean to
    // need (0.5 to 1.5) in round 3, half of it in rounds 1-2 as for any
    // need; later picks answer less of a starter's job.
    let need_at = |r: &DraftRun| draft_value(&w, r, t, i, 1).unwrap().2;
    let late = need_at(&run(3, &heard)) - need_at(&run(3, &[]));
    let early = need_at(&run(1, &heard)) - need_at(&run(1, &[]));
    assert!(late >= 0.5 * c.need - 1e-9 && late <= 1.5 * c.need + 1e-9, "{late} for a job of {}", c.need);
    assert!((early - 0.5 * late).abs() < 1e-9);
    // The pick answers the call: the next one there is open, and its why
    // names the man the coaches wanted a man over.
    let mut r = run(3, &heard);
    let total = need_at(&r);
    draft_step(&mut w, &mut r, None, None);
    assert_eq!(r.picked.len(), 1);
    assert_eq!(r.picked[0].0, i);
    assert_eq!(called_need(&w, &r, t, pos), heard.iter().filter(|x| x.club == t && x.pos == pos).nth(1));
    let why = &r.picked[0].3;
    if total >= 1.0 {
        let name = &w.people[c.i].name;
        assert!(why.starts_with(&format!("their coaches wanted a man over {name}")), "{why}");
    }
    // A save made mid-draft before the calls carries on with none.
    let mut v = serde_json::to_value(run(4, &heard)).unwrap();
    assert!(v.as_object_mut().unwrap().remove("called").is_some());
    let old: DraftRun = serde_json::from_value(v).unwrap();
    assert!(old.called.is_empty());
    let depth = heard.len() - starters;
    let mean = heard.iter().filter(|c| c.starter).map(|c| c.need).sum::<f64>() / starters as f64;
    eprintln!(
        "draft needs from the coaches: {starters} starters' jobs (a mean {mean:.2} points of need) and {depth} \
         two-deep places across {} clubs; the {} at {}: need {:.2} at a round 3 pick, {late:.2} of it the \
         coaches' ({why})",
        clubs.len(),
        w.nfl[t].name,
        pos.name(),
        total
    );
}

/// A pro who once left college early keeps that plan on his record, and his
/// coaches see him all the same (thread "Draft fewer first-round
/// quarterbacks", 2026-12-28). They didn't: a quarter of the NFL was missing
/// from its own coaches' calls, so a star's backup read as the starter and
/// his club drafted for a job that was filled.
#[test]
fn coaches_see_the_pros_who_left_college_early() {
    use crate::world::folk::roster_call;
    use crate::world::pro::scouts::Board;
    use crate::world::recruiting::{DraftRun, draft_value};
    let (mut w, you) = nfl_world();
    let marks = roster_call::LevelMarks::nfl(&w);
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(&w, t, w.year)).collect();
    let read = |w: &World| -> Vec<_> {
        let calls = |&t: &usize| roster_call::club_calls_at(w, t, Some(&marks));
        clubs.iter().flat_map(calls).map(|c| (c.i, c.job, c.place, c.mv)).collect()
    };
    let before = read(&w);
    let needs: Vec<_> = clubs.iter().map(|&t| pro::coaches_needs(&w, t, Some(&marks))).collect();
    for &t in &clubs {
        for i in w.clubs[t].roster.clone() {
            w.people[i].cal.declare_plan = Some(true);
        }
    }
    assert_eq!(before, read(&w), "a pro's old plan for the draft changed his coaches' calls");
    let after: Vec<_> = clubs.iter().map(|&t| pro::coaches_needs(&w, t, Some(&marks))).collect();
    assert_eq!(needs, after);

    // And a club with its franchise quarterback hears no call for another.
    let t = *clubs.iter().find(|&&t| t != you).unwrap();
    let i = (0..w.people.len())
        .find(|&i| w.people[i].player.position == Position::QB && !w.clubs[t].roster.contains(&i))
        .expect("a quarterback to draft");
    let mut boards = vec![Board::default(); w.clubs.len()];
    boards[t].grade.insert(i, 84.0);
    let mut run = DraftRun {
        year: w.year,
        board: vec![(t, 1)],
        pool: vec![(i, 84.0)],
        boards,
        next: 1,
        franchise: vec![true; w.clubs.len()],
        ..Default::default()
    };
    let alone = draft_value(&w, &run, t, i, 1).unwrap();
    run.called = vec![pro::Called { club: t, pos: Position::QB, i, starter: true, need: 3.0 }];
    assert_eq!(alone, draft_value(&w, &run, t, i, 1).unwrap());
}

/// Gap 3 (12-22 gap read): a man the league hasn't seen play is worth his
/// draft slot to another club, more to the club and GM that drafted him,
/// and his rating only as he proves it in games.
#[test]
fn a_fresh_pick_is_worth_his_slot_until_he_plays() {
    use crate::world::pro::trades;
    let (mut w, mine) = nfl_world();
    w.today = w.dates.draft[2].date.add(30);
    let year = w.year;
    let teams: Vec<usize> =
        (0..w.clubs.len()).filter(|&t| t != mine && crate::world::franchise::active_in(&w, t, year)).collect();
    // A club's man on a deal, made its second-round pick of this spring by
    // its GM, on a rookie deal with no snaps yet.
    let (t, i) = teams
        .iter()
        .flat_map(|&t| w.clubs[t].roster.iter().map(move |&i| (t, i)))
        .find(|&(t, i)| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.status == Status::Roster
                && c.contract.as_ref().is_some_and(|k| k.team == t)
                && !w.people[i].player.position.is_specialist()
        })
        .expect("a pro on a deal");
    w.clubs[t].office.gm.since = year - 3;
    {
        let c = w.people[i].pro.as_mut().unwrap();
        c.draft = Some((year, 2, 40, t));
        c.first_year = year;
        c.seasons.clear();
        c.case = None;
        let k = c.contract.as_mut().unwrap();
        k.kind = money::Kind::Rookie;
    }
    assert_eq!(trades::unproven(&w, i), 1.0);
    // Another club pays his slot, whatever its own read.
    let o = *teams.iter().find(|&&o| o != t).unwrap();
    // A man with nothing on his record, so the doctors take nothing off him,
    // and each club's own word on how he works left out.
    w.people[i].player.history.clear();
    w.people[i].player.injury_proneness = 1.0;
    w.people[i].player.wear = 0.0;
    let clean = |w: &World, c: usize| {
        let cut = pro::bargain::health_cut(pro::bargain::doctors(w, c, i));
        assert_eq!(cut, 0.0, "the doctors find something");
        crate::world::character::pro_share(w, c, i)
    };
    let theirs = trades::player_price(&w, o, i) / clean(&w, o);
    let ours = trades::player_price(&w, t, i) / clean(&w, t);
    assert!(theirs > 0.0, "{theirs}");
    // His own club believes in its pick.
    assert!((ours / theirs - trades::BELIEF).abs() < 0.01, "{ours} against {theirs}");
    // A starter's season of snaps proves him: his worth is his play's.
    let c = w.people[i].pro.as_mut().unwrap();
    c.seasons.push(pro::ProSeason { year, snaps: [900, 0, 0], ..Default::default() });
    assert_eq!(trades::unproven(&w, i), 0.0);
    // And by his fourth league year the slot says nothing.
    w.people[i].pro.as_mut().unwrap().seasons.clear();
    w.people[i].pro.as_mut().unwrap().draft = Some((year - 3, 2, 40, t));
    assert_eq!(trades::unproven(&w, i), 0.0);
}

/// Gap 3: next year's pick is priced about a round later (real draft-night
/// trades 2010-2025: 0.40 of a mid-round pick's classic points), more so
/// for a contender or a GM losing his owner's trust.
#[test]
fn a_pick_next_year_is_priced_about_a_round_later() {
    use crate::world::pro::office::Mode;
    use crate::world::pro::trades;
    let (mut w, mine) = nfl_world();
    w.today = w.dates.draft[2].date.add(30);
    let year = w.year;
    // The pick of a club in the middle of the league: a good club's or a bad
    // one's is expected nearer the middle a year further off.
    let off = |t: usize| (pro::pick_place::place(&w, year + 1, 1, t).slot - 16.5).abs();
    let t = (0..w.clubs.len())
        .filter(|&t| t != mine && crate::world::franchise::active_in(&w, t, year))
        .min_by(|&a, &b| off(a).same_cmp(&off(b)))
        .unwrap();
    let o = &mut w.clubs[t].office;
    o.gm.classic_chart = true;
    o.mode = Mode::Middle;
    o.owner.trust = 0.5;
    let first = |year| deals::Pick { year, round: 1, orig: t, comp: false };
    let share = |w: &World| trades::pick_value(w, t, &first(year + 2)) / trades::pick_value(w, t, &first(year + 1));
    let middle = share(&w);
    assert!((0.38..0.46).contains(&middle), "{middle}");
    w.clubs[t].office.mode = Mode::Contend;
    let contend = share(&w);
    w.clubs[t].office.mode = Mode::Rebuild;
    let rebuild = share(&w);
    assert!(contend < middle && middle < rebuild, "{contend} {middle} {rebuild}");
    w.clubs[t].office.owner.trust = 0.1;
    assert!(share(&w) < rebuild);
}
