//! Group meetings GM2 (`docs/design/group-meetings.md`, items 1 to 3, and
//! the night proxy's pick): the open floor asks from what's at stake, a
//! question is the room's when several men share it, your answer reaches
//! every man who shares it and a dodge costs each of them, a question you
//! leave open weighs on them week by week until you answer it, and a line
//! that calls one man by name is his.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::coach::{Group as Pos, Role};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::crowd::{self, Bloc};
use crate::world::folk::persona::ear::{Act, Hit, How, Item, Reading, Resolving, Sized};
use crate::world::folk::persona::floor::{self, On};
use crate::world::folk::persona::gameday::group;
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::persona::room::Seat;
use crate::world::folk::persona::talk::stakes::{self, Holdover};
use crate::world::folk::persona::talk::{self, Conversation, Parts, Said, store};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talks::Reason;
use crate::world::folk::{Team, facts, person};
use crate::world::{Stage, World};

/// Your college program with only `n` players on it, half at receiver and
/// half at linebacker, everyone calm and quiet but the first receiver, a
/// bold captain who trusts you and cares little for himself; the staff you
/// took over still waiting on your word.
fn team(n: usize) -> (World, Vec<u32>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    super::rosters::clear(&mut w, p);
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    for (k, &i) in v.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.player.position = if k < n / 2 { Position::WR } else { Position::LB };
        w.programs[p].roster.push(i);
    }
    for i in w.programs[p].roster.clone() {
        let q = &mut w.people[i];
        q.mood = 0.0;
        q.trust = 0.5;
        let t = &mut q.player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism) = (1, 1, 1, 20);
    }
    {
        let q = &mut w.people[v[0]];
        q.trust = 0.9;
        let t = &mut q.player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism, t.ambition, t.greed) = (20, 20, 20, 1, 1, 1);
    }
    w.programs[p].captains = vec![v[0], v[n / 2]];
    // The staff meeting where you decide on the coaches you took over.
    let mut s = Scene::new(Kind::Holdover, w.today.add(3), "Staff meeting");
    s.a = u64::MAX;
    scene::add(&mut w, s);
    let ids = v.iter().map(|&i| w.people[i].player.id).collect();
    (w, ids)
}

/// A team meeting without your staff along the wall, so each man asks
/// about his own coach by name (with the staff in the room:
/// `a_man_never_asks_about_his_coach_in_front_of_him`).
fn meeting(w: &mut World) -> (u32, crate::world::folk::persona::room::Room) {
    let (sid, mut room) = team_meeting(w);
    room.present.retain(|p| p.seat != Seat::YourStaff);
    store::begin(w, sid, room.clone());
    (sid, room)
}

/// A team meeting as the game holds it: your staff along the wall (GM5).
fn team_meeting(w: &mut World) -> (u32, crate::world::folk::persona::room::Room) {
    let mut s = Scene::new(Kind::TeamMeeting, w.today, "A team meeting");
    s.team = Team::seat(w);
    let sid = scene::add(w, s);
    let s = w.folk.scenes.iter().find(|x| x.id == sid).unwrap().clone();
    (sid, group::room(w, &s).expect("a room"))
}

fn said(sid: u32, words: &str, reading: Reading) -> Conversation<'static> {
    Conversation {
        parts: Parts::today(),
        said: Said { scene: sid, words: words.into(), reading, promises: Vec::new(), plans: Vec::new() },
    }
}

/// "Any questions for me?"
fn floor_line() -> Reading {
    Reading {
        acts: vec![Act::Question { topic: Topic::Nothing, about: None, words: "Any questions for me?".into() }],
        ..Reading::default()
    }
}

/// Your receivers coach, one of the staff you took over.
fn receivers_coach(w: &World) -> usize {
    let team = Team::seat(w).unwrap();
    facts::assistants(w, team)
        .into_iter()
        .find(|x| x.1 == Role::PositionCoach(Pos::of(Position::WR)))
        .map(|x| x.0)
        .expect("a receivers coach")
}

/// The floor opened on a fresh meeting: the question asked, applied.
fn asked(w: &mut World, sid: u32, room: &crate::world::folk::persona::room::Room) -> floor::Asked {
    let conv = said(sid, "Any questions for me?", floor_line());
    let t = conv.turn(w, room, &conv.said.reading);
    let a = t.crowd.as_ref().and_then(|c| c.asked.clone()).expect("a question from the floor");
    conv.apply(w, &t);
    a
}

fn moved(hits: &[Sized], who: Them) -> f32 {
    let (t, m, _) = crowd::take(hits, who);
    t + m
}

#[test]
fn the_floor_asks_what_several_men_share_by_the_man_it_weighs_on_most() {
    let (mut w, ids) = team(8);
    let c = receivers_coach(&w);
    assert_eq!(stakes::holdover(&w, c), Some(Holdover::OnTheLine));
    let (sid, room) = meeting(&mut w);
    // The receivers share their coach's future; the linebackers don't.
    let shared = floor::shared(&w, &room);
    let q = shared.iter().find(|q| q.on == On::Holdover(c)).expect("the receivers coach's future is shared");
    assert_eq!(q.bloc, Some(Bloc::Room(Pos::of(Position::WR))));
    for &id in &ids[..4] {
        assert!(q.men.iter().any(|m| m.0 == Them::Player(id)), "receiver {id} shares it: {q:?}");
    }
    for &id in &ids[4..] {
        assert!(!q.men.iter().any(|m| m.0 == Them::Player(id)), "linebacker {id} doesn't: {q:?}");
    }
    assert!(shared.iter().all(|q| q.men.len() >= floor::SHARE_FULL), "a full room's question is three men's at least");
    // Given the floor, the bold captain stands up to ask for the men who
    // share it, and no one answers after him.
    let conv = said(sid, "Any questions for me?", floor_line());
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.clone().expect("a room");
    let a = cr.asked.clone().expect("a question from the floor");
    assert_eq!(a.who, Them::Player(ids[0]), "{a:?}");
    assert!(!cr.silent && cr.second.is_none(), "{cr:?}");
    assert_eq!(t.speaker.map(|x| x.0), Some(Them::Player(ids[0])));
    assert!(a.men.len() >= floor::SHARE_FULL && a.men.contains(&Them::Player(ids[0])), "{a:?}");
    assert_eq!(t.his_asks.len(), 1, "one question, the room's");
    assert!(t.his_asks[0].asks[0].starts_with("he asks ") && t.his_asks[0].asks[0].contains("to know"));
    assert!(!a.words.contains("his own"), "{}", a.words);
    conv.apply(&mut w, &t);
    let o = store::open(&w, sid).unwrap();
    let on = floor::on_table(o).expect("the room's question is on the table");
    assert_eq!((on.who, on.on.clone()), (a.who, Some(a.on.clone())));
}

#[test]
fn a_timid_full_room_keeps_its_questions_and_stays_quiet() {
    let (mut w, ids) = team(8);
    let cap = person(&w, ids[0]).unwrap();
    {
        let t = &mut w.people[cap].player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism) = (1, 1, 1, 20);
    }
    w.people[cap].trust = 0.1;
    let (sid, room) = meeting(&mut w);
    let conv = said(sid, "Any questions for me?", floor_line());
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.expect("a room");
    assert!(cr.asked.is_none() && cr.silent, "nobody clears the bar in front of the team: {cr:?}");
}

#[test]
fn an_answer_reaches_every_man_who_shares_the_question() {
    let (mut w, _) = team(8);
    let (sid, room) = meeting(&mut w);
    let a = asked(&mut w, sid, &room);
    let asker = a.who;
    // You answer the man who asked: every man who shares it hears it as his.
    let r = Reading { hits: vec![Hit { on: asker, item: Item::Pride, how: How::Reassured }], ..Reading::default() };
    let conv = said(sid, "He's staying. I watched the tape and I like how he coaches you.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.clone().expect("a room");
    assert_eq!(cr.answered.as_ref().map(|x| x.on.clone()), Some(a.on.clone()), "{cr:?}");
    // Each as one of a group, on the question's room or side (a man's day
    // still moves him a little either way).
    let item = a.on.bloc(&w).map_or(Item::Room, |b| b.item());
    let present: Vec<Them> = room.present.iter().map(|p| p.who).collect();
    let men: Vec<Them> = a.men.iter().copied().filter(|m| present.contains(m)).collect();
    for &m in men.iter().filter(|m| **m != asker) {
        let heard = t.hits.iter().any(|h| h.hit.on == m && h.hit.item == item && h.hit.how == How::Reassured);
        assert!(heard, "{m:?} shares the question and hears the answer: {:?}", t.hits);
    }
    let all: f32 = men.iter().map(|m| moved(&t.hits, *m)).sum();
    assert!(all > 0.0, "{all}: {:?}", t.hits);
    // A man who doesn't share it hears nothing of it.
    for x in present.iter().filter(|x| !men.contains(x)) {
        assert!(!t.hits.iter().any(|h| h.hit.on == *x && h.hit.item == item), "{x:?}: {:?}", t.hits);
    }
    // The man who asked it answers back for them; no new man's own ask.
    assert_eq!(t.speaker.map(|x| x.0), Some(asker));
    conv.apply(&mut w, &t);
    let o = store::open(&w, sid).unwrap();
    assert!(o.room_asks.iter().any(|x| x.on == Some(a.on.clone()) && x.answered), "{:?}", o.room_asks);
    // Answered, it isn't left open when the meeting ends.
    talk::end(&mut w, sid);
    assert!(!w.folk.live.persona.left.iter().any(|l| l.on == a.on), "{:?}", w.folk.live.persona.left);
}

#[test]
fn a_dodge_costs_a_little_with_each_man_who_shares_it() {
    let (mut w, ids) = team(8);
    let (sid, room) = meeting(&mut w);
    let a = asked(&mut w, sid, &room);
    let name = w.people[person(&w, ids[0]).unwrap()].name.clone();
    if let Some(s) = w.folk.scenes.iter_mut().find(|s| s.id == sid) {
        s.them(&name, "Coach, the guys want to know. What's the plan?", None);
    }
    let r = Reading { dodged: true, ..Reading::default() };
    let conv = said(sid, "We'll get to all that. Let's talk about the weight room.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    assert!(t.dodged);
    let present: Vec<Them> = room.present.iter().map(|p| p.who).collect();
    let men: Vec<Them> = a.men.iter().copied().filter(|m| present.contains(m)).collect();
    assert!(men.len() >= floor::SHARE_FULL);
    for &m in &men {
        let (tr, _, _) = crowd::take(&t.hits, m);
        assert!(tr < 0.0, "{m:?} waited on that answer: {:?}", t.hits);
    }
    // One man's dodge to his face costs more than the room's share of it.
    let one = crate::world::folk::persona::talk::hits::dodged(&w, men[0]);
    let (tr, _, _) = crowd::take(&t.hits, men[0]);
    assert!(tr > one.trust, "{tr} against {}", one.trust);
}

#[test]
fn a_question_left_open_weighs_each_week_until_you_answer_it() {
    let (mut w, _) = team(8);
    let (sid, room) = meeting(&mut w);
    let a = asked(&mut w, sid, &room);
    talk::end(&mut w, sid);
    let left = w.folk.live.persona.left.iter().find(|l| l.on == a.on).cloned().expect("left open");
    assert!(left.men.len() >= floor::SHARE_FULL);
    // It is on each man's own card for a one-on-one.
    let Them::Player(id) = left.men[0] else { panic!("a player") };
    let items = floor::left_items(&w, id);
    assert!(items.iter().any(|x| x.0 == a.on.key() && x.1.contains("left open")), "{items:?}");
    // A week on, each man waits a little more.
    let i = person(&w, id).unwrap();
    let before = w.people[i].mood;
    w.today = w.today.add(7);
    let d = w.today;
    floor::day(&mut w, d);
    let after = w.people[i].mood;
    assert!((before - after - floor::WAIT_MOOD).abs() < 1e-4, "{before} to {after}");
    let note =
        w.folk.moods.iter().find(|x| x.0 == id).and_then(|x| x.1.iter().find(|e| e.1 == Reason::OpenQuestion as u8));
    assert!(note.is_some_and(|n| n.2 == -1), "{note:?}");
    // The next week adds to the same reason.
    w.today = w.today.add(7);
    let d = w.today;
    floor::day(&mut w, d);
    let notes: Vec<_> = w.folk.moods.iter().find(|x| x.0 == id).map(|x| x.1.clone()).unwrap_or_default();
    let open: Vec<_> = notes.iter().filter(|e| e.1 == Reason::OpenQuestion as u8).collect();
    assert_eq!(open.len(), 1, "{notes:?}");
    assert_eq!(open[0].2, -2);
    // Taken up in his one-on-one, it is no longer open for him.
    let k = a.on.key();
    let took = Sized {
        hit: Hit { on: left.men[0], item: Item::Point(k), how: How::Reassured },
        trust: 0.0,
        mood: 0.0,
        faded: false,
    };
    floor::heard(&mut w, &[took]);
    assert!(!w.folk.live.persona.left.iter().any(|l| l.on == a.on && l.men.contains(&left.men[0])));
    // The rest wait no longer than `WAIT_WEEKS`.
    w.today = w.today.add(7 * i32::from(floor::WAIT_WEEKS));
    let d = w.today;
    floor::day(&mut w, d);
    assert!(!w.folk.live.persona.left.iter().any(|l| l.on == a.on), "{:?}", w.folk.live.persona.left);
}

#[test]
fn a_promise_in_your_answer_is_to_each_man_who_shares_the_question() {
    let (mut w, _) = team(8);
    let (sid, room) = meeting(&mut w);
    let a = asked(&mut w, sid, &room);
    let present: Vec<Them> = room.present.iter().map(|p| p.who).collect();
    let men: Vec<Them> = a.men.iter().copied().filter(|m| present.contains(m)).collect();
    let answered = floor::Answered { on: a.on.clone(), men: a.men.clone(), whole: false };
    let to = floor::covers(&w, &room, Some(&answered), None, "role", a.who);
    assert_eq!(to, men);
    // A promise to one man by name stays his.
    let one = floor::covers(&w, &room, Some(&answered), Some(a.who), "role", a.who);
    assert_eq!(one, vec![a.who]);
}

#[test]
fn a_line_that_calls_one_man_by_name_is_his() {
    let (mut w, ids) = team(8);
    let (_, room) = meeting(&mut w);
    let i = person(&w, ids[4]).unwrap();
    let first = w.people[i].name.split_whitespace().next().unwrap().to_string();
    let him = Them::Player(ids[4]);
    let to_room = |how| Reading { hits: vec![Hit { on: group::ROOM, item: Item::Room, how }], ..Reading::default() };
    // "Name, I need more from you": the room's hit is his.
    let r = floor::to_one(&w, &room, &format!("{first}, I need more from you."), to_room(How::Stung));
    assert_eq!(r.hits, vec![Hit { on: him, item: Item::Pride, how: How::Stung }], "{first}");
    // To the whole room, it stays the room's.
    let r = floor::to_one(&w, &room, &format!("{first}, everybody in here needs to step up."), to_room(How::Stung));
    assert_eq!(r.hits, vec![Hit { on: group::ROOM, item: Item::Room, how: How::Stung }]);
    // A name two men share is no one's.
    let j = person(&w, ids[5]).unwrap();
    let last = crate::world::names::surname_of(&w.people[j].name).to_string();
    w.people[i].name = format!("{first} {last}");
    let k = person(&w, ids[6]).unwrap();
    w.people[k].name = format!("{first} Other");
    let r = floor::to_one(&w, &room, &format!("{first}, I need more from you."), to_room(How::Stung));
    assert_eq!(r.hits, vec![Hit { on: group::ROOM, item: Item::Room, how: How::Stung }]);
}

#[test]
fn a_line_that_only_opens_the_floor_again_answers_nothing() {
    let (mut w, _) = team(8);
    let (sid, room) = meeting(&mut w);
    let a = asked(&mut w, sid, &room);
    // "Anything else?", heard by the room as a whole as a brush-off (the
    // real-model replay), takes nothing up.
    let mut r = floor_line();
    r.hits = crowd::listeners(&room).map(|m| Hit { on: m, item: Item::Room, how: How::Stung }).collect();
    let conv = said(sid, "Anything else?", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.clone().expect("a room");
    assert!(cr.answered.is_none(), "{cr:?}");
    conv.apply(&mut w, &t);
    let o = store::open(&w, sid).unwrap();
    assert!(o.room_asks.iter().any(|x| x.on == Some(a.on.clone()) && !x.answered), "{:?}", o.room_asks);
    // Still unanswered when the meeting ends, it stays open.
    talk::end(&mut w, sid);
    assert!(w.folk.live.persona.left.iter().any(|l| l.on == a.on), "{:?}", w.folk.live.persona.left);
}

#[test]
fn an_answer_for_the_whole_staff_answers_every_mans_coach() {
    let (mut w, ids) = team(8);
    let (sid, room) = meeting(&mut w);
    // The receivers and the linebackers each wait on a coach you took over.
    let shared = floor::shared(&w, &room);
    let lb: Vec<Them> = ids[4..].iter().map(|&x| Them::Player(x)).collect();
    let theirs = shared
        .iter()
        .find(|q| matches!(q.on, On::Holdover(_)) && lb.iter().all(|m| q.men.iter().any(|x| x.0 == *m)))
        .expect("the linebackers share their coach's future")
        .on
        .clone();
    let a = asked(&mut w, sid, &room);
    assert!(matches!(a.on, On::Holdover(_)) && a.on != theirs, "{a:?}");
    // The replay's answer: every coach, by Friday.
    let words = "Fair question. I'm meeting with every coach on this staff this week, and I'll tell you who's staying by Friday.";
    let r = Reading {
        acts: vec![Act::Deadline(w.today.add(3))],
        hits: vec![Hit { on: a.who, item: Item::Pride, how: How::Respected }],
        ..Reading::default()
    };
    let conv = said(sid, words, r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let ans = t.crowd.as_ref().and_then(|c| c.answered.clone()).expect("answered");
    assert!(ans.whole && ans.on == a.on, "{ans:?}");
    for m in &lb {
        assert!(ans.men.contains(m), "linebacker {m:?} waits on his own coach: {ans:?}");
        let heard = t.hits.iter().any(|h| h.hit.on == *m && matches!(h.hit.item, Item::Group(_)));
        assert!(heard, "{m:?}: {:?}", t.hits);
    }
    assert!(t.crowd.as_ref().and_then(|c| c.asked.as_ref()).is_none_or(|q| !matches!(q.on, On::Holdover(_))));
    conv.apply(&mut w, &t);
    // A bold linebacker given the floor again doesn't ask about his coach.
    let i = person(&w, ids[4]).unwrap();
    {
        let tr = &mut w.people[i].player.personality.traits;
        (tr.ego, tr.temper, tr.leadership, tr.professionalism) = (20, 20, 20, 1);
    }
    w.people[i].trust = 0.9;
    let conv = said(sid, "Anything else?", floor_line());
    let t = conv.turn(&w, &room, &conv.said.reading);
    let again = t.crowd.as_ref().and_then(|c| c.asked.clone());
    assert!(again.as_ref().is_none_or(|q| !matches!(q.on, On::Holdover(_))), "{again:?}");
    conv.apply(&mut w, &t);
    talk::end(&mut w, sid);
    let left = &w.folk.live.persona.left;
    assert!(!left.iter().any(|l| matches!(l.on, On::Holdover(_))), "{left:?}");
}

#[test]
fn a_man_never_asks_about_his_coach_in_front_of_him() {
    let (mut w, ids) = team(8);
    let c = receivers_coach(&w);
    // A full team meeting with your staff along the wall: the men waiting on
    // a coach you took over ask about the staff as a whole, never about one
    // coach by name with him standing there.
    let (sid, room) = team_meeting(&mut w);
    assert!(crowd::staff(&room).any(|x| x == Them::Coach(c)), "your receivers coach stands along the wall");
    store::begin(&mut w, sid, room.clone());
    let shared = floor::shared(&w, &room);
    assert!(!shared.iter().any(|q| matches!(q.on, On::Holdover(_))), "{shared:?}");
    let q = shared.iter().find(|q| q.on == On::WholeStaff).expect("the staff as a whole");
    assert_eq!(q.bloc, None);
    for &id in &ids {
        assert!(q.men.iter().any(|m| m.0 == Them::Player(id)), "{id} waits on his coach: {q:?}");
    }
    let a = asked(&mut w, sid, &room);
    assert_eq!(a.on, On::WholeStaff, "{a:?}");
    assert!(!a.words.contains("Coach "), "{}", a.words);
    // Any answer to it answers every man's question about his coach.
    let r = Reading {
        acts: vec![Act::Deadline(w.today.add(3))],
        hits: vec![Hit { on: a.who, item: Item::Pride, how: How::Respected }],
        ..Reading::default()
    };
    let conv = said(sid, "I'll sit down with each of them this week and tell you by Friday.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let ans = t.crowd.as_ref().and_then(|c| c.answered.clone()).expect("answered");
    assert!(ans.whole && ans.on == On::WholeStaff, "{ans:?}");
    for &id in &ids[4..] {
        assert!(ans.men.contains(&Them::Player(id)), "linebacker {id}: {ans:?}");
    }
    conv.apply(&mut w, &t);
    talk::end(&mut w, sid);
    assert!(!w.folk.live.persona.left.iter().any(|l| l.on.staff()), "{:?}", w.folk.live.persona.left);
    // In his own room, with him at the board, nobody asks about him at all.
    let wr = Pos::of(Position::WR);
    let sid = crowd::start_position_room(&mut w, wr).expect("the receivers' room");
    let s = w.folk.scenes.iter().find(|x| x.id == sid).unwrap().clone();
    let room = group::room(&w, &s).expect("a room");
    assert!(crowd::staff(&room).any(|x| x == Them::Coach(c)), "your receivers coach at the board");
    let shared = floor::shared(&w, &room);
    assert!(!shared.iter().any(|q| q.on == On::Holdover(c) || q.on == On::WholeStaff), "{shared:?}");
}
