//! The clock on the choice (developer's loop lane DL5,
//! `world/ground/window.rs`): the dates a kid's clock names are the dates
//! the world plays, for kids found on Ground or not, and your coordinator
//! writes once a week, one list, when ones you value have ten days or fewer.

use crate::calendar::Date;
use crate::same::Same;
use crate::world::combines::{self, Stop};
use crate::world::ground::leads::{self, How, Lead};
use crate::world::ground::window::{self, Kind};
use crate::world::scouting::{self, readers};
use crate::world::times;
use crate::world::{World, geo};

/// The tiny college seat, five days before the open combine nearest a high
/// school, with twenty two-star juniors there whose families can make the
/// trip.
fn ready() -> (World, usize, Vec<u32>, Date, Stop) {
    let (mut w, prog, h, _) = super::ground_leads::world();
    w.front_office.college.board.clear();
    w.ground.leads.clear();
    let y = w.today.year() + 1;
    let school = &w.high_schools[h];
    let (state, town) = (school.state, geo::place(school.state, &school.town));
    let stop = combines::stops(y)
        .into_iter()
        .min_by(|a, b| geo::miles_between(town, a.place()).same_cmp(&geo::miles_between(town, b.place())))
        .unwrap();
    let day = stop.date;
    let picks: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].college != Some(prog)).skip(3).take(20).collect();
    let mut kids = Vec::new();
    for i in picks {
        let q = &mut w.people[i];
        q.stage = crate::world::Stage::HighSchool;
        q.college = None;
        q.class_of = y + 1;
        q.hs = h;
        q.home_state = state;
        q.stars = 2;
        q.bg.money = 1.0;
        q.cal.signed = None;
        q.cal.commit = None;
        q.cal.offers.clear();
        q.cal.early_offers.clear();
        kids.push(q.player.id);
    }
    w.today = day.add(-5);
    (w, prog, kids, day, stop)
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
        clock: None,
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
    let (mut w, prog, kids, day, stop) = ready();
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
        .filter(|&k| times::combine_goes(&w, &w.people[scouting::place(&w, k).unwrap()], &stop))
        .collect();
    assert!(!goes.is_empty() && goes.len() < kids.len(), "some go: {} of {}", goes.len(), kids.len());
    for &k in &kids {
        let c = window::read(&w, k).expect("a clock on a kid you're ahead on");
        let at = c.events.iter().find(|e| e.date == day);
        assert_eq!(at.is_some(), goes.contains(&k), "the clock names the combine only for a kid who goes");
        if let Some(e) = at {
            assert_eq!(e.kind, Kind::Combine(stop.index()));
            // A combine's time is the paper's: everyone two days on (2010 on).
            assert_eq!(e.public, day.add(2));
            assert_eq!(c.next().unwrap().date, day, "the combine is his first public date");
            assert_eq!(c.days(), Some(7));
            let line = window::line(&w, &c);
            println!("{line}");
            assert!(line.contains(&stop.name()), "{line}");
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
    assert_eq!(ran, goes, "the combine's runners are the clock's");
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
fn your_coordinator_writes_one_list_a_week_for_the_kids_you_value() {
    let (mut w, prog, kids, day, stop) = ready();
    // The combine is on a Sunday and public two days on, so the Monday six
    // days before it is the list's day.
    let mon = day.add(-6).on_or_after(crate::calendar::Weekday::Mon);
    let goes: Vec<u32> = kids
        .iter()
        .copied()
        .filter(|&k| times::combine_goes(&w, &w.people[scouting::place(&w, k).unwrap()], &stop))
        .collect();
    assert!(goes.len() > 5, "{}", goes.len());
    let (valued, plain, late, last) = (goes[..3].to_vec(), goes[3], goes[4], goes[5]);
    let memos = |w: &World| -> Vec<crate::world::desk::Mail> {
        let mails = &w.career.as_ref().unwrap().desk.mails;
        mails.iter().filter(|m| m.subject.contains("before every staff sees")).cloned().collect()
    };
    let public = day.add(2);
    // A lead you were told can play for you is valued; a lead with no claim
    // you never worked isn't.
    for &k in &valued {
        leads::add(&mut w, lead(k, mon, Some(1)));
    }
    leads::add(&mut w, lead(plain, mon, None));
    // Days that can wait for Monday's list do.
    w.today = mon.add(-1);
    assert!(public > mon);
    window::day(&mut w, prog, mon.add(-1));
    assert!(memos(&w).is_empty(), "Monday's list is in time");
    w.today = mon;
    window::day(&mut w, prog, mon);
    let m = memos(&w);
    assert_eq!(m.len(), 1, "one memo for the three");
    println!("{}\n{:#?}\n{:#?}", m[0].subject, m[0].body, m[0].table);
    let mut ids = m[0].ids.clone();
    ids.sort_unstable();
    let mut want = valued.clone();
    want.sort_unstable();
    assert_eq!((ids, m[0].count), (want, 3));
    assert_eq!(m[0].table.len(), 4, "a header and a row a kid");
    assert!(m[0].table.iter().all(|r| r.len() == m[0].table[0].len()));
    assert!(m[0].table[1][3].contains(&format!("({} days)", mon.days_to(public))), "{:?}", m[0].table[1]);
    // Not again for the same date, the day after or on the days that follow.
    for k in 1..4 {
        w.today = mon.add(k);
        window::day(&mut w, prog, mon.add(k));
    }
    assert_eq!(memos(&w).len(), 1, "once a date");
    // Two you find midweek who run before the next Monday's list are told at
    // once: one memo for both.
    for k in [late, last] {
        leads::add(&mut w, lead(k, mon.add(3), Some(1)));
    }
    for k in 3..8 {
        w.today = mon.add(k);
        window::day(&mut w, prog, mon.add(k));
    }
    let m = memos(&w);
    assert_eq!(m.len(), 2, "{:?}", m.iter().map(|m| (&m.subject, m.date)).collect::<Vec<_>>());
    assert_eq!((m[1].count, m[1].date), (2, mon.add(3)));
    // Once he has been seen, his next dates this season are no news.
    for k in 8..40 {
        w.today = mon.add(k);
        window::day(&mut w, prog, mon.add(k));
    }
    let of = memos(&w).iter().filter(|m| m.ids.iter().any(|i| valued.contains(i))).count();
    assert_eq!(of, 1, "told once a season");
}

/// A kid you find midweek whose camp comes before the next Monday can't
/// wait for its list.
#[test]
fn a_kid_too_late_for_mondays_list_is_told_at_once() {
    let (mut w, prog, kids, ..) = ready();
    let camp = Date::nth_weekday(w.today.year(), 6, crate::calendar::Weekday::Sat, 2);
    let wed = camp.add(-3);
    w.today = wed;
    leads::add(&mut w, lead(kids[0], wed, Some(1)));
    w.scouting.dept.asks.push((kids[0], scouting::Kind::Camp, wed));
    window::day(&mut w, prog, wed);
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let m = mails.iter().find(|m| m.subject.contains("before every staff sees him")).expect("his memo, on Wednesday");
    assert_eq!((m.ids.clone(), m.date), (vec![kids[0]], wed));
}

#[test]
fn one_kid_alone_keeps_his_own_words() {
    let (mut w, prog, kids, day, stop) = ready();
    let mon = day.add(-6).on_or_after(crate::calendar::Weekday::Mon);
    let k = kids
        .iter()
        .copied()
        .find(|&k| times::combine_goes(&w, &w.people[scouting::place(&w, k).unwrap()], &stop))
        .unwrap();
    leads::add(&mut w, lead(k, mon, Some(1)));
    w.today = mon;
    window::day(&mut w, prog, mon);
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let m = mails.iter().find(|m| m.subject.contains("before every staff sees him")).expect("his memo");
    assert_eq!((m.ids.clone(), m.about, m.table.len()), (vec![k], Some((0, k)), 0));
    assert!(m.subject.contains(&format!("{} days", mon.days_to(day.add(2)))), "{}", m.subject);
}
