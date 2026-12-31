//! One store for your ten attributes: your coach record is the only place
//! they, your reputation and your style live. The career keeps who you are
//! and the setup page's numbers as a record, and a career from before the
//! ten loads and turns into them.

use crate::tests::legacy::{seat, you};
use crate::world::folk::persona::talk::feel;
use crate::world::folk::talks;
use crate::world::seat::{Career, Me, You};
use crate::world::ten::{Ability, Attr, archetype::Archetype, sizes::from_file};

fn mine(w: &crate::world::World) -> usize {
    w.career.as_ref().unwrap().coach
}

/// What you earn reaches what reads you: your read of people in a
/// one-on-one and the live talk's read.
#[test]
fn what_you_earn_reaches_your_talks() {
    let mut w = seat("college");
    let c = mine(&w);
    let before = talks::sharpness(&w);
    // Twelve on the scale the talks read (`Coach::measured`).
    assert_eq!(feel::your_relationships(&w), 17.0);
    w.coaches[c].ability.relationships += 4.0;
    assert!((talks::sharpness(&w) - before - 0.2).abs() < 1e-9, "four points are a fifth of the read");
    assert_eq!(feel::your_relationships(&w), 21.0);
    // And what you lose: a decline is read the same day.
    w.coaches[c].ability.relationships = 6.0;
    assert_eq!(feel::your_relationships(&w), 11.0);
    assert!((talks::sharpness(&w) - before + 0.3).abs() < 1e-9);
}

/// The record of day one never moves, whatever your coach record does.
#[test]
fn the_setup_record_stays_as_it_was() {
    let mut w = seat("hs");
    let c = mine(&w);
    let day_one = you();
    w.coaches[c].ability.relationships = 18.0;
    w.coaches[c].ability.evaluation = 4.0;
    w.coaches[c].reputation = 15.0;
    let me = &w.career.as_ref().unwrap().you;
    let s = me.at_setup();
    assert_eq!(s.ability, day_one.ability);
    assert_eq!(s.reputation, day_one.reputation);
    assert_eq!(s.yours, day_one.yours);
    assert_eq!(w.your_ability().unwrap().relationships, 18.0);
    assert_eq!(w.your_coach().unwrap().reputation, 15.0);
}

/// A save keeps its shape: what the career writes for you reads back the
/// same, byte for byte, archetype and all.
#[test]
fn a_save_keeps_its_shape() {
    let mut form = you();
    form.aura = 11.5;
    form.road = "Former college player".into();
    form.path.archetype = Some(Archetype::Headhunter);
    form.path.learning.reps[Attr::Scheme as usize] = 2.5;
    form.path.hunter.called = vec![7, 9];
    let old = rmp_serde::to_vec_named(&form).unwrap();
    let me: Me = crate::save::from_bytes(&old).expect("it loads");
    assert_eq!(me.name, form.name);
    assert_eq!(me.aura(), 11.5);
    assert_eq!(rmp_serde::to_vec_named(&me).unwrap(), old, "written back as it was read");
    let back: You = crate::save::from_bytes(&rmp_serde::to_vec_named(&me).unwrap()).unwrap();
    assert_eq!(back.ability, form.ability);
    assert_eq!(back.path.archetype, Some(Archetype::Headhunter));
}

/// `v` as a file from before the ten held a coach's numbers: the ten taken
/// out, the old ones beside the rest, a number each.
fn as_before(v: &mut serde_json::Value) {
    let m = v.as_object_mut().unwrap();
    m.remove("ability");
    m.remove("contacts");
    m.remove("path");
    for (k, x) in [
        ("scheme", 14.0),
        ("game_management", 9.0),
        ("motivation", 16.0),
        ("discipline", 7.0),
        ("recruiting", 15.0),
        ("network", 13.0),
        ("relationships", 11.0),
    ] {
        m.insert(k.into(), serde_json::json!(x));
    }
    m.insert("teaching".into(), serde_json::json!([8.0, 8.0, 8.0, 8.0, 16.0, 8.0, 8.0, 8.0]));
    m.insert(
        "yours".into(),
        serde_json::json!({
            "calls_offense": true, "calls_defense": false,
            "play_calling": 14.0, "adaptation": 12.0, "evaluation": 13.0, "negotiating": 6.0
        }),
    );
}

/// A career from before the ten: its setup numbers become the ten, what
/// was called motivation is Leadership, and he has no archetype until he
/// picks one.
#[test]
fn a_career_from_before_the_ten_turns_into_them() {
    let w = seat("college");
    let mut file = serde_json::to_value(w.career.as_ref().unwrap()).unwrap();
    as_before(&mut file["you"]);
    file["you"]["aura"] = serde_json::json!(0.0);
    let bytes = rmp_serde::to_vec_named(&file).unwrap();
    let career: Career = crate::save::from_bytes(&bytes).expect("an old career loads");
    assert!(career.you.aura() >= 1.0, "a file from before Aura draws it on load");
    let s = career.you.at_setup();
    let a = &s.ability;
    assert_eq!(a.scheme, from_file(Attr::Scheme, 14.0));
    assert_eq!(a.leadership, from_file(Attr::Leadership, 16.0));
    assert_eq!(a.game_management, from_file(Attr::GameManagement, 9.0));
    assert_eq!(a.discipline, from_file(Attr::Discipline, 7.0));
    assert_eq!(a.relationships, from_file(Attr::Relationships, 13.0));
    assert_eq!(a.adjustments, from_file(Attr::Adjustments, 12.0));
    assert_eq!(a.negotiation, from_file(Attr::Negotiation, 6.0));
    assert!((2.0..=11.0).contains(&a.development), "{}", a.development);
    assert_eq!(s.contacts, 13.0);
    assert!(s.yours.calls_offense && !s.yours.calls_defense);
    assert_eq!(career.you.path.archetype, None);
    // Written again it is the new shape, and reads back the same.
    let again: Career = crate::save::from_bytes(&rmp_serde::to_vec_named(&career).unwrap()).unwrap();
    assert_eq!(&again.you.at_setup().ability, a);
}

/// Every coach in an old world turns into the ten as well.
#[test]
fn a_coach_from_before_the_ten_turns_into_them() {
    let w = seat("college");
    let c = (0..w.coaches.len()).find(|&c| w.coaches[c].job.is_some() && c != mine(&w));
    let Some(c) = c else { return };
    let mut file = serde_json::to_value(&w.coaches[c]).unwrap();
    file.as_object_mut().unwrap().remove("contacts");
    file["ability"] = serde_json::json!({
        "teaching": [8.0, 8.0, 8.0, 8.0, 16.0, 8.0, 8.0, 8.0],
        "scheme": 14.0, "game_management": 9.0, "motivation": 16.0, "discipline": 7.0,
        "recruiting": 15.0, "network": 13.0, "relationships": 11.0
    });
    let read = |f: &serde_json::Value| -> crate::world::coach::Coach {
        crate::save::from_bytes(&rmp_serde::to_vec_named(f).unwrap()).expect("an old coach loads")
    };
    let co = read(&file);
    assert_eq!(
        (co.ability.scheme, co.ability.leadership, co.ability.discipline),
        (from_file(Attr::Scheme, 14.0), from_file(Attr::Leadership, 16.0), from_file(Attr::Discipline, 7.0))
    );
    assert_eq!(co.contacts, 13.0);
    for a in Attr::ALL {
        assert!((1.0..=20.0).contains(&co.ability.get(a)), "{a:?}: {}", co.ability.get(a));
    }
    assert_eq!(read(&file).ability, co.ability, "the same ten every time it loads");
    assert_ne!(co.ability, Ability::all(10.0));
}
