//! Your yes to a star is a promise (`world::folk::star`): it goes on the
//! ledger as the thing he asked for, it is judged on what really happened,
//! and it leaves your game plan as it was.

use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::game::stats::{GameStats, StatLine};
use crate::player::{PlayingTime, Trait};
use crate::positions::Position;
use crate::world::coach::Role;
use crate::world::folk::parts::catalogue::{self, Fact};
use crate::world::folk::parts::warn::{self, Act};
use crate::world::folk::parts::{About, Mark, judge};
use crate::world::folk::promise::{self, State, Terms, Verdict};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talks::{self, Promise, PromiseKind, PromiseTo};
use crate::world::folk::usage::{self, Usage, What};
use crate::world::folk::{Team, staffing};
use crate::world::seat::SeatGame;
use crate::world::{Stage, World};

/// Your college program and a starter at `pos` on it who thinks a lot of
/// himself.
fn star(pos: Position) -> (World, usize, u32) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let (year, you) = (w.year, w.career.as_ref().map(|c| c.coach).unwrap() as u32);
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let q = &mut w.people[i];
    (q.stage, q.college, q.class_of, q.college_seasons) = (Stage::College, Some(p), year - 1, 1);
    q.last_role = Some(PlayingTime::Starter);
    q.player.position = pos;
    q.player.personality.traits.set(Trait::Ego, 16.0);
    (q.trust, q.trust_in, q.mood) = (0.5, you, -0.4);
    let id = q.player.id;
    w.programs[p].roster.push(i);
    let arrived = w.today.add(-300);
    w.training.arrived.push((id, arrived));
    (w, i, id)
}

/// He closes your door: `coach` when it is his coordinator he wants gone.
fn at_your_door(w: &mut World, id: u32, coach: bool) -> Scene {
    let mut s = Scene::new(Kind::StarPower, w.today, "He wants a word");
    (s.a, s.b, s.stops, s.team) = (u64::from(id), u64::from(coach), false, Team::seat(w));
    let at = scene::add(w, s);
    scene::open(w, at).expect("the meeting opens")
}

/// Your yes, and the promise it made.
fn yes(w: &mut World, s: &Scene) -> (Scene, Promise) {
    let n = w.folk.promises.len();
    let s = scene::answer(w, s.id, 800).unwrap();
    assert_eq!(w.folk.promises.len(), n + 1, "one promise: {:?}", s.outcome);
    (s, w.folk.promises[n].clone())
}

fn told(s: &Scene) -> String {
    s.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ")
}

/// One of your games on `d` with his line in it.
fn game(w: &mut World, d: Date, id: u32, line: StatLine) {
    let p = w.seat.and_then(|s| s.program).unwrap();
    let opp = (0..w.programs.len()).find(|&j| j != p).unwrap();
    let mut stats = GameStats::default();
    stats.players[0].insert(id, line);
    w.seat_games.push(SeatGame {
        date: d,
        level: Level::College,
        teams: [p, opp],
        names: [w.program_name(p).to_string(), w.program_name(opp).to_string()],
        stats,
        replay: Vec::new(),
        marks: Vec::new(),
        gone: Vec::new(),
        spread: None,
        neutral: false,
        talks: Default::default(),
        whistle: None,
        mine: None,
        hurt: Vec::new(),
        rested: Vec::new(),
    });
}

#[test]
fn a_yes_is_a_promise_of_what_his_spot_asks_for() {
    use Position as P;
    let cases: [(P, Option<What>, PromiseKind); 9] = [
        (P::RB, None, PromiseKind::Touches),
        (P::WR, None, PromiseKind::Touches),
        (P::TE, None, PromiseKind::Touches),
        (P::QB, Some(What::Freedom), PromiseKind::Usage),
        (P::EDGE, Some(What::Stunts), PromiseKind::Usage),
        (P::LB, Some(What::Blitzes), PromiseKind::Usage),
        (P::CB, Some(What::Man), PromiseKind::Usage),
        (P::S, None, PromiseKind::Start),
        (P::IOL, None, PromiseKind::Start),
    ];
    for (pos, what, kind) in cases {
        let (mut w, i, id) = star(pos);
        let s = at_your_door(&mut w, id, false);
        if !matches!(kind, PromiseKind::Touches) {
            assert!(!told(&s).contains("the ball"), "{pos:?} asks for no ball: {}", told(&s));
        }
        assert!(s.picks[0].hint.contains("He'll hold you to it: "), "{pos:?}: {}", s.picks[0].hint);
        let trust = w.people[i].trust;
        let (s, p) = yes(&mut w, &s);
        assert!(w.people[i].trust > trust, "{pos:?}: he likes it");
        assert_eq!((p.kind, p.terms.usage.map(|u| u.what), p.kept), (kind, what, None), "{pos:?}");
        assert!(p.due > w.today && p.belief > 0.0, "{pos:?}: {p:?}");
        assert!(s.outcome.iter().any(|x| x.contains("It's on your promises, judged")), "{:?}", s.outcome);
        // Your plan is as it was, and your staff tells you so.
        assert!(!usage::open(&w).iter().any(|x| x.0 == id), "{pos:?}: nothing set for him");
        let warned = usage::warnings(&w);
        assert_eq!(warned.iter().any(|x| x.contains("is off: we won't keep it")), what.is_some(), "{warned:?}");
        if what.is_some() {
            let k = w.folk.promises.len() - 1;
            usage::set_off(&mut w, k, false).unwrap();
            assert!(usage::open(&w).iter().any(|x| x.0 == id), "{pos:?}: yours to turn on");
        }
    }
}

#[test]
fn a_benched_star_wants_his_job_back() {
    let (mut w, i, id) = star(Position::WR);
    w.people[i].last_role = Some(PlayingTime::Backup);
    let s = at_your_door(&mut w, id, false);
    assert!(told(&s).contains("his starting job back"), "{}", told(&s));
    assert_eq!(yes(&mut w, &s).1.kind, PromiseKind::Start);
}

#[test]
fn halfway_and_no_promise_nothing() {
    for code in [801, 802] {
        let (mut w, _, id) = star(Position::RB);
        let s = at_your_door(&mut w, id, false);
        scene::answer(&mut w, s.id, code).unwrap();
        assert!(w.folk.promises.is_empty(), "{code}");
    }
}

#[test]
fn more_of_the_ball_is_judged_on_his_touches() {
    for (rush, kept) in [(20, true), (12, false)] {
        let (mut w, i, id) = star(Position::RB);
        let line = |rush| StatLine { snaps_off: 60, rush, games: 1, ..Default::default() };
        for n in 1..=4 {
            let d = w.today.add(-7 * n);
            game(&mut w, d, id, line(14));
        }
        w.seat_games.sort_by_key(|g| g.date);
        let s = at_your_door(&mut w, id, false);
        let (_, p) = yes(&mut w, &s);
        assert!(s.picks[0].hint.contains("at least 18 touches a game"), "{}", s.picks[0].hint);
        assert!(promise::test_words(&w, &p).contains("18 touches or more"));
        for n in 1..=4 {
            let d = w.today.add(7 * n);
            game(&mut w, d, id, line(rush));
        }
        w.today = p.due;
        let r = promise::judge(&w, &p);
        assert_eq!(r, Some(if kept { Verdict::Kept } else { Verdict::Broken(1.0) }));
        let trust = w.people[i].trust;
        let due = p.due;
        talks::check_promises(&mut w, due);
        assert_eq!(w.folk.promises[0].kept, Some(kept));
        assert_eq!(w.people[i].trust > trust, kept, "{} then {}", trust, w.people[i].trust);
    }
}

/// The man in this job on your staff, put there when the job is empty.
fn coordinator(w: &mut World, role: Role) -> usize {
    let team = Team::seat(w).unwrap();
    let on = |w: &World, r: Role| catalogue::staff(w, team).into_iter().find(|x| x.1 == r).map(|x| x.0);
    on(w, role).unwrap_or_else(|| panic!("the test's program has a {}", role.name()))
}

#[test]
fn his_coordinator_gone_is_kept_by_letting_him_go() {
    for (pos, role) in [(Position::WR, Role::OffensiveCoordinator), (Position::LB, Role::DefensiveCoordinator)] {
        for fired in [true, false] {
            let (mut w, i, id) = star(pos);
            let c = coordinator(&mut w, role);
            let name = w.coaches[c].name.clone();
            let s = at_your_door(&mut w, id, true);
            assert!(told(&s).contains(&name), "his own side's man: {}", told(&s));
            let (_, p) = yes(&mut w, &s);
            let part = &p.shape.as_deref().unwrap().parts[0];
            assert_eq!((part.fact, part.mark, part.about), (Fact::CoachJob, Mark::Isnt, About::Coach(c as u32)));
            assert!(p.words().contains(&format!("{name} is no longer your {}", role.name())), "{}", p.words());
            assert!(w.today.days_to(p.due) >= 21, "{:?}", p.due);
            assert_eq!(promise::state(&w, &p), State::Waiting);
            // Letting him go keeps this one, so nothing warns you against it.
            assert!(warn::breaks(&w, Act::Fire(c)).is_empty(), "{:?}", warn::breaks(&w, Act::Fire(c)));
            let trust = w.people[i].trust;
            if fired {
                // Let go: kept the next morning.
                staffing::fire(&mut w, c, "a new direction");
                let next = w.today.add(1);
                judge::day(&mut w, next);
                assert_eq!(w.folk.promises[0].kept, Some(true), "{:?}", w.folk.promises[0]);
                assert!(w.people[i].trust > trust);
            } else {
                // Still there on the day: broken, and it's all on you.
                judge::day(&mut w, p.due.add(-1));
                assert_eq!(w.folk.promises[0].kept, None);
                w.today = p.due;
                judge::day(&mut w, p.due);
                assert_eq!(w.folk.promises[0].kept, Some(false));
                assert!(w.people[i].trust < trust - 0.05, "{trust} then {}", w.people[i].trust);
            }
        }
    }
}

#[test]
fn with_no_coordinator_he_wants_out_of_the_system() {
    for changed in [true, false] {
        let (mut w, _, id) = star(Position::WR);
        let c = coordinator(&mut w, Role::OffensiveCoordinator);
        let p = w.seat.and_then(|s| s.program).unwrap();
        w.coaches[c].job = None;
        w.programs[p].oc = None;
        let s = at_your_door(&mut w, id, true);
        assert!(told(&s).contains("wants you out of the"), "{}", told(&s));
        let (_, pr) = yes(&mut w, &s);
        let part = pr.shape.as_deref().unwrap().parts[0].clone();
        assert_eq!((part.fact, part.mark), (Fact::System, Mark::Isnt));
        assert!(pr.words().contains("your team stops running the"), "{}", pr.words());
        let day = if changed {
            let off = w.programs[p].installed.off;
            w.programs[p].installed.off = (off + 1) % crate::world::systems::OFFENSES.len();
            w.today.add(1)
        } else {
            pr.due
        };
        w.today = day;
        judge::day(&mut w, day);
        assert_eq!(w.folk.promises[0].kept, Some(changed));
    }
}

#[test]
fn a_yes_names_the_word_it_goes_against() {
    use crate::world::folk::parts::{self, Ctx, Draft};
    let (mut w, _, id) = star(Position::WR);
    let c = coordinator(&mut w, Role::OffensiveCoordinator);
    let p = w.seat.and_then(|s| s.program).unwrap();
    let mate = w.programs[p].roster[0];
    let to = PromiseTo::Player(w.people[mate].player.id);
    let d = Draft { fact: Fact::CoachJob.code(), about: c as u32, ..Draft::default() };
    parts::make(&mut w, &Ctx { to, family: false }, &d).unwrap();
    let s = at_your_door(&mut w, id, true);
    assert!(
        s.picks[0].hint.contains(&format!("It breaks your word to {}", w.people[mate].name)),
        "{}",
        s.picks[0].hint
    );
}

#[test]
fn two_words_on_how_you_use_him_both_stand() {
    let (mut w, _, id) = star(Position::LB);
    let term = |what, n| Terms { usage: Some(Usage { what, n, share: true, ..Usage::default() }), ..Terms::default() };
    talks::promise_usage(&mut w, id, term(What::Snaps, 0.7));
    talks::promise_usage(&mut w, id, term(What::Blitzes, 0.4));
    assert_eq!(w.folk.promises.len(), 2, "his snaps and his blitzes");
    talks::promise_usage(&mut w, id, term(What::Blitzes, 0.3));
    let n: Vec<f32> = w.folk.promises.iter().filter_map(|p| p.terms.usage.map(|u| u.n)).collect();
    assert_eq!(n, [0.7, 0.3], "your newest word on his blitzes is the one he holds");
    // A yes to the star who wants to be sent is the word he has already.
    let s = at_your_door(&mut w, id, false);
    scene::answer(&mut w, s.id, 800).unwrap();
    assert_eq!(w.folk.promises.len(), 2);
}
