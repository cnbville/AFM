//! An assistant holds his own job's powers, never his head coach's: whoever
//! runs the team (`folk::Team::run`) hires, pays, lets go, sets the rules
//! and answers to the people above. Your team stays your team
//! (`Team::seat`), and you can tell your head coach what you think.

use super::legacy::seat;
use crate::calendar::Date;
use crate::game::OffScheme;
use crate::game::live::{Ask, Input, Job, LiveGame, Params, Settings, StopMode};
use crate::game::synthetic::synthetic_team;
use crate::game::{GameSetup, play_game};
use crate::player::Level;
use crate::positions::Position;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::scene::{Kind, Who as With};
use crate::world::folk::{self, Team, boss, staffing};
use crate::world::front_office::planned::{self, When, Who};
use crate::world::recruiting::DraftRun;
use crate::world::scouting::own::{self, Call, Measure, Service};
use crate::world::scouting::{live, predraft, pro, readers, satellite};
use crate::world::staff_read;

/// Your seat in `role` at a team of `level` whose head job another man has.
pub(super) fn assistant(level: &str, role: Role) -> (World, usize, usize) {
    let mut w = seat(level);
    let you = w.career.as_ref().unwrap().coach;
    let mine = w.coaches[you].job.unwrap().employer;
    let to = if level == "nfl" {
        let t = (0..w.nfl.len()).find(|&t| Employer::Nfl(t) != mine && w.nfl[t].head_coach.is_some()).unwrap();
        Employer::Nfl(t)
    } else {
        let p = (0..w.programs.len())
            .find(|&p| Employer::College(p) != mine && w.programs[p].head_coach.is_some())
            .unwrap();
        Employer::College(p)
    };
    crate::world::staff::take_job(&mut w, to, role);
    let hc = w.your_boss().expect("a head coach over you");
    assert_ne!(hc, you);
    (w, you, hc)
}

/// The other men on the staff.
fn staff(w: &World, you: usize, hc: usize) -> Vec<usize> {
    let team = Team::seat(w).unwrap();
    (0..w.coaches.len())
        .filter(|&c| c != you && c != hc)
        .filter(|&c| w.coaches[c].job.is_some_and(|j| Team::from_employer(j.employer) == team))
        .collect()
}

#[test]
fn an_assistant_cannot_hire_pay_or_let_a_coach_go() {
    for (level, role) in [
        ("college", Role::PositionCoach(Group::QB)),
        ("college", Role::DefensiveCoordinator),
        ("nfl", Role::OffensiveCoordinator),
    ] {
        let (mut w, you, hc) = assistant(level, role);
        assert!(Team::seat(&w).is_some(), "it's still your team");
        assert!(Team::run(&w).is_none(), "but not yours to run");
        let name = w.coaches[hc].name.clone();
        let mut men = staff(&w, you, hc);
        // Himself and his head coach too.
        men.extend([you, hc]);
        let jobs: Vec<_> = men.iter().map(|&c| w.coaches[c].job).collect();
        for &c in &men {
            let why = staffing::start_firing(&mut w, c).unwrap_err();
            assert!(why.contains(&name), "{level}: {why}");
            assert!(staffing::raise(&mut w, c, 0.2).is_err());
            assert!(staffing::cut(&mut w, c, 1.0e5).is_err());
            assert!(planned::file(&mut w, Who::Coach(c), When::Season, None).is_err());
        }
        let free = (0..w.coaches.len()).find(|&c| w.coaches[c].job.is_none());
        if let Some(c) = free {
            assert!(staffing::start_interview(&mut w, c, Role::PositionCoach(Group::OL)).is_err());
        }
        assert!(staffing::openings(&w).is_empty());
        if level == "college" {
            // Nor send the staff to a satellite camp.
            let why = satellite::add(&mut w, 0).unwrap_err();
            assert!(why.contains(&name), "{why}");
        }
        let now: Vec<_> = men.iter().map(|&c| w.coaches[c].job).collect();
        assert_eq!(jobs, now, "{level}: nobody's job moved");
    }
}

#[test]
fn an_assistant_answers_to_his_head_coach() {
    let (mut w, _, hc) = assistant("college", Role::OffensiveCoordinator);
    let team = Team::seat(&w).unwrap();
    let over = boss::over_you(&w, team);
    assert_eq!(over.coach, Some(hc));
    assert_eq!(over.name, w.coaches[hc].name);
    // Trust with the man over you is your head coach's.
    let before = over.trust;
    boss::nudge(&mut w, team, 0.1);
    assert!(boss::over_you(&w, team).trust > before);
    // A word with him is a sit-down in his office, not the athletic
    // director's meeting.
    let id = boss::request_meeting(&mut w).unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == id).unwrap();
    assert_eq!(s.kind, Kind::Sitdown);
    assert_eq!(s.who, [With::Coach(hc)]);
}

#[test]
fn no_head_coachs_work_is_filed_for_an_assistant() {
    let (mut w, ..) = assistant("college", Role::OffensiveCoordinator);
    w.folk.scenes.clear();
    w.folk.goals.clear();
    let from = Date::ymd(w.year, 6, 1);
    for n in 0..150 {
        let d = from.add(n);
        w.today = d;
        for t in [7 * 60, 10 * 60, 17 * 60, 20 * 60] {
            folk::step(&mut w, d, t);
        }
    }
    assert!(w.folk.goals.is_empty(), "the athletic director's goals are his head coach's: {:?}", w.folk.goals);
    let theirs = [
        Kind::BossFirst,
        Kind::BossMeeting,
        Kind::TeamMeeting,
        Kind::PressIntro,
        Kind::Press,
        Kind::StaffReport,
        Kind::StaffMeeting,
        Kind::Discipline,
        Kind::Council,
        Kind::Captains,
    ];
    let filed: Vec<Kind> = w.folk.scenes.iter().map(|s| s.kind).filter(|k| theirs.contains(k)).collect();
    assert!(filed.is_empty(), "{filed:?}");
}

#[test]
fn a_save_from_before_drops_the_head_coachs_meetings_and_goals() {
    let (mut w, ..) = assistant("college", Role::OffensiveCoordinator);
    let today = w.today;
    let old = |kind| folk::scene::Scene::new(kind, today, "Old");
    w.folk.scenes = vec![old(Kind::BossMeeting), old(Kind::Captains), old(Kind::OneOnOne)];
    w.folk.goals = vec![boss::Goal {
        kind: boss::GoalKind::Develop,
        season: w.year,
        deal: 0,
        met: None,
        set_on: today,
        talk: false,
        tier: 0,
    }];
    folk::after_load(&mut w);
    assert_eq!(w.folk.scenes.iter().map(|s| s.kind).collect::<Vec<_>>(), [Kind::OneOnOne]);
    assert!(w.folk.goals.is_empty());
}

#[test]
fn a_head_coach_keeps_every_power() {
    let mut w = seat("college");
    assert_eq!(Team::run(&w), Team::seat(&w));
    assert!(w.game_job().is_none());
    let you = w.career.as_ref().unwrap().coach;
    if let Some(&c) = staff(&w, you, you).first() {
        staffing::start_firing(&mut w, c).unwrap();
    }
    let team = Team::seat(&w).unwrap();
    assert_eq!(boss::over_you(&w, team).coach, None);
}

/// Every decision a scouting department waits on, and what each answers.
fn scouting_calls(w: &mut World, level: &str) -> Vec<(&'static str, Result<String, String>)> {
    let mut out = vec![("a hard minimum", own::set_minimum(w, Position::QB, Measure::Height, Some(74.0), true))];
    if level == "nfl" {
        out.push(("the scouting service", own::set_service(w, Service::National)));
        out.push(("a scout's contract", own::review_call(w, 0, Call::LetGo)));
        out.push(("signing a scout", own::sign(w, 0, None)));
        out.push(("a leak", predraft::plant(w, 0, true)));
        out.push(("a tryout", pro::tryout(w, 0).map(|()| String::new())));
    } else {
        out.push(("who watches practice", own::set_openness(w, 0)));
        out.push(("a personnel hire", own::hire_personnel(w, 0)));
        out.push(("letting a personnel man go", own::let_go_personnel(w, 0)));
        out.push(("the committee's names", own::request_advisory(w, 0, true)));
    }
    out
}

#[test]
fn the_scouting_department_and_the_draft_are_the_head_coachs() {
    for (level, role) in [("college", Role::DefensiveCoordinator), ("nfl", Role::DefensiveCoordinator)] {
        let (mut w, _, hc) = assistant(level, role);
        let name = w.coaches[hc].name.clone();
        assert!(readers::seat_staff(&w).is_some(), "he still scouts for his staff");
        assert_eq!(readers::seat_front_office(&w), None);
        for (what, said) in scouting_calls(&mut w, level) {
            let why = said.unwrap_err();
            assert!(why.contains(&name), "{level}, {what}: {why}");
        }
        assert!(w.scouting.own.minimums.is_empty());
        // His club drafts on its own, whatever pick it holds.
        if let Some(t) = w.seat.and_then(|s| s.nfl_team) {
            let mut run = DraftRun { board: vec![(t, 1)], ..Default::default() };
            assert!(!live::start(&mut w, &mut run));
            assert_eq!(run.board, [(t, 1)], "the draft is left whole to run");
        }
        // The program's practices are as open as any other's, not as a
        // setting he can't reach says.
        if let Some(p) = w.seat_college() {
            w.scouting.own.openness = 0;
            assert_eq!(own::openness_factor(&w, Some(p)), 1.0);
        }
    }
    for level in ["college", "nfl"] {
        let mut w = seat(level);
        assert_eq!(readers::seat_front_office(&w).is_some(), level == "nfl");
        // A head coach is never told a call is another man's.
        for (what, said) in scouting_calls(&mut w, level) {
            if let Err(why) = said {
                assert!(!why.contains("Tell him"), "{level}, {what}: {why}");
            }
        }
        assert_eq!(w.scouting.own.minimums.len(), 1);
    }
}

#[test]
fn an_assistant_never_took_the_program_over() {
    let first = |w: &World| -> Vec<String> {
        staff_read::members(w).iter().filter(|m| m.kept).map(|m| staff_read::steps(w, m)[0].0.clone()).collect()
    };
    let (w, ..) = assistant("college", Role::OffensiveCoordinator);
    assert!(first(&w).iter().all(|s| s == "You arrived"), "{:?}", first(&w));
    assert!(first(&seat("college")).iter().all(|s| s == "You took over"));
}

/// A game played by an assistant with every snap stopping: what stopped.
fn stops(job: Job, level: Level, seed: u64) -> Vec<(Ask, bool)> {
    let home = synthetic_team("Home", level, 0.55, OffScheme::WestCoast, seed as u32);
    let away = synthetic_team("Away", level, 0.5, OffScheme::SpreadOption, seed as u32 + 77);
    let setup = GameSetup::new(&home, &away, level, seed);
    let whole = play_game(&setup);
    let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
    let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
    live.ctl.job = Some(job.clone());
    let mut out = Vec::new();
    let mut step = live.run();
    while let Some(p) = step.pending {
        assert!(out.len() < 2000, "the game never ends");
        // A word that comes to him is for one of his own men.
        for x in &p.words {
            let pos = live.home.players.iter().find(|q| q.id == x.id).unwrap().position;
            assert!(job.men.contains(&pos), "{pos:?}");
        }
        // So are the lineup's men and the changes the staff wants.
        assert!(p.men.iter().all(|m| job.men.contains(&m.pos)));
        assert!(p.offers.iter().all(|o| p.men.iter().any(|m| m.id == o.out)));
        assert!(p.staff_fourth.is_none(), "the kick is the head coach's");
        // A man who needs the ball comes to him on the sideline when he is
        // one of his men, or when the offense's calls are his.
        if let Some(b) = &p.ball {
            let pos = live.home.players.iter().find(|q| q.id == b.id).unwrap().position;
            assert!(job.offense || job.men.contains(&pos), "{pos:?}");
        }
        out.push((p.ask, !p.words.is_empty() || !p.offers.is_empty() || p.ball.is_some()));
        step = live.answer(Input::Staff);
    }
    // The staff's answers play the same game whoever watches.
    assert_eq!(step.result.stats.score, whole.stats.score);
    assert_eq!(step.result.stats.plays.len(), whole.stats.plays.len());
    out
}

#[test]
fn a_coordinator_calls_his_side_and_a_position_coach_talks_to_his_men() {
    let men = |g: fn(Position) -> bool| Position::ALL.iter().copied().filter(|&p| g(p)).collect::<Vec<_>>();
    for seed in [31, 32] {
        let oc = Job { offense: true, defense: false, men: men(|p| Group::of(p).offense()) };
        let got = stops(oc, Level::NFL, seed);
        assert!(got.iter().filter(|x| x.0 == Ask::Snap).count() > 30, "{}", got.len());
        assert!(got.iter().all(|x| x.0 == Ask::Snap || (x.0 == Ask::Defense && x.1)), "{got:?}");
        let dc = Job { offense: false, defense: true, men: men(|p| !Group::of(p).offense()) };
        let got = stops(dc, Level::FBS, seed);
        assert!(got.iter().filter(|x| x.0 == Ask::Defense).count() > 30, "{}", got.len());
        assert!(got.iter().all(|x| x.0 == Ask::Defense || (x.0 == Ask::Snap && x.1)), "{got:?}");
        let wr = Job { offense: false, defense: false, men: vec![Position::WR] };
        assert!(stops(wr, Level::NFL, seed).iter().all(|x| x.1), "nothing but his men stops for him");
    }
}
