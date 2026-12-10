//! People ask for your word (custom promises lane PW4, the spec's section
//! 8): a player who wants what a fact can give and doubts it asks in his
//! one-on-one, and your promise is a promise in your own words on that
//! fact. He asks once.

use super::legacy::seat;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::parts::asks::{self, Ask};
use crate::world::folk::parts::catalogue::{self, Fact};
use crate::world::folk::parts::{self, About, Ctx, Mark, When};
use crate::world::folk::talks::{self, PromiseKind, PromiseTo, Subject};
use crate::world::folk::{Team, scene};
use crate::world::{Stage, World};

/// A man on your roster with a position coach who isn't you: a fresh
/// sophomore, and nine coaches with jobs made college position coaches of
/// his group, the first his.
fn man_with_coach(w: &mut World) -> (usize, usize) {
    let Some(Team::College(j)) = Team::seat(w) else { panic!("a college seat") };
    let before = w.people.len();
    w.add_class_aged(19);
    let i = before;
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(j);
    q.college_seasons = 1;
    w.programs[j].roster.push(i);
    let g = Group::of(w.people[i].player.position);
    let me = w.career.as_ref().map(|k| k.coach);
    let men: Vec<usize> =
        (0..w.coaches.len()).filter(|&k| Some(k) != me && w.coaches[k].job.is_some()).take(9).collect();
    assert_eq!(men.len(), 9);
    for (n, &k) in men.iter().enumerate() {
        let job = w.coaches[k].job.as_mut().unwrap();
        job.role = Role::PositionCoach(g);
        job.employer = Employer::College(if n == 0 { j } else { (j + n) % w.programs.len() });
    }
    w.programs[j].position_coaches[g as usize] = Some(men[0]);
    (i, men[0])
}

/// Every college man in coach `k`'s job is new this season: the world's
/// odds of one staying a year are low.
fn all_new(w: &mut World, k: usize) {
    let role = w.coaches[k].job.unwrap().role;
    let season = w.dates.season;
    for c in w.coaches.iter_mut() {
        if let Some(j) = c.job.as_mut()
            && j.role == role
            && matches!(j.employer, Employer::College(_))
        {
            j.first = season;
        }
    }
}

#[test]
fn a_man_who_doubts_his_coach_stays_asks_your_word_once() {
    let mut w = seat("college");
    let (i, k) = man_with_coach(&mut w);
    let f = &mut w.people[i].family;
    f.own_wants.development = 1.0;
    f.own_wants.playing_time = 0.05;
    // The world's odds of a man in his job staying are high: he doesn't ask.
    assert!(asks::of(&w, i).is_none_or(|a| a.code() != 1) || catalogue::stay(&w, k) < 0.7);
    all_new(&mut w, k);
    assert_eq!(asks::of(&w, i), Some(Ask::CoachStays(k)));
    let id = w.people[i].player.id;
    // You've met: a first meeting asks nothing.
    w.folk.bonds.talked.insert(id, Default::default());
    let sid = talks::start_talk(&mut w, id, Subject::Team).unwrap();
    let s = scene::open(&mut w, sid).unwrap();
    let last = w.coaches[k].name.split_whitespace().last().unwrap().to_string();
    assert!(s.lines.iter().any(|l| l.text.contains(&last)), "{:?}", s.lines);
    let pick = s.picks.iter().find(|p| p.mv == "Promise").expect("a promise answer");
    let before = w.folk.promises.len();
    scene::answer(&mut w, sid, pick.code).unwrap();
    assert_eq!(w.folk.promises.len(), before + 1);
    let p = w.folk.promises.last().unwrap();
    assert_eq!((p.kind, p.to), (PromiseKind::Parts, PromiseTo::Player(id)));
    let part = &p.shape.as_deref().unwrap().parts[0];
    assert_eq!((part.fact, part.about, part.when), (Fact::CoachJob, About::Coach(k as u32), When::Through));
    // He asks once: now he holds your word, and he asked this year.
    assert!(asks::of(&w, i).is_none());
    assert!(w.folk.mine.asked_word.iter().any(|x| x.0 == id && x.1 == 1));
}

#[test]
fn your_word_that_nobody_else_comes_at_his_spot_is_a_signings_part() {
    let mut w = seat("college");
    let (i, _) = man_with_coach(&mut w);
    let id = w.people[i].player.id;
    let d = asks::draft(&w, i, Ask::NoSigning(1), "Nobody else at your spot.");
    let shape = parts::build(&w, &Ctx { to: PromiseTo::Player(id), family: false }, &d).unwrap();
    let part = &shape.parts[0];
    assert_eq!((part.fact, part.mark, part.when), (Fact::Signings, Mark::AtMost, When::Through));
    assert_eq!((part.arg, part.n), (w.people[i].player.position as u16, 1.0));
    assert!(part.day > w.today && !shape.lie);
}
