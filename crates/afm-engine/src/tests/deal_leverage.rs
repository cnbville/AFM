//! Leverage lane LV6: on a negotiation call an agent (or a pro on his own
//! deal) and another club's GM carry themselves from what they hold, read
//! from the desk's own deal math: his client's number against the market
//! the desk prices him by, the clubs that would bid, the tag as the tag
//! button reads it, your cap as your cap manager reads it, and a GM's
//! reasons to move a man by the AI's own trade rule. A fair challenge on
//! the deal hits home; a bluff stays the desk's to judge.

use super::persona_negotiate::{expiring, nfl_world};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::ear::{Hit, How, Item};
use crate::world::folk::persona::makeup::Makeup;
use crate::world::folk::persona::negotiate::{self, leverage as deal, trade};
use crate::world::folk::persona::talk::{
    self,
    leverage::{self, Decides, Factor, Frame, Hand, Leverage, Part},
};
use crate::world::folk::persona::wants::{Want, WantKind};
use crate::world::front_office::nfl::{self, TagBar};
use crate::world::pro::{market, money};
use crate::world::{World, franchise};

fn by_words<'a>(l: &'a Leverage, part: Part, has: &str) -> Option<&'a Factor> {
    l.factors.iter().find(|x| x.part == part && x.words.contains(has))
}

/// The other clubs that would bid for your expiring man, as the agent's
/// read of the market counts them (`market::agent_read`).
fn bidders(w: &World, t: usize, i: usize) -> usize {
    let kind = nfl::negotiable(w, i).unwrap();
    let ideal = nfl::ideal_argued(w, i, kind, 0.0);
    (0..w.nfl.len()).filter(|&o| o != t && market::make_offer(w, o, i, &ideal, 30, 0.0, w.year).is_some()).count()
}

#[test]
fn an_agent_reads_his_clients_market_as_the_desk_prices_it() {
    let (mut w, t) = nfl_world();
    let i = expiring(&mut w, t, true);
    let id = w.people[i].player.id;
    let him = Them::Agent(negotiate::agent_of(&w, i).unwrap());
    let sid = negotiate::call_agent(&mut w, id).unwrap();
    let s = talk::scene(&w, sid).unwrap().clone();
    let l = leverage::read(&w, Some(&s), him).expect("the agent on the call has a read");
    assert_eq!((l.frame, l.decides, l.on_the_line), (Frame::Deal, Decides::Both, true));
    assert!(l.stake.contains(&w.people[i].name) && l.stake.contains(w.nfl[t].name), "{}", l.stake);
    // Only the man across the desk, and only on the call.
    assert!(leverage::read(&w, None, him).is_none());
    assert!(deal::read(&w, &s, Them::Player(id)).is_none(), "his agent speaks for him");
    // His number against the market the desk prices him by.
    let kind = nfl::negotiable(&w, i).unwrap();
    let ask = nfl::asking(&w, id).unwrap();
    let r = ask.apy / market::market_apy(&w, i, &nfl::ideal_argued(&w, i, kind, 0.0));
    let expect = if r <= deal::NUMBER_BACKED {
        deal::NUMBER_BY
    } else if r <= deal::NUMBER_ROOM {
        0.0
    } else if r <= deal::NUMBER_FAR {
        -deal::NUMBER_OVER_BY
    } else {
        -deal::NUMBER_BY
    };
    let number = by_words(&l, Part::Case, "number").expect("his number");
    assert_eq!(number.by, expect, "{r}: {}", number.words);
    // The other clubs, counted as his read of the market counts them; a
    // man paid the minimum has none to point to.
    let n = bidders(&w, t, i);
    let view = market::market_grade(&w, w.people[i].player.position, market::consensus(&w, i));
    let expect = match n {
        _ if n > 0 && view < deal::LADDER_FLOOR => None,
        0 => Some(-deal::NO_BIDDER_BY),
        n if n >= deal::BIDDERS_MANY && view >= deal::STARTER_PAY => Some(deal::BIDDERS_BY),
        _ => Some(deal::BIDDER_BY),
    };
    let way = by_words(&l, Part::WayOut, "other club");
    assert_eq!(way.map(|x| x.by), expect, "{n} at {view}: {way:?}");
    // The tag counts only where a club would use it, as the AI's tags do.
    let worthy = market::tag_worthy(&w, t, i, nfl::tag_prices(&w, i).0);
    let open = worthy && nfl::tag_bar(&w, t, i, "franchise").is_ok();
    assert_eq!(by_words(&l, Part::YourWayOut, "franchise tag").is_some(), open);
    // Your cap against his number in year one, as your cap manager reads it.
    let (hit, room) = nfl::year_one(&w, t, i, &ask, kind).expect("a capped year");
    assert_eq!(by_words(&l, Part::YourWayOut, "the cap room for").is_some(), hit > room + 1.0);
    assert_eq!(by_words(&l, Part::YourWayOut, "cap room to pay").is_some(), room >= deal::CAP_EASY * hit);
    // His card: his client's case, and how he carries himself.
    let card = l.card(&Makeup::default()).join(" | ");
    assert!(card.contains("Your client's case, as it stands: the market pays"), "{card}");
    assert!(card.contains("it takes both of you"), "{card}");
    assert!(card.contains("You stay even and businesslike"), "{card}");
    assert!(!card.contains("$"), "no dollar figure: {card}");
}

/// A core man of yours whose deal runs out, worth the franchise tag to
/// your club by the AI's own rule.
fn core_expiring(w: &mut World, t: usize) -> Option<usize> {
    w.today = w.dates.tag_window_open;
    let year = w.year;
    let roster = w.clubs[t].roster.clone();
    roster.into_iter().find(|&i| {
        if w.people[i].pro.as_ref().is_none_or(|c| c.status != crate::world::pro::Status::Roster) {
            return false;
        }
        let c = w.people[i].pro.as_mut().unwrap();
        let keep = (c.accrued, c.contract.clone());
        c.accrued = c.accrued.max(5);
        c.contract = Some(money::build(t, money::Kind::Veteran, year - 3, &money::Terms::flat(3, 6.0e6)));
        let ok = nfl::negotiable(w, i) == Some(nfl::TalkKind::ReSign)
            && market::tag_worthy(w, t, i, nfl::tag_prices(w, i).0)
            && nfl::tag_bar(w, t, i, "franchise").is_ok();
        if !ok {
            let c = w.people[i].pro.as_mut().unwrap();
            (c.accrued, c.contract) = keep;
        }
        ok
    })
}

#[test]
fn the_tag_counts_while_a_club_would_use_it() {
    let (mut w, t) = nfl_world();
    let i = core_expiring(&mut w, t).expect("a core man worth the tag");
    let id = w.people[i].player.id;
    let him = negotiate::agent_of(&w, i).map_or(Them::Player(id), Them::Agent);
    let sid = negotiate::call_agent(&mut w, id).unwrap();
    let s = talk::scene(&w, sid).unwrap().clone();
    let l = leverage::read(&w, Some(&s), him).unwrap();
    let tag = by_words(&l, Part::YourWayOut, "can still put the franchise tag").expect("the tag");
    assert_eq!(tag.by, -deal::TAG_BY);
    assert!(tag.words.contains(&crate::calendar::text::date_words(w.dates.tag_deadline.date)), "{}", tag.words);
    // Past the deadline the tag is gone, and he knows it.
    w.today = w.dates.tag_deadline.date.add(1);
    let l = leverage::read(&w, Some(&s), him).unwrap();
    assert_eq!(by_words(&l, Part::Clock, "tag deadline has passed").unwrap().by, deal::NO_TAG_BY);
    assert!(by_words(&l, Part::YourWayOut, "franchise tag").is_none());
    // Used on another man this year, it's gone too.
    w.today = w.dates.tag_window_open;
    let other = w.clubs[t].roster.iter().copied().find(|&j| j != i).unwrap();
    let k = w.people[other].pro.as_mut().unwrap().contract.as_mut().unwrap();
    (k.kind, k.signed) = (money::Kind::Franchise, w.year);
    assert_eq!(nfl::tag_bar(&w, t, i, "franchise"), Err(TagBar::Used));
    let l = leverage::read(&w, Some(&s), him).unwrap();
    assert_eq!(by_words(&l, Part::YourWayOut, "used this year's tag").unwrap().by, deal::NO_TAG_BY);
}

#[test]
fn a_pro_on_his_own_deal_reads_as_his_own_agent() {
    let (mut w, t) = nfl_world();
    let i = expiring(&mut w, t, false);
    let id = w.people[i].player.id;
    let sid = negotiate::call_agent(&mut w, id).unwrap();
    let s = talk::scene(&w, sid).unwrap().clone();
    let him = Them::Player(id);
    let l = leverage::read(&w, Some(&s), him).expect("the pro on the call has a read");
    assert_eq!(l.frame, Frame::Deal);
    assert!(l.stake.starts_with("your new deal with the"), "{}", l.stake);
    assert!(l.factors[0].words.starts_with("the market pays you "), "{:?}", l.factors);
    let card = l.card(&Makeup::default()).join(" | ");
    assert!(card.contains("Your case, as it stands"), "{card}");
    assert!(!card.contains("client"), "{card}");
}

#[test]
fn a_fair_challenge_on_the_deal_hits_home() {
    let (mut w, t) = nfl_world();
    let i = expiring(&mut w, t, true);
    let id = w.people[i].player.id;
    let him = Them::Agent(negotiate::agent_of(&w, i).unwrap());
    let sid = negotiate::call_agent(&mut w, id).unwrap();
    let s = talk::scene(&w, sid).unwrap().clone();
    let mut l = leverage::read(&w, Some(&s), him).unwrap();
    // His number sits well over what the market pays: the case is against him.
    l.case = Hand::Even;
    l.factors = vec![Factor { part: Part::Case, by: -deal::NUMBER_OVER_BY, words: "over".into() }];
    let wants = vec![Want { kind: WantKind::Money, weight: 0.5, met: false }];
    let hit = |item: Item, how: How| Hit { on: him, item, how };
    let judged = |l: &Leverage, h: Hit| leverage::judge(Some(l), &wants, &h).how;
    assert_eq!(judged(&l, hit(Item::Want(0), How::Doubted)), How::Pressed, "nobody pays him that");
    assert_eq!(judged(&l, hit(Item::Friend(id), How::Stung)), How::Pressed, "on his client");
    assert_eq!(judged(&l, hit(Item::Want(0), How::Threatened)), How::Pressed, "we'll go another way");
    assert_eq!(judged(&l, hit(Item::Want(0), How::Insulted)), How::Insulted);
    // Whether his claim of other interest is a bluff is the desk's call.
    l.case = Hand::Weak;
    assert_eq!(judged(&l, hit(Item::HisWord, How::Doubted)), How::Doubted);
    // The market backs his number: a doubt stays a doubt.
    l.case = Hand::Strong;
    assert_eq!(judged(&l, hit(Item::Want(0), How::Doubted)), How::Doubted);
}

#[test]
fn a_gm_reads_his_club_and_yours_by_the_trade_rules() {
    let (mut w, t) = nfl_world();
    w.today = w.dates.league_year.date.add(2);
    let year = w.year;
    let o = (0..w.clubs.len()).find(|&o| o != t && franchise::active_in(&w, o, year)).unwrap();
    let him = negotiate::gm(&w, o);
    let call = |w: &mut World, about: usize| {
        let sid = negotiate::call_gm(w, o, Some(w.people[about].player.id)).unwrap();
        talk::scene(w, sid).unwrap().clone()
    };
    // A man of his he'd move: his case is against keeping him.
    let sell = w.clubs[o].roster.iter().copied().find(|&i| !trade::moves(&w, o, i).is_empty()).expect("a man to move");
    let s = call(&mut w, sell);
    let l = leverage::read(&w, Some(&s), him).expect("the GM on the call has a read");
    assert_eq!((l.frame, l.decides, l.on_the_line), (Frame::Trade, Decides::Both, true));
    let reasons = trade::moves(&w, o, sell).len();
    let case = l.factors.iter().find(|x| x.part == Part::Case).unwrap();
    let expect = if reasons == 1 { -deal::REASON_BY } else { -deal::REASONS_BY };
    assert_eq!(case.by, expect, "{}", case.words);
    assert!(l.card(&Makeup::default()).join(" | ").contains("Where your club stands"));
    // A man he'd keep: a strong case.
    let keep = w.clubs[o].roster.iter().copied().find(|&i| trade::moves(&w, o, i).is_empty()).expect("a man to keep");
    let s = call(&mut w, keep);
    let l = leverage::read(&w, Some(&s), him).unwrap();
    assert_eq!(l.case, Hand::Strong, "{:?}", l.factors);
    // One of yours: his need at the man's spot is his case.
    let yours = w.clubs[t].roster[0];
    let s = call(&mut w, yours);
    let l = leverage::read(&w, Some(&s), him).unwrap();
    let need = crate::career::need(&w.nfl[o], w.people[yours].player.position);
    let case = l.factors.iter().find(|x| x.part == Part::Case).map(|x| x.by);
    let expect = if need >= market::EAGER_NEED {
        Some(-deal::NEED_BY)
    } else if need >= negotiate::knows::HOLE {
        Some(-deal::HOLE_BY)
    } else if need <= 0.0 {
        Some(deal::NEED_BY)
    } else {
        Some(0.0)
    };
    assert_eq!(case, expect, "{need}: {:?}", l.factors);
    // Before the new league year a trade can be agreed, and he knows when it
    // becomes official.
    w.today = w.dates.league_year.date.add(-10);
    let l = leverage::read(&w, Some(&s), him).unwrap();
    assert!(l.on_the_line);
    assert!(l.factors.iter().any(|f| f.words.contains("becomes official on")), "{:?}", l.factors);
    // A fair challenge on his club hits home only while his numbers back it.
    let wants = vec![Want { kind: WantKind::Club, weight: 0.5, met: false }];
    let doubt = Hit { on: him, item: Item::Want(0), how: How::Doubted };
    let mut l = l;
    l.case = Hand::Even;
    l.factors = vec![Factor { part: Part::Case, by: -deal::HOLE_BY, words: "a hole".into() }];
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Pressed);
    l.case = Hand::Strong;
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Doubted);
}
