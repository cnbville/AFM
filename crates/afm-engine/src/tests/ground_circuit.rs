//! National recruiting lane NR6: 7v7 directors and trainers send their
//! sheets to the staffs they know, wherever they are
//! (`world/ground/circuit.rs`).

use super::ground_leads::world;
use crate::calendar::Date;
use crate::world::World;
use crate::world::background::Bloodline;
use crate::world::ethnicity::Ethnicity;
use crate::world::former::{Former, Life, Played};
use crate::world::ground::leads::{self, How};
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{Holder, Memory, Moment, Who, circuit, people};
use crate::world::scouting::dept::Look;

fn idx(w: &World, id: u32) -> usize {
    crate::world::scouting::place(w, id).unwrap()
}

/// A 7v7 director or trainer in another state than your campus, where
/// the kids' school is too, who never played for you or your school.
pub(super) fn man(w: &mut World, prog: usize, h: usize, id: u32, life: Life) -> Who {
    let home = w.programs[prog].state;
    let far = (0..w.states.len()).find(|&s| s != home).unwrap();
    w.high_schools[h].state = far;
    let season = w.dates.season;
    let f = Former {
        id,
        name: "Darnell Price".into(),
        ethnicity: Ethnicity::Black,
        born: Date::ymd(season - 38, 5, 1),
        home_state: far as u8,
        hs: 0,
        played: Played {
            pos: crate::positions::Position::WR,
            grade: 0,
            div: 0,
            college: None,
            last: season - 16,
            former: None,
        },
        colleges: Vec::new(),
        clubs: Vec::new(),
        coached_by: Vec::new(),
        life,
        since: (season - 10) as i16,
        coach: None,
        area: far as u8,
        eye: 12,
        straight: 12,
        iq: 60,
        lead: 12,
        agent: None,
    };
    let k = w.formers.list.binary_search_by_key(&id, |x| x.id).unwrap_err();
    w.formers.list.insert(k, f);
    if life == Life::Camp { Who::SevenOnSeven(id) } else { Who::Trainer(id) }
}

/// Your program's memory with him at a level's points, met long ago.
pub(super) fn stand(w: &mut World, prog: usize, who: Who, points: f32) {
    let d = w.today;
    let ph = Holder::Program(prog as u32);
    let m = w.ground.entry(who, ph, || Memory::new(who, ph, 0.0, d));
    m.points = points;
    m.contacts = 6;
    m.met = d.add(-6 * 365);
    m.known_since = Some(d.add(-4 * 365));
}

/// The class tables: the kids' film above everyone (`film`) or below
/// everyone, their ceilings the other way.
pub(super) fn tables(w: &mut World, kids: &[u32], film: bool) {
    let season = w.dates.season;
    let (a, b) = if film { (-1.0e9, 1.0e9) } else { (1.0e9, -1.0e9) };
    let by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![a; 1000])).collect();
    let ceil: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![b; 1000])).collect();
    let h = w.people[idx(w, kids[0])].hs;
    let mut map = std::collections::HashMap::new();
    map.insert(h, kids.iter().map(|&id| idx(w, id)).collect::<Vec<usize>>());
    w.ground.classes = leads::Classes { day: Some(w.today), by, ceil, kids: map };
    for &id in kids {
        let i = idx(w, id);
        // A true reason to project, and a spot a 7v7 team carries.
        w.people[i].family.bloodline = Bloodline::NflPlayer;
        w.people[i].player.position = crate::positions::Position::WR;
    }
}

fn mails<'a>(w: &'a World, start: &str) -> Vec<&'a crate::world::desk::Mail> {
    w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject.starts_with(start)).collect()
}

#[test]
fn a_known_director_far_away_pushes_his_best_now_kids() {
    let (mut w, prog, h, kids) = world();
    let who = man(&mut w, prog, h, 4_100_000_001, Life::Camp);
    assert_ne!(w.high_schools[h].state, w.programs[prog].state, "another state");
    stand(&mut w, prog, who, 30.0);
    tables(&mut w, &kids, true);
    let d = w.today;
    assert!(circuit::knows_you(&w, prog, who, d));
    let list: Vec<usize> = kids.iter().map(|&id| idx(&w, id)).collect();
    let sent = circuit::sheet(&mut w, prog, who, &list, d);
    assert_eq!(sent.names, 3);
    assert_eq!(sent.pushed.len(), 3.min(circuit::PUSH), "his best now, on film");
    for &id in &sent.pushed {
        let l = leads::lead(&w, id).unwrap();
        println!("{}", l.said);
        assert_eq!(l.how, How::Sheet);
        assert_eq!(l.from, Some(who));
        assert_eq!(l.level, Level::Known as u8);
        assert!(!l.projected);
        assert!(w.scouting.dept.asks.iter().any(|a| a.0 == id), "the sheet carries his tape");
    }
    let m = mails(&w, "His ");
    assert_eq!(m.len(), 1, "one email, his sheet");
    println!("{} | {:?} | {:?}", m[0].subject, m[0].why, m[0].body);
    assert!(m[0].subject.contains("7v7 roster"));
    assert!(m[0].body[0].starts_with("\"Coach"), "{}", m[0].body[0]);
    assert_eq!(m[0].why[1], "Known with your staff");
    assert_eq!(m[0].minute, people::makeup(&w, who).hour);
}

#[test]
fn only_a_trusted_man_tells_you_about_the_raw_one() {
    let (mut w, prog, h, kids) = world();
    let who = man(&mut w, prog, h, 4_100_000_002, Life::Trainer);
    stand(&mut w, prog, who, 30.0);
    tables(&mut w, &kids, false);
    w.scouting.dept.reach_look = Look::Now;
    let d = w.today;
    let list: Vec<usize> = kids.iter().map(|&id| idx(&w, id)).collect();
    // Known: raw kids only, and he pushes his best now. Nothing for you,
    // and your staff sorting for the best now flags none of them.
    let sent = circuit::sheet(&mut w, prog, who, &list, d);
    assert!(sent.pushed.is_empty() && sent.flagged.is_empty(), "{sent:?}");
    assert!(mails(&w, "His ").is_empty(), "no email when nothing came of it");
    // Trusted: he names the raw one he believes in, with his reasons.
    stand(&mut w, prog, who, 60.0);
    let sent = circuit::sheet(&mut w, prog, who, &list, d);
    assert_eq!(sent.pushed.len(), circuit::RAW);
    let l = leads::lead(&w, sent.pushed[0]).unwrap();
    println!("{}", l.said);
    assert!(l.projected && l.how == How::Sheet && l.level == Level::Trusted as u8);
    assert!(l.said.len() > 100, "his reasons and the truth: {}", l.said);
    let m = mails(&w, "His clients");
    assert_eq!(m.len(), 1);
    assert!(m[0].body.iter().any(|b| b.contains("more on the sheet")), "{:?}", m[0].body);
}

#[test]
fn your_staff_flags_the_raw_kids_off_his_sheet() {
    let (mut w, prog, h, kids) = world();
    let who = man(&mut w, prog, h, 4_100_000_003, Life::Camp);
    stand(&mut w, prog, who, 30.0);
    tables(&mut w, &kids, false);
    w.scouting.dept.reach_look = Look::Projection;
    let d = w.today;
    let list: Vec<usize> = kids.iter().map(|&id| idx(&w, id)).collect();
    let sent = circuit::sheet(&mut w, prog, who, &list, d);
    assert!(sent.pushed.is_empty(), "a Known director pushes no raw kid");
    assert_eq!(sent.flagged.len(), circuit::STAFF_FLAGS);
    for &id in &sent.flagged {
        let l = leads::lead(&w, id).unwrap();
        assert_eq!(l.how, How::Sheet);
        assert!(l.from.is_none() && l.tipper.is_some(), "your staffer's find");
        assert!(l.projected);
        let looks = w.scouting.dept.looks.get(&id).unwrap();
        assert!(looks.iter().any(|x| x.kind == crate::world::scouting::Kind::HsFilm), "his full tape watched");
    }
    let memo = mails(&w, "Off ");
    assert_eq!(memo.len(), 1);
    println!("{:?}", memo[0].body);
    assert!(memo[0].body[0].contains("all 3 kids"), "{}", memo[0].body[0]);
    // The director's sheet came too: what came of it is your staff's.
    assert_eq!(mails(&w, "His ").len(), 1);
}

#[test]
fn no_sheet_from_a_stranger_or_a_man_with_a_grudge() {
    let (mut w, prog, h, kids) = world();
    let who = man(&mut w, prog, h, 4_100_000_004, Life::Camp);
    let d = w.today;
    assert_eq!(standing::level(&w, prog, who), Level::Stranger);
    assert!(!circuit::knows_you(&w, prog, who, d));
    stand(&mut w, prog, who, 40.0);
    assert!(circuit::knows_you(&w, prog, who, d));
    let bad =
        Moment { date: d, words: "You never called back.".into(), good: false, big: true, holds_to: Some(d.add(900)) };
    w.ground.get_mut(who, Holder::Program(prog as u32)).unwrap().keep(bad);
    assert!(!circuit::knows_you(&w, prog, who, d), "a grudge holds his sheet");
    let _ = kids;
}

#[test]
fn he_sends_on_his_day_in_his_months_with_his_own_kids() {
    let (mut w, prog, h, kids) = world();
    let who = man(&mut w, prog, h, 4_100_000_005, Life::Camp);
    stand(&mut w, prog, who, 30.0);
    tables(&mut w, &kids, true);
    // The only 7v7 man in the kids' state: they're his team.
    let st = w.high_schools[h].state;
    for f in &mut w.formers.list {
        if f.life == Life::Camp && f.area as usize == st && f.id != 4_100_000_005 {
            f.area = w.programs[prog].state as u8;
        }
    }
    let theirs = people::kids_of(&w, &[who]);
    for &id in &kids {
        let i = idx(&w, id);
        assert_eq!(people::seven_of(&w, i), Some(who), "one rule");
        assert!(theirs[&who].contains(&i));
    }
    let day = circuit::his_day(&w, who);
    let year = w.today.parts().0;
    // Not his month, not his day.
    circuit::day(&mut w, Date::ymd(year, 4, day));
    circuit::day(&mut w, Date::ymd(year, 3, if day == 1 { 2 } else { day - 1 }));
    assert!(kids.iter().all(|&id| leads::lead(&w, id).is_none()));
    circuit::day(&mut w, Date::ymd(year, 3, day));
    assert!(kids.iter().any(|&id| leads::lead(&w, id).is_some_and(|l| l.how == How::Sheet)), "his spring roster");
}
