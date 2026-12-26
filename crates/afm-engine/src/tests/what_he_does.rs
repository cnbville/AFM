//! What he'll do for you (talk direction lane TD7, items 16 and 17 of
//! `docs/design/talk-direction.md`): your own people say yes to their head
//! coach, with a reason when they don't; how well they do it is their
//! makeup and their trust in you; anyone else is weighed from who he is,
//! the power between you and what you put up, a coach at another school
//! too.

use super::legacy::seat;
use crate::player::{PlayingTime, Trait};
use crate::world::folk::Team;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::asks::{self, Asks, Effort};
use crate::world::folk::persona::makeup;
use crate::world::folk::persona::terms::{Give, Request};
use crate::world::folk::persona::wants::{Acting, Kind, Willing};
use crate::world::{Stage, World};

/// Your college program with one ordinary sophomore backup on it, who
/// trusts you as little as a stranger would.
fn one_man() -> (World, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    w.add_class_aged(17);
    let year = w.year;
    let you = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    let i =
        (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.age == 19).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.trust = 0.4;
    q.trust_in = you;
    q.mood = 0.0;
    for t in Trait::ALL {
        q.player.personality.traits.set(t, 10.0);
    }
    q.player.personality.work_ethic = 10.0;
    w.programs[p].roster.push(i);
    (w, i)
}

fn lead_the_room() -> Request {
    Request::Other("lead the linebacker room in the weight room".into())
}

#[test]
fn your_player_says_yes_to_his_head_coach() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    assert!(asks::own(&w, him));
    // Before, his trust was the base: at a stranger's 0.4 he wanted
    // something for it.
    assert_eq!(Asks.willing(&w, him, &lead_the_room()), Willing::Yes);
    assert_eq!(Asks.willing(&w, him, &Request::Class), Willing::Yes);
    // On his way out: in the portal, or leaning to it past the whisper.
    w.people[i].cal.lean = asks::OUT_LEAN;
    assert_ne!(Asks.willing(&w, him, &lead_the_room()), Willing::Yes);
    w.people[i].cal.lean = 0.0;
    assert_eq!(Asks.willing(&w, him, &lead_the_room()), Willing::Yes);
    // The bond broken.
    w.people[i].trust = 0.15;
    assert_ne!(Asks.willing(&w, him, &lead_the_room()), Willing::Yes);
}

#[test]
fn an_ask_against_his_own_interest_is_weighed_as_for_anyone() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    w.people[i].last_role = Some(PlayingTime::Starter);
    w.people[i].player.personality.traits.set(Trait::Ego, 18.0);
    // A proud starter asked to change positions, at a stranger's trust.
    assert_ne!(Asks.willing(&w, him, &Request::Position(0)), Willing::Yes);
    assert_ne!(Asks.willing(&w, him, &Request::PayCut), Willing::Yes);
    // The same man asked to go to class says yes.
    assert_eq!(Asks.willing(&w, him, &Request::Class), Willing::Yes);
}

#[test]
fn how_well_he_does_it_is_the_man() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    // A leader the room follows, who trusts you and works: he makes it
    // happen, and the room comes with him.
    w.people[i].trust = 0.8;
    w.people[i].player.personality.traits.set(Trait::Leadership, 18.0);
    w.people[i].player.personality.traits.set(Trait::Professionalism, 15.0);
    w.people[i].player.personality.work_ethic = 17.0;
    w.folk.rules.council.push(id);
    assert_eq!(asks::effort(&w, him, &lead_the_room()), Effort::Owns);
    assert!(asks::yes_words(&w, him, &lead_the_room()).contains("bring the others"));
    // A wary man who doesn't love the work says yes and goes through the
    // motions.
    w.folk.rules.council.retain(|x| *x != id);
    w.people[i].trust = 0.3;
    w.people[i].player.personality.traits.set(Trait::Leadership, 6.0);
    w.people[i].player.personality.traits.set(Trait::Professionalism, 6.0);
    w.people[i].player.personality.work_ethic = 5.0;
    assert_eq!(Asks.willing(&w, him, &lead_the_room()), Willing::Yes);
    assert_eq!(asks::effort(&w, him, &lead_the_room()), Effort::Motions);
    let ran = Asks.run(&mut w, him, &lead_the_room());
    assert!(ran.done.iter().any(|l| l.contains("motions")), "{:?}", ran.done);
}

#[test]
fn more_work_on_his_own_moves_his_hours_in_an_open_career() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    let ask = Request::OwnWork("watch an hour of film every night".into());
    assert_eq!(Asks.willing(&w, him, &ask), Willing::Yes);
    // His word is kept and his sessions counted, in any career
    // (`training::word`).
    let ran = Asks.run(&mut w, him, &ask);
    assert!(w.training.urged.is_empty() && ran.done[0].contains("He gave you his word"), "{:?}", ran.done);
    // In an open one the film he really watches is hours of his own.
    w.career.as_mut().unwrap().open_development = true;
    let hours = |w: &World| crate::training::seat::hours_of(w, i).unwrap().hours();
    let before = hours(&w);
    let monday = w.today;
    w.training.words[0].weeks.push(crate::training::word::Week { monday, done: 0, due: 3 });
    assert_eq!(hours(&w), before);
    w.training.words[0].weeks[0].done = 3;
    assert!(hours(&w) > before);
    let sizes = [Effort::Owns, Effort::Does, Effort::Motions].map(|how| asks::own_work(true, how));
    assert!(sizes[0] > sizes[1] && sizes[1] > sizes[2] && sizes[2] > 0.0);
    assert!(asks::own_work(false, Effort::Owns) < 0.0);
}

#[test]
fn your_staff_say_yes_unless_they_are_leaving() {
    let (mut w, _) = one_man();
    let team = Team::seat(&w).unwrap();
    let c = (0..w.coaches.len())
        .find(|&c| {
            w.coaches[c].job.is_some_and(|j| Team::from_employer(j.employer) == team)
                && Some(c) != w.career.as_ref().map(|x| x.coach)
        })
        .expect("a coach on your staff");
    let him = Them::Coach(c);
    assert_eq!(makeup::kind(&w, him), Kind::Staff);
    let ask = Request::Other("get the tight ends in the film room every morning".into());
    assert_eq!(Asks.willing(&w, him, &ask), Willing::Yes);
    // He has said yes to another school.
    let job = w.coaches[c].job.unwrap();
    w.ground.staff.courted.push(crate::world::ground::staff::Courted {
        man: c as u32,
        employer: job.employer,
        role: job.role,
        prestige: 0.0,
        pay: 0.0,
        why: String::new(),
        made: w.today,
        until: w.today,
        pull: 0.0,
        counter: None,
        state: 2,
        line: String::new(),
    });
    assert_ne!(Asks.willing(&w, him, &ask), Willing::Yes);
}

#[test]
fn a_coach_elsewhere_is_weighed_from_the_man() {
    let (mut w, _) = one_man();
    let team = Team::seat(&w).unwrap();
    let c = (0..w.coaches.len())
        .find(|&c| {
            w.coaches[c].job.is_some_and(|j| {
                let t = Team::from_employer(j.employer);
                t != team && matches!(t, Team::College(_))
            })
        })
        .expect("a college coach elsewhere");
    let him = Them::Coach(c);
    assert_eq!(makeup::kind(&w, him), Kind::OtherCoach);
    let kid = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let flip = Request::Recruit(w.people[kid].player.id);
    // A driven man with no loyalty to his school: for the job, he's coming
    // with the kid; for nothing, he'd want something for it.
    w.coaches[c].personality.ambition = 20.0;
    w.coaches[c].personality.loyalty = 1.0;
    assert_eq!(Asks.willing_given(&w, him, &flip, asks::PUT_UP), Willing::Yes);
    match Asks.willing(&w, him, &flip) {
        Willing::If(c) => assert!(matches!(c.gives[..], [Give::StaffJob(_)]), "{c:?}"),
        x => assert_ne!(x, Willing::No),
    }
    // A loyal one won't work his own school's kid, even for the job.
    w.coaches[c].personality.ambition = 3.0;
    w.coaches[c].personality.loyalty = 19.0;
    assert_eq!(Asks.willing_given(&w, him, &flip, asks::PUT_UP), Willing::No);
    // What he'd want is the job: already in the line, it covers his price.
    assert!(asks::covered(&Give::StaffJob(None), &[Give::Money(1.5e6), Give::Years(3)]));
}
