//! Sanity check Y1, the people side: when a job ends, the old school's
//! things stay with it and what is yours comes with you (`folk::job`). A
//! new job in mid-career closes the old job's meetings and drops its
//! goals, asks and cases, and your time at the job counts from the new
//! one's first day.

use crate::calendar::Date;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role};
use crate::world::data::Division;
use crate::world::folk::boss::{Ask, AskKind, Goal, GoalKind};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::memory::Ready;
use crate::world::folk::rules::{self, Response, RuleKind, Ruling, Violation};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Name, Team, coach_key, dialogue, hiring, job};

fn other_fbs(w: &World, not: &[usize]) -> usize {
    (0..w.programs.len()).find(|&p| w.programs[p].division == Division::FBS && !not.contains(&p)).unwrap()
}

fn meeting(w: &mut World, kind: Kind, d: Date, team: Option<Team>) -> u32 {
    let mut s = Scene::new(kind, d, format!("{kind:?}"));
    s.team = team;
    scene::add(w, s)
}

fn open(w: &World, id: u32) -> bool {
    w.folk.scenes.iter().any(|s| s.id == id && !s.done)
}

/// Everything the people side holds of a job, set at `team` on `d`.
fn fill(w: &mut World, team: Team, d: Date) -> u32 {
    let id = team.roster(w).first().map_or(1, |&i| w.people[i].player.id);
    let prog = if let Team::College(p) = team { p } else { 0 };
    let f = &mut w.folk;
    f.goals.push(Goal {
        kind: GoalKind::Postseason,
        season: w.year,
        deal: 0,
        met: None,
        set_on: d,
        talk: false,
        tier: 0,
    });
    f.asks.push(Ask { kind: AskKind::Facility, date: d, granted: true, words: "a facility project".into() });
    f.cases.push(Violation { id, kind: RuleKind::Curfew, date: d, scene: 0, prior: 0 });
    f.staff.recruit_bonus = 0.1;
    f.staff.pool_bonus = 0.1;
    f.mine_tones.push(3);
    f.bulletin = Some((team, d));
    f.fence = Some((5, d));
    f.dialogue.case = Some(dialogue::Case { coach: 0, kind: 1, said: 0, date: d, before: 21, mine: None });
    f.hiring.talks.push(hiring::Talk { coach: 1, opened: d, ..Default::default() });
    f.hiring.promises.push(hiring::Promise {
        coach: 1,
        kind: hiring::PROMISE_RECRUIT,
        group: Group::QB,
        made: d,
        due: d.add(200),
        kept: None,
        effort: false,
    });
    f.live.persona.ready.push(Ready {
        scene: 0,
        by: d.add(5),
        with: Them::Player(id),
        player: id,
        offer: Default::default(),
    });
    f.rules.council.push(id);
    f.rules.rulings.push(Ruling {
        date: d,
        id,
        kind: RuleKind::Curfew,
        response: Response::Talk,
        star: false,
        held: 0,
        captain: 0,
    });
    f.commit_calls = Some((prog, d, true));
    f.commits_heard.push((id, true));
    f.mine.expectation = 0.5;
    f.mine.unseen.push((id, -0.1, 0, d));
    id
}

#[test]
fn a_new_job_leaves_the_old_jobs_people_behind() {
    let mut w = super::legacy::seat("college");
    let old = w.seat.and_then(|s| s.program).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    let d0 = w.today;
    assert_eq!((w.folk.mine.team, w.folk.mine.since), (Some(Team::College(old)), Some(d0)));
    assert!(w.folk.takeover.as_ref().is_some_and(|t| t.team == Some(Team::College(old))));
    let d = d0.add(30);
    w.today = d;
    fill(&mut w, Team::College(old), d);
    // Yours: how the world reads you, a person's trust in you, your names.
    let boss_key = coach_key(you + 1);
    w.folk.mine.hard = 0.4;
    w.folk.mine.set_trust(boss_key, 0.8);
    w.folk.mine.told_straight.push((7, d));
    w.folk.mine.names = [0.3, -0.2, 0.1];
    let other_program = other_fbs(&w, &[old]);
    let boss = meeting(&mut w, Kind::BossMeeting, d, None);
    let talk = meeting(&mut w, Kind::Discipline, d, None);
    let call = meeting(&mut w, Kind::JobCall, d, None);
    let home = meeting(&mut w, Kind::Family, d, None);
    let interview = meeting(&mut w, Kind::JobInterview, d.add(2), Some(Team::College(other_program)));
    assert!(job::this_job(&w, d), "a ruling here is this room's");

    // A move to another program.
    let other = other_fbs(&w, &[old, other_program]);
    let d1 = d.add(3);
    w.today = d1;
    crate::world::staff::take_job(&mut w, Employer::College(other), Role::HeadCoach);
    let f = &w.folk;
    assert_eq!((f.mine.team, f.mine.since), (Some(Team::College(other)), Some(d1)), "the job's first day");
    for id in [boss, talk] {
        let s = f.scenes.iter().find(|s| s.id == id).unwrap();
        assert!(s.done && s.picks.is_empty(), "the old job's meeting closes");
        assert_eq!(s.handed.as_deref(), Some("nobody: you left the job"));
    }
    for id in [call, home] {
        assert!(open(&w, id), "your own meetings stay yours");
    }
    assert!(!open(&w, interview), "you took a job: the other panel's interview is off");
    assert!(f.goals.is_empty() && f.asks.is_empty() && f.cases.is_empty(), "the old boss's goals, asks and cases");
    assert_eq!((f.staff.recruit_bonus, f.staff.pool_bonus), (0.0, 0.0));
    assert!(f.mine_tones.is_empty());
    assert!(f.bulletin.is_none() && f.fence.is_none() && f.dialogue.case.is_none());
    assert!(f.hiring.talks.iter().all(|t| t.closed == Some(d1) && t.thinking.is_none()), "the offer went with it");
    assert!(f.hiring.promises.is_empty());
    assert!(f.live.persona.ready.is_empty() && f.rules.council.is_empty() && f.mine.unseen.is_empty());
    assert!(f.commit_calls.is_none() && f.commits_heard.is_empty());
    assert!(f.takeover.is_none(), "the takeover file was the old job's");
    assert_eq!(f.mine.expectation, 0.0, "the public bar you set there");
    // Yours come with you; the new room hears of you along the trail.
    assert_eq!(f.mine.hard, 0.4);
    assert_eq!(f.mine.trust_of(boss_key), Some(0.8));
    assert_eq!(f.mine.told_straight, vec![(7, d)]);
    assert_eq!(f.mine.name(Name::Room), -0.2, "the room starts from your trail name");
    assert_eq!((f.mine.name(Name::Trail), f.mine.name(Name::Agents)), (-0.2, 0.1));
    assert_eq!(f.rules.rulings.len(), 1, "your rulings are your history");
    assert!(!job::this_job(&w, d) && job::this_job(&w, d1), "the new room never saw the old one's rulings");

    // A promotion at the same team keeps everything.
    w.folk.goals.push(Goal {
        kind: GoalKind::Title,
        season: w.year,
        deal: 0,
        met: None,
        set_on: d1,
        talk: false,
        tier: 0,
    });
    let here = meeting(&mut w, Kind::BossMeeting, d1, None);
    crate::world::staff::leave(&mut w, you, "promoted");
    crate::world::staff::hire(&mut w, you, Employer::College(other), Role::HeadCoach);
    assert_eq!((w.folk.mine.team, w.folk.mine.since), (Some(Team::College(other)), Some(d1)));
    assert_eq!(w.folk.goals.len(), 1);
    assert!(open(&w, here));

    let interview = meeting(&mut w, Kind::JobInterview, d1.add(12), Some(Team::College(other_program)));
    // Fired: out of work, nothing of the team is yours, and your names stay.
    let d2 = d1.add(10);
    w.today = d2;
    crate::world::staff::leave(&mut w, you, "fired");
    let f = &w.folk;
    assert_eq!((f.mine.team, f.mine.since), (None, None));
    assert!(!open(&w, here) && w.folk.goals.is_empty());
    assert!(open(&w, call) && open(&w, interview));
    assert_eq!(w.folk.mine.names, [-0.2, -0.2, 0.1]);
    // A save while out of work loads with your names as they were.
    crate::world::folk::after_load(&mut w);
    assert_eq!((w.folk.mine.team, w.folk.mine.names), (None, [-0.2, -0.2, 0.1]));

    // The next job counts from its own first day.
    let d3 = d2.add(20);
    w.today = d3;
    let third = other_fbs(&w, &[old, other, other_program]);
    crate::world::staff::hire(&mut w, you, Employer::College(third), Role::HeadCoach);
    assert_eq!((w.folk.mine.team, w.folk.mine.since), (Some(Team::College(third)), Some(d3)));
}

#[test]
fn a_book_you_never_set_is_the_new_levels_standard() {
    for set in [false, true] {
        let mut w = super::legacy::seat("college");
        w.folk.rules.rules = rules::standard(crate::calendar::Level::College).rules;
        w.folk.rules.set = set;
        let college = w.folk.rules.rules.clone();
        let t = (0..w.clubs.len()).find(|&t| crate::world::franchise::active_in(&w, t, w.year)).unwrap();
        crate::world::staff::take_job(&mut w, Employer::Nfl(t), Role::HeadCoach);
        assert_eq!(w.folk.mine.team, Some(Team::Nfl(t)));
        let want = if set { college } else { rules::standard(crate::calendar::Level::Nfl).rules };
        assert_eq!(w.folk.rules.rules, want, "set by you: {set}");
    }
}

#[test]
fn a_later_hire_gives_the_players_their_window() {
    let mut w = super::legacy::seat("college");
    let old = w.seat.and_then(|s| s.program).unwrap();
    let other = other_fbs(&w, &[old]);
    // Its head coach left after the cycle's window opened: his players get
    // theirs five days after the next hire (minor bug 88), here yours.
    w.late_windows.push((other, None));
    let d = w.today;
    crate::world::staff::take_job(&mut w, Employer::College(other), Role::HeadCoach);
    let (p, open, close) = w.folk.window.expect("your players' window");
    assert_eq!((p, open), (other, d.add(5)));
    assert!(close > open);
    assert!(!w.late_windows.iter().any(|x| x.0 == other), "one window for them, yours");
}

#[test]
fn an_old_save_past_a_job_change_hands_the_people_over() {
    let mut w = super::legacy::seat("college");
    let old = w.seat.and_then(|s| s.program).unwrap();
    let d = w.today.add(30);
    w.today = d;
    let other = other_fbs(&w, &[old]);
    let d1 = d.add(40);
    w.today = d1;
    crate::world::staff::take_job(&mut w, Employer::College(other), Role::HeadCoach);
    // As a save from before the people hook kept it: the people side still
    // the old job's, with what the old job left and what the new one set.
    w.folk.mine.team = Some(Team::College(old));
    w.folk.mine.since = Some(d.add(-30));
    fill(&mut w, Team::College(old), d);
    let stale = meeting(&mut w, Kind::BossMeeting, d, Some(Team::College(old)));
    let new_goal =
        Goal { kind: GoalKind::Title, season: w.year, deal: 0, met: None, set_on: d1.add(5), talk: false, tier: 0 };
    w.folk.goals.push(new_goal.clone());
    let fresh = meeting(&mut w, Kind::BossMeeting, d1.add(5), Some(Team::College(other)));
    w.today = d1.add(9);
    w.job_after_load();
    let f = &w.folk;
    assert_eq!((f.mine.team, f.mine.since), (Some(Team::College(other)), Some(d1)), "the job's own first day");
    assert!(!open(&w, stale) && open(&w, fresh));
    assert_eq!(f.goals.len(), 1, "only the new boss's goal");
    assert_eq!(f.goals[0].set_on, new_goal.set_on);
    assert!(f.asks.is_empty() && f.cases.is_empty() && f.fence.is_none() && f.dialogue.case.is_none());
    assert!(f.rules.council.is_empty() && f.mine.unseen.is_empty() && f.live.persona.ready.is_empty());
    assert!(f.takeover.is_none());
    // Loading again changes nothing.
    let goals = w.folk.goals.len();
    w.job_after_load();
    assert_eq!((w.folk.goals.len(), w.folk.mine.since), (goals, Some(d1)));
}
