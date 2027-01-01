//! A coach knows his own coaching (talk direction lane TD6, item 14,
//! agreed by Cain 2026-12-10): asked his weakest point in Cain's offensive
//! coordinator interview, Kentucky's receivers coach answered "Truthfully,
//! I don't know yet", because the game's answer to the question was "He
//! doesn't know". Now he knows his two best and his two worst against the
//! men at his job and level, names a weak spot by his honesty and pride,
//! and your staff's read of what he named goes under his answer.

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::Role;
use crate::world::data::Division;
use crate::world::folk::persona::knows::{Answer, Known, Topic};
use crate::world::folk::persona::talk::own_coaching::{self as oc, Level};
use crate::world::folk::persona::{Them, coaching, knowing, makeup, telling};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, staffing};

/// Coaches with a job, other than you.
fn coaches(w: &World) -> Vec<usize> {
    let you = makeup::your_coach(w);
    (0..w.coaches.len()).filter(|&c| w.coaches[c].job.is_some() && Some(c) != you).collect()
}

/// A position coach on your staff.
fn yours(w: &World) -> usize {
    let team = Team::seat(w).unwrap();
    coaches(w)
        .into_iter()
        .find(|&c| {
            w.coaches[c].job.is_some_and(|j| Team::from_employer(j.employer) == team)
                && matches!(w.coaches[c].job.map(|j| j.role), Some(Role::PositionCoach(_)))
        })
        .expect("a position coach on your staff")
}

#[test]
fn a_coach_knows_his_two_best_and_two_worst_at_his_job_and_level() {
    let w = seat("college");
    let all = coaches(&w);
    assert!(all.len() > 40, "{} coaches", all.len());
    for &c in all.iter().take(60) {
        let j = w.coaches[c].job.unwrap();
        let r = oc::read(&w, c).unwrap();
        // Out of an interview he measures himself in the job he holds,
        // among the men who hold it at his level.
        assert_eq!((r.role, r.level), (j.role, Level::of(&w, j.employer)));
        assert!(r.gaps.windows(2).all(|x| x[0].1 >= x[1].1), "best first: {:?}", r.gaps);
        assert_eq!(r.best().len(), 2);
        assert_eq!(r.worst().len(), 2);
        assert!(r.best().iter().all(|b| !r.worst().contains(b)), "his best and worst never overlap");
        // A recruiting coach's job has recruiting on it at a college, and
        // nobody's does in the NFL.
        let has = |f: usize| r.gaps.iter().any(|x| x.0 == f);
        assert_eq!(has(14), matches!(r.level, Level::College(_)), "{:?} {:?}", r.role, r.level);
        // The same man reads himself the same way every time.
        assert_eq!(oc::read(&w, c), Some(r));
    }
}

#[test]
fn a_real_strength_and_a_real_weak_spot_are_named_as_such() {
    let mut w = seat("college");
    let c = yours(&w);
    let Some(Role::PositionCoach(g)) = w.coaches[c].job.map(|j| j.role) else { unreachable!() };
    w.coaches[c].ratings_mut().unwrap().teaching[g as usize] = 20.0;
    w.coaches[c].ratings_mut().unwrap().recruiting = 1.0;
    let r = oc::read(&w, c).unwrap();
    assert_eq!(r.best()[0].0, g as usize, "{:?}", r.gaps);
    assert_eq!(r.worst()[0].0, 14, "{:?}", r.gaps);
    let words = oc::words(&w, Them::Coach(c)).join(" | ");
    assert!(words.contains(&format!("{} (a real strength)", oc::facet_words(g as usize))), "{words}");
    assert!(words.contains("recruiting (a real weak spot)"), "{words}");
    assert!(words.contains("you measure yourself against the "), "{words}");
    assert!(!words.chars().any(|ch| ch.is_ascii_digit()), "words only, never a number: {words}");
}

#[test]
fn pride_over_honesty_names_the_smaller_weak_spot_and_keeps_the_real_one() {
    let w = seat("college");
    let m = |c: usize| makeup::makeup(&w, Them::Coach(c));
    let all = coaches(&w);
    let proud = *all.iter().find(|&&c| m(c).ego - m(c).honesty >= oc::PRIDE_OVER).expect("a proud man");
    let honest = *all.iter().find(|&&c| m(c).ego - m(c).honesty < oc::PRIDE_OVER).expect("an honest man");

    let r = oc::read(&w, proud).unwrap();
    assert!(!r.straight);
    let worst = r.worst();
    assert_eq!(r.named(), Some(worst[1]));
    assert_eq!(r.kept(), Some(worst[0]));
    let card = oc::words(&w, Them::Coach(proud)).join(" | ");
    let (named, kept) = (oc::facet_words(worst[1].0), oc::facet_words(worst[0].0));
    assert!(card.contains(&format!("you own up to {named}")), "{card}");
    assert!(card.contains(&format!("your pride keeps {kept} out of it unless he names it himself")), "{card}");
    // The game's answer never names the one he keeps.
    let said = knowing::knows(&w, Them::Coach(proud), Topic::Character, None);
    assert!(said.iter().any(|k| k.words.contains(&named)), "{said:?}");
    assert!(said.iter().all(|k| !k.words.contains(&kept)), "{said:?}");

    let r = oc::read(&w, honest).unwrap();
    assert!(r.straight);
    assert_eq!(r.named(), Some(r.worst()[0]));
    assert_eq!(r.kept(), None);
    let card = oc::words(&w, Them::Coach(honest)).join(" | ");
    assert!(card.contains(&format!("asked about a weakness, you name {}", oc::facet_words(r.worst()[0].0))), "{card}");
    assert!(!card.contains("your pride keeps"), "{card}");
}

#[test]
fn asked_about_himself_a_coach_answers_from_his_own_coaching() {
    // Before TD6 the game's answer to "what's your weakest point?" (read as
    // his character) was "He doesn't know".
    let w = seat("college");
    for &c in coaches(&w).iter().take(20) {
        let him = Them::Coach(c);
        let k = knowing::knows(&w, him, Topic::Character, None);
        assert!(k[0].words.starts_with("His strengths as a coach: "), "{k:?}");
        assert!(k.iter().any(|x| x.words.starts_with("His weak spot as a coach: ")), "{k:?}");
        assert_eq!(knowing::knows(&w, him, Topic::Character, Some(him)).len(), k.len());
    }
}

#[test]
fn a_coach_of_yours_answers_straight_and_your_staffs_read_of_it_goes_under() {
    let w = seat("college");
    let c = yours(&w);
    let him = Them::Coach(c);
    assert!(telling::works_for_you(&w, him));
    let k = knowing::knows(&w, him, Topic::Character, None);
    let parts = telling::parts(&w, him, Topic::Character, None, None, 0);
    let told = telling::tell(&w, him, &k, &parts);
    assert_eq!(told.answer, Answer::Straight);
    assert_eq!(told.released, k.iter().map(|x| x.words.clone()).collect::<Vec<_>>());
    let note = coaching::read_note(&w, c, Topic::Character).unwrap();
    assert!(note.starts_with(&format!("Your staff's read of what {} told you: ", w.coaches[c].name)), "{note}");
    let r = oc::read(&w, c).unwrap();
    for f in r.said() {
        assert!(note.contains(&format!("{}: ", oc::facet_words(f))), "{note}");
    }
    // Only what he named: a facet he left out stays unread here.
    let left: Vec<usize> = r.gaps.iter().map(|x| x.0).filter(|f| !r.said().contains(f)).collect();
    for f in left {
        assert!(!note.contains(&format!("{}: ", oc::facet_words(f))), "{note}");
    }
}

#[test]
fn a_position_coach_up_for_coordinator_measures_himself_in_that_job() {
    // Finley, Kentucky's receivers coach, up for offensive coordinator: his
    // weak spot is in the job he's up for, and it's his first.
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let ran = |r: Role| !matches!(r, Role::PositionCoach(_));
    let c = coaches(&w)
        .into_iter()
        .find(|&c| {
            let co = &w.coaches[c];
            co.job.is_some_and(|j| {
                matches!(j.role, Role::PositionCoach(g) if g.offense())
                    && matches!(Team::from_employer(j.employer), t @ Team::College(_) if t != team)
            }) && !co.history.iter().any(|s| ran(s.role))
        })
        .expect("a position coach at another college");
    // Not yet interviewing, a coach elsewhere has no football of his own to
    // give with no one named.
    assert!(knowing::knows(&w, Them::Coach(c), Topic::Football, None).is_empty());
    staffing::start_interview(&mut w, c, Role::OffensiveCoordinator).unwrap();
    let r = oc::read(&w, c).unwrap();
    assert_eq!((r.role, r.level), (Role::OffensiveCoordinator, Level::College(Division::FBS)));
    let fs: Vec<usize> = r.gaps.iter().map(|x| x.0).collect();
    let Some(Role::PositionCoach(g)) = w.coaches[c].job.map(|j| j.role) else { unreachable!() };
    assert!(fs.contains(&8) && fs.contains(&10) && fs.contains(&(g as usize)), "scheme, calls and his room: {fs:?}");
    assert!(r.firsts.contains(&oc::First::Coordinator), "{:?}", r.firsts);
    let card = oc::words(&w, Them::Coach(c)).join(" | ");
    assert!(card.contains("this job would be new to you: you've never been a coordinator"), "{card}");
    assert!(card.contains("against the offensive coordinators at FBS programs"), "{card}");
    let said = knowing::knows(&w, Them::Coach(c), Topic::Character, None);
    assert!(said.iter().any(|k| k.words.starts_with("He has never been a coordinator")), "{said:?}");
    // Asked his weak spot, he owns up to what the job would be his first at.
    assert!(card.contains("you've never been a coordinator"), "{card}");
    // Asked about his football with no one named (the ear read Cain's
    // weakest-point line as football in two of seven replays): in an interview
    // his football is his coaching, never "he doesn't know".
    let football = knowing::knows(&w, Them::Coach(c), Topic::Football, None);
    let words = |v: &[Known]| v.iter().map(|k| k.words.clone()).collect::<Vec<_>>();
    assert_eq!(words(&football), words(&said), "{football:?}");
    // The typical man he reads himself against is the coordinators': his
    // room's teaching reads the room's coaches.
    let oc_men = oc::typical(&w, Role::OffensiveCoordinator, r.level, &[8, g as usize]);
    let room_men = oc::typical(&w, Role::PositionCoach(g), r.level, &[g as usize]);
    assert_eq!(oc_men[1], room_men[0]);
}

#[test]
fn on_a_reference_call_a_coach_talks_about_the_other_man_not_himself() {
    let mut w = seat("college");
    let all = coaches(&w);
    let (reference, about) = (all[0], all[1]);
    let mut s = Scene::new(Kind::Reference, w.today, "A reference call");
    s.a = about as u64;
    s.b = reference as u64;
    scene::add(&mut w, s);
    let him = Them::Coach(reference);
    assert!(knowing::knows(&w, him, Topic::Character, None).is_empty());
    assert_eq!(coaching::read_note(&w, reference, Topic::Character), None);
}
