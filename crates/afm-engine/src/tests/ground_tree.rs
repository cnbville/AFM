//! National recruiting lane NR3: your coaching tree calls you from
//! wherever he coaches, grows by itself and holds at Known
//! (`world/ground/tree.rs`, `standing.rs`).

use super::ground_leads::world;
use crate::calendar::Date;
use crate::world::World;
use crate::world::background::Bloodline;
use crate::world::ethnicity::Ethnicity;
use crate::world::former::{Former, Life, Played};
use crate::world::ground::leads::{self, How, Lead};
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{Holder, Memory, Moment, Who, people, projection, tree};

fn idx(w: &World, id: u32) -> usize {
    crate::world::scouting::place(w, id).unwrap()
}

fn you(w: &World) -> usize {
    w.career.as_ref().unwrap().coach
}

/// Your own memory with a man of your tree (an old player, or a man who
/// learned under you), met long ago.
pub(super) fn tree_row(w: &mut World, who: Who, points: f32, player: bool) {
    let d = w.today;
    let yh = Holder::Coach(you(w) as u32);
    let m = w.ground.entry(who, yh, || Memory::new(who, yh, 0.0, d));
    m.points = points;
    m.contacts = 6;
    m.met = d.add(-6 * 365);
    m.known_since = Some(d.add(-4 * 365));
    if player {
        m.roots.old_player = true;
    } else {
        m.roots.tree = true;
    }
}

/// A former player you coached at your program, a linebacker, who now
/// coaches (`coach`) or trains kids.
pub(super) fn former(w: &mut World, id: u32, name: &str, coach: Option<u32>, life: Life) {
    let (you, prog, season) = (you(w), w.seat.and_then(|s| s.program).unwrap(), w.dates.season);
    let f = Former {
        id,
        name: name.into(),
        ethnicity: Ethnicity::White,
        born: Date::ymd(season - 27, 5, 1),
        home_state: 0,
        hs: 0,
        played: Played {
            pos: crate::positions::Position::LB,
            grade: 0,
            div: 0,
            college: Some(prog),
            last: season - 4,
            former: None,
        },
        colleges: vec![(prog as u16, (season - 7) as i16, (season - 4) as i16)],
        clubs: Vec::new(),
        coached_by: vec![you as u32],
        life,
        since: (season - 3) as i16,
        coach,
        area: 0,
        eye: 12,
        straight: 12,
        iq: 60,
        lead: 12,
        agent: None,
    };
    let k = w.formers.list.binary_search_by_key(&id, |x| x.id).unwrap_err();
    w.formers.list.insert(k, f);
}

/// Each class's film full of better kids and its ceilings full of worse
/// ones: a kid is worth naming only on what he'll be (as lane DL1's test).
fn raw_classes(w: &mut World, kids: &[u32]) {
    let season = w.dates.season;
    let h = w.people[idx(w, kids[0])].hs;
    let by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![1.0e9; 1000])).collect();
    let ceil: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![-1.0e9; 1000])).collect();
    let list: Vec<usize> = kids.iter().map(|&id| idx(w, id)).collect();
    let mut map = std::collections::HashMap::new();
    map.insert(h, list);
    w.ground.classes = leads::Classes { day: Some(w.today), by, ceil, kids: map };
}

/// Raw kids with a true reason to project (their fathers played in the
/// league), none a kicker (a leg is found, not projected).
pub(super) fn raw_kids(w: &mut World, kids: &[u32]) {
    for &id in kids {
        let i = idx(w, id);
        w.people[i].family.bloodline = Bloodline::NflPlayer;
        if w.people[i].player.position.kicks() {
            w.people[i].player.position = crate::positions::Position::WR;
        }
    }
    raw_classes(w, kids);
}

/// The school's head coach, his school moved to a state that isn't yours.
pub(super) fn far_coach(w: &mut World, prog: usize, h: usize) -> (Who, usize) {
    let home = w.programs[prog].state;
    let far = (0..w.states.len()).find(|&s| s != home).unwrap();
    w.high_schools[h].state = far;
    let c = w.high_schools[h].coach.unwrap();
    (Who::Coach(c as u32), c)
}

/// The first day of the next month.
fn next_first(d: Date) -> Date {
    let (y, m, _) = d.parts();
    if m == 12 { Date::ymd(y + 1, 1, 1) } else { Date::ymd(y, m + 1, 1) }
}

#[test]
fn your_old_player_calls_about_his_raw_kids_from_wherever_he_coaches() {
    let (mut w, prog, h, kids) = world();
    let me = you(&w);
    assert!(standing::holders(&w, prog).contains(&Holder::Coach(me as u32)), "you hold your staff's ground");
    let (who, c) = far_coach(&mut w, prog, h);
    assert_ne!(w.high_schools[h].state, w.programs[prog].state);
    former(&mut w, 4_000_000_001, "Marcus Bell", Some(c as u32), Life::Coaching);
    tree_row(&mut w, who, 40.0, true);
    raw_kids(&mut w, &kids);
    let d = w.today;
    assert_eq!(standing::level(&w, prog, who), Level::Known);
    assert!(tree::call(&mut w, prog, me, who, h, d), "a Known old player calls");
    let named: Vec<&Lead> = kids.iter().filter_map(|&id| leads::lead(&w, id)).collect();
    assert_eq!(named.len(), kids.len().min(tree::NAMES));
    for l in &named {
        println!("{}", l.said);
        assert_eq!(l.how, How::Tree);
        assert_eq!(l.from, Some(who));
        assert_eq!(l.man, Some(me as u32), "you heard it: the find is yours");
        assert_eq!(l.level, Level::Known as u8);
        assert!(l.projected, "his film alone wouldn't: he names what the kid will be");
        assert_eq!(l.claim, Some(2));
        // A true reason, his two strongest in his words (as lane DL1's).
        let eye = people::makeup(&w, who).eye as f64;
        let why = projection::why(&w, idx(&w, l.kid), eye, projection::teller_key(Some(who), 0));
        assert!(!why.is_empty() && l.said.len() > 100, "his reasons in his words: {}", l.said);
    }
    // His call goes into the week's list of calls, a row a kid, with who he
    // is to you.
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids.contains(&kids[0])).expect("his call");
    println!("{} | {:?}", mail.subject, mail.table);
    assert_eq!(mail.subject, format!("This week's calls: {} kids", named.len()));
    assert_eq!(mail.date, crate::world::desk::digest_day(d), "on Monday, with the week's other digests");
    assert_eq!(mail.table.len(), 1 + named.len(), "a head row and one a kid");
    assert!(mail.table[1][2].starts_with("\"Coach"), "his first words go with the first kid: {}", mail.table[1][2]);
    let caller = &mail.table[1][1];
    assert!(caller.contains("He played linebacker for you at"), "{caller}");
    assert!(caller.contains(" now, in "), "{caller}");
    // Once a month at most.
    assert!(!tree::call(&mut w, prog, me, who, h, d));
    // Known gets his real list: no tape before you ask.
    assert!(!w.scouting.dept.asks.iter().any(|a| a.0 == kids[0]));
}

#[test]
fn a_trusted_man_of_your_tree_sends_the_truth_and_the_tape() {
    let (mut w, prog, h, kids) = world();
    let me = you(&w);
    let (who, c) = far_coach(&mut w, prog, h);
    w.coaches[c].mentor = Some(me);
    tree_row(&mut w, who, 60.0, false);
    raw_kids(&mut w, &kids);
    let d = w.today;
    assert!(tree::call(&mut w, prog, me, who, h, d));
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids.contains(&kids[0])).expect("his call");
    assert!(mail.table[1][1].contains("He learned the job under you"), "{}", mail.table[1][1]);
    let l = leads::lead(&w, kids[0]).unwrap();
    assert_eq!(l.level, Level::Trusted as u8);
    assert!(l.said.len() > 120, "the truth about him: {}", l.said);
    assert!(w.scouting.dept.asks.iter().any(|a| a.0 == kids[0]), "his tape before you ask");
}

#[test]
fn no_call_from_a_stranger_a_grudge_or_about_a_kid_you_have() {
    let (mut w, prog, h, kids) = world();
    let me = you(&w);
    let (who, c) = far_coach(&mut w, prog, h);
    former(&mut w, 4_000_000_002, "Dwayne Price", Some(c as u32), Life::Coaching);
    raw_kids(&mut w, &kids);
    let d = w.today;
    // A Stranger: a broken word took him below Known.
    tree_row(&mut w, who, 10.0, true);
    assert!(!tree::call(&mut w, prog, me, who, h, d), "a Stranger doesn't call");
    // Known, but he holds a grudge.
    tree_row(&mut w, who, 40.0, true);
    let yh = Holder::Coach(me as u32);
    let bad = Moment { date: d, words: "You ran me off.".into(), good: false, big: true, holds_to: Some(d.add(900)) };
    w.ground.get_mut(who, yh).unwrap().keep(bad);
    assert!(!tree::call(&mut w, prog, me, who, h, d), "a grudge holds his calls");
    w.ground.get_mut(who, yh).unwrap().moments.clear();
    // A kid on your leads already, and a kid every board has (a fourth
    // star): he names the one you don't have.
    let old = Lead {
        kid: kids[0],
        since: d.add(-10),
        how: How::List,
        from: None,
        tipper: None,
        man: None,
        level: 0,
        said: String::new(),
        height: None,
        forty: None,
        clock: None,
        claim: None,
        projected: false,
        news: Vec::new(),
        word: None,
        dropped: false,
        closed: None,
        again: None,
    };
    leads::add(&mut w, old);
    let i2 = idx(&w, kids[2]);
    w.people[i2].stars = 4;
    assert!(tree::call(&mut w, prog, me, who, h, d));
    assert_eq!(leads::lead(&w, kids[0]).unwrap().how, How::List, "his lead stays his first teller's");
    assert_eq!(leads::lead(&w, kids[1]).unwrap().how, How::Tree);
    assert!(leads::lead(&w, kids[2]).is_none(), "a four-star is on every board");
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids.contains(&kids[1])).unwrap();
    assert_eq!(mail.subject, format!("This week's calls: {}", w.people[idx(&w, kids[1])].name));
}

#[test]
fn he_calls_on_his_own_weekday() {
    let (mut w, prog, h, kids) = world();
    let (who, c) = far_coach(&mut w, prog, h);
    former(&mut w, 4_000_000_003, "Terrell Hayes", Some(c as u32), Life::Coaching);
    tree_row(&mut w, who, 40.0, true);
    raw_kids(&mut w, &kids);
    let day = tree::his_day(&w, who);
    let d0 = w.today;
    let on = (0..7).map(|k| d0.add(k)).find(|x| x.weekday() as usize == day).unwrap();
    let off = (0..7).map(|k| d0.add(k)).find(|x| (x.weekday() as usize) < 5 && x.weekday() as usize != day).unwrap();
    tree::day(&mut w, off);
    assert!(kids.iter().all(|&id| leads::lead(&w, id).is_none()), "not his day");
    tree::day(&mut w, on);
    assert!(kids.iter().any(|&id| leads::lead(&w, id).is_some_and(|l| l.how == How::Tree)), "his day");
}

#[test]
fn a_player_you_coached_who_becomes_a_coach_joins_your_tree() {
    let (mut w, prog, h, _) = world();
    let me = you(&w);
    let d0 = w.today;
    standing::day(&mut w, d0); // day one
    let c = w.high_schools[h].coach.unwrap();
    let who = Who::Coach(c as u32);
    assert!(w.ground.get(who, Holder::Coach(me as u32)).is_none());
    former(&mut w, 4_000_000_004, "Marcus Bell", Some(c as u32), Life::Coaching);
    // A man on your staff today is lane G10's when he leaves, not here.
    let p = &w.programs[prog];
    let mine =
        [p.oc, p.dc].into_iter().flatten().chain(p.position_coaches.iter().copied().flatten()).find(|&k| k != me);
    if let Some(k) = mine {
        former(&mut w, 4_000_000_005, "Staff Man", Some(k as u32), Life::Coaching);
    }
    let first = next_first(d0);
    w.today = first;
    standing::day(&mut w, first);
    let m = w.ground.get(who, Holder::Coach(me as u32)).expect("he joined your tree");
    assert!(m.roots.old_player);
    assert_eq!(m.points, standing::TREE, "coaching high school: Trusted");
    if let Some(k) = mine {
        assert!(w.ground.get(Who::Coach(k as u32), Holder::Coach(me as u32)).is_none(), "on your staff: not yet");
    }
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let line = mails.iter().flat_map(|x| x.body.iter()).find(|b| b.contains("one more in your coaching tree"));
    println!("{line:?}");
    assert!(line.is_some_and(|b| b.starts_with("Marcus Bell played linebacker for you at")), "{line:?}");
    // A row you have keeps its own story: a month on, nothing is added again.
    let n = mails.iter().flat_map(|x| x.body.iter()).filter(|b| b.contains("one more in your coaching tree")).count();
    let second = next_first(first);
    w.today = second;
    standing::day(&mut w, second);
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let again =
        mails.iter().flat_map(|x| x.body.iter()).filter(|b| b.contains("one more in your coaching tree")).count();
    assert_eq!(n, again);
}

#[test]
fn your_tree_holds_at_known_without_contact() {
    let (mut w, _, h, _) = world();
    let me = you(&w);
    let d0 = w.today;
    standing::day(&mut w, d0); // day one
    let c = w.high_schools[h].coach.unwrap();
    let tree_man = Who::Coach(c as u32);
    let sour = (0..w.coaches.len())
        .find(|&k| k != me && k != c && people::coach_school(&w, k).is_some())
        .map(|k| Who::Coach(k as u32))
        .expect("another high school coach");
    let plain = Who::Counselor(h as u32);
    let yh = Holder::Coach(me as u32);
    tree_row(&mut w, tree_man, 30.0, true);
    tree_row(&mut w, sour, 30.0, false);
    {
        let m = w.ground.entry(plain, yh, || Memory::new(plain, yh, 0.0, d0));
        m.points = 30.0;
        m.contacts = 6;
        m.met = d0.add(-6 * 365);
        m.known_since = Some(d0.add(-4 * 365));
    }
    let bad =
        Moment { date: d0, words: "You ran me off.".into(), good: false, big: true, holds_to: Some(d0.add(3000)) };
    w.ground.get_mut(sour, yh).unwrap().keep(bad);
    for who in [tree_man, sour, plain] {
        w.ground.get_mut(who, yh).unwrap().last = d0.add(-200);
    }
    let mut d = d0;
    for _ in 0..12 {
        d = next_first(d);
        w.today = d;
        standing::day(&mut w, d);
    }
    let pts = |w: &World, who: Who| w.ground.get(who, yh).map_or(0.0, |m| m.points);
    assert_eq!(pts(&w, tree_man), Level::Known.floor(), "your old player stays Known");
    assert!(pts(&w, plain) < Level::Known.floor(), "anyone else fades: {}", pts(&w, plain));
    assert!(pts(&w, sour) < Level::Known.floor(), "a grudge fades it as before: {}", pts(&w, sour));
    let name = people::name(&w, tree_man);
    let warned = w
        .career
        .as_ref()
        .unwrap()
        .desk
        .mails
        .iter()
        .any(|m| m.subject.ends_with("is slipping") && m.body.iter().any(|b| b.contains(&name)));
    assert!(!warned, "no warning for a tie that holds");
}

#[test]
fn a_weeks_calls_from_everyone_are_one_letter() {
    let (mut w, prog, h, kids) = world();
    let (who, _) = far_coach(&mut w, prog, h);
    let other = people::head_coach_of(&w, (h + 1) % w.high_schools.len()).expect("another school's head coach");
    assert_ne!(who, other);
    let monday = w.today.on_or_after(crate::calendar::Weekday::Mon);
    standing::post_call_about(&mut w, who, monday.add(1), kids[0], "\"A kid for you.\"".into());
    standing::post_call_about(&mut w, other, monday.add(3), kids[1], "\"Another.\"".into());
    // The same kid from a second man is a second row, one kid.
    standing::post_call_about(&mut w, other, monday.add(3), kids[0], "\"Him too.\"".into());
    let mails: Vec<_> =
        w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject.starts_with("This week's calls")).collect();
    assert_eq!(mails.len(), 1, "one list for the week");
    let m = mails[0];
    assert_eq!(m.date, monday.add(7), "it comes on the next Monday");
    assert_eq!(m.subject, "This week's calls: 2 kids");
    assert_eq!(m.table.len(), 4, "a head row and a row a call: {:?}", m.table);
    assert_eq!(m.count, 3);
    assert_eq!(m.ids, vec![kids[0], kids[1]]);
    assert!(m.answers.is_empty(), "nothing to answer, so it never stops the game");
    // The next week's calls open the next list.
    standing::post_call_about(&mut w, who, monday.add(8), kids[2], "\"One more.\"".into());
    let n = w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject.starts_with("This week's calls")).count();
    assert_eq!(n, 2);
}
