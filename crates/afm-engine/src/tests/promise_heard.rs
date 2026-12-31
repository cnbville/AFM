//! A promise in your own words heard in a talk (custom promises lane PW2,
//! `parts::heard`): the ear's reading on one fact becomes the builder's
//! draft once the game has checked it (it fits him at your seat, its
//! argument is one the world keeps, a coach named by his job is the one in
//! it), or comes back as why it can't be held in words for "Heard as"; a
//! promise on a fact the world doesn't keep is counted on the missing facts
//! list kept with your save.

use super::legacy::seat;
use crate::positions::Position;
use crate::world::capital::rooms::Room;
use crate::world::folk::Team;
use crate::world::folk::parts::catalogue::{self, Fact};
use crate::world::folk::parts::heard::{self, FactRead};
use crate::world::folk::parts::{self, Ctx, Mark};
use crate::world::folk::talks::PromiseTo;
use crate::world::{Stage, World};

/// Your college program and one linebacker on it.
fn college() -> (World, Ctx) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.player.position = Position::LB;
    let id = q.player.id;
    w.programs[p].roster.push(i);
    (w, Ctx { to: PromiseTo::Player(id), family: false })
}

fn read(key: &str, arg: &str) -> FactRead {
    FactRead { key: key.into(), arg: arg.into(), ..FactRead::default() }
}

#[test]
fn the_ear_names_only_facts_the_catalogue_keeps_and_their_args_are_its_own() {
    for k in heard::EAR_FACTS {
        if k != heard::CARE && k != heard::NO_FACT {
            assert!(heard::fact_of(k).is_some(), "{k}");
        }
    }
    // A built kind's fact comes from its own talk, never this way.
    assert!(heard::fact_of("drafted").is_none() && heard::fact_of("touches").is_none());
    let names = heard::all_arg_names();
    assert!(names.iter().any(|n| n == "QB") && names.iter().any(|n| n == "oc"));
    assert!(names.iter().any(|n| n == "weight room") && names.iter().any(|n| n == "rush_yards"));
    for (code, n) in heard::arg_names(Fact::System) {
        assert!(catalogue::system_words(code).is_some() && !n.starts_with("the "), "{n}");
    }
}

#[test]
fn a_reading_becomes_the_builders_draft_once_checked() {
    let (w, c) = college();
    let words = "We won't take another linebacker in this class.";
    // Signings at his spot, at most none, your words kept.
    let r = FactRead { mark: Some(Mark::AtMost), n: Some(0.0), ..read("signings", "") };
    let d = heard::draft(&w, &c, &r, words, false).unwrap();
    assert_eq!((d.fact, d.arg, d.mark, d.n), (Fact::Signings.code(), Position::LB as u16, Mark::AtMost as u8, 0.0));
    assert_eq!(d.words, words);
    let r = FactRead { mark: Some(Mark::AtMost), n: Some(0.0), ..read("signings", "QB") };
    assert_eq!(heard::draft(&w, &c, &r, "", false).unwrap().arg, Position::QB as u16);
    // A room by its name and level; a season line needs its number.
    let r = FactRead { n: Some(4.0), ..read("room", "weight room") };
    let d = heard::draft(&w, &c, &r, "", false).unwrap();
    assert_eq!((d.arg, d.n), (Room::Weight as u16, 4.0));
    assert!(heard::draft(&w, &c, &read("season", "rush_yards"), "", false).is_err());
    let r = FactRead { n: Some(1000.0), ..read("season", "rush_yards") };
    assert!(heard::draft(&w, &c, &r, "", false).is_ok());
    // A title is its own mark, and his team's even said to him; the team's
    // wins still need their number.
    let d = heard::draft(&w, &c, &read("season", "title"), "We win the title this year.", true).unwrap();
    assert_eq!(d.n, 1.0);
    let shape = parts::build(&w, &c, &d).unwrap();
    assert!(shape.parts.iter().any(|p| p.fact == Fact::Season && p.about == parts::About::Team));
    assert!(heard::draft(&w, &c, &read("season", "wins"), "", false).is_err());
    let r = FactRead { n: Some(9.0), ..read("season", "wins") };
    assert!(heard::draft(&w, &c, &r, "", false).is_ok());
}

#[test]
fn this_season_after_the_regular_season_is_the_coming_one() {
    // A new coach's "we win it all this season" in December reads next
    // fall's season, judged after its own postseason, in one plain line.
    let (mut w, c) = college();
    w.today = w.dates.fbs_regular_end.add(20);
    let d = heard::draft(&w, &c, &read("season", "title"), "", true).unwrap();
    let shape = parts::build(&w, &c, &d).unwrap();
    let p = shape.parts.iter().find(|p| p.fact == Fact::Season).unwrap();
    let next = w.dates.fbs_regular_end.add(368);
    assert_eq!(p.year, next.year());
    assert_eq!(catalogue::season_year(&w, 0), p.year);
    assert!(p.day > next, "{:?}", p.day);
    let said = catalogue::part_words(&w, c.to, p);
    assert_eq!(said, format!("the team wins a title in the {} season", p.year));
    // A system the game doesn't run is no fact; none named is the offense
    // you run now.
    let e = heard::draft(&w, &c, &read("system", "Wing-T"), "", false).unwrap_err();
    assert_eq!(e, "the game doesn't keep Wing-T");
    let d = heard::draft(&w, &c, &read("system", ""), "", false).unwrap();
    let inst = catalogue::installed(&w, Team::seat(&w).unwrap()).unwrap();
    assert_eq!(d.arg, catalogue::system_code(0, inst.off));
    // His side, in writing, a share of the snaps said as a percent.
    let r = FactRead { n: Some(60.0), side: Some(Fact::Clean), written: true, ..read("snaps", "") };
    let d = heard::draft(&w, &c, &r, "", false).unwrap();
    assert_eq!((d.n, d.side, d.written), (0.6, Fact::Clean.code(), true));
    // Vague words are a promise of care.
    assert_eq!(heard::draft(&w, &c, &read("care", ""), "", false).unwrap().fact, 0);
}

#[test]
fn a_reading_the_game_cant_hold_says_why() {
    let (w, c) = college();
    let no = FactRead { missing: "His jersey number.".into(), ..read("no_fact", "") };
    assert_eq!(heard::draft(&w, &c, &no, "", false).unwrap_err(), "the game doesn't keep his jersey number");
    // An NFL club's no-trade isn't a college coach's to give.
    let e = heard::draft(&w, &c, &read("club", ""), "", false).unwrap_err();
    assert!(e.contains("isn't something you can promise him at your seat today"), "{e}");
    // A pay multiple of nothing.
    let r = FactRead { n: Some(2.0), times: true, ..read("school_pay", "") };
    if w.people[parts_i(&w, &c)].nil_paid() <= 0.0 {
        assert!(heard::draft(&w, &c, &r, "", false).is_err());
    }
    // A coach in a job you don't have, or the one who has it.
    let oc = catalogue::staff(&w, Team::seat(&w).unwrap())
        .into_iter()
        .find(|x| x.1 == crate::world::coach::Role::OffensiveCoordinator);
    match (oc, heard::draft(&w, &c, &read("coach_job", "oc"), "", false)) {
        (Some((k, _)), Ok(d)) => assert_eq!(d.about, k as u32),
        (None, Err(e)) => assert_eq!(e, "you have no offensive coordinator on your staff"),
        (oc, x) => panic!("{oc:?} {x:?}"),
    }
    // Care is a promise to a player.
    let coach = Ctx { to: PromiseTo::Coach(0), family: false };
    assert!(heard::draft(&w, &coach, &read("care", ""), "", false).is_err());
}

fn parts_i(w: &World, c: &Ctx) -> usize {
    let PromiseTo::Player(id) = c.to else { unreachable!() };
    crate::world::folk::person(w, id).unwrap()
}

#[test]
fn a_draft_from_the_ear_makes_the_same_promise_as_the_builder() {
    let (mut w, c) = college();
    let r = FactRead { span: 1, written: true, ..read("practice", "") };
    let d = heard::draft(&w, &c, &r, "You'll run with the ones next year.", false).unwrap();
    let k = parts::make(&mut w, &c, &d).unwrap();
    let s = w.folk.promises[k].shape.as_deref().unwrap();
    assert_eq!(s.parts[0].fact, Fact::Practice);
    assert_eq!(s.words, "You'll run with the ones next year.");
    assert!(w.folk.promises[k].terms.written);
}

#[test]
fn the_missing_facts_are_counted_and_kept_with_your_save() {
    let (mut w, _) = college();
    heard::note_missing(&mut w, "His jersey number.");
    heard::note_missing(&mut w, "his jersey number");
    heard::note_missing(&mut w, "a second sport");
    heard::note_missing(&mut w, "   ");
    let m = heard::missing(&w);
    assert_eq!(m.len(), 2);
    assert_eq!((m[0].label.as_str(), m[0].count), ("his jersey number", 2));
    for k in 0..heard::MISSING_MAX + 5 {
        heard::note_missing(&mut w, &format!("fact {k}"));
    }
    assert_eq!(w.folk.missing_facts.len(), heard::MISSING_MAX);
    assert!(heard::missing(&w).iter().any(|x| x.label == "his jersey number"), "the most said stays");
    let bytes = rmp_serde::to_vec_named(&w.folk).unwrap();
    let back: crate::world::folk::Folk = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.missing_facts, w.folk.missing_facts);
}
