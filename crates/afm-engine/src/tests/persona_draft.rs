//! Live talks v3, lane N5e: scouting and the draft (`world::folk::persona::
//! draft`). These prove that the whiteboard reads a prospect's football
//! mind into your file and costs the room's clock, that a coached answer
//! shades your read until you press it, that the people you send find
//! things out on their own days and answer from their own looks, that a
//! prospect's word of you follows him into the rush and onto your roster,
//! that your staff's smoke read never reads the truth, and that smoke told
//! to one GM reaches only his club.

use super::legacy::seat;
use crate::world::folk::persona::draft::{self, Sub, coached, facet, remember, scouts, smoke, whiteboard};
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::persona::terms::Request;
use crate::world::folk::persona::wants::Willing;
use crate::world::folk::persona::{Them, makeup};
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::scouting::own::Topic as Room;
use crate::world::scouting::readers::{self, Staff};
use crate::world::scouting::{self as sc, Kind as LookKind, predraft};
use crate::world::{Stage, World};

/// Your NFL club and a declared prospect your area scout has seen.
fn club() -> (World, usize, u32) {
    let mut w = seat("nfl");
    let t = draft::club(&w).expect("an NFL seat");
    let year = w.year;
    crate::world::pro::scouts::staff(&mut w, false, year);
    assert!(!w.clubs[t].scouts.is_empty());
    let i = w.people.iter().position(|p| p.stage == Stage::Pro).expect("a pro to make a prospect");
    let p = &mut w.people[i];
    p.stage = Stage::Declared;
    p.pro = None;
    let id = p.player.id;
    let d = w.today;
    sc::dept::add(&mut w, id, 0, LookKind::School, d.add(-20));
    (w, t, id)
}

/// An interview room open with him today, `minutes` long.
fn room(w: &mut World, id: u32, minutes: i64) -> u32 {
    let mut s = Scene::new(Kind::CombineTalk, w.today, "Combine interview: him");
    s.stops = false;
    s.a = id as u64;
    s.c = minutes;
    s.f[0] = minutes as f32;
    s.who = vec![Who::Player(id)];
    s.outcome.clear();
    scene::add(w, s)
}

fn sd(w: &World, t: usize, id: u32, a: crate::attributes::Attr) -> Option<f64> {
    let (_, _, f) = readers::read(w, Staff::Club(t), id)?;
    let r = &f.attrs[a.index()];
    r.seen.then_some(r.sd)
}

#[test]
fn the_whiteboard_reads_his_football_mind_and_costs_the_clock() {
    use crate::attributes::Attr;
    let (mut w, t, id) = club();
    let parts = facet::parts();
    // Only a man in your room goes to the board.
    assert_eq!(parts.acting.willing(&w, Them::Player(id), &Request::Whiteboard), Willing::No);
    let s = room(&mut w, id, 30);
    assert!(facet::in_room(&w, id));
    assert_eq!(parts.acting.willing(&w, Them::Player(id), &Request::Whiteboard), Willing::Yes);
    let before = sd(&w, t, id, Attr::FootballIq);
    let ran = parts.acting.run(&mut w, Them::Player(id), &Request::Whiteboard);
    assert!(ran.done.len() == 2, "what he had, and how he put it across: {:?}", ran.done);
    let sc = w.folk.scenes.iter().find(|x| x.id == s).unwrap();
    // Six minutes of an 18-minute room, scaled to this 30-minute one.
    let m = (whiteboard::MINUTES * 30.0 / 18.0).round() as i64;
    assert_eq!(sc.c, 30 - m, "the session's minutes come off the clock");
    assert_eq!(w.folk.live.persona.draft.boards.len(), 1);
    // The board is a read with its own spread, never the true number: it
    // tightens the file's read of his football IQ.
    let after = sd(&w, t, id, Attr::FootballIq).expect("the whiteboard reads football IQ");
    assert!(before.is_none_or(|b| after < b), "{before:?} -> {after}");
    let (_, _, f) = readers::read(&w, Staff::Club(t), id).unwrap();
    let i = sc::place(&w, id).unwrap();
    let truth = w.people[i].player.attributes.get(Attr::FootballIq);
    assert!(f.attrs[Attr::FootballIq.index()].centre != truth, "a read, not the truth");
    // No time left, no session.
    let s2 = w.folk.scenes.iter_mut().find(|x| x.id == s).unwrap();
    s2.c = 2;
    let ran = parts.acting.run(&mut w, Them::Player(id), &Request::Whiteboard);
    assert!(ran.done[0].contains("isn't time"), "{:?}", ran.done);
    assert_eq!(w.folk.live.persona.draft.boards.len(), 1);
}

#[test]
fn a_coached_answer_shades_the_read_until_you_press_it() {
    let (mut w, _, id) = club();
    let i = sc::place(&w, id).unwrap();
    // A declared prospect has been prepped; the whiteboard can't be.
    assert!(coached::prep(&w, i) >= 0.3, "{}", coached::prep(&w, i));
    let d = w.today;
    let first = coached::shade(&w, id, d, Room::Family);
    assert!(first > 0.0);
    assert_eq!(coached::shade(&w, id, d, Room::Whiteboard), 0.0);
    // Each follow-up peels half the script off.
    coached::press(&mut w, id, Room::Family);
    let pressed = coached::shade(&w, id, d, Room::Family);
    assert!((pressed - first * coached::PEEL).abs() < 1e-9, "{first} -> {pressed}");
    // The press is kept for that room's day only.
    assert_eq!(coached::shade(&w, id, d.add(1), Room::Family), first);
    // A recruit on a visit is barely coached.
    w.people[i].stage = Stage::HighSchool;
    assert!(coached::prep(&w, i) <= 0.3);
}

#[test]
fn the_people_you_send_find_out_on_their_own_days() {
    let (mut w, t, id) = club();
    let parts = facet::parts();
    let scout = draft::scout(t, 0);
    let sec = draft::security(t);
    assert!(scouts::yours(&w, scout) && scouts::yours(&w, sec));
    // Another club's GM is not yours to send.
    let gm = draft::gm(&w, (t + 1) % w.nfl.len());
    assert!(!scouts::yours(&w, gm));
    let ask = Request::FindOut(id, Topic::Character);
    assert_eq!(parts.acting.willing(&w, scout, &ask), Willing::Yes);
    let ran = parts.acting.run(&mut w, scout, &ask);
    assert!(ran.done[0].contains("days"), "{:?}", ran.done);
    // Asking twice keeps one question.
    parts.acting.run(&mut w, scout, &ask);
    assert_eq!(w.folk.live.persona.draft.questions.len(), 1);
    // Security runs a background check before it has anything to say.
    let words = scouts::security_words(&w, Staff::Club(t), id);
    assert!(words[0].contains("haven't run"), "{words:?}");
    parts.acting.run(&mut w, sec, &Request::FindOut(id, Topic::Case));
    let q = w.folk.live.persona.draft.questions[1];
    assert_eq!(q.kind, LookKind::Background);
    // Nothing lands before its day; on it, each is a look in your file
    // under his own name.
    let looks = |w: &World| w.scouting.dept.looks.get(&id).map_or(0, |v| v.len());
    let n = looks(&w);
    let d = w.today;
    w.today = d.add(1);
    draft::day(&mut w, d.add(1));
    assert_eq!(looks(&w), n);
    w.today = d.add(scouts::SCHOOL_DAYS);
    draft::day(&mut w, d.add(scouts::SCHOOL_DAYS));
    assert_eq!(looks(&w), n + 2);
    let codes: Vec<u32> = w.scouting.dept.looks[&id].iter().map(|l| l.who).collect();
    assert!(codes.contains(&readers::SECURITY), "{codes:?}");
    assert!(w.folk.live.persona.draft.questions.iter().all(|q| q.done));
    let words = scouts::security_words(&w, Staff::Club(t), id);
    assert!(!words[0].contains("haven't run"), "{words:?}");
}

#[test]
fn his_word_of_you_follows_him_into_the_rush_and_onto_your_roster() {
    let (mut w, t, id) = club();
    let i = sc::place(&w, id).unwrap();
    assert_eq!(remember::rush_pull(&w, i, t), 0.0, "a man you never talked to: the world is unchanged");
    w.folk.mine.set_trust(makeup::key(Them::Player(id)), 0.9);
    assert!(remember::rush_pull(&w, i, t) > 0.0);
    assert_eq!(remember::rush_pull(&w, i, (t + 1) % w.nfl.len()), 0.0, "only your club's call");
    // A talk reads his word of you, not his trust in his own coach (N4's
    // reader for someone you don't coach).
    w.people[i].trust = 0.1;
    let read = crate::world::folk::persona::talk::trust_of(&w, Them::Player(id));
    assert!((read - 0.9).abs() < 1e-6, "{read}");
    // He joins you: half the way from where he stands with his new coach
    // to his word of you, once.
    let you = readers::you(&w).unwrap() as u32;
    w.people[i].stage = Stage::Pro;
    w.people[i].trust_in = you;
    w.people[i].trust = 0.5;
    w.clubs[t].roster.push(i);
    remember::week(&mut w);
    assert!((w.people[i].trust - 0.7).abs() < 1e-6, "{}", w.people[i].trust);
    remember::week(&mut w);
    assert!((w.people[i].trust - 0.7).abs() < 1e-6, "once");
}

#[test]
fn your_staffs_smoke_read_never_reads_the_truth() {
    let (mut w, t, id) = club();
    let other = (t + 1) % w.nfl.len();
    let d = w.today;
    let leak = |real| predraft::Leak { team: other, player: id, date: d, real, yours: false, to: None };
    w.scouting.predraft.leaks.push(leak(true));
    let a = smoke::read(&w, other, id, false);
    w.scouting.predraft.leaks[0] = leak(false);
    let b = smoke::read(&w, other, id, false);
    assert_eq!(a.odds, b.odds, "the same read whether it was real or not");
    assert!(!a.why.is_empty() && !a.band.is_empty());
    assert!((0.0..=1.0).contains(&a.odds));
}

#[test]
fn smoke_told_to_one_gm_reaches_only_his_club() {
    let (mut w, t, id) = club();
    let n = w.nfl.len();
    let (told, deaf) = ((t + 1) % n, (t + 2) % n);
    let parts = facet::parts();
    let gm = draft::gm(&w, told);
    assert_eq!(parts.acting.willing(&w, gm, &Request::Plant(id)), Willing::Yes);
    let ran = parts.acting.run(&mut w, gm, &Request::Plant(id));
    assert!(!ran.done.is_empty());
    let l = w.scouting.predraft.leaks.last().unwrap();
    assert_eq!((l.team, l.to, l.real, l.yours), (t, Some(told), false, true));
    // Your club picks right behind both of them.
    let slot = |x: usize| Some(if x == t { 5 } else { 0 });
    assert!(predraft::leak_pull(&w, told, id, &slot, 0) > 0.0, "the club you told hears it");
    assert_eq!(predraft::leak_pull(&w, deaf, id, &slot, 0), 0.0, "no other club does");
}

#[test]
fn the_draft_side_talks_open_with_picks_that_do_things() {
    let (mut w, t, id) = club();
    // The world's own history already holds acts.
    let before = w.infractions.acts.len();
    // Your security director: what he has, and sending him.
    let s = draft::scene::start(&mut w, Sub::Security, id).unwrap();
    let open = scene::open(&mut w, s).unwrap();
    assert!(open.picks.iter().any(|p| p.code == 812), "{:?}", open.picks);
    let after = scene::answer(&mut w, s, 812).unwrap();
    assert!(!after.done);
    assert_eq!(w.folk.live.persona.draft.questions.len(), 1);
    let done = scene::answer(&mut w, s, 819).unwrap();
    assert!(done.done);
    // His family, once a year, only while he's a prospect.
    let f = draft::scene::start(&mut w, Sub::Family, id).unwrap();
    scene::open(&mut w, f).unwrap();
    scene::answer(&mut w, f, 801).unwrap();
    assert!(draft::scene::start(&mut w, Sub::Family, id).is_err(), "once a year");
    // A declared man's people may be called; an underclassman's his school
    // hasn't cleared may not, and the call is an act for the league office.
    assert_eq!(w.infractions.acts.len(), before, "a declared man's people");
    let year = w.year;
    let k = w.people.iter().position(|p| p.stage == Stage::Pro).unwrap();
    let p = &mut w.people[k];
    p.stage = Stage::College;
    p.pro = None;
    p.class_of = year;
    p.college = Some(0);
    let young = p.player.id;
    let f = draft::scene::start(&mut w, Sub::Family, young).unwrap();
    let open = scene::open(&mut w, f).unwrap();
    assert!(open.lines.iter().any(|l| l.text.contains("hasn't cleared")), "it says so");
    assert_eq!(w.infractions.acts.len(), before + 1, "one act");
    let a = w.infractions.acts.last().unwrap();
    assert_eq!(a.rule, crate::calendar::infractions::RuleId::NflTampering);
    assert_eq!(a.other, Some(crate::world::infractions::Party::Player(young)));
    // The draft room needs you on the clock.
    assert!(draft::scene::start(&mut w, Sub::Room, id).is_err());
    // A scout tells you what he has on him from his own look.
    let sc0 = draft::scene::start(&mut w, Sub::Scout(0), id).unwrap();
    scene::open(&mut w, sc0).unwrap();
    let said = scene::answer(&mut w, sc0, 821).unwrap();
    assert!(said.lines.iter().any(|l| l.by != 1 && !l.text.is_empty()));
    let _ = t;
}

/// The spring's scouting days to the visits' deadline.
fn spring(w: &mut World) {
    let to = w.dates.top30_deadline;
    let mut d = w.today;
    while d <= to {
        w.today = d;
        crate::world::pro::scout_year::day(w, d);
        d = d.add(1);
    }
}

/// Your NFL club on 1 March with a class every club has a school look on:
/// the ids, and how many of them can fill a visit list.
fn class(n: usize) -> (World, usize, Vec<u32>) {
    let (mut w, t, _) = club();
    w.today = crate::calendar::Date::ymd(w.year, 3, 1);
    let d = w.today;
    let pros: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro).take(n).collect();
    assert_eq!(pros.len(), n, "enough men for a class");
    let mut ids = Vec::new();
    for i in pros {
        let p = &mut w.people[i];
        p.stage = Stage::Declared;
        p.pro = None;
        ids.push(p.player.id);
        let look = crate::world::pro::scouts::Look {
            who: 0,
            kind: crate::world::pro::scouts::LookKind::School,
            date: d.add(-100),
        };
        let id = p.player.id;
        for c in w.clubs.iter_mut().filter(|c| !c.scouts.is_empty()) {
            c.files.entry(id).or_default().push(look);
        }
    }
    (w, t, ids)
}

/// Who came in for a top-30 visit at your club once the deadline has run.
fn came(w: &World, t: usize) -> std::collections::BTreeSet<u32> {
    let visit = crate::world::pro::scouts::LookKind::Visit;
    w.clubs[t].files.iter().filter(|(_, v)| v.iter().any(|l| l.kind == visit)).map(|(&id, _)| id).collect()
}

#[test]
fn your_staff_fills_the_visits_you_leave_open() {
    use crate::world::pro::scout_year::invited;
    // The staff's own thirty, with nobody on your list.
    let (mut w, t, ids) = class(60);
    spring(&mut w);
    assert_eq!(invited(&w, t).len(), 30, "the staff fills its places");
    let staff = came(&w, t);
    assert!(staff.len() >= 20, "{} visits", staff.len());
    // A man they would not have brought in, on your list: he comes, on one
    // of the thirty places, and your staff still fills the other 29. It
    // counts places, not names: every week's looks move the board the next
    // week calls from, so two springs may differ by a man near its end.
    let yours = *ids
        .iter()
        .find(|&&id| !staff.contains(&id) && !predraft::declines(&w, sc::place(&w, id).unwrap(), t))
        .expect("a man off the staff's list");
    let (mut w, t, _) = class(60);
    predraft::set_list(&mut w, yours, predraft::LIST_VISIT, true);
    spring(&mut w);
    assert!(came(&w, t).contains(&yours));
    assert_eq!(invited(&w, t).len(), 30, "your staff left a place empty");
    // On a board that stands still he takes the place of the last man on
    // it, and every other man your staff wants still comes.
    let (mut w, t, ids) = class(60);
    let season = |w: &World| {
        let mut had: Vec<u32> = Vec::new();
        for k in 0..6 {
            let v = predraft::visits(w, t, &had, ids.iter().copied(), (k, 6));
            had.extend(v);
        }
        had
    };
    assert_eq!(season(&w), ids[..30].to_vec());
    predraft::set_list(&mut w, ids[59], predraft::LIST_VISIT, true);
    assert_eq!(season(&w), [&ids[59..], &ids[..29]].concat());
    // Thirty places in all, however many you choose; a man who isn't in
    // this draft takes none of them.
    let (mut w, t, ids) = class(60);
    for &id in &ids[..30] {
        predraft::set_list(&mut w, id, predraft::LIST_VISIT, true);
    }
    let rev: Vec<u32> = ids.iter().rev().copied().collect();
    let v = predraft::visits(&w, t, &[], rev.iter().copied(), (0, 1));
    assert_eq!(v, ids[..30].to_vec());
    // A few a week: five of the thirty in the first of six weeks, and your
    // staff brings nobody while your own list fills the places.
    assert_eq!(predraft::visits(&w, t, &[], rev.iter().copied(), (0, 6)), ids[..5].to_vec());
    assert_eq!(predraft::visits(&w, t, &ids[..5], rev.iter().copied(), (1, 6)), ids[5..10].to_vec());
    let i = sc::place(&w, ids[0]).unwrap();
    w.people[i].stage = Stage::College;
    let v = predraft::visits(&w, t, &[], rev.iter().copied(), (0, 1));
    assert_eq!((v.len(), v[29]), (30, ids[59]));
    // Another club never reads your list.
    let other = (0..w.clubs.len()).find(|&c| c != t).unwrap();
    let v = predraft::visits(&w, other, &[], rev.iter().copied(), (0, 1));
    assert_eq!(v, rev[..30].to_vec());
}

#[test]
fn a_man_off_the_workout_list_is_not_worked_out() {
    let worked = |w: &World, id: u32| {
        w.scouting.dept.looks.get(&id).is_some_and(|v| v.iter().any(|l| l.kind == LookKind::Workout))
    };
    let run = |w: &mut World| {
        let from = w.today;
        for k in 0..14 {
            w.today = from.add(k);
            let d = w.today;
            sc::dept::day(w, d);
        }
    };
    let (mut w, t, ids) = class(4);
    if w.nfl[t].head_coach.is_none() {
        w.nfl[t].head_coach = Some(0);
    }
    let (on, off, early) = (ids[0], ids[1], ids[2]);
    predraft::set_list(&mut w, on, predraft::LIST_WORKOUT, true);
    predraft::set_list(&mut w, off, predraft::LIST_WORKOUT, true);
    predraft::set_list(&mut w, off, predraft::LIST_MEDICAL, true);
    predraft::set_list(&mut w, off, predraft::LIST_WORKOUT, false);
    // On twice is one errand; off one list leaves the other.
    predraft::set_list(&mut w, on, predraft::LIST_WORKOUT, true);
    assert_eq!(w.scouting.dept.asks.iter().filter(|a| a.0 == on).count(), 1);
    assert!(w.scouting.dept.asks.iter().any(|a| (a.0, a.1) == (off, LookKind::Medical)));
    // One you listed last August is still worked out in the spring.
    predraft::set_list(&mut w, early, predraft::LIST_WORKOUT, true);
    let d = w.today;
    w.scouting.dept.asks.iter_mut().filter(|a| a.0 == early).for_each(|a| a.2 = d.add(-240));
    run(&mut w);
    assert!(worked(&w, on), "the man on the list works out");
    assert!(!worked(&w, off), "the man you took off doesn't");
    assert!(worked(&w, early), "the man listed in August works out");
}
