//! Changing jobs and your scouting (`world/scouting/handover.rs`): the old
//! club's draft board, tiers, do-not-draft list, lists, staff looks and May
//! review stay there; your pools, your own looks and your look-backs come
//! with you. A promotion keeps it all, and a save already past a move lets
//! go of what was the old job's.

use super::draft_board::{club, order};
use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::folk::Team;
use crate::world::pro::scouts::HC;
use crate::world::scouting::board::SeatBoard;
use crate::world::scouting::dept::{Assignment, Look, Target};
use crate::world::scouting::lookback::Graded;
use crate::world::scouting::own::{Call, Meeting, Review, Service, Trip, TripKind};
use crate::world::scouting::pitch::Pitch;
use crate::world::scouting::predraft::{LIST_VISIT, set_list};
use crate::world::scouting::{Kind, SeatLook, board, handover, live, lookback, pools, readers};
use crate::world::{recruiting, staff};

fn me(w: &World) -> u32 {
    readers::COACH + readers::you(w).unwrap() as u32
}

fn another(w: &World, not: usize) -> usize {
    (0..w.clubs.len()).find(|&t| t != not && crate::world::franchise::active_in(w, t, w.year)).unwrap()
}

fn looks(w: &World, id: u32) -> Vec<(u32, Kind)> {
    w.scouting.dept.looks.get(&id).map_or(Vec::new(), |v| v.iter().map(|l| (l.who, l.kind)).collect())
}

fn graded(id: u32, year: i32, lead: u32) -> Graded {
    serde_json::from_value(serde_json::json!({
        "year": year, "id": id, "name": "A man", "pos": "WR", "ours": 1, "lead": lead, "numbers": 3, "outcome": 1,
        "size": 300, "looks": 5,
    }))
    .unwrap()
}

/// Your club's scouting as a spring leaves it, on `d`: returns four men of
/// the class and your pool.
fn fill(w: &mut World, d: Date) -> ([u32; 4], u32) {
    let b = order(w);
    let ids = [b[0], b[1], b[2], b[3]];
    let you = me(w);
    board::place(w, ids[3], Some(0)).unwrap();
    w.scouting.board.tiers.push((ids[1], 2));
    w.scouting.board.dnd.push((ids[2], "Not here".into()));
    w.scouting.board.pfa.push((ids[1], 10_000, 0));
    set_list(w, ids[0], LIST_VISIT, true);
    let pool = pools::make(w, "Mine", None).unwrap();
    pools::put(w, Some(pool), &ids[..2]).unwrap();
    let look = |who, kind| SeatLook { who, kind, date: d };
    let s = &mut w.scouting;
    // Him: your film, your doctors' exam, your workout as head coach.
    s.dept.looks.insert(
        ids[0],
        vec![look(you, Kind::Film), look(readers::MEDICAL, Kind::Medical), look(HC as u32, Kind::Workout)],
    );
    s.dept.looks.insert(ids[1], vec![look(readers::SECURITY, Kind::Background)]);
    s.dept.assignments.push(Assignment { who: 0, target: Target::Player(ids[0]), since: d, look: Look::default() });
    s.dept.asks.push((ids[0], Kind::Film, d));
    s.own.meetings.push(Meeting { date: d, kind: "February".into(), items: Vec::new() });
    s.own.service = Service::Blesto;
    s.own.trips = vec![
        Trip { date: d, id: ids[0], kind: TripKind::Game, done: true, seen: false, sent: None },
        Trip { date: d.add(9), id: ids[1], kind: TripKind::Game, done: false, seen: false, sent: None },
    ];
    s.records.drafts = vec![graded(ids[0], d.year() - 1, 0), graded(ids[1], d.year() - 1, you)];
    (ids, pool)
}

#[test]
fn a_new_club_has_its_own_board_and_yours_stays_behind() {
    let mut w = club();
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    assert_eq!(w.scouting.of, Some(Team::Nfl(t)), "the scouting is your club's from the first day");
    let d = w.today.add(-20);
    let (ids, pool) = fill(&mut w, d);
    // This small world's clubs have no scouts until they are hired.
    let year = w.year;
    crate::world::pro::scouts::staff(&mut w, false, year);
    // The May review is open, with a man signed for the 1st of June.
    let man = w.clubs[t].scouts[0].clone();
    let market = w.scouting.market.len();
    w.scouting.own.review =
        Some(Review { year: w.year, due: w.today.add(30), calls: vec![(0, Call::LetGo)], hires: vec![(0, man)] });
    let scouts: Vec<String> = w.clubs[t].scouts.iter().map(|s| s.name.clone()).collect();
    let held = w.clubs[t].scouts[0].held;

    let new = another(&w, t);
    staff::take_job(&mut w, Employer::Nfl(new), Role::HeadCoach);

    let s = &w.scouting;
    assert_eq!(s.of, Some(Team::Nfl(new)));
    let b = &s.board;
    assert!(b.moved.is_empty() && b.tiers.is_empty() && b.dnd.is_empty() && b.pfa.is_empty(), "a fresh board");
    assert_eq!(order(&w), board::staff_order(&board::seat_grades(&w)), "the new club's staff ranks it");
    assert!(s.predraft.lists.is_empty() && s.dept.assignments.is_empty() && s.dept.asks.is_empty());
    assert!(s.own.meetings.is_empty() && s.own.service == Service::Unset);
    assert!(s.own.review.is_none(), "the review is the old club's");
    assert_eq!(s.market.len(), market + 1, "the man you had signed is free again");
    assert_eq!(w.clubs[t].scouts.iter().map(|s| s.name.clone()).collect::<Vec<_>>(), scouts, "its scouts stay on");
    assert!(w.clubs[t].scouts[0].held > held, "with the record they made with you");
    // The old staff's looks are theirs; yours come with you, the head
    // coach's workout too.
    assert_eq!(
        looks(&w, ids[0]).into_iter().filter(|l| l.1 != Kind::ProFilm).collect::<Vec<_>>(),
        [(me(&w), Kind::Film), (me(&w), Kind::Workout)]
    );
    assert!(looks(&w, ids[1]).iter().all(|l| l.0 != readers::SECURITY));
    assert_eq!(s.own.trips.len(), 1, "the day you were there stays, the one planned is off");
    assert_eq!(s.pools.get(pool).unwrap().men.len(), 2, "your pools come with you");
    // Your look-backs too, without the old staff's credit.
    let (a, b) = (&s.records.drafts[0], &s.records.drafts[1]);
    assert_eq!((a.lead, a.numbers), (None, None));
    assert_eq!(b.lead, Some(me(&w)));
    assert_eq!(lookback::record_of(&s.records, 0), (0, 0, 0), "the new club's scouts start without it");
}

#[test]
fn a_promotion_keeps_the_board_and_losing_the_job_leaves_it() {
    let mut w = club();
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let you = readers::you(&w).unwrap();
    let d = w.today.add(-20);
    let (ids, pool) = fill(&mut w, d);
    let kept = serde_json::to_string(&w.scouting.board).unwrap();
    staff::leave(&mut w, you, "promoted");
    staff::hire(&mut w, you, Employer::Nfl(t), Role::HeadCoach);
    assert_eq!(serde_json::to_string(&w.scouting.board).unwrap(), kept, "the same club, the same board");
    assert_eq!(w.scouting.predraft.lists.len(), 1);
    assert!(looks(&w, ids[1]).contains(&(readers::SECURITY, Kind::Background)));

    staff::leave(&mut w, you, "fired");
    assert_eq!(w.scouting.of, None);
    assert!(w.scouting.board.tiers.is_empty() && w.scouting.board.dnd.is_empty());
    assert!(w.scouting.predraft.lists.is_empty());
    assert!(looks(&w, ids[0]).contains(&(me(&w), Kind::Film)));
    assert_eq!(w.scouting.pools.get(pool).unwrap().men.len(), 2);
    // Back at the same club later: its new regime's board, not your old one.
    staff::hire(&mut w, you, Employer::Nfl(t), Role::HeadCoach);
    assert!(w.scouting.board.dnd.is_empty() && w.scouting.of == Some(Team::Nfl(t)));
}

#[test]
fn an_old_save_past_a_move_lets_go_of_the_old_jobs_scouting() {
    let mut w = club();
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    // Still at the first job: nothing to let go of.
    let d = w.today.add(-20);
    let (ids, _) = fill(&mut w, d);
    let board = serde_json::to_string(&w.scouting.board).unwrap();
    w.scouting.of = None;
    handover::after_load(&mut w);
    assert_eq!(w.scouting.of, Some(Team::Nfl(t)));
    assert_eq!(serde_json::to_string(&w.scouting.board).unwrap(), board);
    assert_eq!(w.scouting.dept.assignments.len(), 1);

    // As a save from before the handover kept it: the old club's work and
    // some of the new club's, at the new club.
    let new = another(&w, t);
    let old = w.scouting.clone();
    staff::take_job(&mut w, Employer::Nfl(new), Role::HeadCoach);
    let pro = std::mem::take(&mut w.scouting.pro);
    w.scouting = old;
    w.scouting.pro = pro;
    w.scouting.of = None;
    let now = w.today;
    w.scouting.dept.looks.insert(ids[3], vec![SeatLook { who: readers::MEDICAL, kind: Kind::Medical, date: now }]);
    w.scouting.dept.asks.push((ids[3], Kind::Film, now));
    handover::after_load(&mut w);
    let s = &w.scouting;
    assert_eq!(s.of, Some(Team::Nfl(new)));
    assert_eq!(looks(&w, ids[0]), [(me(&w), Kind::Film), (me(&w), Kind::Workout)], "the old doctors' exam goes");
    assert_eq!(looks(&w, ids[3]), [(readers::MEDICAL, Kind::Medical)], "the new club's stays");
    assert!(s.dept.assignments.is_empty() && s.own.meetings.is_empty());
    assert_eq!(s.dept.asks, [(ids[3], Kind::Film, now)]);
    assert_eq!(s.records.drafts[0].lead, None);
    // No date tells the board of one club from the other's: it is kept
    // until the draft clears it.
    assert_eq!(serde_json::to_string(&s.board).unwrap(), board);
    let after = serde_json::to_string(&w.scouting).unwrap();
    handover::after_load(&mut w);
    assert_eq!(serde_json::to_string(&w.scouting).unwrap(), after, "once");

    // Out of work, an old save's board goes, and what you do since stays.
    let you = readers::you(&w).unwrap();
    staff::leave(&mut w, you, "fired");
    w.scouting.board = SeatBoard { year: w.year, dnd: vec![(ids[2], "Not here".into())], ..Default::default() };
    handover::after_load(&mut w);
    assert!(w.scouting.board.dnd.is_empty());
}

#[test]
fn a_club_you_leave_during_the_draft_picks_on_without_you() {
    let mut w = club();
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let mut run = recruiting::draft_begin(&mut w);
    // This tiny league's draft has few picks: the first is yours.
    run.board[0].0 = t;
    assert!(live::start(&mut w, &mut run), "your war room opens");
    let slots = w.scouting.live.as_ref().unwrap().run.board.len();
    let new = another(&w, t);
    staff::take_job(&mut w, Employer::Nfl(new), Role::HeadCoach);
    assert!(w.scouting.live.is_none(), "the old club's room is shut to you");
    assert!(!live::holds(&w), "and the clock runs on");
    assert_eq!(w.draft_run.as_ref().map(|r| r.board.len()), Some(slots), "the draft goes on");

    // On the last day nothing is left to open: the club finishes it.
    let mut run = w.draft_run.take().unwrap();
    run.board[run.next as usize - 1].0 = new;
    assert!(live::start(&mut w, &mut run));
    w.scouting.live.as_mut().unwrap().night = 2;
    let you = readers::you(&w).unwrap();
    staff::leave(&mut w, you, "fired");
    assert!(w.scouting.live.is_none() && w.draft_run.is_none());
    let year = w.year;
    let drafted = w.people.iter().filter(|p| p.pro.as_ref().and_then(|c| c.draft).is_some_and(|d| d.0 == year)).count();
    assert_eq!(drafted, slots, "every pick is made");
}

#[test]
fn a_family_you_talked_to_doesnt_follow_you_to_another_school() {
    let mut w = super::legacy::seat("school");
    let h = w.seat.and_then(|s| s.program).unwrap();
    let date = w.today;
    w.scouting.pitches.list.push(Pitch {
        id: 1,
        date,
        from: h + 1,
        yes: true,
        moved: false,
        caught: None,
        done: false,
        act: None,
    });
    let other =
        (0..w.high_schools.len()).find(|&k| k != h && w.high_schools[k].state == w.high_schools[h].state).unwrap();
    staff::take_job(&mut w, Employer::HighSchool(other), Role::HeadCoach);
    assert_eq!(w.scouting.of, Some(Team::High(other)));
    assert!(w.scouting.pitches.list[0].done);
}
