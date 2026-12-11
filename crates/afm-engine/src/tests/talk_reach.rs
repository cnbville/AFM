//! Threats and reach (talk direction lane TD11, items 23 and 24): a
//! support head's job is on her card, most when the talk can touch it, and
//! a threat to it is about the job, fair when the record backs it; her
//! exposure reads your sway through your boss, never the rules' own calls.

use super::legacy::seat;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::cast::{self, CastRef, Role as CastRole};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::ear::{Hit, How, Item};
use crate::world::folk::persona::talk::leverage::{self, Decides, Frame, Hand};
use crate::world::folk::persona::talk::reach::{self, Whose};
use crate::world::folk::persona::talk::{channels, items, store};
use crate::world::folk::persona::wanting;
use crate::world::folk::persona::wants::WantKind;
use crate::world::folk::scene::{self, Kind, Scene, Who};

fn cast_of(w: &World, team: Team, role: CastRole) -> (CastRef, Them) {
    let r = CastRef::new(team, role, 0);
    (r, Them::Cast(r, cast::get(w, r).term))
}

fn security(w: &World, him: Them) -> Option<(usize, f32)> {
    wanting::wants(w, him).iter().enumerate().find(|x| x.1.kind == WantKind::Security).map(|(k, x)| (k, x.weight))
}

/// A scene of this kind with her, its talk open.
fn talk(w: &mut World, kind: Kind, r: CastRef) -> u32 {
    let mut s = Scene::new(kind, w.today, "A talk");
    s.team = Team::seat(w);
    s.who.push(Who::Cast(r.token()));
    let id = scene::add(w, s);
    let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone();
    let room = channels::room_of(w, &s).expect("a room");
    store::begin(w, id, room);
    id
}

fn scene_of(w: &World, id: u32) -> Scene {
    w.folk.scenes.iter().find(|s| s.id == id).unwrap().clone()
}

#[test]
fn your_say_on_each_support_job() {
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let reach = reach::reach(&w, team);
    // Your reach reads your hand with your boss (lane LV5).
    let want = match leverage::boss::yours(&w, team).map(|l| l.hand) {
        Some(Hand::Weak) => reach::REACH_STRONG,
        Some(Hand::Strong) => reach::REACH_WEAK,
        _ => reach::REACH_EVEN,
    };
    assert_eq!(reach, want);
    assert_eq!(reach::whose(&w, cast_of(&w, team, CastRole::Academic).0), Whose::Through(reach));
    assert_eq!(reach::whose(&w, cast_of(&w, team, CastRole::Comms).0), Whose::Through(reach));
    assert_eq!(reach::whose(&w, cast_of(&w, team, CastRole::Strength).0), Whose::Yours);
    // A college trainer's job is out of reach under the independent
    // medical care rule: nothing of it on his card.
    let (r, trainer) = cast_of(&w, team, CastRole::Trainer);
    assert_eq!(reach::whose(&w, r), Whose::Out);
    assert!(security(&w, trainer).is_none(), "{:?}", wanting::wants(&w, trainer));
    // The sizes: a strong reach exposes her, a weak one holds, even counts
    // nothing.
    assert!(reach::reach_by(reach::REACH_STRONG, 0.5) < 0.0);
    assert!(reach::reach_by(reach::REACH_WEAK, 0.5) > 0.0);
    assert_eq!(reach::reach_by(reach::REACH_EVEN, 0.5), 0.0);

    // At an NFL club the trainer works for the club.
    let w = seat("nfl");
    let team = Team::seat(&w).unwrap();
    assert!(matches!(reach::whose(&w, cast_of(&w, team, CastRole::Trainer).0), Whose::Through(_)));
    // A high school counselor is the school's.
    let w = seat("hs");
    let team = Team::seat(&w).unwrap();
    if cast::has(&w, team, CastRole::Academic) {
        assert_eq!(reach::whose(&w, cast_of(&w, team, CastRole::Academic).0), Whose::Out);
    }
}

#[test]
fn her_job_is_on_her_card_and_a_threat_to_it_is_heard_as_one() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let (r, her) = cast_of(&w, team, CastRole::Academic);
    let say = reach::whose(&w, r).say();

    // Any talk: keeping her job is on the card, a little.
    let (_, quiet) = security(&w, her).expect("her job on her card");
    let l = leverage::read(&w, None, her).unwrap();
    assert!(!l.on_the_line);
    assert_eq!((l.frame, l.decides), (Frame::Rules, Decides::Rules));
    // The ear reads it as her job.
    let card = items::items(&w, her, &wanting::wants(&w, her));
    assert!(card.iter().any(|x| x.1.contains("job, on a deal that lasts")), "{card:?}");

    // Her report: the talk touches her job.
    let id = talk(&mut w, Kind::Academic, r);
    let s = scene_of(&w, id);
    assert!(reach::touched(&w, Some(&s), her, r));
    let (k, at) = security(&w, her).unwrap();
    assert!(at > quiet, "{at} against {quiet}");
    let raw = wanting::raw_in(&w, her, Some(true));
    let x = raw.iter().find(|x| x.0 == WantKind::Security).unwrap().1;
    assert!(x > 0.0 && say > 0.0);
    let l = leverage::read(&w, Some(&s), her).unwrap();
    assert!(l.on_the_line, "{:?}", l.factors);
    assert_eq!((l.frame, l.decides), (Frame::Job, Decides::Above));
    let card = l.card(&crate::world::folk::persona::makeup::makeup(&w, her)).join(" | ");
    assert!(card.contains("your job; eligibility itself stays the NCAA's rules"), "{card}");
    assert!(l.factors.iter().any(|f| f.words.contains("you answer to the athletic department")), "{:?}", l.factors);
    // Her record is on her case: the players behind against the level's
    // (a tiny world's roster can be empty).
    let Team::College(p) = team else { unreachable!() };
    if reach::behind(&w, p).1 > 0 {
        assert!(l.factors.iter().any(|f| f.words.contains("behind in class or out for grades")), "{:?}", l.factors);
    }

    // "Fix it or you're out": a threat to her job, fair unless her record
    // is strong; an insult with it stays an insult.
    let wants = wanting::wants(&w, her);
    let threat = Hit { on: her, item: Item::Want(k as u8), how: How::Threatened };
    let judged = leverage::judge(Some(&l), &wants, &threat);
    if l.case == Hand::Strong {
        assert_eq!(judged.how, How::Threatened);
    } else {
        assert_eq!(judged.how, How::Pressed);
    }
    let insult = Hit { on: her, item: Item::Pride, how: How::Insulted };
    assert_eq!(leverage::judge(Some(&l), &wants, &insult).how, How::Insulted);
}

#[test]
fn a_line_that_names_her_job_puts_it_at_stake() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let (r, her) = cast_of(&w, team, CastRole::Comms);
    // A talk that isn't about her work.
    let id = talk(&mut w, Kind::Sitdown, r);
    let s = scene_of(&w, id);
    assert!(w.folk.live.persona.open.iter().any(|o| o.scene == id && o.room.present.iter().any(|p| p.who == her)));
    assert!(!reach::touched(&w, Some(&s), her, r));
    let (k, quiet) = security(&w, her).expect("her job on her card");
    // You put it at stake.
    let o = w.folk.live.persona.open.iter_mut().find(|o| o.scene == id).unwrap();
    o.hits.push((her, Item::Want(k as u8), How::Threatened));
    assert!(reach::touched(&w, Some(&s), her, r));
    let (_, at) = security(&w, her).unwrap();
    assert!(at > quiet, "{at} against {quiet}");
    let l = leverage::read(&w, Some(&s), her).unwrap();
    assert!(l.on_the_line);
    assert!(l.card(&crate::world::folk::persona::makeup::makeup(&w, her)).join(" | ").contains("your job"));
    // A hit on her pride names nothing of her job.
    let mut w2 = seat("college");
    let id2 = talk(&mut w2, Kind::Sitdown, r);
    let s2 = scene_of(&w2, id2);
    let o = w2.folk.live.persona.open.iter_mut().find(|o| o.scene == id2).unwrap();
    o.hits.push((her, Item::Pride, How::Threatened));
    assert!(!reach::touched(&w2, Some(&s2), her, r));
}
