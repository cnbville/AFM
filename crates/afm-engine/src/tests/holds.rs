//! What your own people hold and what you're waiting on, for the screens
//! (`folk::holds`, `world::waiting_on`).

use super::legacy::seat;
use crate::world::coach::Role;
use crate::world::folk::hiring::Terms;
use crate::world::folk::holds;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::memory::{Owed, Treated, Treatment};
use crate::world::folk::persona::talk::leverage;
use crate::world::folk::persona::terms::Offer;
use crate::world::folk::talks::PromiseTo;
use crate::world::folk::{self, Team};
use crate::world::waiting_on::{self, Source};

/// Your words never carry his side's: nobody on your screen is told "you"
/// for a man across the desk, and no size or hand slips out.
fn plain(s: &holds::Stand) {
    for t in s.good.iter().chain(&s.bad).chain(&s.facts).chain([&s.hand]) {
        assert!(t.chars().next().is_some_and(|c| c.is_uppercase() || c.is_ascii_digit()), "{t}");
        for odd in ["you is", "you has", "he are", "he have", "him are", "him have", "you needs"] {
            assert!(!t.contains(odd), "{t}");
        }
    }
}

#[test]
fn a_coach_a_player_and_your_job_show_the_read_your_talks_run_on() {
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let staff: Vec<usize> = (0..w.coaches.len())
        .filter(|&c| w.coaches[c].job.is_some_and(|j| Team::from_employer(j.employer) == team))
        .collect();
    let me = w.career.as_ref().unwrap().coach;
    let mut seen = 0;
    for &c in staff.iter().filter(|&&c| c != me) {
        let Some(s) = holds::coach(&w, c) else { continue };
        let l = leverage::read(&w, None, Them::Coach(c)).unwrap();
        assert_eq!(s.good.len(), l.factors.iter().filter(|f| f.by > 0.0).count());
        assert_eq!(s.bad.len(), l.factors.iter().filter(|f| f.by < 0.0).count());
        plain(&s);
        seen += 1;
    }
    assert!(seen > 0, "your coordinators have a read");
    // You have none on your own page as a coach on your staff.
    assert!(holds::coach(&w, me).is_none());
    let you = holds::you(&w).expect("your boss has a read of you");
    plain(&you);
    for &i in team.roster(&w).iter().take(40) {
        plain(&holds::player(&w, w.people[i].player.id).expect("a man on your roster"));
    }
    // Another team's man is his own staff's to read.
    let theirs = w.programs.iter().position(|p| p.id != w.programs[0].id && !p.roster.is_empty()).unwrap();
    let theirs = w.programs[theirs].roster.iter().copied().find(|i| !team.roster(&w).contains(i)).unwrap();
    assert!(holds::player(&w, w.people[theirs].player.id).is_none());
}

#[test]
fn what_he_remembers_is_the_last_of_each_kind() {
    let mut w = seat("college");
    let id = w.people[Team::seat(&w).unwrap().roster(&w)[0]].player.id;
    let him = Them::Player(id);
    let today = w.today;
    let t = &mut w.folk.live.persona.treated;
    for (how, ago) in [(Treated::Hot, 500), (Treated::Dodged, 40), (Treated::Dodged, 3), (Treated::Apologised, 2)] {
        t.push(Treatment { who: him, how, day: today.add(-ago) });
    }
    let marks = holds::between(&w, him);
    let dated: Vec<_> = marks.iter().filter(|m| m.date.is_some()).collect();
    assert_eq!(dated.len(), 2, "one a kind, none older than a year: {marks:?}");
    assert_eq!((dated[0].good, dated[1].good), (Some(true), Some(false)));
    assert_eq!(dated[1].date, Some(today.add(-3)));
    assert!(holds::promised(&w, PromiseTo::Player(id)).is_empty());
}

#[test]
fn an_offer_out_waits_on_your_list_until_it_is_answered() {
    let mut w = seat("college");
    let quiet = waiting_on::open(&w).len();
    let me = w.career.as_ref().unwrap().coach;
    let c = (0..w.coaches.len()).find(|&c| c != me && w.coaches[c].job.is_none()).expect("a coach out of work");
    let today = w.today;
    let talk = folk::hiring::Talk {
        coach: c,
        role: folk::staffing::role_code(Role::OffensiveCoordinator),
        opened: today,
        thinking: Some((today.add(3), Terms::default())),
        ..Default::default()
    };
    w.folk.hiring.talks.push(talk);
    let id = w.people[Team::seat(&w).unwrap().roster(&w)[0]].player.id;
    w.folk.live.persona.owed.push(Owed {
        with: Them::Player(id),
        made: today,
        by: today.add(1),
        offer: Offer::default(),
        next: None,
        warned: false,
    });
    let open = waiting_on::open(&w);
    assert_eq!(open.len(), quiet + 2);
    let at = |s: Source| open.iter().position(|x| x.source == s).unwrap();
    let (owed, coach) = (at(Source::Owed(Them::Player(id))), at(Source::Coach(c)));
    assert!(owed < coach, "the soonest answer first");
    assert!(open[coach].who.contains(&w.coaches[c].name) && open[coach].what.contains("offensive coordinator"));
    assert_eq!(open[coach].by.map(|m| m.date), Some(today.add(3)));
    w.folk.hiring.talks.last_mut().unwrap().thinking = None;
    assert!(waiting_on::open(&w).iter().all(|x| x.source != Source::Coach(c)), "his answer closes it");
}
