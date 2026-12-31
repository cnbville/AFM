//! Group meetings GM4 (items 6 to 9 of `docs/design/group-meetings.md`):
//! a typed meeting moves who leans to the portal the way the five messages
//! do, everyone who held back comes to you over three days or goes to his
//! position coach, the word reaches families, recruits and the press, a
//! "we win now" raises your boss's bar only once it's public, and the men
//! who weren't there hear it from a teammate.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::after_meeting;
use crate::world::folk::persona::crowd;
use crate::world::folk::persona::ear::{Act, Reading};
use crate::world::folk::persona::gameday::group::{self, Away};
use crate::world::folk::persona::talk::{self, Said, store};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, case, claims, person};
use crate::world::{PortalEntry, Stage, World};

/// Your college program with only `n` players on it, half at receiver and
/// half at linebacker, the first of each a captain, everyone calm, each
/// leaning a little toward the portal.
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
        q.cal.lean = 0.2;
        q.cal.lean_events.clear();
        q.player.personality.traits.professionalism = 12;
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

fn meeting(w: &mut World, kind: Kind) -> u32 {
    let mut s = Scene::new(kind, w.today, "A team meeting");
    s.team = Team::seat(w);
    let sid = scene::add(w, s);
    let s = w.folk.scenes.iter().find(|x| x.id == sid).unwrap().clone();
    let room = group::room(w, &s).expect("a room");
    store::begin(w, sid, room);
    sid
}

/// The meeting so far: its lines and each man's take.
fn took(w: &mut World, sid: u32, takes: &[(u32, f32)]) {
    let o = w.folk.live.persona.open.iter_mut().find(|o| o.scene == sid).unwrap();
    o.lines = 3;
    o.stands = takes.iter().map(|&(id, v)| crowd::Stand { who: Them::Player(id), v, up: None, down: None }).collect();
}

fn lean(w: &World, id: u32) -> f64 {
    w.people[person(w, id).unwrap()].cal.lean
}

fn outcome(w: &World, sid: u32) -> String {
    w.folk.scenes.iter().find(|s| s.id == sid).unwrap().outcome.join("\n")
}

#[test]
fn a_typed_meeting_moves_who_leans_to_the_portal() {
    let (mut w, ids) = team(8);
    let sid = meeting(&mut w, Kind::TeamMeeting);
    took(&mut w, sid, &[(ids[1], 0.05), (ids[5], -0.05), (ids[2], 0.01)]);
    talk::end(&mut w, sid);
    // The first meeting counts in full: warmed x0.95, cooled x1.08, a man
    // it barely moved stays where he was.
    assert!((lean(&w, ids[1]) - 0.2 * after_meeting::LEAN_WARM).abs() < 1e-9, "{}", lean(&w, ids[1]));
    assert!((lean(&w, ids[5]) - 0.2 * after_meeting::LEAN_COLD).abs() < 1e-9, "{}", lean(&w, ids[5]));
    assert!((lean(&w, ids[2]) - 0.2).abs() < 1e-9);
    let i = person(&w, ids[5]).unwrap();
    assert!(
        w.people[i].cal.lean_events.iter().any(|e| e.1 == "didn't like what the new coach told the team"),
        "{:?}",
        w.people[i].cal.lean_events
    );
}

#[test]
fn a_later_meeting_counts_at_the_chips_weight_and_some_of_you_wont_be_here_leans_hard() {
    let (mut w, ids) = team(8);
    let sid = meeting(&mut w, Kind::TeamTalk);
    // An unprofessional man in the room.
    let rough = person(&w, ids[6]).unwrap();
    w.people[rough].player.personality.traits.professionalism = 4;
    took(&mut w, sid, &[(ids[1], 0.05), (ids[2], 0.08), (ids[6], 0.0)]);
    // "Some of you won't be here in the fall."
    let r = Reading {
        acts: vec![Act::Threat { ultimatum: true, words: "some of you won't be here".into() }],
        ..Reading::default()
    };
    let said = Said {
        scene: sid,
        words: "Some of you won't be here in the fall.".into(),
        reading: r,
        promises: Vec::new(),
        plans: Vec::new(),
    };
    after_meeting::line(&mut w, sid, &said);
    assert!(store::open(&w, sid).unwrap().loud.purge);
    talk::end(&mut w, sid);
    // At the chips' weight (0.5): 0.05 x 0.5 doesn't pass 0.03, 0.08 x 0.5
    // does.
    assert!((lean(&w, ids[1]) - 0.2).abs() < 1e-9, "{}", lean(&w, ids[1]));
    assert!((lean(&w, ids[2]) - 0.2 * after_meeting::LEAN_WARM).abs() < 1e-9, "{}", lean(&w, ids[2]));
    // The unprofessional man hears "find out if you want this".
    assert!(lean(&w, ids[6]) >= 0.2 * 1.25 - 1e-9, "{}", lean(&w, ids[6]));
}

#[test]
fn everyone_who_held_back_comes_over_three_days_and_the_rest_go_to_their_coach() {
    let (mut w, ids) = team(8);
    let sid = meeting(&mut w, Kind::TeamMeeting);
    took(&mut w, sid, &[]);
    // Seven held back: six trust you, one doesn't.
    let low = person(&w, ids[7]).unwrap();
    w.people[low].trust = 0.2;
    if let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == sid) {
        o.held_back = ids[1..8].iter().map(|&id| Them::Player(id)).collect();
    }
    let today = w.today;
    talk::end(&mut w, sid);
    let mut days: Vec<i32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.kind == Kind::OneOnOne && !s.done && s.title.contains("wants a word after the meeting"))
        .map(|s| today.days_to(s.date))
        .collect();
    days.sort();
    assert_eq!(days, vec![1, 1, 2, 2, 3], "five come, over three days");
    // Before its day each one already names the man coming (Cain
    // 2026-12-20: the page for a later one-on-one showed nobody).
    for s in w.folk.scenes.iter().filter(|s| s.kind == Kind::OneOnOne && !s.done && s.date > today) {
        assert!(s.who.is_empty(), "the room fills only as it opens");
        assert_eq!(crate::world::folk::scene::across(&w, s), vec![crate::world::folk::scene::Who::Player(s.a as u32)]);
    }
    // Cain 2026-12-21: call one in today. The same meeting, its reason and
    // its title kept, its day moved.
    let later = w.folk.scenes.iter().find(|s| s.kind == Kind::OneOnOne && !s.done && s.date > today).unwrap().clone();
    assert!(crate::world::folk::scene::can_move_up(&w, &later));
    crate::world::folk::scene::move_up(&mut w, later.id).unwrap();
    let now = w.folk.scenes.iter().find(|s| s.id == later.id).unwrap();
    assert_eq!((now.date, now.opened, now.a, now.b, &now.title), (today, false, later.a, later.b, &later.title));
    assert!(crate::world::folk::scene::move_up(&mut w, later.id).is_err(), "it is today's now");
    let all = outcome(&w, sid);
    assert!(all.contains("want a word with you over the next few days"), "{all}");
    assert!(all.contains("2 more looked like they had something on their mind."), "{all}");
    // The two who didn't come went to their position coach, whose note
    // waits in your inbox the next morning.
    let team = Team::seat(&w).unwrap();
    let staffed = [crate::world::coach::Group::of(Position::WR), crate::world::coach::Group::of(Position::LB)]
        .iter()
        .any(|&g| crowd::position_coach(&w, team, g).is_some());
    assert!(staffed, "the receivers or the linebackers have a coach");
    let car = w.career.as_ref().unwrap();
    let note = car.desk.mails.iter().find(|m| m.subject == "My guys after the meeting");
    let note = note.expect("a position coach's note");
    assert_eq!(note.date, today.add(1));
    assert!(note.body[0].contains("came to me after the meeting"), "{:?}", note.body);
}

/// A man who held back and asked for a word opens as the one who asked
/// (Cain 2026-12-21: "Kaden Wilson wants a word after the meeting" opened
/// with him saying you called him in): he leads, the meeting says he
/// asked for it, and his first words are his own ask, said at once.
#[test]
fn a_man_who_asked_for_a_word_opens_with_his_own_ask() {
    use crate::world::folk::persona::talk::lead::{self, Asked};
    let (mut w, ids) = team(4);
    let sid = meeting(&mut w, Kind::TeamMeeting);
    took(&mut w, sid, &[]);
    if let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == sid) {
        o.held_back = ids[1..4].iter().map(|&id| Them::Player(id)).collect();
    }
    talk::end(&mut w, sid);
    let ids: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.kind == Kind::OneOnOne && !s.done && s.title.contains("wants a word after the meeting"))
        .map(|s| s.id)
        .collect();
    assert!(!ids.is_empty(), "someone asked for a word");
    w.typed_talks = true;
    for id in ids {
        let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap();
        assert!(s.his_ask, "filed as his ask");
        assert_eq!(lead::asked(&w, s), Some(Asked::Him), "he asked for it");
        let s = scene::open(&mut w, id).expect("it opens");
        let all: Vec<&str> = s.lines.iter().map(|l| l.text.as_str()).collect();
        assert!(all.iter().any(|x| x.contains("He asked for this meeting.")), "{all:?}");
        assert!(s.held.is_empty(), "he says what he came about at once: {:?}", s.held);
        let said = all.join(" ");
        for called in [
            "You wanted",
            "You needed me",
            "They said come see you",
            "Is this about",
            "I got the message",
            "you called me",
        ] {
            assert!(!said.contains(called), "{called}: {said}");
        }
    }
}

#[test]
fn the_word_reaches_his_family_and_a_recruit_from_his_school() {
    let (mut w, ids) = team(8);
    let prog = w.seat.and_then(|s| s.program).unwrap();
    let warm = person(&w, ids[1]).unwrap();
    // A recruit at his old high school, holding your offer.
    let k = (0..w.people.len())
        .find(|&k| w.people[k].stage == Stage::HighSchool && w.people[k].hs != w.people[warm].hs)
        .unwrap();
    w.people[k].hs = w.people[warm].hs;
    if !w.people[k].cal.offers.contains(&prog) {
        w.people[k].cal.offers.push(prog);
    }
    let kin = Them::Kin(ids[1], 0);
    let before = talk::trust_of(&w, kin);
    let sid = meeting(&mut w, Kind::TeamMeeting);
    took(&mut w, sid, &[(ids[1], 0.06)]);
    talk::end(&mut w, sid);
    // His family's trust moved by half his take.
    let after = talk::trust_of(&w, kin);
    assert!((after - (before + 0.03).min(1.0)).abs() < 1e-4, "{before} -> {after}");
    // The recruit heard it: a point on the people with your school.
    let c = case::of(&w.people[k], prog).expect("a case with your school");
    assert!(c.has(claims::Group::People), "{c:?}");
    assert!(c.total() > 0.0);
}

#[test]
fn a_room_that_loved_it_gets_out_and_win_now_counts_once_public() {
    let (mut w, ids) = team(8);
    let team = Team::seat(&w).unwrap();
    let s = Scene::new(Kind::TeamMeeting, w.today, "Your first team meeting");
    let bar = w.folk.mine.expectation;
    // A quiet room: nothing gets out, the bar stays.
    let quiet: Vec<(usize, f32)> = ids.iter().map(|&id| (person(&w, id).unwrap(), 0.0)).collect();
    let out = after_meeting::picked(&mut w, &s, team, quiet, false, true);
    let recorded = out.iter().any(|l| l.contains("recorded"));
    if !recorded {
        assert_eq!(w.folk.mine.expectation, bar, "{out:?}");
    }
    // A room that loved it: the beat writers have it, and the promise to
    // win now is public.
    let loved: Vec<(usize, f32)> = ids.iter().map(|&id| (person(&w, id).unwrap(), 0.08)).collect();
    let before = w.folk.mine.expectation;
    let out = after_meeting::picked(&mut w, &s, team, loved, false, true);
    assert!(!crate::world::folk::cast::all(&w, team, crate::world::folk::cast::Role::Reporter).is_empty());
    assert!(out.iter().any(|l| l.contains("the meeting went over")), "{out:?}");
    assert!(w.folk.mine.expectation > before, "{out:?}");
}

#[test]
fn a_title_promised_to_a_room_that_loved_it_is_a_public_win_now() {
    use crate::world::folk::parts::{self, heard::FactRead};
    use crate::world::folk::talks::PromiseTo;
    let (mut w, ids) = team(8);
    let sid = meeting(&mut w, Kind::TeamMeeting);
    let bar = w.folk.mine.expectation;
    // "We win the conference this season", said to the room: one promise
    // to each man in it.
    let mut made = Vec::new();
    for &id in &ids {
        let c = parts::Ctx { to: PromiseTo::Player(id), family: false };
        let r = FactRead { key: "season".into(), arg: "title".into(), ..FactRead::default() };
        let d = parts::heard::draft(&w, &c, &r, "We win the conference this season.", true).unwrap();
        made.push(parts::make(&mut w, &c, &d).unwrap() as u32);
    }
    store::promised(&mut w, sid, made.into_iter());
    took(&mut w, sid, &ids.iter().map(|&id| (id, 0.08)).collect::<Vec<_>>());
    talk::end(&mut w, sid);
    let all = outcome(&w, sid);
    assert!(all.contains("Your promise to win now is public"), "{all}");
    assert!(w.folk.mine.expectation > bar);
    assert_eq!(all.matches("the team wins a title").count(), 1, "{all}");
}

#[test]
fn a_man_in_the_portal_isnt_in_the_room_and_hears_it_from_a_teammate() {
    let (mut w, ids) = team(8);
    let gone = person(&w, ids[2]).unwrap();
    w.people[gone].cal.portal = Some(PortalEntry {
        entered: w.today,
        decide_by: w.today.add(30),
        why: "a fresh start",
        held: false,
        looking: false,
    });
    let team = Team::seat(&w).unwrap();
    assert_eq!(group::away(&w, gone), Some(Away::Portal));
    assert!(!group::in_room(&w, team).contains(&gone));
    let sid = meeting(&mut w, Kind::TeamMeeting);
    assert!(!store::open(&w, sid).unwrap().room.present.iter().any(|p| p.who == Them::Player(ids[2])));
    // His closest teammate in the room loved it.
    took(&mut w, sid, &[(ids[1], 0.08)]);
    let trust = w.people[gone].trust;
    talk::end(&mut w, sid);
    let all = outcome(&w, sid);
    assert!(all.contains("One man wasn't there (in the portal). He'll hear it from a teammate."), "{all}");
    // Half his teammate's take, as trust and mood, won at your Relationships'
    // pace.
    let moved = w.people[gone].trust - trust;
    let half = crate::world::ten::trust_won(&w, 0.5 * 0.08 / 1.6);
    assert!((moved - half).abs() < 1e-4, "{moved} against {half}");
}
