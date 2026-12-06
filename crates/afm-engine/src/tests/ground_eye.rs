//! The developer's loop, lane DL2: what your eye catches in person
//! (`world/ground/scenes/eye.rs`): each place shows its own things, the eye
//! picks where a kid stands out most against his class, a mental thing is
//! harder to catch than a body one, coaching a group reads aptitude and a
//! knack through your eye, and what you caught is kept for the lead card.

use crate::attributes::Attr;
use crate::calendar::Date;
use crate::positions::Position;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::ground::scenes::eye::{self, Catch, Looker, Place, Seen};
use crate::world::{Stage, World};

/// The tiny college seat with twelve high school juniors at one position:
/// every rating and trait at its middle, so one kid can be made to stand
/// out at one thing.
fn juniors(pos: Position) -> (World, Vec<usize>) {
    let mut w = super::legacy::seat("college");
    w.today = Date::ymd(2026, 6, 10);
    let season = w.dates.season;
    // The world's own juniors move a class on, so the twelve are the class.
    for p in w.people.iter_mut().filter(|p| p.class_of == season + 2) {
        p.class_of = season + 3;
    }
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::Pro).take(12).enumerate() {
        p.stage = Stage::HighSchool;
        p.pro = None;
        p.class_of = season + 2;
        p.player.age = 16;
        p.player.position = pos;
        for a in Attr::ALL {
            p.player.attributes.set(a, 45.0 + (k % 4) as f64);
        }
        let pe = &mut p.player.personality;
        pe.work_ethic = 10.0;
        pe.coachability = 10.0;
        pe.traits.leadership = 10;
        pe.traits.aptitude = 10;
        p.player.prog.drawn = true;
        p.player.prog.knack = [0; 7];
    }
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == season + 2)
        .filter(|&i| w.people[i].player.position == pos)
        .take(12)
        .collect();
    (w, kids)
}

#[test]
fn each_place_shows_its_own_things() {
    use Seen::*;
    assert_eq!(Place::WeightRoom.shows(), &[Strength, LowerBody, WorkEthic, Following]);
    assert_eq!(Place::Practice.shows(), &[Motor, Blocking, Hands, Toughness, TakesCoaching]);
    assert_eq!(Place::Stations.shows(), &[Agility, Footwork, Hands]);
    assert_eq!(Place::OneOnOnes.shows(), &[HandUse, Press, Release, Routes]);
    assert_eq!(Place::Group.shows(), &[Learns, Knack]);
    // A mental thing is harder to see than a body one; a rating's is the
    // film room's own.
    assert!(Learns.subtle() > WorkEthic.subtle() && WorkEthic.subtle() > Strength.subtle());
    assert_eq!(HandUse.subtle(), crate::world::scouting::film::words::subtle(Attr::HandUse));
    // A thing means something only at the positions that do it.
    assert!(Press.applies(Position::CB) && !Press.applies(Position::WR));
    assert!(Release.applies(Position::WR) && !Release.applies(Position::OT));
    assert!(Blocking.applies(Position::WR) && !Blocking.applies(Position::QB));
    assert!(!Knack.applies(Position::K));
    // Every thing has its own part of the bank.
    let mut keys: Vec<&str> = Seen::ALL.iter().map(|s| s.key()).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), Seen::ALL.len());
}

#[test]
fn the_eye_picks_where_he_stands_out_most_against_his_class() {
    let (mut w, kids) = juniors(Position::WR);
    let i = kids[0];
    // Middling at everything: nothing in the weight room stands out.
    let (_, z) = eye::pick(&mut w, i, Place::WeightRoom.shows()).unwrap();
    assert!(z < eye::STANDS_OUT, "{z}");
    // His work ethic at 19 (z 2.6) beats a strength a little over his class.
    w.people[i].player.personality.work_ethic = 19.0;
    w.people[i].player.attributes.set(Attr::Strength, 49.0);
    w.ground.marks = Default::default();
    assert_eq!(eye::pick(&mut w, i, Place::WeightRoom.shows()).unwrap().0, Seen::WorkEthic);
    // Far the strongest junior receiver: strength.
    w.people[i].player.attributes.set(Attr::Strength, 80.0);
    w.ground.marks = Default::default();
    let (s, z) = eye::pick(&mut w, i, Place::WeightRoom.shows()).unwrap();
    assert_eq!(s, Seen::Strength);
    assert!(z > 2.6, "{z}");
    // A receiver's practice: his blocking when that is his best, never a
    // thing his position doesn't do.
    w.people[i].player.attributes.set(Attr::RunBlocking, 85.0);
    w.ground.marks = Default::default();
    assert_eq!(eye::pick(&mut w, i, Place::Practice.shows()).unwrap().0, Seen::Blocking);
    assert!(eye::pick(&mut w, i, &[Seen::Press]).is_none());
}

#[test]
fn a_sharp_eye_catches_more_and_a_mental_thing_less() {
    let (mut w, kids) = juniors(Position::CB);
    let i = kids[0];
    w.people[i].player.attributes.set(Attr::Agility, 85.0);
    w.ground.marks = Default::default();
    let count = |w: &mut World, place: Place, eye: f64| {
        (0..400u64).filter(|&k| eye::look(w, i, place, eye, 0.0, &[0xAB, k]).is_some()).count()
    };
    let (sharp, weak) = (count(&mut w, Place::Stations, 18.0), count(&mut w, Place::Stations, 6.0));
    assert!(sharp > weak + 40, "sharp {sharp}, weak {weak}");
    // The same kid, standing out as much in how he takes coaching: harder.
    w.people[i].player.attributes.set(Attr::Agility, 46.0);
    w.people[i].player.personality.coachability = 20.0;
    w.ground.marks = Default::default();
    let mental = count(&mut w, Place::Practice, 18.0);
    assert!(mental + 40 < sharp, "mental {mental}, body {sharp}");
    // Every catch is the thing he stands out at.
    let c = (0..400u64).find_map(|k| eye::look(&mut w, i, Place::Practice, 18.0, 0.0, &[0xAC, k])).unwrap();
    assert_eq!(c.seen, Seen::TakesCoaching);
}

#[test]
fn coaching_a_group_reads_aptitude_and_knack_through_your_eye() {
    assert_eq!(eye::read_miss(20.0), 0.5);
    assert_eq!(eye::read_miss(10.0), 1.0);
    assert_eq!(eye::read_miss(1.0), 1.45);
    let (mut w, kids) = juniors(Position::OT);
    let (fast, slow, knack) = (kids[0], kids[1], kids[2]);
    w.people[fast].player.personality.traits.aptitude = 20;
    w.people[slow].player.personality.traits.aptitude = 1;
    w.people[knack].player.prog.knack[crate::progression::Kind::Blocking.index()] = 60; // z 2.4
    let looks = |w: &mut World, i: usize, eye: f64| -> Vec<Catch> {
        (0..300u64).filter_map(|k| eye::look(w, i, Place::Group, eye, 0.0, &[0x6C, k])).collect()
    };
    let f = looks(&mut w, fast, 18.0);
    assert!(f.len() > 40, "{}", f.len());
    assert!(f.iter().filter(|c| c.seen == Seen::Learns && c.read > 0.0).count() * 10 >= f.len() * 9);
    let s = looks(&mut w, slow, 18.0);
    assert!(s.iter().filter(|c| c.seen == Seen::Learns && c.read < 0.0).count() * 10 >= s.len() * 9);
    assert!(s.iter().any(|c| eye::part(c) == "ground.eye.learns_low"));
    let k = looks(&mut w, knack, 18.0);
    assert!(k.iter().filter(|c| c.seen == Seen::Knack && c.read > 0.0).count() * 10 >= k.len() * 9);
    // A middling kid shows only when the eye misreads him: rarely.
    let mid = kids[3];
    assert!(looks(&mut w, mid, 18.0).len() * 4 < f.len(), "a middling kid looks like the fast one");
}

#[test]
fn what_you_caught_becomes_a_lead_and_stays_on_his_card() {
    let (mut w, kids) = juniors(Position::WR);
    let i = kids[0];
    let id = w.people[i].player.id;
    w.people[i].player.attributes.set(Attr::Release, 90.0);
    w.ground.marks = Default::default();
    let s = Scene::new(SceneKind::Ground, w.today, "Your camp");
    let me = crate::world::ground::scenes::you(&w).map(|c| c as u32);
    let by = Looker { man: me, yours: true, eye: 20.0, tired: 0.0 };
    let mut got = Vec::new();
    for salt in 0..60u64 {
        got = eye::scan(&mut w, &s, Place::OneOnOnes, &[i], by, Some("in your camp's one-on-ones"), salt, 3);
        if !got.is_empty() {
            break;
        }
    }
    let (kid, line, new) = got.first().cloned().expect("a sharp eye catches a release like that");
    assert_eq!(kid, id);
    assert!(new, "a lead you found yourself");
    let lead = crate::world::ground::leads::lead(&w, id).unwrap();
    assert!(lead.said.starts_with("You saw him yourself in your camp's one-on-ones: "), "{}", lead.said);
    assert!(!line.is_empty() && line.contains(&w.people[i].name), "{line}");
    let n = eye::of(&w, id);
    assert_eq!(n.len(), 1);
    assert_eq!((n[0].place, n[0].seen, n[0].by), (Place::OneOnOnes, Seen::Release, None));
    assert_eq!(eye::read_words(n[0]), "the best of his class you've seen");
    // A rating your own eye caught is a catch in your file too.
    assert!(w.scouting.film.catches.iter().any(|c| c.id == id && c.attr == Attr::Release.index() as u8));
}
