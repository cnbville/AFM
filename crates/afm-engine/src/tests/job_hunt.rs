//! The job hunt after a job ends (final college pass, high 12 to 14): the
//! place you parted with doesn't call, your old team's stories stay with it,
//! and every job your name was in for answers you.

use super::legacy::seat;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::Team;
use crate::world::folk::scene::Kind;
use crate::world::front_office::market;
use crate::world::staff::roads;
use crate::world::staff::{fill_now, hire, holder, leave, parted, take_job};
use crate::world::stories::TeamKey;
use crate::world::storylines::{self as sl, K, Part, Spot, Who};
use crate::world::yours::{From, Weight};

fn me(w: &World) -> usize {
    market::me(w).unwrap()
}

/// Your college seat, let known to want any head job.
fn college() -> (World, usize) {
    let mut w = seat("college");
    let c = me(&w);
    let Employer::College(p) = w.coaches[c].job.unwrap().employer else { panic!("a college seat") };
    w.career.as_mut().unwrap().market.interest.listening = true;
    (w, p)
}

/// Another FBS program with a head coach.
fn other(w: &World, p: usize) -> usize {
    (0..w.programs.len())
        .find(|&q| q != p && w.programs[q].division == Division::FBS && w.programs[q].head_coach.is_some())
        .unwrap()
}

/// Fired, resigned or passed over, for any job there and whatever you do
/// next, this cycle and the next; a move up or away parts nobody.
#[test]
fn the_place_you_parted_with_does_not_call() {
    for why in ["fired", "let go by the new staff", roads::RESIGNED, roads::DECLINED] {
        let (mut w, p) = college();
        let (c, e) = (me(&w), Employer::College(p));
        let oc = holder(&w, e, Role::OffensiveCoordinator).unwrap();
        leave(&mut w, c, why);
        leave(&mut w, oc, "left for another job");
        assert!(parted(&w, c, e), "{why}");
        for r in [Role::HeadCoach, Role::OffensiveCoordinator] {
            assert!(!market::candidate(&w, e, r), "{why}: {r:?}");
            let said = market::apply(&mut w, e, r).unwrap_err();
            assert!(said.contains("parted ways"), "{said}");
        }
        assert!(market::openings(&w).iter().all(|o| o.employer != e), "{why}: not on your market");
        // The search for the next man never offers it to you.
        fill_now(&mut w, e, Role::HeadCoach, 0.5);
        assert!(w.career.as_ref().unwrap().market.offers.is_empty() && holder(&w, e, Role::HeadCoach).is_some());
        // A new job doesn't make them call; two cycles do.
        let q = Employer::College(other(&w, p));
        let h = holder(&w, q, Role::HeadCoach).unwrap();
        leave(&mut w, h, "fired");
        hire(&mut w, c, q, Role::HeadCoach);
        assert!(parted(&w, c, e), "{why}: with a new job");
        w.coaches[c].history.iter_mut().for_each(|s| s.to -= 2);
        assert!(!parted(&w, c, e), "{why}: long ago");
    }
    // Moving on, and moving up in the building.
    let (mut w, p) = college();
    let (c, e) = (me(&w), Employer::College(p));
    let q = Employer::College(other(&w, p));
    let h = holder(&w, q, Role::HeadCoach).unwrap();
    leave(&mut w, h, "fired");
    take_job(&mut w, q, Role::HeadCoach);
    assert!(!parted(&w, c, e), "you left for a better job");
    assert!(parted(&w, h, q), "the same rule for him");
}

/// A story of a team with a player at its center, its head coach deciding.
fn tell(w: &mut World, kind: K, t: TeamKey, c: usize, n: u64) -> u32 {
    let s = Spot::new(kind, sl::subj(n, 7)).team(t).with(Who::Coach(c as u32), Part::Decider).public();
    sl::detect::tell(w, s).unwrap()
}

fn hot(w: &mut World, kind: K, t: TeamKey, c: usize) -> u32 {
    let s = sl::detect::coach_spot(w, kind, c, t).public();
    sl::detect::tell(w, s).unwrap()
}

/// Your old team's stories stay with its chair, those of the job end, and
/// what is about you comes along: out of work and in the next job.
#[test]
fn your_old_teams_stories_stay_behind() {
    for why in ["fired", roads::RESIGNED, "left for another job"] {
        let (mut w, p) = college();
        let c = me(&w);
        let t = TeamKey::College(p as u32);
        // The carousel watches your staff.
        let g = &w.programs[p];
        let now = [g.head_coach, g.oc, g.dc].map(|x| x.map_or(0, |x| x as u32 + 1));
        w.storylines.watch.heads.insert(sl::tcode(t), now);
        let battle = tell(&mut w, K::QbBattle, t, c, 1);
        let room = hot(&mut w, K::RoomRift, t, c);
        let farewell = hot(&mut w, K::CoachFarewell, t, c);
        for id in [battle, room, farewell] {
            assert!(w.storylines.get(id).unwrap().you.is_some(), "{why}: yours while you are there");
        }
        if why == "left for another job" {
            let q = Employer::College(other(&w, p));
            let h = holder(&w, q, Role::HeadCoach).unwrap();
            leave(&mut w, h, "fired");
            take_job(&mut w, q, Role::HeadCoach);
        } else {
            leave(&mut w, c, why);
        }
        let s = w.storylines.get(battle).unwrap();
        assert!(s.you.is_none() && s.phase.open(), "{why}: the battle goes on without you");
        let decider = s.cast.iter().find(|m| m.part == Part::Decider).unwrap().who;
        assert_ne!(decider, Who::Coach(c as u32), "{why}");
        let s = w.storylines.get(room).unwrap();
        assert!(!s.phase.open(), "{why}: your old room is no longer yours to lose");
        assert!(w.storylines.get(farewell).unwrap().you.is_some(), "{why}: a farewell is the man's");
        // The next man has the chair and the call.
        if w.programs[p].head_coach.is_none() {
            fill_now(&mut w, Employer::College(p), Role::HeadCoach, 0.5);
        }
        let now = w.programs[p].head_coach.unwrap();
        let s = w.storylines.get(battle).unwrap();
        assert!(s.cast.iter().any(|m| m.who == Who::Coach(now as u32) && m.part == Part::Decider), "{why}");
        assert_eq!(s.cast.iter().filter(|m| m.part == Part::Decider).count(), 1);
        let open: Vec<_> = w
            .folk
            .scenes
            .iter()
            .filter(|x| x.kind == Kind::Story && !x.done && x.a == battle as u64)
            .map(|x| (&x.title, x.team, x.date, x.stops))
            .collect();
        assert!(open.is_empty(), "{why}: {open:?}, {:?}", w.storylines.get(battle).map(|s| (s.you, s.phase)));
    }
}

/// The news of an answer from employer `e`.
fn answer(w: &World, e: Employer) -> Option<crate::world::yours::News> {
    let key = "job:answer:";
    let team = Some(Team::from_employer(e));
    w.career.as_ref().unwrap().yours.news.iter().find(|n| n.key.starts_with(key) && n.team == team).cloned()
}

/// A search that takes another man writes to you the next morning, once,
/// with who and why; the interview you hadn't held is off.
#[test]
fn a_job_that_goes_to_someone_else_answers_you() {
    for out in [false, true] {
        let (mut w, p) = college();
        let q = other(&w, p);
        let e = Employer::College(q);
        let old = w.programs[q].head_coach.unwrap();
        let oc = w.programs[q].oc.unwrap();
        leave(&mut w, old, "retired");
        let y = me(&w);
        if out {
            leave(&mut w, y, "fired");
        }
        market::apply(&mut w, e, Role::HeadCoach).unwrap();
        let open = |w: &World| w.folk.scenes.iter().filter(|s| s.kind == Kind::JobInterview && !s.done).count();
        assert_eq!(open(&w), 1);
        let d = w.today;
        market::morning(&mut w, d);
        assert!(answer(&w, e).is_none() && w.career.as_ref().unwrap().market.applied.len() == 1, "still looking");
        leave(&mut w, oc, "promoted");
        hire(&mut w, oc, e, Role::HeadCoach);
        market::morning(&mut w, d);
        let n = answer(&w, e).expect("an answer");
        assert_eq!(n.weight, Weight::Letter);
        let l = n.letter.as_ref().unwrap();
        assert_eq!(l.from, From::Boss);
        let body = l.body.join(" ");
        assert!(body.contains(&w.coaches[oc].name) && body.contains("offensive coordinator"), "{body}");
        assert!(body.contains("in this building every day"), "{body}");
        assert!(body.contains("calls off the interview"), "{body}");
        assert_eq!(open(&w), 0);
        let k = w.career.as_ref().unwrap();
        assert!(k.market.applied.is_empty() && k.market.log.iter().any(|x| x.1.contains("job you wanted")));
        let told = k.yours.news.len();
        market::morning(&mut w, d.add(1));
        assert_eq!(w.career.as_ref().unwrap().yours.news.len(), told, "told once");
    }
}

/// An assistant's job answers in its head coach's name, one from long ago
/// not at all, and a job you take ends every other search of yours.
#[test]
fn assistants_jobs_answer_and_a_new_job_ends_the_rest() {
    let (mut w, p) = college();
    let q = other(&w, p);
    let e = Employer::College(q);
    let today = w.today;
    let applied = |w: &mut World, d| w.career.as_mut().unwrap().market.applied.push((e, Role::DefensiveCoordinator, d));
    applied(&mut w, today.add(-90));
    market::morning(&mut w, today);
    assert!(answer(&w, e).is_none() && w.career.as_ref().unwrap().market.applied.is_empty());
    applied(&mut w, today.add(-9));
    market::morning(&mut w, today);
    let n = answer(&w, e).expect("an answer");
    assert_eq!(n.letter.unwrap().from, From::Head);

    let x = (0..w.programs.len())
        .find(|&x| x != p && x != q && w.programs[x].division == Division::FBS && w.programs[x].head_coach.is_some())
        .unwrap();
    for j in [q, x] {
        let h = w.programs[j].head_coach.unwrap();
        leave(&mut w, h, "retired");
    }
    market::apply(&mut w, Employer::College(x), Role::HeadCoach).unwrap();
    take_job(&mut w, e, Role::HeadCoach);
    assert!(w.career.as_ref().unwrap().market.applied.is_empty());
    let s = w.folk.scenes.iter().find(|s| s.kind == Kind::JobInterview).unwrap();
    assert!(s.done && s.outcome.iter().any(|o| o.contains("another job")), "{:?}", s.outcome);
}
