//! Lane 18, finding and hiring coaches: how fast a coach grows by his job
//! (C59, C61), what a promotion is worth to him (C29, C44), how wide a read
//! is for the evidence behind it (C40, C41), the junior posts as real
//! coaches (C36), and an honest read from someone who knows him (C43): one
//! a person, counted once, in his own words.

use super::legacy::seat;
use crate::rng::Rng;
use crate::world::coach::{CoachTier, Employer, Group, Job, Junior, Post, Role, generate_coach};
use crate::world::ethnicity::Ethnicity;
use crate::world::folk::coach_look::{self, width};
use crate::world::folk::hiring::promotion_worth;
use crate::world::folk::persona::office::refs;
use crate::world::folk::talks;
use crate::world::ten::Attr;

fn coach(up: Group, role: Option<Role>) -> crate::world::coach::Coach {
    let mut rng = Rng::new(7);
    let mut c = generate_coach(0, "Test Coach".into(), Ethnicity::White, CoachTier::Fbs, 34, &mut rng);
    c.came_up = up;
    c.job = role.map(|r| Job { employer: Employer::College(0), role: r, since: 2020, first: 2021 });
    c
}

fn pace(c: &crate::world::coach::Coach, a: Attr) -> f64 {
    c.pace()[a as usize]
}

#[test]
fn a_position_coach_learns_to_teach_and_recruit() {
    let c = coach(Group::DL, Some(Role::PositionCoach(Group::DL)));
    assert_eq!(pace(&c, Attr::Development), 1.0);
    assert_eq!(pace(&c, Attr::Relationships), 1.0, "a college staff recruits");
    // What he doesn't do yet comes at half pace or slower.
    assert_eq!(pace(&c, Attr::Scheme), 0.5);
    assert!(pace(&c, Attr::GameManagement) < 0.5);
    // He knows his own room best.
    for g in Group::ALL.into_iter().filter(|g| *g != Group::DL) {
        assert!(c.teaching(Group::DL) > c.teaching(g), "{g:?}");
    }
}

#[test]
fn a_coordinator_learns_what_he_runs_and_a_head_coach_the_game() {
    let dc = coach(Group::DB, Some(Role::DefensiveCoordinator));
    for a in [Attr::Scheme, Attr::Preparation, Attr::Adjustments] {
        assert_eq!(pace(&dc, a), 1.0, "{a:?}");
    }
    let hc = coach(Group::QB, Some(Role::HeadCoach));
    for a in [Attr::GameManagement, Attr::Leadership, Attr::Discipline, Attr::Negotiation] {
        assert_eq!(pace(&hc, a), 1.0, "{a:?}");
        assert!(pace(&dc, a) < 1.0, "{a:?} is the head coach's work");
    }
}

#[test]
fn an_analyst_grows_his_scheme_at_full_pace() {
    let mut c = coach(Group::OL, None);
    c.junior = Some(Junior {
        employer: Employer::College(0),
        post: Post::Analyst,
        group: Group::OL,
        since: 2025,
        until: None,
    });
    assert_eq!(pace(&c, Attr::Scheme), 1.0);
    assert_eq!(pace(&c, Attr::Development), 1.0);
}

#[test]
fn a_promotion_is_worth_more_to_the_young_and_the_ambitious() {
    assert!((promotion_worth(10.0, 50) - 0.5 * (2.0 - 5.0 / 15.0)).abs() < 1e-9);
    assert_eq!(promotion_worth(10.0, 40), 1.0);
    assert_eq!(promotion_worth(10.0, 62), 0.5);
    assert!(promotion_worth(20.0, 62) > promotion_worth(1.0, 62));
    assert!((promotion_worth(1.0, 62) - 0.23).abs() < 1e-9);
    assert!((promotion_worth(20.0, 62) - 0.8).abs() < 1e-9);
}

#[test]
fn a_strangers_read_is_the_whole_scale_and_ten_hours_make_it_two_wide() {
    assert_eq!(width(0.0), 20.0);
    assert!((width(10.0) - 2.0).abs() < 1e-9);
    assert!(width(3.0) < width(1.0));
}

/// The people who could give you an honest read of a coach (C43): label,
/// who, and your tie.
type Sources = Vec<(String, coach_look::Source, f32)>;

/// A college seat's coaches, each with the people who could give you an
/// honest read of him (C43), first the ones with the most.
fn with_sources(w: &crate::world::World) -> Vec<(usize, Sources)> {
    let you = w.career.as_ref().map(|k| k.coach);
    let mut v: Vec<_> = (0..w.coaches.len())
        .filter(|&c| Some(c) != you)
        .map(|c| (c, coach_look::sources(w, c)))
        .filter(|x| !x.1.is_empty())
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    v
}

#[test]
fn everyone_you_could_ask_about_a_coach_can_read_him() {
    // The button is there only for people who know him: each of them reads
    // him as a reference does, so asking never comes back empty.
    let w = seat("college");
    let all = with_sources(&w);
    assert!(all.len() > 50, "{}", all.len());
    for (c, list) in &all {
        for (label, src, _) in list {
            let him = refs::them(&w, *src);
            assert!(refs::agenda(&w, him, *c).is_some(), "{label} can't read coach {c}");
        }
    }
}

#[test]
fn a_person_gives_one_honest_read_and_counts_once() {
    let mut w = seat("college");
    let all = with_sources(&w);
    let (c, list) = all[0].clone();
    let (label, src, _) = list[0].clone();
    let owed = w.folk.network.ledger.len();
    let hours = talks::hours_left(&w);
    let text = coach_look::ask_for_read(&mut w, c, src).unwrap();
    assert!(text.starts_with(&format!("{label}: ")), "{text}");
    assert_eq!(w.folk.network.ledger.len(), owed + 1, "you owe him one");
    let a = coach_look::invested(&w, c).unwrap().asked.last().unwrap().clone();
    assert_eq!(a.src, src.code());
    assert!(!a.words.is_empty() && !a.words.contains(['{', '}', '[', ']']), "{}", a.words);
    assert_eq!(coach_look::asked_on(&w, c, src, &label), Some(w.today));
    // Asked again, he has nothing new: no hours, no favour, no second read.
    let widths: Vec<u8> = (0..coach_look::FACETS.len())
        .map(|f| {
            let r = coach_look::read(&w, c, f);
            r.1 - r.0
        })
        .collect();
    let again = coach_look::ask_for_read(&mut w, c, src);
    assert!(again.is_err(), "{again:?}");
    assert_eq!(w.folk.network.ledger.len(), owed + 1);
    assert_eq!(talks::hours_left(&w), hours - 0.5);
    assert_eq!(coach_look::invested(&w, c).unwrap().asked.len(), 1);
    // A save from before one read a person held the same man twice: one
    // read without its source is still his, and twice is still one.
    let mut old = a.clone();
    old.src = String::new();
    let look = coach_look::look_mut(&mut w, c);
    look.asked.clear();
    look.asked.push(old.clone());
    let once: Vec<u8> = (0..coach_look::FACETS.len())
        .map(|f| {
            let r = coach_look::read(&w, c, f);
            r.1 - r.0
        })
        .collect();
    coach_look::look_mut(&mut w, c).asked.push(old);
    let twice: Vec<u8> = (0..coach_look::FACETS.len())
        .map(|f| {
            let r = coach_look::read(&w, c, f);
            r.1 - r.0
        })
        .collect();
    assert_eq!(once, twice, "the same man twice is one read");
    assert_eq!(once, widths, "a read without its source is still his");
    // The old read without its source still finds him by his label.
    assert_eq!(coach_look::asked_on(&w, c, src, &label), Some(w.today));
}

#[test]
fn people_who_know_a_coach_tell_you_what_they_saw_of_him() {
    // Their words come from their own read of each side of the man, so
    // across coaches and people they differ: no one stock line.
    let mut w = seat("college");
    let all = with_sources(&w);
    let mut said: Vec<String> = Vec::new();
    for (c, list) in all.into_iter().take(40) {
        for (_, src, _) in list {
            let him = refs::them(&w, src);
            if let Some(x) = refs::honest_words(&mut w, him, c) {
                assert!(!x.contains(['{', '}']), "{x}");
                said.push(x);
            }
        }
    }
    let n = said.len();
    said.sort();
    said.dedup();
    assert!(n >= 40, "{n}");
    assert!(said.len() * 10 >= n * 8, "{} different of {n}: {:?}", said.len(), &said[..said.len().min(8)]);
    // Most name a side of the man.
    let sides = [
        "judging players",
        "connecting with players",
        "getting deals done",
        "making players better",
        "play hard",
        "scheme",
        "preparing a team",
        "adjusting when",
        "managing a game",
        "keeping a room in line",
        "knowing what he wants",
        "how he is with players",
        "getting a deal done",
        "making his players better",
        "ready for the next opponent",
        "changing with the game",
        "running a game",
        "discipline",
    ];
    let named = said.iter().filter(|x| sides.iter().any(|s| x.contains(s))).count();
    assert!(named * 3 >= said.len(), "{named} of {}", said.len());
}
