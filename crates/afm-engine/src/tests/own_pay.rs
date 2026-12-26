//! Whose business a player's pay is (`persona::own_pay`, `pro::reopen`;
//! Cain 2026-12-25: "why is a 3rd round pick in his 2nd year asking for
//! money", "a player asking for a new deal straight up to a coach is
//! unheard of", "same goes for ncaa", "i still have the final decision"):
//! a rookie deal the rules hold shut is nobody's to talk about; once it
//! may be reopened, his agent or his family asks, never he; and nothing
//! is agreed, settled or dropped without you.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::Trait;
use crate::world::World;
use crate::world::folk::claims;
use crate::world::folk::persona::coming::{self, Approach, Come};
use crate::world::folk::persona::wants::{Want, WantKind};
use crate::world::folk::persona::{Them, own_pay, talk};
use crate::world::folk::scene::{self, Kind as SceneKind, Scene};
use crate::world::folk::talks;
use crate::world::front_office::nfl;
use crate::world::people::Why;
use crate::world::pro::money::Kind;
use crate::world::pro::reopen;

/// A starter of yours on a deal of this kind signed so many years ago.
fn pro(w: &mut World, kind: Kind, ago: i32, cheap: f64) -> usize {
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let year = w.year;
    let i = w.clubs[t].depth[crate::positions::Position::WR.index()][0];
    let c = w.people[i].pro.as_mut().unwrap();
    c.agent = Some(0);
    c.accrued = ago.max(0) as u8 as _;
    let k = c.contract.as_mut().unwrap();
    k.kind = kind;
    k.signed = year - ago;
    for y in k.years.iter_mut() {
        y.base *= cheap;
    }
    k.signing_bonus *= cheap;
    i
}

fn pay_ask(w: &World, id: u32) -> Option<Approach> {
    coming::comes(w).into_iter().find(|a| a.why == Come::Pay && a.about == id)
}

#[test]
fn a_rookie_deal_stays_shut_until_the_rules_open_it() {
    let mut w = seat("nfl");
    let i = pro(&mut w, Kind::Rookie, 2, 1.0);
    let at = |w: &mut World, i: usize, kind: Kind, signed: i32| {
        let k = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
        k.kind = kind;
        k.signed = signed;
        reopen::barred_man(w, i)
    };
    let y = w.year;
    // In the season of his third year the last game isn't played: shut.
    w.today = w.dates.black_monday.add(-1);
    assert_eq!(at(&mut w, i, Kind::Rookie, y - 2), Some(y), "a drafted man's third season is still on");
    assert_eq!(at(&mut w, i, Kind::Rookie, y - 1), Some(y + 1), "a third-round pick after two seasons");
    assert_eq!(at(&mut w, i, Kind::Undrafted, y - 1), Some(y));
    assert_eq!(at(&mut w, i, Kind::Undrafted, y - 2), None);
    assert_eq!(at(&mut w, i, Kind::Veteran, y), None, "only a rookie's first deal");
    assert_eq!(at(&mut w, i, Kind::Rookie, 2010), None, "no such rule before 2011");
    w.today = w.dates.black_monday;
    assert_eq!(at(&mut w, i, Kind::Rookie, y - 2), None, "the day after the last regular-season game");
    assert_eq!(at(&mut w, i, Kind::Rookie, y - 1), Some(y + 1));
}

#[test]
fn a_barred_rookie_and_his_people_never_bring_up_a_deal() {
    let mut w = seat("nfl");
    let i = pro(&mut w, Kind::Rookie, 1, 0.1);
    let id = w.people[i].player.id;
    let p = &mut w.people[i];
    p.player.personality.traits.set(Trait::Greed, 20.0);
    p.mood = -0.6;
    p.mood_why = Why::Money as u8;
    assert!(reopen::barred_man(&w, i).is_some());
    assert!(!claims::player(&w, i).has(claims::Kind::Pay), "his pay is the rules', not a slight");
    assert!(pay_ask(&w, id).is_none());
    assert!(nfl::negotiable(&w, i).is_none(), "nor can you open one");
    let s = one_on_one(&w, id, talks::Subject::Money);
    assert!(
        own_pay::you_opened(&w, &s) && !own_pay::shows(&w, &s, Them::Player(id)),
        "asked, there is no deal to want"
    );
    assert!(own_pay::card(&w, Them::Player(id)).unwrap().contains("no new deal"));
}

/// A one-on-one you called on a subject.
fn one_on_one(w: &World, id: u32, on: talks::Subject) -> Scene {
    let mut s = Scene::new(SceneKind::OneOnOne, w.today, "One-on-one");
    s.a = id as u64;
    s.b = talks::Topic::from(on).code();
    s
}

#[test]
fn a_pros_agent_asks_and_you_decide() {
    let mut w = seat("nfl");
    let i = pro(&mut w, Kind::Veteran, 3, 0.05);
    let id = w.people[i].player.id;
    w.people[i].player.personality.traits.set(Trait::Greed, 18.0);
    assert!(claims::player(&w, i).get(claims::Kind::Pay).is_some_and(|p| p.is("gap", "big")));
    if nfl::negotiable(&w, i).is_none() {
        // His last year is past or far off: bring the end near.
        let y = w.year;
        let k = w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap();
        for (n, x) in k.years.iter_mut().enumerate() {
            x.year = y + n as i32;
        }
        k.years.truncate(1);
    }
    assert!(nfl::negotiable(&w, i).is_some());
    let a = pay_ask(&w, id).expect("his agent asks");
    assert_eq!(a.who, Them::Agent(0));
    assert!(a.words.contains("agent") && a.words.contains("front office"), "{}", a.words);
    assert!(!coming::comes(&w).iter().any(|a| a.who == Them::Player(id) && a.why == Come::Pay));
    assert!(own_pay::numbers(&w, i).is_some() && own_pay::view(&w, i).is_some());
    stays_until_you_answer(w, i, a);
}

/// Left alone it costs his trust and stays; a talk with him on anything
/// else doesn't settle it; "not now" answers it, his deal untouched.
fn stays_until_you_answer(mut w: World, i: usize, a: Approach) {
    let id = a.about;
    let paid = |w: &World| {
        (
            w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map(|k| (k.signed, k.years.len(), k.apy())),
            claims::Reader::new(w).deal(id),
        )
    };
    let was = paid(&w);
    let waits = |w: &World| coming::waiting(w).iter().any(|(x, _)| x.why == Come::Pay && x.about == id);
    coming::day(&mut w);
    assert!(waits(&w));
    let mut s = one_on_one(&w, id, talks::Subject::Role);
    s.done = true;
    scene::add(&mut w, s);
    coming::day(&mut w);
    assert!(waits(&w), "a talk about his role is no answer on his money");
    let trust = w.people[i].trust;
    let since: Date = w.today.add(-coming::WAIT_DAYS);
    w.folk.live.persona.asked.iter_mut().find(|b| b.why == Come::Pay && b.about == id).unwrap().since = since;
    coming::day(&mut w);
    let left = w.people[i].trust;
    assert!(left < trust, "left waiting: {trust} -> {left}");
    coming::day(&mut w);
    assert_eq!(w.people[i].trust, left, "once, not every day");
    assert!(waits(&w), "and it is still yours to answer");
    coming::pay_not_now(&mut w, id).unwrap();
    coming::day(&mut w);
    assert!(!waits(&w));
    assert_eq!(w.people[i].trust, left, "an answer costs nothing more");
    assert_eq!(paid(&w), was, "no deal changed");
}

#[test]
fn a_college_players_family_asks_never_he() {
    let mut w = seat("scholarship");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.programs[p].collective.budget = 40.0e6;
    w.programs[p].collective.base = 40.0e6;
    let you = w.career.as_ref().unwrap().coach as u32;
    let mut man = None;
    for i in w.programs[p].roster.clone() {
        let q = &mut w.people[i];
        q.trust_in = you;
        q.trust = 0.6;
        q.player.personality.traits.set(Trait::Greed, 18.0);
        q.cal.nil_paid = 0.0;
        q.cal.nil_school = 0.0;
        q.nil_income = 0.0;
        if claims::player(&w, i).get(claims::Kind::Pay).is_some_and(|x| x.is("gap", "big")) {
            man = Some(i);
            break;
        }
    }
    let i = man.expect("a man well under the going rate");
    let id = w.people[i].player.id;
    let a = pay_ask(&w, id).expect("his family asks");
    assert_eq!(a.who, Them::Kin(id, 0));
    // He keeps it out of the talk: not after it, not in his stakes, and his
    // card says whose business it is.
    let him = Them::Player(id);
    let s = one_on_one(&w, id, talks::Subject::Role);
    assert!(own_pay::keeps_quiet(&w, Some(&s), him) && !own_pay::shows(&w, &s, him));
    let wants = [Want { kind: WantKind::Money, weight: 0.9, met: false }];
    let said = talk::stakes::stakes(&w, &s, him, &wants).join(" ");
    assert!(!said.contains("What you want from it") && said.contains("your family's business"), "{said}");
    // You ask him about it: then it may show.
    let s = one_on_one(&w, id, talks::Subject::Money);
    assert!(own_pay::shows(&w, &s, him));
    // Called back from the list, the call is about his money.
    let sid = coming::call_family(&mut w, id, true).expect("you can call them back");
    assert_eq!(coming::open_meeting(&w, &a), Some(sid));
    w.folk.scenes.retain(|s| s.id != sid);
    stays_until_you_answer(w, i, a);
}

#[test]
fn a_man_never_opens_on_his_pay() {
    use crate::world::folk::claims::{Kind as K, Point, Sheet};
    use crate::world::folk::talk_points::leads;
    let mut sheet = Sheet::new(Date::ymd(2037, 9, 1), None, None);
    let mut pay = Point::new(K::Pay).state("gap", "big");
    pay.mind = 0.9;
    sheet.points.push(pay);
    assert!(leads(&sheet).is_none());
    let mut job = Point::new(K::LostJob);
    job.mind = 0.8;
    sheet.points.push(job);
    assert_eq!(leads(&sheet).map(|p| p.kind), Some(K::LostJob), "what else weighs on him still comes out");
}
