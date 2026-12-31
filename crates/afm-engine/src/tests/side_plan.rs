//! A coordinator's own side of the week's plan and his head coach's say on
//! it (`world::side_plan`, the coordinator's desk, lane DK1).

use super::assistants::assistant;
use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::game::stats::GameStats;
use crate::game::synthetic::synthetic_league;
use crate::game::week::Part;
use crate::game::{GameSetup, play_game};
use crate::same::Same;
use crate::world::World;
use crate::world::coach::{Group, Role};
use crate::world::decisions;
use crate::world::desk::{Mail, act};
use crate::world::folk::{Team, boss};
use crate::world::side_plan::{self, Answer, Asked, End};
use crate::world::{for_you, plan_back, plans};

const OC: Role = Role::OffensiveCoordinator;
const DC: Role = Role::DefensiveCoordinator;

/// A coordinator's college seat in the season, on the night his staff
/// drafts the plan for the next game: the world, his head coach and the
/// game.
fn week(role: Role) -> (World, usize, plans::Next) {
    let (mut w, _, hc) = assistant("college", role);
    w.college = Some(crate::world::college::new_season(&w));
    w.today = w.dates.cfb_weeks[2].add(-3);
    let n = plans::next_game(&w).expect("a game ahead");
    w.today = plans::plan_day(n.level, n.date);
    (w, hc, n)
}

/// The same with a head coach who sees something another way: the world's
/// seeds from `from` until he does, its plan drafted. The seed too.
fn asking(role: Role, from: u32) -> (World, usize, plans::Next, u32) {
    let (mut w, hc, n) = week(role);
    let seed = asks_next(&mut w, hc, n, from);
    assert!(plans::ensure_draft(&mut w), "the plan is drafted");
    (w, hc, n, seed)
}

/// The next seed he asks something at, with nothing said about the plan yet.
fn asks_next(w: &mut World, hc: usize, n: plans::Next, from: u32) -> u32 {
    w.plans.asks.clear();
    w.plans.week = Default::default();
    w.career.as_mut().unwrap().desk.mails.clear();
    let side = side_plan::yours(w).unwrap().0;
    let team = plans::our_team(w).expect("a team");
    (from..from + 200)
        .find(|&s| {
            w.options.seed = s;
            side_plan::sees(w, &team, &n, side, hc).first().is_some_and(|x| x.over >= 0.0)
        })
        .expect("a week he asks for something")
}

/// The morning of `d`, as the clock plays it.
fn morning(w: &mut World, d: Date) {
    w.today = d;
    side_plan::morning(w, d);
}

fn asked(w: &World) -> Asked {
    side_plan::this_week(w).expect("his week").clone()
}

fn letter(w: &World, id: u64) -> Mail {
    w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.id == id).expect("his letter").clone()
}

fn level(w: &World, n: &plans::Next, p: Part) -> i8 {
    plans::week_plan(w, &plans::our_team(w).unwrap(), n).level(p)
}

/// A game played, for what comes after it.
fn game() -> GameStats {
    let teams = synthetic_league(crate::player::Level::FBS, 2, 41);
    play_game(&GameSetup::new(&teams[0], &teams[1], crate::player::Level::FBS, 9)).stats
}

fn trust(w: &World) -> f32 {
    boss::over_you(w, Team::seat(w).unwrap()).trust
}

#[test]
fn a_coordinators_side_of_the_plan_is_his() {
    for (level, role, sides) in [
        ("college", OC, [true, false]),
        ("college", DC, [false, true]),
        ("nfl", OC, [true, false]),
        ("nfl", DC, [false, true]),
        ("college", Role::PositionCoach(Group::QB), [false, false]),
    ] {
        let (w, _, hc) = assistant(level, role);
        assert_eq!(w.plan_sides(), sides, "{level} {role:?}");
        assert_eq!(side_plan::yours(&w), sides.iter().position(|&s| s).map(|s| (s, hc)), "{level} {role:?}");
    }
    // The man in charge has both, and nobody over his plan.
    for level in ["college", "hs", "nfl"] {
        let mut w = seat(level);
        assert_eq!(w.plan_sides(), [true, true], "{level}");
        assert_eq!(side_plan::yours(&w), None, "{level}");
        let d = w.today;
        morning(&mut w, d);
        assert!(w.plans.asks.is_empty(), "{level}: nobody asks a head coach for anything");
    }
}

#[test]
fn the_plan_goes_in_day_by_day() {
    let (w, _, _) = assistant("nfl", OC);
    let at = |date: Date, level: Level| {
        let d = side_plan::days(&w, &plans::Next { date, due: date, opp: 0, home: true, level });
        (d.work.map(|x| x.weekday().name()), d.sign.weekday().name(), date.0 - d.sign.0)
    };
    // A Saturday game: Monday to Wednesday, and he reads it on Thursday.
    let saturday = Date::ymd(2037, 10, 10);
    assert_eq!(saturday.weekday().name(), "Saturday");
    assert_eq!(at(saturday, Level::College), (["Monday", "Tuesday", "Wednesday"], "Thursday", 2));
    // A Sunday game: Wednesday to Friday, and he reads it on Saturday.
    assert_eq!(at(saturday.add(1), Level::Nfl), (["Wednesday", "Thursday", "Friday"], "Saturday", 1));
    // A Thursday game after a Sunday one: Monday and Tuesday, he reads it
    // on Wednesday.
    let mut w = w;
    let last = Date::ymd(2037, 10, 11);
    let t = w.seat_team().unwrap().1;
    w.today = last;
    w.keep_seat_game(Level::Nfl, [t, (t + 1) % 32], &game(), None, &Default::default());
    let date = last.add(4);
    let d = side_plan::days(&w, &plans::Next { date, due: date, opp: 0, home: true, level: Level::Nfl });
    assert_eq!(d.work.map(|x| x.weekday().name()), ["Monday", "Tuesday", "Tuesday"]);
    assert_eq!(d.sign.weekday().name(), "Wednesday");
}

/// He asks in a letter the morning the plan is in; what you leave alone goes
/// in his way on the morning he signs it off, and costs nothing.
#[test]
fn what_you_leave_goes_in_his_way() {
    let (mut w, hc, n, _) = asking(OC, 0);
    let (at, before) = (side_plan::days(&w, &n), trust(&w));
    morning(&mut w, at.work[0].add(-1));
    assert!(side_plan::this_week(&w).is_none(), "not before the plan is on your desk");
    morning(&mut w, at.work[0]);
    let a = asked(&w);
    assert!((1..=2).contains(&a.wishes.len()));
    for x in &a.wishes {
        assert!(x.part.offense() && x.want != x.from && !x.met(level(&w, &n, x.part)), "{x:?}");
        assert!(!x.why.is_empty() && x.why.iter().all(|y| y.ends_with('.')), "{x:?}");
        let m = letter(&w, x.letter);
        assert_eq!((&m.from, &m.org), (&w.coaches[hc].name, &Team::seat(&w).unwrap().name(&w)));
        assert_eq!(m.keys, 1, "filed under your job");
        assert_eq!(m.answers.iter().map(|a| a.act).collect::<Vec<_>>(), [act::HIS_WAY, act::MAKE_CASE]);
        assert!(m.answers.iter().all(|a| !a.does.is_empty()) && !m.if_not.is_empty());
        assert_eq!(m.answer_by, Some(at.sign.add(-1)));
        assert!(decisions::mail_open(&w, &m), "it waits for you");
    }
    // Once a week, whatever the clock does.
    morning(&mut w, at.work[1]);
    assert_eq!(asked(&w).wishes.len(), a.wishes.len());
    morning(&mut w, at.sign);
    let a = asked(&w);
    for x in &a.wishes {
        assert_eq!(x.end.as_ref().unwrap().0, End::His);
        assert!(x.met(level(&w, &n, x.part)), "{x:?}");
        assert!(!decisions::mail_open(&w, &letter(&w, x.letter)));
    }
    assert_eq!(a.signed.unwrap().0, at.sign);
    assert_eq!(trust(&w), before, "leaving it to him costs nothing");
}

#[test]
fn doing_it_his_way_answers_his_letter() {
    let (mut w, _, n, _) = asking(DC, 0);
    let at = side_plan::days(&w, &n);
    morning(&mut w, at.work[0]);
    let x = asked(&w).wishes[0].clone();
    assert!(!x.part.offense());
    assert!(side_plan::his_way(&mut w, Part::Heavy).is_err(), "the offense isn't yours");
    side_plan::his_way(&mut w, x.part).unwrap();
    assert!(x.met(level(&w, &n, x.part)));
    assert_eq!(letter(&w, x.letter).answered, Some(0));
    assert!(side_plan::case(&mut w, x.part).is_err(), "nothing left to argue about");
}

/// What he weighs: your men's numbers aside, his trust, his own hand in it
/// and the size of what he asks.
#[test]
fn he_weighs_your_case() {
    let (mut w, hc, n, _) = asking(OC, 0);
    let at = side_plan::days(&w, &n);
    morning(&mut w, at.work[0]);
    let mut x = asked(&w).wishes[0].clone();
    let team = plans::our_team(&w).unwrap();
    let read = |w: &World, x: &side_plan::Wish| side_plan::weigh(w, &team, &n, 0, hc, x);
    let base = read(&w, &x);
    assert!(base.points.iter().all(|p| p.text.ends_with('.')), "{base:?}");
    let me = Team::seat(&w).unwrap();
    boss::nudge(&mut w, me, 0.2);
    assert!(read(&w, &x).chance > base.chance + 0.05, "a man he trusts gets more of his way");
    boss::nudge(&mut w, me, -0.2);
    let hand = |mould: f64| crate::tendencies::Style { mould, ..Default::default() };
    w.coaches[hc].style_set = Some(hand(18.0));
    let firm = read(&w, &x).chance;
    w.coaches[hc].style_set = Some(hand(4.0));
    assert!(read(&w, &x).chance > firm + 0.2, "and more from a man who leaves the plan to his coordinators");
    (x.from, x.want, x.to) = (0, 1, 1);
    let small = read(&w, &x).chance;
    (x.from, x.want, x.to) = (-1, 2, 2);
    assert!(read(&w, &x).chance < small, "a big change is harder to talk him out of");
}

/// Your case is heard once. His yes keeps your plan, halfway goes in as he
/// says it, and after a no the letter waits for you again.
#[test]
fn he_hears_your_case_once() {
    let (mut w, hc, n, mut seed) = asking(OC, 0);
    let at = side_plan::days(&w, &n);
    let mut seen = [0; 3];
    let mut chance = 0.0;
    for _ in 0..24 {
        seed = asks_next(&mut w, hc, n, seed + 1);
        morning(&mut w, at.work[0]);
        let x = asked(&w).wishes[0].clone();
        let team = plans::our_team(&w).unwrap();
        chance += side_plan::weigh(&w, &team, &n, 0, hc, &x).chance;
        let ans = side_plan::case(&mut w, x.part).unwrap();
        assert!(side_plan::case(&mut w, x.part).is_err(), "once");
        let (y, m) = (asked(&w).wishes[0].clone(), letter(&w, x.letter));
        let said = &y.answer.as_ref().unwrap().1;
        assert!(m.body.last().unwrap().contains(said), "his words are on the letter");
        assert!(!said.contains("numbers"), "no game is played, so there are no numbers to point to: {said}");
        let now = level(&w, &n, x.part);
        match ans {
            Answer::Yes => assert_eq!((now, m.answered), (x.from, Some(1))),
            Answer::Half => {
                assert!(now == y.to && y.to != x.want && y.to != x.from, "{y:?}");
                assert_eq!(m.answered, Some(1));
            }
            Answer::No => {
                assert_eq!((now, m.answered), (x.from, None));
                assert_eq!(m.answers.iter().map(|a| a.act).collect::<Vec<_>>(), [act::HIS_WAY, act::KEEP_MINE]);
            }
        }
        seen[ans as usize] += 1;
        morning(&mut w, at.sign);
        let end = asked(&w).wishes[0].end.as_ref().unwrap().0;
        assert_eq!(end, if ans == Answer::Yes { End::Yours } else { End::His });
    }
    println!("yes {} half {} no {}, the chance {:.1}", seen[0], seen[1], seen[2], chance);
    assert!(seen[0] > 0 && seen[2] > 0, "{seen:?}");
    assert!((seen[0] as f64 - chance).abs() < 7.0, "{seen:?} against {chance:.1}");
}

/// Keeping your own against him costs his trust on the morning he signs the
/// plan off, more against his answer, and he may put his own back.
#[test]
fn keeping_your_own_costs_his_trust() {
    let (mut w, hc, n, mut seed) = asking(OC, 0);
    let at = side_plan::days(&w, &n);
    let mut ends = [0; 2];
    for _ in 0..16 {
        seed = asks_next(&mut w, hc, n, seed + 1);
        morning(&mut w, at.work[0]);
        let x = asked(&w).wishes[0].clone();
        side_plan::keep(&mut w, x.part).unwrap();
        let before = trust(&w);
        morning(&mut w, at.sign);
        let a = asked(&w);
        let y = &a.wishes[0];
        let (end, said) = y.end.clone().unwrap();
        assert!(trust(&w) < before && !said.is_empty(), "{y:?}");
        assert_eq!(y.met(level(&w, &n, x.part)), end == End::Overruled, "{y:?}");
        ends[(end == End::Overruled) as usize] += 1;
        let (me, back) = (Team::seat(&w).unwrap(), before - trust(&w));
        boss::nudge(&mut w, me, back);
    }
    assert!(ends[0] > 0 && ends[1] > 0, "he lets some stand and turns some round: {ends:?}");
}

/// What you change after he signed the plan off is his to find on game day.
#[test]
fn a_change_behind_his_back_is_found_out() {
    let (mut w, hc, n, _) = asking(OC, 0);
    let at = side_plan::days(&w, &n);
    morning(&mut w, at.work[0]);
    let x = asked(&w).wishes[0].clone();
    morning(&mut w, at.sign);
    plans::set_show(&mut w, x.part, Some(x.from)).unwrap();
    assert_eq!(asked(&w).behind, [x.part]);
    plans::set_show(&mut w, x.part, Some(x.want)).unwrap();
    assert!(asked(&w).behind.is_empty(), "put back in time");
    plans::set_show(&mut w, x.part, Some(x.from)).unwrap();
    let before = trust(&w);
    let stats = game();
    let p = w.seat_team().unwrap().1;
    w.today = n.date;
    w.keep_seat_game(Level::College, [p, n.opp], &stats, None, &Default::default());
    let a = w.plans.asks.last().unwrap();
    assert_eq!(a.words[0].text, "That isn't the plan I signed off.");
    assert!((trust(&w) - before + 0.08).abs() < 0.005, "{before} to {}", trust(&w));
    // The look back says so on his line, in place of yours on that part.
    let v = plan_back::game_lines(&w, &stats, 0, n.date);
    assert_eq!(v[0].kind, "wish");
    assert_eq!(v[0].coach, Some(hc));
    assert_eq!(v[0].view.as_deref(), Some("That isn't the plan I signed off."));
    assert!(v[0].what.contains(" wanted ") && v[0].what.contains("after he signed the plan off"), "{}", v[0].what);
    assert!(!v.iter().any(|l| l.kind == "show"), "{v:?}");
    assert!(side_plan::last_said(&w).iter().any(|s| s.1.contains("signed off")));
}

/// Next for you stops a coordinator the morning his side is in and the day
/// before his head coach signs it off, for his own six parts.
#[test]
fn the_plan_stops_a_coordinator_on_his_own_days() {
    let (mut w, hc, n) = week(OC);
    assert!(plans::ensure_draft(&mut w));
    let at = side_plan::days(&w, &n);
    let here = |w: &mut World, d: Date| {
        w.today = d;
        w.played = w.seat_zone().stops(d)[1] + 1;
        for_you::plan_here(w)
    };
    let first = here(&mut w, at.work[0]).expect("the plan is in");
    assert!(first.starts_with("Your side of the plan for ") && first.ends_with(" is in: 6 parts to check."), "{first}");
    assert_eq!(here(&mut w, at.work[1]), None);
    let last = here(&mut w, at.sign.add(-1)).expect("his last day");
    let name = w.coaches[hc].name.rsplit(' ').next().unwrap().to_string();
    assert!(last.starts_with(&name) && last.ends_with(" tomorrow: 6 parts of your side still to check."), "{last}");
    assert_eq!(here(&mut w, at.sign), None);
    w.plans.draft.as_mut().unwrap().status[0] = [1; 6];
    assert_eq!(here(&mut w, at.sign.add(-1)), None, "his side is checked, the other isn't his");
    // A position coach coaches his room to it.
    let (mut w, ..) = week(Role::PositionCoach(Group::OL));
    assert!(plans::ensure_draft(&mut w));
    assert_eq!((here(&mut w, at.work[0]), for_you::plan_waiting(&w)), (None, 0));
}

/// A bye week's study of your own film reads the side you coach.
#[test]
fn a_coordinators_self_scout_reads_his_own_side() {
    let (mut w, _, _) = week(DC);
    let games = plans::upcoming(&w);
    let bye = games.windows(2).find(|g| g[1].date.0 - g[0].date.0 > 10).expect("a bye week");
    let p = w.seat_team().unwrap().1;
    w.today = bye[0].date;
    w.keep_seat_game(Level::College, [p, bye[0].opp], &game(), None, &Default::default());
    w.today = bye[0].date.add(1);
    plans::study(&mut w).unwrap();
    assert_eq!([0, 1].map(|s| plans::studied(&w, s)), [false, true]);
}

/// Another man leads the team on game day: a coordinator who was here when
/// its games began plans his side as always, and nobody asks him for anything.
/// One who came later comes to another staff's games.
#[test]
fn a_coordinator_keeps_his_side_under_another_man() {
    let (mut w, _, n) = week(OC);
    assert!(plans::ensure_draft(&mut w));
    let p = w.seat_team().unwrap().1;
    let dc = w.programs[p].dc.expect("a coordinator beside him");
    let season = w.college.as_mut().unwrap();
    season.started = true;
    let first = season.games.iter().filter(|g| g.involves(p)).map(|g| g.date).min().unwrap();
    let planned = |w: &World| crate::world::season::game_team(w, &w.programs[p]).unwrap().prep.week.is_some();
    let ask = side_plan::days(&w, &n).work[0];
    w.programs[p].sideline = Some(dc);
    for (came, his) in [(first.add(-30), true), (first.add(7), false)] {
        w.career.as_mut().unwrap().market.job_since = Some(came);
        assert_eq!((w.seat_interim(), planned(&w)), ((!his).then_some(dc), his), "since {came:?}");
        assert_eq!((side_plan::yours(&w), side_plan::stand_in(&w)), (None, Some(dc)));
        morning(&mut w, ask);
        assert!(w.plans.asks.is_empty());
    }
    // The head coach is back.
    w.programs[p].sideline = None;
    assert!(planned(&w) && side_plan::yours(&w).is_some() && side_plan::stand_in(&w).is_none());
    morning(&mut w, ask);
    assert_eq!(w.plans.asks.len(), 1);
}

/// Yards just under none read as none, never "-0.0".
#[test]
fn just_under_no_yards_reads_as_none() {
    let s = side_plan::Split { with: (16, -0.02), without: (71, -1.26), z: 1.0 };
    let words = side_plan::numbers(Part::Rush, &s).unwrap();
    assert!(words.contains("gain 0.0 yards a play when you blitz and -1.3 when you don't"), "{words}");
}

/// A head coach with his hand in every plan asks about two weeks in three, one
/// who leaves it to his coordinators about one in five, on either side of the
/// ball.
#[test]
fn he_asks_as_often_as_his_hand_is_in_it() {
    for (role, side) in [(OC, 0), (DC, 1)] {
        let (mut w, _, n) = week(role);
        let team = plans::our_team(&w).expect("a team");
        let mut hcs: Vec<usize> = w.programs.iter().filter_map(|p| p.head_coach).collect();
        hcs.sort_by(|&a, &b| w.coaches[a].style().mould.same_cmp(&w.coaches[b].style().mould));
        // Four games in each of eight worlds: every head coach looks at the
        // same plan for a game, so a few games alone measure those plans.
        let mut share = |hcs: &[usize]| {
            let (mut asks, mut weeks) = (0, 0);
            for seed in 1..=8 {
                w.options.seed = seed;
                for date in (0..4).map(|k| n.date.add(7 * k)) {
                    let next = plans::Next { date, due: date, ..n };
                    for &hc in hcs {
                        weeks += 1;
                        asks += usize::from(
                            side_plan::sees(&w, &team, &next, side, hc).first().is_some_and(|x| x.over >= 0.0),
                        );
                    }
                }
            }
            asks as f64 / weeks as f64
        };
        let fifth = hcs.len() / 5;
        let (off, on) = (share(&hcs[..fifth]), share(&hcs[hcs.len() - fifth..]));
        println!("side {side}: {off:.2} and {on:.2}");
        assert!((0.12..0.34).contains(&off) && (0.52..0.8).contains(&on), "side {side}: {off:.2} and {on:.2}");
    }
}
