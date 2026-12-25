//! Your word on where a player plays (`talks::PromiseKind::Move`): a
//! promised move is kept by making it and broken by not making it, a
//! promise that he stays the other way round, and his other promises when
//! he changes spots.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::folk::parts::{self, Ctx, Done, Draft, When, catalogue::Fact, judge, speak};
use crate::world::folk::plans::{self, End, PlanRead};
use crate::world::folk::promise::{self, Cond, Stat, State, Verdict};
use crate::world::folk::scene::PromiseRead;
use crate::world::folk::talks::{self, PromiseKind, PromiseTo};
use crate::world::folk::usage::{self, Usage};
use crate::world::{Stage, World};

const LB: u8 = Position::LB as u8;
const S: u8 = Position::S as u8;

/// Your college program and two linebackers on it.
fn room() -> (World, usize, u32, u32) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    let you = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.player.position = Position::LB;
        q.trust = 0.6;
        q.trust_in = you;
        w.programs[p].roster.push(i);
    }
    let (him, other) = (w.people[v[0]].player.id, w.people[v[1]].player.id);
    (w, v[0], him, other)
}

/// The world as it stands, to play a second ending from the same day.
fn mark(w: &World, i: usize) -> impl Fn(&mut World) + use<> {
    let (folk, training, him, day) = (w.folk.clone(), w.training.clone(), w.people[i].clone(), w.today);
    move |w| {
        (w.folk, w.training, w.people[i], w.today) = (folk.clone(), training.clone(), him.clone(), day);
    }
}

fn read(spot: Option<Position>) -> PromiseRead {
    PromiseRead { kind: "position".into(), position: spot.map(|p| p as u8), ..PromiseRead::default() }
}

/// A typed promise to him on where he plays.
fn say(w: &mut World, him: u32, spot: Option<Position>) -> usize {
    talks::typed_promise(w, 0, him, &read(spot));
    w.folk.promises.len() - 1
}

/// His practice plan moves him to a spot (or drops the move).
fn learn(w: &mut World, him: u32, to: Option<u8>) {
    let mut plan = w.training.plan_of(him).clone();
    plan.moving = to.map(|k| (k, 40));
    w.training.set_plan(plan);
}

fn on(w: &mut World, d: crate::calendar::Date) {
    w.today = d;
    talks::check_promises(w, d);
    plans::day(w, d);
}

fn play(w: &mut World, i: usize, at: Position) {
    crate::athlete::set_position(&mut w.people[i].player, at);
    let id = w.people[i].player.id;
    talks::moved(w, id);
}

#[test]
fn a_promised_move_is_kept_by_making_it() {
    let (mut w, i, him, _) = room();
    let k = say(&mut w, him, Some(Position::S));
    let p = w.folk.promises[k].clone();
    assert_eq!(p.kind, PromiseKind::Move(S));
    assert!(p.words().contains("a move to safety"), "{}", p.words());
    assert!(p.due > w.today.add(20), "time to make it: {:?}", p.due);
    let part = parts::built::part(&w, &p).unwrap();
    assert_eq!(part.when, When::By);
    let said = speak::words(&w, &p, speak::Voice::His).unwrap_or_default();
    assert!(!said.contains("stay"), "{said}");
    assert!(promise::test_words(&w, &p).starts_with("He plays safety"));
    // Nothing to judge before its day while he's still a linebacker.
    let soon = w.today.add(5);
    on(&mut w, soon);
    assert_eq!(w.folk.promises[k].kept, None);
    // On his plan, he sees it coming.
    learn(&mut w, him, Some(S));
    assert_eq!(promise::standing(&w, &w.folk.promises[k]).state, State::OnTrack);
    // Made: kept that morning, well before its day.
    let trust = w.people[i].trust;
    play(&mut w, i, Position::S);
    let next = w.today.add(1);
    on(&mut w, next);
    assert_eq!((w.folk.promises[k].kept, w.folk.promises[k].quiet()), (Some(true), false));
    assert!(w.people[i].trust > trust, "a kept word pays");
}

#[test]
fn a_move_never_made_breaks_it_and_one_under_way_gets_its_time() {
    let (mut w, i, him, _) = room();
    let k = say(&mut w, him, Some(Position::S));
    let due = w.folk.promises[k].due;
    let trust = w.people[i].trust;
    let back = mark(&w, i);
    on(&mut w, due);
    assert_eq!(w.folk.promises[k].kept, Some(false));
    assert!(w.people[i].trust < trust);
    // Still learning it on the day: it waits, and pays when it's done.
    back(&mut w);
    learn(&mut w, him, Some(S));
    let back = mark(&w, i);
    on(&mut w, due);
    assert_eq!(w.folk.promises[k].kept, None);
    play(&mut w, i, Position::S);
    on(&mut w, due.add(20));
    assert_eq!(w.folk.promises[k].kept, Some(true));
    // Taken off his plan, it's broken.
    back(&mut w);
    on(&mut w, due);
    learn(&mut w, him, None);
    on(&mut w, due.add(1));
    assert_eq!(w.folk.promises[k].kept, Some(false));
}

#[test]
fn a_promise_that_he_stays_reads_the_other_way() {
    let (mut w, i, him, _) = room();
    let k = say(&mut w, him, Some(Position::LB));
    assert_eq!(w.folk.promises[k].kind, PromiseKind::Position(LB));
    assert!(w.folk.promises[k].words().contains("stay at linebacker"));
    let due = w.folk.promises[k].due;
    let back = mark(&w, i);
    on(&mut w, due);
    assert_eq!(w.folk.promises[k].kept, Some(true));
    back(&mut w);
    // Moved without his yes, it breaks; your screens say so first.
    assert!(talks::spot_word_against(&w, him, S).is_some());
    play(&mut w, i, Position::S);
    on(&mut w, due);
    assert_eq!(w.folk.promises[k].kept, Some(false));
    // He said yes to the move: your older word is his to let go of.
    back(&mut w);
    let trust = w.people[i].trust;
    talks::agreed_to_move(&mut w, him, S);
    assert_eq!(talks::spot_word_against(&w, him, S), None);
    play(&mut w, i, Position::S);
    on(&mut w, due);
    assert!(w.folk.promises[k].quiet(), "closed, nothing broken");
    assert_eq!(w.people[i].trust, trust);
    assert!(w.folk.moves_agreed.is_empty());
}

#[test]
fn the_newest_word_on_his_spot_takes_the_olds_place() {
    let (mut w, i, him, _) = room();
    let stay = say(&mut w, him, Some(Position::LB));
    let trust = w.people[i].trust;
    let go = say(&mut w, him, Some(Position::S));
    assert!(w.folk.promises[stay].quiet());
    assert_eq!(w.people[i].trust, trust, "the move is better news");
    // A line that names no spot is about the move he was told of.
    assert!(matches!(talks::read_kind(&w, i, &read(None)), Some(PromiseKind::Move(S))));
    // Telling him he stays goes back on it.
    say(&mut w, him, Some(Position::LB));
    assert_eq!(w.folk.promises[go].kept, Some(false));
    assert!(w.people[i].trust < trust);
}

#[test]
fn a_planned_move_reads_the_same_way() {
    let (mut w, i, him, _) = room();
    let x = PlanRead { read: read(Some(Position::S)), words: "I see you at safety".into() };
    let k = plans::tell(&mut w, him, Some(&x), &x.words).unwrap();
    let due = w.folk.plans[k].what.as_ref().unwrap().due;
    let back = mark(&w, i);
    play(&mut w, i, Position::S);
    let next = w.today.add(1);
    on(&mut w, next);
    assert_eq!(w.folk.plans[k].end.map(|e| e.0), Some(End::Done));
    back(&mut w);
    on(&mut w, due);
    assert_eq!(w.folk.plans[k].end.map(|e| e.0), Some(End::Broken));
    back(&mut w);
    learn(&mut w, him, Some(S));
    on(&mut w, due);
    assert_eq!(w.folk.plans[k].end, None, "under way");
}

#[test]
fn his_other_promises_follow_him_to_the_new_spot() {
    let (mut w, i, him, other) = room();
    let to = PromiseTo::Player(him);
    let tackles = usage::read(Position::LB, "tackles", Some(6.0), None, false, "any", 0, 0, 0, 0, 0)
        .or_else(|| usage::read(Position::LB, "snaps", Some(0.5), None, false, "any", 0, 0, 0, 0, 0))
        .unwrap();
    let blitz: Usage = usage::MEASURES
        .iter()
        .filter(|m| m.spots.contains(&Position::LB) && !m.spots.contains(&Position::WR) && !m.most)
        .find_map(|m| usage::read(Position::LB, m.key, None, None, false, "any", 0, 0, 0, 0, 0))
        .unwrap();
    assert!(blitz.fits_spot(Position::LB) && !blitz.fits_spot(Position::WR));
    assert!(tackles.fits_spot(Position::LB));
    talks::promise(&mut w, to, PromiseKind::Start, 0);
    let start = w.folk.promises.len() - 1;
    let mut t = w.folk.promises[start].terms;
    (t.cond, t.stat, t.bar, t.ahead) = (Cond::Stat, Stat::Tackles, 5.0, Some(other));
    talks::set_terms(&mut w, start, t);
    talks::promise(&mut w, to, PromiseKind::Usage, 0);
    let used = w.folk.promises.len() - 1;
    let u = promise::Terms { usage: Some(blitz), ..Default::default() };
    talks::set_terms(&mut w, used, u);
    let back = mark(&w, i);
    let trust = w.people[i].trust;
    // His move as much as yours: what only a linebacker gets is over, the
    // start holds at receiver, on a receiver's line.
    talks::agreed_to_move(&mut w, him, Position::WR as u8);
    play(&mut w, i, Position::WR);
    assert!(w.folk.promises[used].quiet());
    assert_eq!(w.people[i].trust, trust);
    let s = &w.folk.promises[start];
    assert_eq!((s.kept, s.terms.stat), (None, Stat::Catches));
    assert!(s.terms.bar > 0.0);
    // Never asked, he still holds you to it.
    back(&mut w);
    play(&mut w, i, Position::WR);
    assert_eq!(w.folk.promises[used].kept, None);
    assert_eq!(w.folk.promises[start].terms.stat, Stat::Catches, "he can't make tackles at receiver");
}

#[test]
fn a_move_that_hung_on_his_weight_reads_the_way_he_had_to_go() {
    let (mut w, i, him, _) = room();
    let now = w.people[i].player.body.weight as f32;
    assert_eq!(promise::weight_said("if you put on ten pounds", now), now + 10.0);
    assert_eq!(promise::weight_said("if you drop 15lbs", now), now - 15.0);
    assert_eq!(promise::weight_said("if he puts on fifteen pounds by fall camp", now), now + 15.0);
    assert_eq!(promise::weight_said("once he's at 245", now), 245.0);
    assert_eq!(promise::weight_said("if you make weight", now), 0.0);
    let r = PromiseRead {
        condition: "body".into(),
        condition_words: "if you gain 20 pounds".into(),
        ..read(Some(Position::EDGE))
    };
    talks::typed_promise(&mut w, 0, him, &r);
    let k = w.folk.promises.len() - 1;
    let due = w.folk.promises[k].due.max(w.dates.fall_camp.add(1));
    w.today = due;
    let verdict = |w: &World| parts::built::verdict(w, &w.folk.promises[k], due);
    assert_eq!(verdict(&w), Some(Verdict::Released(0.0)), "he never put it on");
    w.people[i].player.body.weight += 24.0;
    assert_eq!(verdict(&w), Some(Verdict::Broken(1.0)), "he did, and you didn't move him");
}

#[test]
fn a_move_on_a_card_is_judged_by_its_day() {
    let (mut w, i, him, _) = room();
    let c = Ctx { to: PromiseTo::Player(him), family: false };
    let d = Draft { fact: Fact::Position.code(), arg: u16::from(S), ..Draft::default() };
    let k = parts::make(&mut w, &c, &d).unwrap();
    let x = w.folk.promises[k].shape.as_ref().unwrap().parts[0].clone();
    assert_eq!(x.when, When::By);
    let later = w.today.add(40);
    w.today = later;
    judge::day(&mut w, later);
    assert_eq!(w.folk.promises[k].kept, None, "a move takes longer than three weeks");
    assert!(talks::spots_promised(&w).contains(&him), "your staff leaves him to you");
    let back = mark(&w, i);
    play(&mut w, i, Position::S);
    judge::day(&mut w, later.add(1));
    assert_eq!(w.folk.promises[k].shape.as_ref().unwrap().parts[0].done, Some(Done::Kept));
    back(&mut w);
    w.today = x.day;
    judge::day(&mut w, x.day);
    assert_eq!(w.folk.promises[k].kept, Some(false));
}

#[test]
fn a_move_survives_a_save_and_old_saves_still_read() {
    let (mut w, _, him, _) = room();
    let k = say(&mut w, him, Some(Position::S));
    w.folk.promises[k].terms.lbs = 231.0;
    talks::agreed_to_move(&mut w, him, S);
    let text = serde_json::to_string(&w.folk).unwrap();
    let back: crate::world::folk::Folk = serde_json::from_str(&text).unwrap();
    assert_eq!(back.promises[k].kind, PromiseKind::Move(S));
    assert_eq!((back.promises[k].due, back.promises[k].terms), (w.folk.promises[k].due, w.folk.promises[k].terms));
    assert_eq!(back.moves_agreed, vec![(him, S)]);
    // A file from before either was kept.
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v.as_object_mut().unwrap().remove("moves_agreed");
    v["promises"][k]["terms"].as_object_mut().unwrap().remove("lbs");
    let old: crate::world::folk::Folk = serde_json::from_value(v).unwrap();
    assert!(old.moves_agreed.is_empty());
    assert_eq!(old.promises[k].terms.lbs, 0.0);
}

/// His yes stands until he takes it back or you tell him he stays, and
/// while it stands, making the move goes back on nothing you told him.
#[test]
fn his_yes_holds_until_someone_takes_it_back() {
    use crate::world::folk::parts::warn::{self, Act as Do};
    use crate::world::folk::persona::ear::{Act, Reading};
    use crate::world::folk::persona::terms::Decision;
    use crate::world::folk::persona::{Them, talk};
    let (mut w, i, him, _) = room();
    let moving = Reading { acts: vec![Act::Decision(Decision::PositionMoved(S))], ..Reading::default() };
    let back = mark(&w, i);
    // A plan you told him: never asked, the move changes it.
    let x = PlanRead { read: read(Some(Position::LB)), words: "You're my linebacker next year".into() };
    talks::agreed_to_move(&mut w, him, S);
    plans::tell(&mut w, him, Some(&x), &x.words).unwrap();
    assert_eq!(talks::move_agreed(&w, him), None, "the newer plan is that he stays");
    assert!(talks::spot_plan_against(&w, him, S).unwrap().contains("linebacker"));
    assert_eq!(talk::plans_undone(&w, him, &moving).len(), 1);
    talks::agreed_to_move(&mut w, him, S);
    assert_eq!(talks::spot_plan_against(&w, him, S), None);
    assert!(talk::plans_undone(&w, him, &moving).is_empty());
    // A promise that he stays, the same way.
    back(&mut w);
    say(&mut w, him, Some(Position::LB));
    assert_eq!(warn::breaks(&w, Do::Move(him, S)).len(), 1);
    talks::agreed_to_move(&mut w, him, S);
    assert!(warn::breaks(&w, Do::Move(him, S)).is_empty());
    let card = || Them::Player(him);
    assert!(talk::between::words(&w, card()).iter().any(|x| x.contains("yes when he asked you to move to safety")));
    // Only to the spot he said yes to.
    assert_eq!(warn::breaks(&w, Do::Move(him, Position::CB as u8)).len(), 1);
    // He takes it back.
    assert!(talks::refused_move(&mut w, him, S) && !talks::refused_move(&mut w, him, S));
    assert_eq!(warn::breaks(&w, Do::Move(him, S)).len(), 1);
    // Your newer word that he stays asks for his yes again.
    talks::agreed_to_move(&mut w, him, S);
    say(&mut w, him, Some(Position::LB));
    assert_eq!(talks::move_agreed(&w, him), None);
    assert!(talks::spot_word_against(&w, him, S).is_some());
    assert_eq!(w.people[i].player.position, Position::LB);
}

#[test]
fn a_stay_promised_on_a_card_warns_too() {
    use crate::world::folk::parts::warn::{self, Act as Do};
    let (mut w, _, him, _) = room();
    talks::agreed_to_move(&mut w, him, S);
    let c = Ctx { to: PromiseTo::Player(him), family: false };
    let d = Draft { fact: Fact::Position.code(), arg: u16::from(LB), ..Draft::default() };
    parts::make(&mut w, &c, &d).unwrap();
    assert_eq!(talks::move_agreed(&w, him), None, "your newest word is that he stays");
    let said = talks::spot_word_against(&w, him, S).unwrap();
    assert!(said.contains("linebacker"), "{said}");
    assert!(warn::breaks(&w, Do::Move(him, S))[0].contains("linebacker"));
}
