//! Group talks as a room (thread "Make group talks feel like a room", the
//! nine items): each man takes a line his own way by his group, leaders
//! pull the room, a promise to the room reaches every man, a man called
//! out takes it harder with his friends, the right man answers, a full room
//! you ask stays quiet and a man who held back asks to see you, the room
//! has its own patience, the read is by groups, and a position room meets.
//! Group meetings GM1: one read for the scene and "Heard as" with its
//! direction, no line said twice, each man's badge on the whole meeting,
//! the second man answering the first man's lean, the room answering
//! together, and a summary however the meeting ends.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::coach::Group as Pos;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::crowd::{self, Bloc};
use crate::world::folk::persona::ear::{Act, Hit, How, Item, Reading, Resolving, Sized};
use crate::world::folk::persona::gameday::group;
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::persona::room::{Channel, Group, Room};
use crate::world::folk::persona::talk::{Conversation, Parts, Said, store};
use crate::world::folk::scene::{self, Kind, PromiseRead, Scene};
use crate::world::folk::{Team, person, ties};
use crate::world::{Stage, World};

/// Your college program with `n` more players on it, half at receiver and
/// half at linebacker, the first of each a captain, everyone calm.
fn team(n: usize) -> (World, Vec<u32>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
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
        w.people[i].mood = 0.0;
        w.people[i].trust = 0.5;
    }
    w.programs[p].captains = vec![v[0], v[n / 2]];
    let ids = v.iter().map(|&i| w.people[i].player.id).collect();
    (w, ids)
}

fn meeting(w: &mut World) -> (u32, crate::world::folk::persona::room::Room) {
    let mut s = Scene::new(Kind::TeamMeeting, w.today, "A team meeting");
    s.team = Team::seat(w);
    let sid = scene::add(w, s);
    let s = w.folk.scenes.iter().find(|x| x.id == sid).unwrap().clone();
    let room = group::room(w, &s).expect("a room");
    store::begin(w, sid, room.clone());
    (sid, room)
}

fn said(sid: u32, words: &str, reading: Reading) -> Conversation<'static> {
    Conversation {
        parts: Parts::today(),
        said: Said { scene: sid, words: words.into(), reading, promises: Vec::new() },
    }
}

#[test]
fn each_group_hears_a_line_its_own_way() {
    let (mut w, ids) = team(8);
    for &id in &ids[1..3] {
        let i = person(&w, id).unwrap();
        w.people[i].last_role = Some(PlayingTime::Starter);
    }
    let (sid, room) = meeting(&mut w);
    // "Every job is open": the starters doubted, the backups reassured.
    let r = Reading {
        hits: vec![
            Hit { on: Bloc::Starters.them(), item: Item::Room, how: How::Doubted },
            Hit { on: Bloc::Backups.them(), item: Item::Room, how: How::Reassured },
        ],
        ..Reading::default()
    };
    let r = crowd::expand(&w, &room, r);
    let starter = Them::Player(ids[1]);
    let backup = Them::Player(ids[5]);
    assert!(r.hits.contains(&Hit { on: starter, item: Bloc::Starters.item(), how: How::Doubted }), "{:?}", r.hits);
    assert!(r.hits.contains(&Hit { on: backup, item: Bloc::Backups.item(), how: How::Reassured }));
    assert!(!r.hits.iter().any(|h| h.item == Item::Room), "a group's reading takes the room's place");
    let conv = said(sid, "Every job is open.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let (st, sm, _) = crowd::take(&t.hits, starter);
    let (bt, bm, _) = crowd::take(&t.hits, backup);
    assert!(st + sm < 0.0 && bt + bm > 0.0, "starter {} backup {}", st + sm, bt + bm);
    // The read names a group, never one captain for the room.
    let read = crowd::read(&w, &room, &t.hits, None);
    assert!(!read.heard.contains("on the team"), "{}", read.heard);
}

#[test]
fn a_line_to_the_defense_is_answered_by_a_defensive_leader() {
    let (mut w, ids) = team(8);
    let (sid, room) = meeting(&mut w);
    let r = crowd::expand(
        &w,
        &room,
        Reading {
            hits: vec![Hit { on: Bloc::Defense.them(), item: Item::Room, how: How::Respected }],
            ..Reading::default()
        },
    );
    let open = store::open(&w, sid).unwrap().clone();
    let v = crowd::voices(&w, w.folk.scenes.iter().find(|s| s.id == sid), &room, &r, &open);
    let first = v.first.expect("someone answers");
    let i = match first {
        Them::Player(id) => person(&w, id).unwrap(),
        _ => panic!("a player"),
    };
    assert!(!Pos::of(w.people[i].player.position).offense(), "{first:?} answered for the defense");
    // To the offense, an offensive man.
    let r = crowd::expand(
        &w,
        &room,
        Reading {
            hits: vec![Hit { on: Bloc::Offense.them(), item: Item::Room, how: How::Respected }],
            ..Reading::default()
        },
    );
    let v = crowd::voices(&w, w.folk.scenes.iter().find(|s| s.id == sid), &room, &r, &open);
    let Some(Them::Player(id)) = v.first else { panic!("a player answers") };
    assert!(Pos::of(w.people[person(&w, id).unwrap()].player.position).offense());
    // Asked about by name, he answers himself.
    let r = Reading {
        acts: vec![Act::Question { topic: Topic::Injury, about: Some(Them::Player(ids[3])), words: String::new() }],
        ..Reading::default()
    };
    let v = crowd::voices(&w, w.folk.scenes.iter().find(|s| s.id == sid), &room, &r, &open);
    assert_eq!(v.first, Some(Them::Player(ids[3])));
    assert!(v.own);
}

#[test]
fn a_full_room_you_ask_stays_quiet_and_a_man_who_held_back_comes_later() {
    let (mut w, ids) = team(8);
    // Quiet men all: what the room shares (the coaches you took over, you)
    // clears no one's bar in front of the team (group meetings GM2).
    let p = w.seat.and_then(|s| s.program).unwrap();
    for i in w.programs[p].roster.clone() {
        let t = &mut w.people[i].player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism) = (1, 1, 1, 20);
    }
    let quiet = person(&w, ids[6]).unwrap();
    w.people[quiet].mood = -0.5;
    {
        let t = &mut w.people[quiet].player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism) = (3, 3, 3, 18);
    }
    let (sid, room) = meeting(&mut w);
    let r = Reading {
        acts: vec![Act::Question { topic: Topic::Nothing, about: None, words: String::new() }],
        ..Reading::default()
    };
    let conv = said(sid, "Anyone have a problem with this?", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let c = t.crowd.clone().expect("a room's turn");
    assert!(c.silent, "a full room stays quiet: {c:?}");
    assert!(c.held.contains(&Them::Player(ids[6])), "{c:?}");
    let before = w.folk.scenes.len();
    conv.apply(&mut w, &t);
    let asks = w.folk.scenes[before..].iter().find(|s| s.kind == Kind::OneOnOne && s.a == u64::from(ids[6]));
    assert!(asks.is_some(), "he asks to see you the next day");
    // The meeting keeps him for its summary (GM1).
    let o = store::open(&w, sid).unwrap();
    assert!(o.coming.contains(&Them::Player(ids[6])) && o.held_back.contains(&Them::Player(ids[6])));
}

#[test]
fn a_promise_to_the_room_is_to_every_man_in_it() {
    let (mut w, ids) = team(6);
    let (sid, room) = meeting(&mut w);
    let before = w.folk.promises.len();
    let p = PromiseRead { kind: "role".into(), to: Some(group::ROOM), ..PromiseRead::default() };
    let conv = Conversation {
        parts: Parts::today(),
        said: Said {
            scene: sid,
            words: "Whoever works hardest plays.".into(),
            reading: Reading {
                acts: vec![Act::Promise { words: "Whoever works hardest plays".into(), terms: Vec::new() }],
                ..Reading::default()
            },
            promises: vec![p],
        },
    };
    let t = conv.turn(&w, &room, &conv.said.reading);
    conv.apply(&mut w, &t);
    let to: Vec<_> = w.folk.promises[before..].iter().map(|p| p.to).collect();
    assert!(to.len() > 2, "{to:?}");
    for id in &ids {
        assert!(to.contains(&crate::world::folk::talks::PromiseTo::Player(*id)), "{id} has it");
    }
    // The summary says it once, to the room (GM1).
    let lines = crowd::summary(&w, store::open(&w, sid).unwrap());
    assert_eq!(lines.iter().filter(|l| l.starts_with("You promised")).count(), 1, "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("You promised everyone in the room")), "{lines:?}");
}

#[test]
fn a_man_called_out_takes_it_harder_and_his_friend_feels_it() {
    let (mut w, ids) = team(6);
    ties::bond(&mut w, ids[1], ids[2], 40);
    let (sid, room) = meeting(&mut w);
    let s = w.folk.scenes.iter().find(|x| x.id == sid).cloned();
    let mut hits = vec![Sized {
        hit: Hit { on: Them::Player(ids[1]), item: Item::Pride, how: How::Stung },
        trust: -0.04,
        mood: -0.02,
        faded: false,
    }];
    crowd::adjust(&w, s.as_ref(), &room, &mut hits);
    assert!((hits[0].trust + 0.04 * crowd::PUBLIC).abs() < 1e-6, "{:?}", hits[0]);
    let friend = crowd::take(&hits, Them::Player(ids[2]));
    assert!(friend.0 < 0.0, "his friend takes a share: {friend:?}");
}

#[test]
fn leaders_pull_the_men_close_to_them() {
    let (mut w, ids) = team(6);
    let cap = ids[0];
    {
        let i = person(&w, cap).unwrap();
        w.people[i].player.personality.traits.leadership = 19;
    }
    ties::bond(&mut w, cap, ids[1], 60);
    let (sid, room) = meeting(&mut w);
    let s = w.folk.scenes.iter().find(|x| x.id == sid).cloned();
    let mut hits = vec![Sized {
        hit: Hit { on: Them::Player(cap), item: Item::Room, how: How::Stung },
        trust: -0.05,
        mood: -0.05,
        faded: false,
    }];
    crowd::adjust(&w, s.as_ref(), &room, &mut hits);
    let (t, m, _) = crowd::take(&hits, Them::Player(ids[1]));
    assert!(t + m < 0.0, "his friend follows the captain's read: {}", t + m);
    assert!(t + m > -0.1 * crowd::PULL * 1.01, "only part of the way");
}

#[test]
fn a_room_is_lost_as_a_room() {
    let (mut w, _) = team(6);
    let (sid, room) = meeting(&mut w);
    if let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == sid) {
        o.lines = 2;
        o.patience.0 = 0.0001;
    }
    let conv = said(sid, "Let me tell you about my time at a clinic in 1998.", Reading::default());
    let t = conv.turn(&w, &room, &conv.said.reading);
    assert!(t.ends.is_some(), "{:?}", t.patience);
    assert!(t.say.released.iter().any(|l| l == "You've lost the room."), "{:?}", t.say.released);
    assert!(!t.say.released.iter().any(|l| l.contains("He's done talking")));
}

/// A typed first team meeting is one dated reason a man, named for it,
/// however many lines it ran: before this each line left him "a talk with
/// you" of its own, some up and some down, all on the day you arrived
/// (Cain 2026-12-10), and a long one pushed his real reasons out.
#[test]
fn a_meeting_is_one_reason_in_his_history() {
    use crate::world::folk::talks::{self, Reason};
    let (mut w, ids) = team(6);
    let (sid, room) = meeting(&mut w);
    // Each man's sum of the lines' moods as the notes keep them (percent).
    let mut kept: Vec<(u32, i32)> = ids.iter().map(|&id| (id, 0)).collect();
    for (k, how) in [How::Reassured, How::Stung, How::Reassured].into_iter().enumerate() {
        let r = crowd::expand(
            &w,
            &room,
            Reading { hits: vec![Hit { on: group::ROOM, item: Item::Room, how }], ..Reading::default() },
        );
        let conv = said(sid, &format!("Line {k}."), r);
        let t = conv.turn(&w, &room, &conv.said.reading);
        for h in &t.hits {
            if let Them::Player(id) = h.hit.on
                && h.mood.abs() >= 0.005
                && let Some(x) = kept.iter_mut().find(|x| x.0 == id)
            {
                x.1 += (h.mood * 100.0).round() as i32;
            }
        }
        conv.apply(&mut w, &t);
        if t.ends.is_some() {
            break;
        }
    }
    let today = w.today;
    let mut felt = 0;
    for &(id, v) in &kept {
        let notes: Vec<_> = w.folk.moods.iter().find(|x| x.0 == id).map_or(Vec::new(), |x| x.1.clone());
        assert!(!notes.iter().any(|n| n.1 == Reason::Talk as u8), "no line is a talk with you: {notes:?}");
        let meeting: Vec<_> = notes.iter().filter(|n| n.0 == today && n.1 == Reason::FirstMeeting as u8).collect();
        assert!(meeting.len() <= 1, "one reason for the meeting: {notes:?}");
        if let Some(n) = meeting.first() {
            assert_eq!(i32::from(n.2), v, "the meeting's lines, summed: {notes:?}");
            felt += 1;
        }
        assert!(
            !talks::reasons(&w, id).iter().any(|r| r.1.contains("a talk with you")),
            "{:?}",
            talks::reasons(&w, id)
        );
    }
    assert!(felt > 2, "the meeting is in their history: {kept:?}");
}

#[test]
fn a_position_room_meets_with_its_coach() {
    let (mut w, _) = team(6);
    let sid = crowd::start_position_room(&mut w, Pos::Receivers).expect("it opens");
    assert_eq!(crowd::start_position_room(&mut w, Pos::Receivers), Ok(sid), "the same meeting while it's open");
    let s = scene::open(&mut w, sid).expect("it opens");
    let room = group::room(&w, &s).expect("a room");
    assert_eq!(room.channel, Channel::Group(Group::Position(Pos::Receivers as u8)));
    for p in crowd::listeners(&room) {
        let Them::Player(id) = p else { continue };
        let i = person(&w, id).unwrap();
        assert_eq!(Pos::of(w.people[i].player.position), Pos::Receivers);
    }
    assert!(group::is_group(&s));
    // Its groups are the starters and the backups, never the sides.
    assert!(!crowd::blocs(&w, &room).contains(&Bloc::Defense));
}

#[test]
fn a_line_that_calls_out_a_group_goes_to_it() {
    assert_eq!(crowd::addressed("Defense, you were flying around."), Some(Bloc::Defense));
    assert_eq!(crowd::addressed("Alright, seniors: I need you to lead."), Some(Bloc::Seniors));
    assert_eq!(crowd::addressed("O-line, that was a clinic."), Some(Bloc::Room(Pos::OL)));
    assert_eq!(crowd::addressed("The defense played hard and I loved it."), None);
    assert_eq!(crowd::addressed("Anyone have a problem with that?"), None);
    let (mut w, _) = team(8);
    let (sid, room) = meeting(&mut w);
    // The ear read it as to the whole room; the words aim it.
    let r =
        Reading { hits: vec![Hit { on: group::ROOM, item: Item::Room, how: How::Respected }], ..Reading::default() };
    let r = crowd::expand(&w, &room, crowd::aim(&w, &room, "Defense, you were flying around.", r));
    assert!(!r.hits.is_empty());
    for h in &r.hits {
        let Them::Player(id) = h.on else { continue };
        let i = person(&w, id).unwrap();
        assert!(!Pos::of(w.people[i].player.position).offense(), "{h:?} reached the offense");
        assert_eq!(h.item, Bloc::Defense.item());
    }
    // The ear tagging the linebackers too still reads as the defense.
    let mut r = r;
    for h in r.hits.clone() {
        r.hits.push(Hit { on: h.on, item: Bloc::Room(Pos::LB).item(), how: h.how });
    }
    // The read names the defense, not its rooms.
    let conv = said(sid, "Defense, you were flying around.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let read = crowd::read(&w, &room, &t.hits, None);
    assert!(read.heard.contains("the defense"), "{}", read.heard);
    assert!(!read.heard.contains("linebackers"), "{}", read.heard);
}

#[test]
fn a_question_put_to_the_room_by_its_tag_is_asking_the_room() {
    let r = Reading {
        acts: vec![Act::Question { topic: Topic::Nothing, about: Some(group::ROOM), words: String::new() }],
        ..Reading::default()
    };
    assert!(crowd::asks_room(&r));
    // Opening the floor, whatever the ear took it to be about.
    let r = Reading {
        acts: vec![Act::Question { topic: Topic::Job, about: None, words: "Anyone have a problem with that?".into() }],
        ..Reading::default()
    };
    assert!(crowd::asks_room(&r));
    // A question about the plan is no open floor.
    let r = Reading {
        acts: vec![Act::Question { topic: Topic::Job, about: None, words: "Who starts at corner?".into() }],
        ..Reading::default()
    };
    assert!(!crowd::asks_room(&r));
}

#[test]
fn a_decision_to_the_room_benches_nobody() {
    let (mut w, _) = team(8);
    let (sid, room) = meeting(&mut w);
    let r = Reading {
        acts: vec![Act::Decision(crate::world::folk::persona::terms::Decision::Benched)],
        ..Reading::default()
    };
    let conv = said(sid, "Every job on this team is open. Nobody is safe.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    assert!(t.confirm.is_empty(), "{:?}", t.confirm);
}

#[test]
fn in_front_of_the_team_a_bold_backup_still_keeps_it_for_later() {
    let (mut w, ids) = team(8);
    let loud = person(&w, ids[5]).unwrap();
    w.people[loud].mood = -0.8;
    {
        let t = &mut w.people[loud].player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism) = (19, 19, 6, 3);
    }
    let (sid, room) = meeting(&mut w);
    let r = Reading {
        acts: vec![Act::Question { topic: Topic::Nothing, about: None, words: "Any questions?".into() }],
        ..Reading::default()
    };
    let conv = said(sid, "Any questions?", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let c = t.crowd.clone().expect("a room's turn");
    // Only a leader stands up in front of the team, with a question the
    // room shares (group meetings GM2), never the backup.
    let loud = Them::Player(ids[5]);
    assert!(t.speaker.is_none_or(|x| x.0 != loud), "only a leader stands up in front of the team: {c:?}");
    assert!(c.asked.as_ref().is_none_or(|a| a.who != loud), "{c:?}");
    assert!(c.held.contains(&loud), "{c:?}");
}

#[test]
fn a_hard_word_to_the_whole_room_sends_no_one_out() {
    let (mut w, ids) = team(8);
    let hot = person(&w, ids[3]).unwrap();
    w.people[hot].mood = -0.6;
    {
        let t = &mut w.people[hot].player.personality.traits;
        (t.ego, t.temper, t.professionalism) = (20, 20, 1);
    }
    let (sid, room) = meeting(&mut w);
    let r = crowd::expand(
        &w,
        &room,
        Reading { hits: vec![Hit { on: group::ROOM, item: Item::Room, how: How::Threatened }], ..Reading::default() },
    );
    let conv = said(sid, "Every job on this team is open. Nobody is safe.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let c = t.crowd.clone().expect("a room's turn");
    assert!(c.walked.is_empty(), "{c:?}");
}

// ---------- group meetings GM1 ----------

/// One man's take on a line, half on his trust and half on his mood.
fn one(on: Them, how: How, v: f32) -> Sized {
    Sized { hit: Hit { on, item: Item::Room, how }, trust: v / 2.0, mood: v / 2.0, faded: false }
}

/// Every man in the room's take, by a rule on his index.
fn hits_by(w: &World, room: &Room, f: impl Fn(usize) -> Option<(How, f32)>) -> Vec<Sized> {
    crowd::players(w, room)
        .into_iter()
        .filter_map(|i| f(i).map(|(how, v)| one(Them::Player(w.people[i].player.id), how, v)))
        .collect()
}

/// Every man on the roster with the same makeup, so who speaks reads the
/// line and not his traits.
fn even(w: &mut World, ids: &[u32]) {
    for &id in ids {
        let i = person(w, id).unwrap();
        let t = &mut w.people[i].player.personality.traits;
        (t.ego, t.temper, t.leadership, t.professionalism) = (10, 10, 10, 10);
    }
}

#[test]
fn heard_as_and_the_scene_say_the_same_thing_with_its_direction() {
    let (mut w, _) = team(8);
    let (_, room) = meeting(&mut w);
    // A hard line: it fires the offense up and stings the defense.
    let hits = hits_by(&w, &room, |i| {
        if Bloc::Offense.has(&w, i) {
            Some((How::Stung, 0.03))
        } else if Bloc::Defense.has(&w, i) {
            Some((How::Stung, -0.03))
        } else {
            None
        }
    });
    let read = crowd::read(&w, &room, &hits, None);
    let overall = read.overall.expect("a line to the whole room reads the room first");
    assert!(matches!(overall, crowd::Overall::Split(_)), "{overall:?}");
    assert!(read.heard.starts_with(overall.heard()), "{}", read.heard);
    assert!(read.heard.contains("fired up the offense"), "{}", read.heard);
    assert!(read.heard.contains("stung the defense"), "{}", read.heard);
    let line = read.line(&[]);
    assert!(overall.lines().iter().any(|l| line.starts_with(l)), "{line}");
    assert!(line.contains("The offense is fired up."), "{line}");
    assert!(line.contains("The defense looks stung."), "{line}");
    assert!(!line.contains("nod"), "a stung group never nods: {line}");
    // A warm line that lands with everyone reads as landing, and names no
    // group that went with the room.
    let hits = hits_by(&w, &room, |_| Some((How::Respected, 0.02)));
    let read = crowd::read(&w, &room, &hits, None);
    assert_eq!(read.overall, Some(crowd::Overall::Lands));
    assert!(read.groups.is_empty(), "{:?}", read.groups);
    assert_eq!(read.heard, "it landed with most of the room");
    assert!(crowd::Overall::Lands.lines().contains(&read.line(&[]).as_str()));
}

#[test]
fn a_meeting_never_hears_the_same_line_twice() {
    let (mut w, _) = team(8);
    let (_, room) = meeting(&mut w);
    // Under the bar: the room took it in quietly, every time.
    let hits = hits_by(&w, &room, |_| Some((How::Respected, 0.004)));
    let read = crowd::read(&w, &room, &hits, None);
    assert_eq!(read.overall, Some(crowd::Overall::Quiet));
    assert!(read.quiet());
    let mut past: Vec<String> = Vec::new();
    loop {
        let l = read.line(&past);
        if l.is_empty() {
            break;
        }
        assert!(!past.contains(&l), "{l} twice");
        past.push(l);
    }
    assert!(past.len() >= 3, "{past:?}");
    // The room's other lines the same way.
    let said = vec!["Nobody says a word.".to_string()];
    assert_eq!(crowd::fresh(&said, crowd::silence(false)).as_deref(), Some("No hands go up."));
    let all: Vec<String> = crowd::DRIFTING.iter().map(|s| s.to_string()).collect();
    assert_eq!(crowd::fresh(&all, crowd::DRIFTING), None);
}

#[test]
fn a_mans_badge_is_where_he_stands_after_the_meeting_so_far() {
    let (mut w, ids) = team(8);
    let (_, room) = meeting(&mut w);
    let [a, b, c, d] = [ids[1], ids[2], ids[5], ids[6]].map(Them::Player);
    let mut stands: Vec<crowd::Stand> = Vec::new();
    // First line: he's honored, he's stung, a sting fires him up, a hair.
    crowd::add_stands(
        &mut stands,
        &room,
        &[
            one(a, How::Respected, 0.05),
            one(b, How::Stung, -0.02),
            one(c, How::Stung, 0.02),
            one(d, How::Respected, 0.004),
        ],
    );
    // Second line: he cools a little, he's stung again.
    crowd::add_stands(&mut stands, &room, &[one(a, How::Doubted, -0.02), one(b, How::Stung, -0.02)]);
    let tag = |x: Them| stands.iter().find(|s| s.who == x).and_then(crowd::tag);
    assert_eq!(tag(a), Some("Warming"), "the whole meeting, not the last line");
    assert_eq!(tag(b), Some("Stung"));
    assert_eq!(tag(c), Some("Fired up"), "a sting that fired him up");
    assert_eq!(tag(d), None, "a hair is no badge: the read counts him unmoved too");
    assert!(stands.iter().all(|s| s.who != Them::Player(ids[3])), "a man no line reached is listening");
    // The room's own badge reads the room like a line.
    assert_eq!(crowd::room_tag(&stands, 8).map(|x| x.0), Some("Warming"));
    assert_eq!(crowd::room_tag(&[], 8), None);
}

#[test]
fn the_second_man_speaks_after_the_first_by_his_own_take() {
    let (mut w, ids) = team(8);
    even(&mut w, &ids);
    let (_, room) = meeting(&mut w);
    let [first, with, against] = [ids[0], ids[1], ids[2]].map(Them::Player);
    let hits =
        vec![one(first, How::Respected, 0.12), one(with, How::Respected, 0.12), one(against, How::Doubted, -0.12)];
    // His own take, when he speaks for himself; the room's when he speaks
    // for it.
    assert!((crowd::lean(&room, &hits, first, true) - 0.12).abs() < 1e-6);
    let n = crowd::listeners(&room).count() as f32;
    assert!((crowd::lean(&room, &hits, first, false) - 0.12 / n).abs() < 1e-6);
    // The lean picks him: a man the line moved the other way speaks.
    assert_eq!(crowd::second(&w, &room, &hits, first, 0.12), Some(against));
    assert_eq!(crowd::second(&w, &room, &hits, first, -0.12), Some(with));
    // His card says his own take and that he speaks right after the first
    // man; whether he backs him up is for the first man's own words, never
    // a label of the game's (a captain the room's read called against you
    // said "Nobody in here is arguing that, Coach" on the real model).
    let words = crowd::take_words(&w, &hits, against, first);
    assert!(words.contains("rubbed him the wrong way: he doesn't like it"), "{words}");
    assert!(words.contains("He speaks right after") && words.contains("words match his own take"), "{words}");
    assert!(!words.contains("pushes back on") && !words.contains("He backs"), "{words}");
    let words = crowd::take_words(&w, &hits, with, first);
    assert!(words.contains("made him feel respected: he's with the coach on it"), "{words}");
    // Said plainly, his own take and nothing about the first man's.
    assert!(crowd::second_words(&w, &hits, against).ends_with("speaks up too: he doesn't like it."));
    assert!(crowd::second_words(&w, &hits, with).ends_with("speaks up too: he's with you on it."));
}

#[test]
fn the_room_answers_together_by_how_many_are_with_you() {
    assert_eq!(
        crowd::calls("Good to see everyone. How's everyone feeling?", &Reading::default()),
        Some(crowd::Call::Feeling)
    );
    assert_eq!(crowd::calls("We go to work this week. You with me?", &Reading::default()), Some(crowd::Call::Yes));
    assert_eq!(crowd::calls("We start Monday, right?", &Reading::default()), Some(crowd::Call::Yes));
    assert_eq!(crowd::calls("Any questions for me?", &Reading::default()), None, "an open floor asks for questions");
    assert_eq!(crowd::calls("You with me.", &Reading::default()), None);
    let asked = |w: &World, sid: u32, room: &crate::world::folk::persona::room::Room| {
        let r = Reading {
            acts: vec![Act::Question { topic: Topic::Mood, about: Some(group::ROOM), words: String::new() }],
            ..Reading::default()
        };
        let conv = said(sid, "Good to see everyone. How's everyone feeling?", r);
        conv.turn(w, room, &conv.said.reading).crowd.expect("a room's turn")
    };
    // A warm room answers, most of it together.
    let (mut w, ids) = team(8);
    for &id in &ids {
        let i = person(&w, id).unwrap();
        (w.people[i].trust, w.people[i].mood) = (0.8, 0.5);
    }
    let (sid, room) = meeting(&mut w);
    let c = asked(&w, sid, &room);
    assert!(c.together, "{c:?}");
    assert!(c.sounds.len() == 1 && c.sounds[0].contains("Good, Coach"), "{c:?}");
    // A cold one doesn't.
    let (mut w, ids) = team(8);
    for &id in &ids {
        let i = person(&w, id).unwrap();
        (w.people[i].trust, w.people[i].mood) = (0.1, -0.8);
    }
    let (sid, room) = meeting(&mut w);
    let c = asked(&w, sid, &room);
    assert!(c.together && c.sounds.len() == 1 && !c.sounds[0].contains("Coach"), "{c:?}");
    // A joke gets a laugh from a warm room.
    let (mut w, ids) = team(8);
    for &id in &ids {
        let i = person(&w, id).unwrap();
        (w.people[i].trust, w.people[i].mood) = (0.8, 0.5);
    }
    let (sid, room) = meeting(&mut w);
    let conv = said(sid, "I've seen better hair on a bowling ball.", Reading { joke: true, ..Reading::default() });
    let c = conv.turn(&w, &room, &conv.said.reading).crowd.expect("a room's turn");
    assert!(c.together && c.sounds.len() == 1 && c.sounds[0].to_lowercase().contains("laugh"), "{c:?}");
}

#[test]
fn a_meeting_ends_with_who_warmed_who_cooled_and_what_is_left_open() {
    let (mut w, ids) = team(8);
    let (sid, _) = meeting(&mut w);
    let stand = |id: u32, v: f32| crowd::Stand { who: Them::Player(id), v, up: None, down: None };
    let raised = |id: u32, words: &str, answered: bool| crowd::Raised {
        who: Them::Player(id),
        words: words.into(),
        line: 1,
        answered,
        on: None,
        men: Vec::new(),
        whole: false,
    };
    if let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == sid) {
        o.lines = 3;
        o.stands = vec![stand(ids[0], 0.05), stand(ids[1], 0.03), stand(ids[4], -0.05), stand(ids[5], 0.004)];
        o.room_asks = vec![
            raised(ids[6], "he asks where he stands and what it takes to play more", false),
            raised(ids[7], "he asks about his money", true),
        ];
        o.coming = vec![Them::Player(ids[6])];
        o.held_back = vec![Them::Player(ids[6]), Them::Player(ids[3])];
    }
    let lines = crowd::summary(&w, store::open(&w, sid).unwrap());
    let all = lines.join("\n");
    assert!(all.contains("warmed to you"), "{all}");
    assert!(all.contains("cooled on you"), "{all}");
    assert!(all.contains("could be looking at the portal"), "{all}");
    assert!(all.contains("Still open:") && all.contains("asked where he stands"), "{all}");
    assert!(!all.contains("his money"), "an answered question isn't open: {all}");
    assert!(all.contains("wants a word with you tomorrow"), "{all}");
    assert!(all.contains("One more looked like he had something on his mind."), "{all}");
    // However it ends, the summary is how it went.
    crate::world::folk::persona::talk::end(&mut w, sid);
    let s = w.folk.scenes.iter().find(|x| x.id == sid).unwrap();
    assert!(s.done, "{s:?}");
    for l in &lines {
        assert!(s.outcome.contains(l), "{l} missing from {:?}", s.outcome);
    }
}

// ---------- GM5: your staff in the room ----------

/// A coach on your staff in `slot` (your receivers coach, or your offensive
/// coordinator), his trust in you at `trust`, no mentor of the old staff.
fn your_coach_in(w: &mut World, receivers: bool, trust: f32) -> usize {
    let p = w.seat.and_then(|s| s.program).unwrap();
    let g = Pos::Receivers as usize;
    let you = w.career.as_ref().map(|c| c.coach);
    let held = if receivers { w.programs[p].position_coaches[g] } else { w.programs[p].oc };
    let c = held.unwrap_or_else(|| {
        let prog = &w.programs[p];
        (0..w.coaches.len())
            .find(|&c| {
                Some(c) != you
                    && prog.head_coach != Some(c)
                    && prog.oc != Some(c)
                    && prog.dc != Some(c)
                    && !prog.position_coaches.contains(&Some(c))
            })
            .unwrap()
    });
    if receivers {
        w.programs[p].position_coaches[g] = Some(c);
    } else {
        w.programs[p].oc = Some(c);
    }
    w.coaches[c].mentor = None;
    w.folk.mine.set_trust(crate::world::folk::coach_key(c), trust);
    c
}

/// His bond with a coach, at `close`.
fn bond(w: &mut World, id: u32, c: usize, close: f32) {
    use crate::world::folk::bonds::{Bond, Met};
    let mut list: Vec<Bond> = w.folk.bonds.by.get(&id).map(|l| l.to_vec()).unwrap_or_default();
    list.retain(|b| b.coach != c as u32);
    list.push(Bond {
        coach: c as u32,
        close,
        best: close,
        trust: 0.6,
        fit: 1.0,
        met: Met::Inherited,
        flags: 0,
        weeks: 20,
    });
    w.folk.bonds.by.insert(id, list);
}

/// The man you replaced, with `c` his protégé kept on from his staff.
fn old_coach_of(w: &mut World, c: usize) -> usize {
    let you = w.career.as_ref().map(|x| x.coach);
    let staff = crowd::your_staff(w, Team::seat(w).unwrap());
    let o = (0..w.coaches.len()).find(|&o| Some(o) != you && o != c && !staff.contains(&o)).unwrap();
    w.folk.takeover =
        Some(crate::world::folk::takeover::Takeover { team: Team::seat(w), old_coach: Some(o), ..Default::default() });
    w.coaches[c].mentor = Some(o);
    o
}

fn receivers_room(w: &mut World) -> (u32, Room) {
    let sid = crowd::start_position_room(w, Pos::Receivers).expect("it opens");
    let s = scene::open(w, sid).expect("it opens");
    let room = group::room(w, &s).expect("a room");
    store::begin(w, sid, room.clone());
    (sid, room)
}

fn to_room(w: &World, room: &Room, how: How) -> Reading {
    crowd::expand(w, room, Reading { hits: vec![Hit { on: group::ROOM, item: Item::Room, how }], ..Reading::default() })
}

/// GM5 (item 10): his backing adds his bond with each man x 0.2 to how your
/// line lands with him, either way; against you it takes it away; cool, it
/// does nothing.
#[test]
fn the_position_coach_backs_your_line_by_his_bond_with_each_man() {
    use crate::world::folk::persona::crowd::{BACKING, Backing};
    let (mut w, ids) = team(6);
    let c = your_coach_in(&mut w, true, 0.6);
    bond(&mut w, ids[0], c, 0.5);
    let (_, room) = receivers_room(&mut w);
    assert!(crowd::staff(&room).any(|x| x == c), "he's at the board");
    let (mine, other) = (Them::Player(ids[0]), Them::Player(ids[1]));
    let at = |on: Them, v: f32| Sized {
        hit: Hit { on, item: Item::Room, how: How::Respected },
        trust: v,
        mood: v,
        faded: false,
    };
    let k = 1.0 + BACKING * 0.5;
    let mut hits = vec![at(mine, 0.02), at(other, 0.02)];
    crowd::back(&w, &room, c, Backing::Backs, &mut hits);
    assert!((hits[0].trust - 0.02 * k).abs() < 1e-6, "{hits:?}");
    assert_eq!(hits[1].trust, 0.02, "no bond with him, no backing");
    // A line that went badly with the man is softened by his backing.
    let mut hits = vec![at(mine, -0.02)];
    crowd::back(&w, &room, c, Backing::Backs, &mut hits);
    assert!((hits[0].trust + 0.02 * (2.0 - k)).abs() < 1e-6, "{hits:?}");
    // Against you, the other way; cool, nothing.
    let mut hits = vec![at(mine, 0.02)];
    crowd::back(&w, &room, c, Backing::Against, &mut hits);
    assert!((hits[0].trust - 0.02 * (2.0 - k)).abs() < 1e-6, "{hits:?}");
    let mut hits = vec![at(mine, 0.02)];
    crowd::back(&w, &room, c, Backing::Cool, &mut hits);
    assert_eq!(hits[0].trust, 0.02);
}

/// GM5: he speaks on a line to his room (and the room's man answers after
/// him, no second man), never on a question to the room, and a question to
/// him by name is his to answer, with nothing of his own job in it.
#[test]
fn the_position_coach_speaks_in_his_room_and_answers_when_asked() {
    use crate::world::folk::persona::crowd::Backing;
    use crate::world::folk::persona::room::Seat;
    let (mut w, _) = team(6);
    let c = your_coach_in(&mut w, true, 0.6);
    let (sid, room) = receivers_room(&mut w);
    let conv = said(sid, "This room is going to carry us this fall.", to_room(&w, &room, How::Respected));
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.clone().expect("a room");
    assert_eq!(cr.staff, Some((c, Backing::Backs)), "{cr:?}");
    assert!(cr.second.is_none(), "two voices a line at most: {cr:?}");
    assert!(matches!(t.speaker, Some((Them::Player(_), _))), "a man of the room answers after him");
    // Asking the room: his players answer, he stays out of it.
    let ask = Reading {
        acts: vec![Act::Question { topic: Topic::Mood, about: None, words: "Where's this room at?".into() }],
        ..Reading::default()
    };
    let conv = said(sid, "Where's this room at?", ask);
    let t = conv.turn(&w, &room, &conv.said.reading);
    assert_eq!(t.crowd.as_ref().and_then(|x| x.staff), None);
    // Asked by name, he answers himself, in his own seat, and raises
    // nothing of his own in front of his players.
    let ask = Reading {
        acts: vec![Act::Question {
            topic: Topic::Football,
            about: Some(Them::Coach(c)),
            words: "Coach, what are you seeing from this group?".into(),
        }],
        ..Reading::default()
    };
    let conv = said(sid, "Coach, what are you seeing from this group?", ask);
    let t = conv.turn(&w, &room, &conv.said.reading);
    assert_eq!(t.speaker, Some((Them::Coach(c), Seat::YourStaff)));
    assert!(t.his_asks.is_empty(), "{:?}", t.his_asks);
    let cr = t.crowd.expect("a room");
    assert!(cr.staff.is_none() && cr.second.is_none(), "{cr:?}");
}

/// GM5: a holdover who came up under the man you replaced stays cool in
/// front of his players until he comes round (his face says it), backs you
/// once he has, and cuts across you only when it has turned nasty.
#[test]
fn a_holdover_tied_to_the_old_coach_stays_cool_until_he_comes_round() {
    use crate::world::folk::persona::crowd::Backing;
    let (mut w, _) = team(6);
    let c = your_coach_in(&mut w, true, 0.4);
    let o = old_coach_of(&mut w, c);
    assert!(crowd::tied_to_old(&w, c));
    assert_eq!(crowd::backing(&w, c), Backing::Cool);
    let (sid, room) = receivers_room(&mut w);
    let conv = said(sid, "This room is going to carry us this fall.", to_room(&w, &room, How::Respected));
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.clone().expect("a room");
    assert_eq!(cr.staff, Some((c, Backing::Cool)));
    let name = w.coaches[c].name.clone();
    let old = w.coaches[o].name.clone();
    assert!(
        cr.faces.iter().any(|f| f.starts_with(&name) && f.contains(&format!("came up under {old}"))),
        "{:?}",
        cr.faces
    );
    // Cool, he doesn't speak: the room's man may still have a second.
    w.folk.mine.set_trust(crate::world::folk::coach_key(c), 0.6);
    assert_eq!(crowd::backing(&w, c), Backing::Backs);
    w.folk.mine.set_trust(crate::world::folk::coach_key(c), 0.15);
    assert_eq!(crowd::backing(&w, c), Backing::Against, "nasty: he says it in front of them");
    // A man who never came up under the old coach backs you at any trust
    // over nasty.
    w.coaches[c].mentor = None;
    w.folk.mine.set_trust(crate::world::folk::coach_key(c), 0.3);
    assert_eq!(crowd::backing(&w, c), Backing::Backs);
}

/// GM5: at a full team meeting your staff stand along the wall. A line
/// about the man you replaced shows on the face of the man who came up
/// under him, and lands on his trust inside the office's caps; asked by
/// name, any of them answers.
#[test]
fn your_staff_stand_along_the_wall_and_wear_a_line_about_the_old_coach() {
    use crate::world::folk::persona::room::Seat;
    let (mut w, _) = team(6);
    let c = your_coach_in(&mut w, false, 0.4);
    let o = old_coach_of(&mut w, c);
    let (sid, room) = meeting(&mut w);
    assert!(room.present.iter().any(|p| p.who == Them::Coach(c) && p.seat == Seat::YourStaff), "along the wall");
    assert!(crowd::listeners(&room).all(|x| x != Them::Coach(c)), "he isn't one of the men");
    let mut r = to_room(&w, &room, How::Stung);
    r.hits.push(Hit { on: Them::Coach(o), item: Item::Pride, how: How::Insulted });
    let conv = said(sid, "The last staff let you get soft.", r);
    let t = conv.turn(&w, &room, &conv.said.reading);
    let cr = t.crowd.clone().expect("a room");
    let name = w.coaches[c].name.clone();
    assert!(cr.faces.iter().any(|f| f.starts_with(&name) && f.contains("along the wall")), "{:?}", cr.faces);
    let on_him: f32 =
        t.hits.iter().filter(|h| h.hit.on == Them::Coach(c) && h.hit.item == Item::Pride).map(|h| h.trust).sum();
    assert!((crate::world::folk::persona::office::CAP_DOWN - 1e-6..0.0).contains(&on_him), "his pride: {on_him}");
    let before = crate::world::folk::persona::talk::trust_of(&w, Them::Coach(c));
    conv.apply(&mut w, &t);
    let after = crate::world::folk::persona::talk::trust_of(&w, Them::Coach(c));
    assert!(after < before, "{before} -> {after}");
    // Asked by name in front of the team, he answers.
    let ask = Reading {
        acts: vec![Act::Question {
            topic: Topic::Football,
            about: Some(Them::Coach(c)),
            words: "Coach, how did the offense finish last year?".into(),
        }],
        ..Reading::default()
    };
    let open = store::open(&w, sid).unwrap().clone();
    let v = crowd::voices(&w, w.folk.scenes.iter().find(|s| s.id == sid), &room, &ask, &open);
    assert_eq!(v.first, Some(Them::Coach(c)));
}
