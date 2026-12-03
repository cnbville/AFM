//! A private move opens the talk (sanity check J9,
//! `world/storylines/private.rs`): a story's private move that is a word
//! with one person runs as the meeting you would hold with him, and the
//! story hears how it went when the talk ends.

use super::legacy::seat;
use crate::world::folk::persona::office::sit;
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::{Team, coach_key};
use crate::world::storylines::moves::Move;
use crate::world::storylines::{self as sl, BeatKind, K, Part, Spot, Voice, Who, private, view};
use crate::world::{Stage, World};

/// Your FBS program with your offensive coordinator's heat open on him.
fn coordinator() -> (World, u32, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let c = w.programs[p].oc.expect("an offensive coordinator");
    let key = sl::team_key(Team::College(p));
    let spot = Spot::new(K::CoordinatorHeat, sl::detect::s_coach(c)).team(key).lead(Who::Coach(c as u32)).public();
    let sid = sl::notice(&mut w, spot).expect("the story opens");
    // It is about your staff, so you are in it.
    let k = w.storylines.idx(sid).unwrap();
    w.storylines.open[k].you = Some(Part::Decider);
    (w, sid, c)
}

/// Your FBS program with a sophomore on it leading a quarterback battle.
fn battle() -> (World, u32, u32, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
    }
    w.programs[p].roster.push(i);
    let id = w.people[i].player.id;
    let key = sl::team_key(Team::College(p));
    let spot = Spot::new(K::QbBattle, sl::subj(sl::tcode(key), 5)).team(key).lead(Who::Player(id)).public();
    let sid = sl::notice(&mut w, spot).expect("the story opens");
    let k = w.storylines.idx(sid).unwrap();
    w.storylines.open[k].you = Some(Part::Decider);
    (w, sid, id, i)
}

/// You say one thing in the one-on-one, then it ends.
fn hold(w: &mut World, id: u32, then: impl FnOnce(&mut World)) {
    let sc = scene::open(w, id).expect("it opens");
    let code = sc.picks.iter().find(|p| p.kind != scene::PickKind::Nav).expect("something to say").code;
    scene::answer(w, id, code).expect("his answer");
    then(w);
    scene::leave(w, id, |_, s| s.end());
}

fn private_code(w: &mut World, sid: u32) -> (u32, Option<String>) {
    let c = view::choices(w, sid).into_iter().find(|c| c.code == Move::Private.code()).expect("a private answer");
    (c.code, c.talk)
}

fn private_beats(w: &World, sid: u32) -> Vec<sl::Beat> {
    w.storylines.get(sid).unwrap().beats.iter().filter(|b| b.what == BeatKind::Private).cloned().collect()
}

/// The plan's proof: the private move on a staff story makes a scene with
/// that coach; ending it writes the beat with the talk's result.
#[test]
fn a_private_move_on_a_staff_story_is_a_sit_down_and_ending_it_writes_the_beat() {
    let (mut w, sid, c) = coordinator();
    let (code, talk) = private_code(&mut w, sid);
    assert_eq!(talk.as_deref(), Some(w.coaches[c].name.as_str()), "the answer says who it sits you down with");
    let before = private_beats(&w, sid).len();
    let moves = w.storylines.get(sid).unwrap().moves;

    let made = view::choose_talk(&mut w, sid, code).expect("the move is open");
    let id = made.scene.expect("it opens the talk");
    let sc = w.folk.scenes.iter().find(|s| s.id == id).expect("the scene is kept");
    assert_eq!(sc.kind, Kind::Sitdown, "a sit-down with a coach on your staff");
    assert_eq!(sc.a, c as u64, "with that coach");
    assert!(sc.who.iter().any(|x| matches!(x, scene::Who::Coach(k) if *k == c)));
    assert_eq!(private_beats(&w, sid).len(), before, "nothing is written until the talk is over");
    assert_eq!(w.storylines.get(sid).unwrap().moves, moves);
    assert_eq!(w.storylines.talks.len(), 1);
    // The same answer again is the talk that is already open.
    assert_eq!(view::choose_talk(&mut w, sid, code).unwrap().scene, Some(id));
    assert_eq!(w.storylines.talks.len(), 1);

    // You hold it: one question, then end it.
    scene::open(&mut w, id).expect("it opens");
    scene::answer(&mut w, id, sit::HOW).expect("his answer");
    w.folk.mine.nudge(coach_key(c), 0.05);
    scene::answer(&mut w, id, sit::END).expect("you end it");
    assert!(w.folk.scenes.iter().find(|s| s.id == id).unwrap().done);

    let beats = private_beats(&w, sid);
    assert_eq!(beats.len(), before + 1, "the talk is told once, when it ends");
    let b = beats.last().unwrap();
    assert_eq!(b.by, Voice::You);
    assert!(b.text.contains(&w.coaches[c].name) && b.text.contains("You sat down with"), "{}", b.text);
    assert!(b.text.contains("It went well"), "his trust rose in the talk: {}", b.text);
    assert_eq!(w.storylines.get(sid).unwrap().moves, moves + 1, "it counts as your move on the story");
    assert!(w.storylines.talks.is_empty(), "the link is gone");
}

/// A talk held with a man who left it worse reads as badly, and one with
/// nothing moved as plain: the result is read off him.
#[test]
fn how_the_talk_went_is_read_off_the_man() {
    let (mut w, sid, id, i) = battle();
    let (code, talk) = private_code(&mut w, sid);
    assert_eq!(talk.as_deref(), Some(w.people[i].name.as_str()));
    let made = view::choose_talk(&mut w, sid, code).unwrap();
    let scene_id = made.scene.expect("a one-on-one");
    let sc = w.folk.scenes.iter().find(|s| s.id == scene_id).unwrap();
    assert_eq!((sc.kind, sc.a), (Kind::OneOnOne, id as u64), "a one-on-one with the man");
    let handled = w.storylines.get(sid).unwrap().handled;
    // Whatever the talk itself did, he leaves it worse than he came.
    hold(&mut w, scene_id, |w| {
        w.people[i].trust = (w.people[i].trust - 0.3).max(0.0);
        w.people[i].mood = (w.people[i].mood - 0.3).max(0.0);
    });
    let b = private_beats(&w, sid).pop().expect("the talk is told");
    assert!(b.text.contains("It went badly"), "{}", b.text);
    assert!(w.storylines.get(sid).unwrap().handled < handled, "a talk that went badly costs your record on it");

    // Another, nothing moved: plain.
    let again = view::choose_talk(&mut w, sid, code).unwrap().scene.expect("a second talk");
    let (t, m) = (w.storylines.talks[0].trust, w.storylines.talks[0].mood);
    hold(&mut w, again, |w| {
        w.people[i].trust = t;
        w.people[i].mood = m;
    });
    let b = private_beats(&w, sid).pop().unwrap();
    assert!(b.text.contains("not much moved"), "{}", b.text);
}

/// A talk your staff held for you leaves a private note and no move.
#[test]
fn a_talk_handed_on_is_a_note_and_no_move() {
    let (mut w, sid, c) = coordinator();
    let (code, _) = private_code(&mut w, sid);
    let id = view::choose_talk(&mut w, sid, code).unwrap().scene.unwrap();
    let moves = w.storylines.get(sid).unwrap().moves;
    scene::hand(&mut w, id).expect("handed on");
    let b = private_beats(&w, sid).pop().expect("a note");
    assert!(b.text.contains("your staff held it for you") && b.text.contains(&w.coaches[c].name), "{}", b.text);
    assert_eq!(w.storylines.get(sid).unwrap().moves, moves, "you made no move");
    assert!(w.storylines.talks.is_empty());
}

/// A word that is not a conversation stays instant: the leaders in, two men
/// in a room, a coach who is not yours; so does every public word.
#[test]
fn a_move_that_is_not_one_conversation_stays_instant() {
    let (mut w, sid, _, _) = battle();
    let s = w.storylines.get(sid).unwrap().clone();
    assert!(private::with(&mut w, &s, "Call the leaders of the team in.").is_none());
    assert!(private::with(&mut w, &s, "Get him and the other one in a room together.").is_none());
    // A public answer makes its move at once, no scene.
    let back = view::choices(&mut w, sid).into_iter().find(|c| c.public).expect("a public answer");
    assert!(back.talk.is_none());
    let made = view::choose_talk(&mut w, sid, back.code).unwrap();
    assert!(made.scene.is_none() && !made.said.is_empty());
    // A coach of another staff: no sit-down is yours to hold.
    let (mut w, sid, c) = coordinator();
    let other = (0..w.coaches.len())
        .find(|&o| o != c && !sit::can_sit(&w, crate::world::folk::persona::Them::Coach(o)))
        .unwrap();
    let s = w.storylines.get(sid).unwrap().clone();
    let label = format!("Sit down with {}.", w.coaches[other].name);
    let mut s2 = s.clone();
    s2.cast.retain(|m| m.part != Part::Lead);
    s2.cast.push(sl::Member { who: Who::Coach(other as u32), part: Part::Lead, side: 0 });
    assert!(private::with(&mut w, &s2, &label).is_none());
}

/// The talk is saved with the career and survives a reload.
#[test]
fn the_open_talk_survives_a_save() {
    let (mut w, sid, _) = coordinator();
    let (code, _) = private_code(&mut w, sid);
    let id = view::choose_talk(&mut w, sid, code).unwrap().scene.unwrap();
    let json = serde_json::to_string(&w.storylines).unwrap();
    let back: sl::Storylines = serde_json::from_str(&json).unwrap();
    assert_eq!(back.talks.len(), 1);
    assert_eq!(back.talks[0].scene, id);
}
