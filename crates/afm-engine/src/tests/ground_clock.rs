//! The clock on the choice (developer's loop lane DL5,
//! `world/ground/window.rs`): the dates a kid's clock names are the dates
//! the world plays, for kids found on Ground or not, and your coordinator
//! writes once when one you value has ten days or fewer.

use crate::calendar::Date;
use crate::world::World;
use crate::world::ground::leads::{self, How, Lead};
use crate::world::ground::window::{self, Kind};
use crate::world::scouting::{self, readers};
use crate::world::times;

/// The tiny college seat, the day before a spring's Georgia regional, with
/// twenty two-star juniors from Georgia whose families can make the trip.
fn ready() -> (World, usize, Vec<u32>, Date, usize) {
    let (mut w, prog, h, _) = super::ground_leads::world();
    w.front_office.college.board.clear();
    w.ground.leads.clear();
    let y = w.today.year() + 1;
    let (regionals, _) = times::showcase_dates(y);
    let (day, code) = regionals.iter().copied().find(|r| r.1 == "GA").unwrap();
    let ga = w.states.iter().position(|s| s.code == code).unwrap();
    let picks: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].college != Some(prog)).skip(3).take(20).collect();
    let mut kids = Vec::new();
    for i in picks {
        let q = &mut w.people[i];
        q.stage = crate::world::Stage::HighSchool;
        q.college = None;
        q.class_of = y + 1;
        q.hs = h;
        q.home_state = ga;
        q.stars = 2;
        q.bg.money = 1.0;
        q.cal.signed = None;
        q.cal.commit = None;
        q.cal.offers.clear();
        q.cal.early_offers.clear();
        kids.push(q.player.id);
    }
    w.today = day.add(-5);
    (w, prog, kids, day, ga)
}

fn lead(kid: u32, d: Date, claim: Option<u8>) -> Lead {
    Lead {
        kid,
        since: d,
        how: How::Tape,
        from: None,
        tipper: None,
        man: None,
        level: 0,
        said: String::new(),
        height: None,
        forty: None,
        claim,
        projected: false,
        news: Vec::new(),
        word: None,
        dropped: false,
        closed: None,
        again: None,
    }
}

#[test]
fn the_clock_names_the_showcase_the_world_plays() {
    let (mut w, prog, kids, day, ga) = ready();
    let d = w.today;
    // Kids you know nothing of have no clock: you aren't ahead on them.
    assert!(window::read(&w, kids[0]).is_none());
    // One found on Ground (a lead), the rest outside it (a call in your file).
    leads::add(&mut w, lead(kids[0], d, None));
    for &k in &kids[1..] {
        scouting::dept::add(&mut w, k, readers::PERSONNEL, scouting::Kind::Call, d);
    }
    let goes: Vec<u32> = kids
        .iter()
        .copied()
        .filter(|&k| times::regional_goes(&w, &w.people[scouting::place(&w, k).unwrap()], day, ga))
        .collect();
    assert!(!goes.is_empty() && goes.len() < kids.len(), "about 45% go: {} of {}", goes.len(), kids.len());
    for &k in &kids {
        let c = window::read(&w, k).expect("a clock on a kid you're ahead on");
        let at = c.events.iter().find(|e| e.date == day);
        assert_eq!(at.is_some(), goes.contains(&k), "the clock names the showcase only for a kid who goes");
        if let Some(e) = at {
            assert_eq!(e.kind, Kind::Regional(ga));
            // A showcase's time is the paper's: everyone two days on (2010 on).
            assert_eq!(e.public, day.add(2));
            assert_eq!(c.next().unwrap().date, day, "the showcase is his first public date");
            assert_eq!(c.days(), Some(7));
            let line = window::line(&w, &c);
            println!("{line}");
            assert!(line.contains("Georgia regional showcase"), "{line}");
        }
        assert!(c.events.windows(2).all(|p| p[0].public <= p[1].public), "in order");
        assert!(c.services.0 >= c.next().map_or(d, |e| e.public), "the services' update after he's public");
    }
    // The world plays the day: exactly the kids the clock named run there.
    w.today = day;
    times::day(&mut w, day);
    let ran: Vec<u32> = kids
        .iter()
        .copied()
        .filter(|&k| w.times.of(k).iter().any(|t| t.date == day && t.at == times::At::Regional))
        .collect();
    assert_eq!(ran, goes, "the showcase's runners are the clock's");
    // An offer of yours ends the clock: the choice is made.
    let k = kids[1];
    let i = scouting::place(&w, k).unwrap();
    w.people[i].cal.offers.push(prog);
    assert!(window::read(&w, k).is_none());
    // A kid the world rates already has none either.
    let i2 = scouting::place(&w, kids[2]).unwrap();
    w.people[i2].stars = 4;
    assert!(window::read(&w, kids[2]).is_none());
}

#[test]
fn your_coordinator_writes_once_when_a_valued_kid_has_ten_days() {
    let (mut w, prog, kids, day, ga) = ready();
    let d = w.today;
    let goes: Vec<u32> = kids
        .iter()
        .copied()
        .filter(|&k| times::regional_goes(&w, &w.people[scouting::place(&w, k).unwrap()], day, ga))
        .collect();
    let (valued, plain) = (goes[0], goes[1]);
    // A lead you were told can play for you is valued; a lead with no claim
    // you never worked isn't.
    leads::add(&mut w, lead(valued, d, Some(1)));
    leads::add(&mut w, lead(plain, d, None));
    let memos = |w: &World| -> Vec<(String, Vec<u32>)> {
        let mails = &w.career.as_ref().unwrap().desk.mails;
        mails
            .iter()
            .filter(|m| m.subject.contains("before every staff sees him"))
            .map(|m| (m.subject.clone(), m.ids.clone()))
            .collect()
    };
    window::day(&mut w, prog, d);
    let m = memos(&w);
    println!("{m:?}");
    assert_eq!(m.len(), 1, "one memo, for the valued kid");
    assert_eq!(m[0].1, vec![valued], "it opens his page");
    assert!(m[0].0.contains("7 days"), "{}", m[0].0);
    // Not again for the same date.
    w.today = d.add(1);
    window::day(&mut w, prog, d.add(1));
    assert_eq!(memos(&w).len(), 1, "once a date");
    let _ = plain;
}
