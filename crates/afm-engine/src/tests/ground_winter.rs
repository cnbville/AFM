//! Summer start lane SS3 (`docs/design/summer-start.md`, gap 4): while
//! Ground waits behind its lock your recruiting coordinator takes what
//! would have rung you, his Monday memo says what he did with it, the leads
//! wait for you, and the guide to your ground comes the day it opens.

use super::{ground_campaign, ground_circuit, ground_from_away, ground_leads, ground_movers, ground_tree};
use crate::calendar::Date;
use crate::world::World;
use crate::world::desk::Mail;
use crate::world::former::Life;
use crate::world::ground::leads::{self, End, How};
use crate::world::ground::news::{self, What};
use crate::world::ground::standing::{self, Contact, Level};
use crate::world::ground::{self, circuit, from_away, movers, people, tree, week};
use crate::world::scouting::{self, Kind, readers};

/// The tiny seat as a career that started on 15 July, on 8 October.
fn locked(w: &mut World) -> Date {
    let y = w.dates.season;
    w.career.as_mut().unwrap().started = Date::ymd(y, 7, 15);
    w.today = Date::ymd(y, 10, 8);
    assert_eq!(ground::first_winter(w), Some(Date::ymd(y + 1, 1, 16)));
    assert!(ground::staff_only(w, w.today));
    w.today
}

fn coord(w: &World, prog: usize) -> usize {
    week::coordinator(w, prog).expect("a recruiting coordinator")
}

fn mails(w: &World) -> &[Mail] {
    &w.career.as_ref().unwrap().desk.mails
}

fn memo(w: &World) -> &Mail {
    let v: Vec<&Mail> = mails(w).iter().filter(|m| m.subject.starts_with("What came in for you")).collect();
    assert_eq!(v.len(), 1, "one memo a week");
    println!("{} | {} | {:?}", v[0].from, v[0].subject, v[0].body);
    v[0]
}

#[test]
fn your_coordinator_takes_your_trees_call_and_the_sheet_in_one_memo() {
    let (mut w, prog, h, kids) = ground_leads::world();
    let d = locked(&mut w);
    let me = w.career.as_ref().unwrap().coach;
    let co = coord(&w, prog);
    assert_ne!(co, me);
    let (who, c) = ground_tree::far_coach(&mut w, prog, h);
    ground_tree::former(&mut w, 4_000_000_001, "Marcus Bell", Some(c as u32), Life::Coaching);
    ground_tree::tree_row(&mut w, who, 40.0, true);
    ground_tree::raw_kids(&mut w, &kids[..2]);
    let before = mails(&w).len();
    assert!(tree::call(&mut w, prog, me, who, h, d));
    for &id in &kids[..2] {
        let l = leads::lead(&w, id).expect("on the map for you");
        assert_eq!((l.how, l.from, l.man), (How::Tree, Some(who), Some(co as u32)), "he heard it, not you");
        assert!(w.scouting.dept.asks.iter().any(|a| a.0 == id && a.1 == Kind::HsFilm), "he asked for the tape");
        assert!(!w.scouting.dept.looks.contains_key(&id), "a Known man told him nothing about the kid's character");
    }
    // A trainer's sheet the same week joins the same memo.
    let man = ground_circuit::man(&mut w, prog, h, 4_100_000_001, Life::Camp);
    ground_circuit::stand(&mut w, prog, man, 60.0);
    ground_circuit::tables(&mut w, &kids[2..], true);
    let i = scouting::place(&w, kids[2]).unwrap();
    let sent = circuit::sheet(&mut w, prog, man, &[i], d);
    assert_eq!(sent.pushed, vec![kids[2]]);
    let look = &w.scouting.dept.looks[&kids[2]];
    assert_eq!(look[0].who, readers::COACH + co as u32, "a Trusted man told your coordinator the truth");
    assert_eq!(mails(&w).len(), before + 1, "nobody rings you");
    let m = memo(&w);
    assert_eq!(m.date, crate::world::desk::digest_day(d));
    assert_eq!((m.from.as_str(), m.role.as_str()), (w.coaches[co].name.as_str(), "Recruiting coordinator"));
    assert_eq!((m.count, m.body.len()), (2, 3));
    assert!(m.body[1].starts_with(&people::name(&w, who)) && m.body[1].contains("called for you about [[p:"));
    assert!(m.body[1].contains("He played linebacker for you at"), "who he is to you: {}", m.body[1]);
    assert!(m.body[1].ends_with("They're on our leads and I've asked for the tape."), "{}", m.body[1]);
    assert!(m.body[2].contains("sent his sheet and pushed [[p:"), "{}", m.body[2]);
    assert!(kids.iter().all(|k| m.ids.contains(k)));
}

#[test]
fn a_movers_coach_and_a_home_coach_get_your_coordinator_too() {
    let (mut w, prog, h, kids) = ground_leads::world();
    let d = locked(&mut w);
    let me = w.career.as_ref().unwrap().coach;
    let co = coord(&w, prog);
    let (j, who) = ground_movers::juco(&mut w, prog);
    ground_movers::to_juco(&mut w, j, &kids[..1]);
    ground_movers::class(&mut w, &kids[..1], false);
    ground_circuit::stand(&mut w, prog, who, 60.0);
    let before = mails(&w).len();
    assert!(movers::call(&mut w, prog, me, who, d));
    assert_eq!(leads::lead(&w, kids[0]).unwrap().man, Some(co as u32));
    let hs = people::head_coach_of(&w, h).unwrap();
    ground_circuit::stand(&mut w, prog, hs, 95.0);
    let mut n = news::make(&w, kids[1], What::Grew(25), "He grew 2.5 inches.".into(), d, Some(hs), h, None, 1);
    (n.you.day, n.you.level, n.place) = (d, Level::Home as u8, 1);
    news::keep(&mut w, n);
    news::deliver(&mut w, prog, d);
    assert_eq!(leads::lead(&w, kids[1]).unwrap().how, How::Called);
    assert_eq!(mails(&w).len(), before + 1, "nobody rings you");
    let m = memo(&w);
    assert!(m.body[1].contains("freshman") && m.body[1].contains(&people::org(&w, who).unwrap()), "{}", m.body[1]);
    assert!(m.body[2].contains("Wanted you to hear it first.\" He's on our leads."), "{}", m.body[2]);
}

#[test]
fn a_players_name_from_home_is_in_the_memo() {
    let (mut w, prog, _, kids) = ground_leads::world();
    let (ha, _) = ground_from_away::away_schools(&w, prog);
    let man = ground_from_away::staff_man(&w, prog);
    ground_from_away::players_from(&mut w, prog, ha, 4, man);
    ground_from_away::raw_kids(&mut w, &kids.iter().map(|&k| (k, ha)).collect::<Vec<_>>());
    let d = ground_from_away::back(&w);
    // The season's first winter: a job taken the July before.
    w.career.as_mut().unwrap().started = Date::ymd(d.year() - 1, 7, 15);
    assert!(ground::staff_only(&w, d) == (d < Date::ymd(d.year(), 1, 16)));
    from_away::day(&mut w, prog, d);
    let named = kids.iter().filter(|&&k| leads::lead(&w, k).is_some()).count();
    assert!(named > 0);
    assert!(!mails(&w).iter().any(|m| m.subject.contains("from home")));
    let m = memo(&w);
    assert_eq!(m.count as usize, named);
    assert!(m.body[1].contains("with a name from home: [[p:"), "{}", m.body[1]);
}

#[test]
fn a_new_level_and_a_slipping_town_are_lines_in_the_weekly_digest() {
    let (mut w, prog, h, _) = ground_leads::world();
    let d = locked(&mut w);
    let co = coord(&w, prog);
    let who = people::head_coach_of(&w, h).unwrap();
    let mut day = d;
    while standing::level(&w, prog, who) < Level::Known {
        standing::contact(&mut w, prog, Some(co), who, Contact::Visit, 1.0, day);
        day = day.add(7);
        w.today = day;
        assert!(day < Date::ymd(d.year() + 1, 1, 16), "the staff's visits make him Known before the opening");
    }
    assert!(!mails(&w).iter().any(|m| m.subject == "Call me any time"), "he told your man, not you");
    let digest = mails(&w).iter().find(|m| m.subject.starts_with("Your ground this week")).expect("a digest");
    println!("{:?}", digest.body);
    assert!(digest.body.iter().any(|b| b.contains(&people::name(&w, who)) && b.ends_with("is Known with us now.")));
}

#[test]
fn his_leads_wait_for_the_opening_and_then_go_cold_as_any() {
    let (mut w, prog, h, kids) = ground_leads::world();
    let d = locked(&mut w);
    let me = w.career.as_ref().unwrap().coach;
    let (who, _) = ground_tree::far_coach(&mut w, prog, h);
    ground_tree::tree_row(&mut w, who, 40.0, false);
    ground_tree::raw_kids(&mut w, &kids[..1]);
    assert!(tree::call(&mut w, prog, me, who, h, d));
    w.scouting.dept.asks.clear();
    let opens = ground::first_winter(&w).unwrap();
    let cold = |w: &mut World, day: Date| {
        w.today = day;
        leads::day(w, day);
        leads::lead(w, kids[0]).unwrap().closed.as_ref().map(|c| c.why)
    };
    assert!(d.days_to(opens) > leads::COLD_DAYS);
    assert_eq!(cold(&mut w, opens), None, "it waited on the map for you");
    assert_eq!(cold(&mut w, opens.add(leads::COLD_DAYS)), None);
    assert_eq!(cold(&mut w, opens.add(leads::COLD_DAYS + 1)), Some(End::Cold), "two months to work him");
}

#[test]
fn the_guide_comes_the_day_ground_opens_and_the_phone_is_yours_again() {
    let year = 2038;
    let (mut w, prog) = ground_campaign::college(year + 1);
    let start = Date::ymd(year - 1, 7, 15);
    w.career.as_mut().unwrap().started = start;
    w.folk.mine.since = Some(start);
    let opens = Date::ymd(year, 1, 16);
    ground_campaign::run(&mut w, start, opens.add(-1));
    assert!(w.ground.campaign.guide.door.is_none(), "no guide to a locked map");
    assert!(!mails(&w).iter().any(|m| m.subject == "Our ground"));
    ground_campaign::run(&mut w, opens, opens);
    let g = &w.ground.campaign.guide;
    assert!(g.on && g.door == Some(opens), "{g:?}");
    let m = mails(&w).iter().find(|m| m.subject == "Our ground").expect("his guide");
    assert!(m.body[0].contains("the staff worked our ground without you"), "{:?}", m.body);
    let me = w.career.as_ref().unwrap().coach;
    assert_eq!(standing::taker(&w, prog, me, opens), (me, false));
    assert_eq!(standing::taker(&w, prog, me, opens.add(-1)), (coord(&w, prog), true));
}
