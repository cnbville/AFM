//! National recruiting lane NR4: junior college and prep school coaches
//! call about their kids moving up, the staffs they trust with them first
//! (`world/ground/movers.rs`).

use super::ground_leads::world;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::world::World;
use crate::world::background::Bloodline;
use crate::world::data::Division;
use crate::world::ground::leads::{self, End, How};
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{Holder, Memory, Who, movers, people};
use crate::world::scouting::Kind;
use crate::world::{Stage, scouting};

fn idx(w: &World, id: u32) -> usize {
    scouting::place(w, id).unwrap()
}

fn you(w: &World) -> usize {
    w.career.as_ref().unwrap().coach
}

/// A junior college with a head coach, in a state that isn't yours.
pub(super) fn juco(w: &mut World, prog: usize) -> (usize, Who) {
    let j = (0..w.programs.len())
        .find(|&j| j != prog && w.programs[j].division == Division::JUCO && w.programs[j].head_coach.is_some())
        .or_else(|| (0..w.programs.len()).find(|&j| j != prog && w.programs[j].head_coach.is_some()))
        .expect("a college with a head coach");
    w.programs[j].division = Division::JUCO;
    let home = w.programs[prog].state;
    if w.programs[j].state == home {
        w.programs[j].state = (0..w.states.len()).find(|&s| s != home).unwrap();
    }
    (j, Who::Coach(w.programs[j].head_coach.unwrap() as u32))
}

/// The kids moved to junior college `j`, a season on their clocks, not
/// signed: movers.
pub(super) fn to_juco(w: &mut World, j: usize, kids: &[u32]) {
    for &id in kids {
        let i = idx(w, id);
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.path = vec![j];
        q.college_seasons = 1;
        q.cal.count_pending = false;
        q.cal.signed = None;
        q.cal.portal = None;
        q.class_of = w.dates.season - 1;
        if !w.programs[j].roster.contains(&i) {
            w.programs[j].roster.push(i);
        }
    }
}

/// The senior class the movers are read against: `raw` puts every film
/// above theirs and every ceiling below (worth naming only on what they'll
/// be, with a true reason: their fathers played in the league); otherwise
/// their film beats the class.
pub(super) fn class(w: &mut World, kids: &[u32], raw: bool) {
    let season = w.dates.season;
    let (f, c) = if raw { (1.0e9, -1.0e9) } else { (-1.0e9, -1.0e9) };
    let by: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![f; 1000])).collect();
    let ceil: Vec<(i32, Vec<f64>)> = (1..=3).map(|k| (season + k, vec![c; 1000])).collect();
    for &id in kids {
        let i = idx(w, id);
        w.people[i].family.bloodline = Bloodline::NflPlayer;
        if w.people[i].player.position.kicks() {
            w.people[i].player.position = crate::positions::Position::WR;
        }
    }
    w.ground.classes = leads::Classes { day: Some(w.today), by, ceil, kids: Default::default() };
}

/// Your program's memory with a person at a level's points, met long ago.
fn stand(w: &mut World, prog: usize, who: Who, points: f32) {
    let d = w.today;
    let ph = Holder::Program(prog as u32);
    let m = w.ground.entry(who, ph, || Memory::new(who, ph, 0.0, d));
    m.points = points;
    m.contacts = 6;
    m.met = d.add(-6 * 365);
    m.known_since = Some(d.add(-4 * 365));
}

/// A day in his window, the season's fall.
fn fall(w: &World, month: u32, day: u32) -> Date {
    Date::ymd(w.dates.season, month, day)
}

#[test]
fn a_mover_is_read_against_the_class_he_signs_beside_and_his_lead_stays_open() {
    let (mut w, prog, _, kids) = world();
    let (j, _) = juco(&mut w, prog);
    to_juco(&mut w, j, &kids);
    let i = idx(&w, kids[0]);
    assert!(movers::mover(&w, &w.people[i]));
    assert_eq!(movers::rank_class(&w, &w.people[i]), w.dates.season + 1);
    assert_eq!(movers::year_words(&w, &w.people[i]), Some("freshman"));
    let d = fall(&w, 10, 1);
    assert!(leads::end_of(&w, prog, &w.people[i], d).is_none(), "a junior college mover is still a recruit");
    // A freshman with no season on his clock yet isn't moving up.
    w.people[i].college_seasons = 0;
    assert!(!movers::mover(&w, &w.people[i]));
    assert_eq!(leads::end_of(&w, prog, &w.people[i], d).map(|c| c.why), Some(End::Left));
    w.people[i].college_seasons = 2;
    w.people[i].class_of = w.dates.season - 2;
    assert_eq!(movers::year_words(&w, &w.people[i]), Some("sophomore"));
    // A four-year college's player isn't a mover.
    let other = (0..w.programs.len()).find(|&p| w.programs[p].division == Division::FBS && p != prog).unwrap();
    w.people[i].college = Some(other);
    assert!(!movers::mover(&w, &w.people[i]));
    // A prep year's kid is one.
    w.people[i].stage = Stage::PrepSchool;
    w.people[i].college = None;
    assert!(movers::mover(&w, &w.people[i]));
    assert_eq!(movers::year_words(&w, &w.people[i]), Some("post-grad"));
    assert!(matches!(movers::coach_of(&w, i), Some(Who::Prep(_))));
}

#[test]
fn his_kids_on_your_roster_make_him_know_you_and_call_you_first() {
    let (mut w, prog, _, kids) = world();
    let (j, who) = juco(&mut w, prog);
    let me = you(&w);
    assert_eq!(standing::level(&w, prog, who), Level::Stranger, "nobody of his with you yet");
    // One of his old kids on your roster, playing for you.
    let mine: Vec<usize> = kids.iter().map(|&id| idx(&w, id)).collect();
    let old = (0..w.people.len()).find(|i| !mine.contains(i)).expect("a person");
    w.people[old].stage = Stage::College;
    w.people[old].college = Some(prog);
    w.people[old].path = vec![j, prog];
    w.people[old].last_role = Some(PlayingTime::Starter);
    if let Some(s) = w.people[old].college_staff.last_mut() {
        s.1 = prog;
    } else {
        w.people[old].college_staff.push((w.dates.season, prog, None, None));
    }
    if !w.programs[prog].roster.contains(&old) {
        w.programs[prog].roster.push(old);
    }
    assert_eq!(movers::pipeline(&w, prog, j), (1, 1));
    assert_eq!(standing::level(&w, prog, who), Level::Known, "a staff that took his kid and plays him knows him");
    assert!(movers::shares_raw(&w, prog, who, Level::Known), "he trusts you with his raw kids");
    to_juco(&mut w, j, &kids);
    class(&mut w, &kids, true);
    // First: on the window's first weekday, and his raw kids too.
    let d = fall(&w, 9, 2);
    assert!(movers::call(&mut w, prog, me, who, d), "he calls a staff that plays his kids first");
    let l = leads::lead(&w, kids[0]).expect("his kid");
    println!("{}", l.said);
    assert_eq!(l.how, How::Moving);
    assert_eq!(l.from, Some(who));
    assert!(l.projected, "a raw kid, named on what he'll be");
    assert!(l.said.contains("freshman"), "{}", l.said);
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids.contains(&kids[0])).expect("his call");
    println!("{} | {:?}", mail.subject, mail.table);
    let caller = &mail.table[1][1];
    assert!(caller.contains(&w.program_name(j)), "the list says where he coaches: {caller}");
    assert!(caller.contains("One of his kids is on your roster, and he plays"), "{caller}");
    assert!(caller.contains("first"), "{caller}");
    assert!(mail.table[1][2].starts_with("\"Coach"), "{}", mail.table[1][2]);
    // Once a month.
    assert!(!movers::call(&mut w, prog, me, who, d.add(7)));
}

#[test]
fn a_known_staff_hears_later_and_only_about_kids_who_can_play_now() {
    let (mut w, prog, _, kids) = world();
    let (j, who) = juco(&mut w, prog);
    let me = you(&w);
    stand(&mut w, prog, who, 35.0);
    assert_eq!(standing::level(&w, prog, who), Level::Known);
    to_juco(&mut w, j, &kids);
    // Raw kids: he keeps them for the staffs he trusts with them.
    class(&mut w, &kids, true);
    let (early, later) = (fall(&w, 9, 2), fall(&w, 10, 1));
    assert!(!movers::call(&mut w, prog, me, who, early), "a Known staff waits its turn");
    assert!(!movers::call(&mut w, prog, me, who, later), "and hears nothing of his raw kids");
    // Kids whose film already sells them.
    class(&mut w, &kids, false);
    let d = fall(&w, 10, 1);
    assert!(movers::call(&mut w, prog, me, who, d));
    let n = kids.iter().filter(|&&id| leads::lead(&w, id).is_some()).count();
    assert_eq!(n, kids.len().min(movers::NAMES));
    let l = leads::lead(&w, kids[0]).unwrap();
    assert!(!l.projected);
    assert_eq!(l.level, Level::Known as u8);
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids.contains(&kids[0])).unwrap();
    assert!(mail.table[1][1].contains("You hear after"), "{}", mail.table[1][1]);
    // No tape before you ask from a Known man.
    assert!(!w.scouting.dept.asks.iter().any(|a| a.0 == kids[0]));
    // Out of his window (May to August) nobody calls.
    stand(&mut w, prog, who, 60.0);
    w.ground.lists.clear();
    let june = Date::ymd(w.dates.season + 1, 6, 1);
    assert!(!movers::call(&mut w, prog, me, who, june));
}

#[test]
fn a_trusted_prep_coach_sends_the_truth_and_the_tape_and_a_stranger_doesnt_call() {
    let (mut w, prog, _, kids) = world();
    let me = you(&w);
    for &id in &kids {
        let i = idx(&w, id);
        w.people[i].stage = Stage::PrepSchool;
        w.people[i].class_of = w.dates.season;
    }
    let i = idx(&w, kids[0]);
    let who = movers::coach_of(&w, i).unwrap();
    let mine: Vec<u32> = kids.iter().copied().filter(|&id| movers::coach_of(&w, idx(&w, id)) == Some(who)).collect();
    assert!(movers::kids_of(&w, who).contains(&i), "his post-grads are his kids");
    class(&mut w, &mine, false);
    let d = fall(&w, 11, 3);
    assert!(!movers::call(&mut w, prog, me, who, d), "a Stranger doesn't call");
    stand(&mut w, prog, who, 60.0);
    assert!(movers::call(&mut w, prog, me, who, d));
    let l = leads::lead(&w, kids[0]).unwrap();
    println!("{}", l.said);
    assert!(l.said.contains("post-grad"), "{}", l.said);
    assert!(l.said.len() > 120, "the truth about him: {}", l.said);
    assert!(w.scouting.dept.asks.iter().any(|a| a.0 == kids[0] && a.1 == Kind::HsFilm), "his tape before you ask");
    let mail = w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.ids.contains(&kids[0])).unwrap();
    let caller = &mail.table[1][1];
    assert!(caller.contains(&people::org(&w, who).unwrap()), "{caller}");
    assert!(caller.contains("Head coach at"), "{caller}");
}

#[test]
fn your_man_at_a_movers_game_gets_his_coachs_list() {
    let (mut w, prog, _, kids) = world();
    let (j, who) = juco(&mut w, prog);
    stand(&mut w, prog, who, 35.0);
    to_juco(&mut w, j, &kids);
    class(&mut w, &kids, false);
    let d = fall(&w, 10, 3);
    let code = scouting::readers::COACH + you(&w) as u32;
    leads::on_look(&mut w, kids[0], code, Kind::Game, d);
    let l = leads::lead(&w, kids[0]).expect("on his coach's list");
    assert_eq!(l.how, How::List);
    assert_eq!(l.from, Some(who));
    assert!(l.said.contains("freshman"), "{}", l.said);
    // A junior college coach in your tree calls about his program's movers
    // too: his kids are his program's.
    assert_eq!(movers::kids_of(&w, who).len(), kids.len());
}
