//! Plans you told a player (`folk::plans`, Cain 2026-12-22: "breaking a
//! plan you agreed with a player costs you his trust"): kept with what they
//! are about, judged by the promises' own readers, and paid for only when
//! you broke them.

use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::game::stats::{GameStats, StatLine};
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::folk::leaving::Exit;
use crate::world::folk::parts::heard::FactRead;
use crate::world::folk::plans::{self, End, PlanRead};
use crate::world::folk::scene::PromiseRead;
use crate::world::folk::talks::{self, PromiseKind, PromiseTo, Reason};
use crate::world::folk::{Team, facts, staffing};
use crate::world::seat::SeatGame;
use crate::world::{Stage, World};

/// Your college program and two linebackers on it, here for every game:
/// the man you tell a plan, and the one who plays ahead of him.
fn room() -> (World, usize, usize, u32, u32) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    let you = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    let arrived = w.today.add(-300);
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.player.position = Position::LB;
        q.trust = 0.6;
        q.trust_in = you;
        q.mood = 0.0;
        let id = q.player.id;
        w.programs[p].roster.push(i);
        w.training.arrived.push((id, arrived));
    }
    let (him, other) = (w.people[v[0]].player.id, w.people[v[1]].player.id);
    (w, p, v[0], him, other)
}

fn plan(kind: &str, by: &str) -> PlanRead {
    PlanRead {
        read: PromiseRead { kind: kind.into(), by: by.into(), ..PromiseRead::default() },
        words: "I see you starting for us".into(),
    }
}

/// A fresh room with this plan told, the same every time.
fn told(x: &PlanRead) -> (World, usize, usize, u32, u32, usize) {
    let (mut w, p, i, him, other) = room();
    let k = plans::tell(&mut w, him, Some(x), &x.words).expect("a plan he counts on");
    (w, p, i, him, other, k)
}

fn game(w: &mut World, p: usize, d: Date, lines: &[(u32, u32)], hurt: &[u32]) {
    let opp = (0..w.programs.len()).find(|&j| j != p).unwrap();
    let mut stats = GameStats::default();
    for &(who, snaps) in lines {
        stats.players[0].insert(who, StatLine { snaps_def: snaps, tackles: 3, games: 1, ..Default::default() });
    }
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
        hurt: hurt.to_vec(),
        rested: Vec::new(),
    });
}

/// Four games with him on the bench (or playing), then the morning after
/// the day the plan is judged.
fn season(w: &mut World, p: usize, k: usize, him: u32, other: u32, plays: bool) {
    let made = w.today;
    for n in 0..4 {
        let (mine, his) = if plays { (62, 8) } else { (6, 64) };
        game(w, p, made.add(7 * n + 5), &[(him, mine), (other, his)], &[]);
    }
    judge(w, k);
}

fn morning(w: &mut World) {
    let d = w.today;
    plans::day(w, d);
}

fn judge(w: &mut World, k: usize) {
    let due = w.folk.plans[k].what.as_ref().unwrap().due;
    w.today = due.max(w.today.add(40));
    morning(w);
}

fn end(w: &World, k: usize) -> Option<End> {
    w.folk.plans[k].end.map(|e| e.0)
}

fn blamed(w: &World, id: u32) -> bool {
    w.folk.moods.iter().any(|m| m.0 == id && m.1.iter().any(|e| e.1 == Reason::PlanBroken as u8))
}

#[test]
fn a_plan_you_dont_do_costs_his_trust_less_than_a_promise() {
    let (mut w, p, i, him, other) = room();
    let k =
        plans::tell(&mut w, him, Some(&plan("start", "")), "I see you starting for us").expect("a plan he counts on");
    assert!(w.folk.promises.is_empty(), "nothing on the promise ledger");
    let clean = w.folk.mine.names;
    season(&mut w, p, k, him, other, false);
    assert_eq!(end(&w, k), Some(End::Broken));
    let cost = 0.6 - w.people[i].trust;
    assert!(cost > 0.01, "{cost}");
    assert!(blamed(&w, him), "with a dated reason in his mood");
    assert!(!blamed(&w, other), "nobody else hears of it");
    assert_eq!(w.folk.mine.names, clean, "no word of yours was broken");
    // The same start as a promise, judged on the same games.
    let (mut same, ..) = room();
    talks::promise(&mut same, PromiseTo::Player(him), PromiseKind::Start, 0);
    let made = same.today;
    for n in 0..4 {
        game(&mut same, p, made.add(7 * n + 5), &[(him, 6), (other, 64)], &[]);
    }
    let due = same.folk.promises.last().unwrap().due;
    same.today = due.max(made.add(40));
    let d = same.today;
    talks::day(&mut same, d);
    let full = 0.6 - same.people[i].trust;
    assert!(full > 2.0 * cost, "a promise costs more: {full} against {cost}");
    // Once: another morning takes nothing more.
    let t = w.people[i].trust;
    w.today = w.today.add(1);
    morning(&mut w);
    assert_eq!(w.people[i].trust, t);
}

#[test]
fn a_plan_that_happens_pays_nothing_and_one_injury_stopped_costs_nothing() {
    let (mut w, p, i, him, other, k) = told(&plan("start", ""));
    season(&mut w, p, k, him, other, true);
    assert_eq!((end(&w, k), w.people[i].trust), (Some(End::Done), 0.6));
    // Hurt all the way: he was in none of the games.
    let (mut hurt, p, i, him, other, k) = told(&plan("start", ""));
    for n in 0..4 {
        let d = hurt.today.add(7 * n + 5);
        game(&mut hurt, p, d, &[(other, 64)], &[him]);
    }
    judge(&mut hurt, k);
    assert_eq!((end(&hurt, k), hurt.people[i].trust), (Some(End::Closed), 0.6));
    assert!(!blamed(&hurt, him));
}

#[test]
fn cut_from_the_place_you_planned_for_him_it_breaks_and_leaving_himself_it_closes() {
    let (mut w, _, i, him, _, k) = told(&plan("start", "next_season"));
    let team = Team::seat(&w).unwrap();
    talks::he_left(&mut w, him, team, Exit::Dismissed);
    assert_eq!(end(&w, k), Some(End::Broken));
    assert!(w.people[i].trust < 0.6);
    let (mut own, ..) = told(&plan("start", "next_season"));
    talks::he_left(&mut own, him, team, Exit::Transferred);
    assert_eq!((end(&own, k), own.people[i].trust), (Some(End::Closed), 0.6));
}

#[test]
fn what_isnt_yours_to_do_is_only_remembered() {
    let (mut w, _, i, him, _) = room();
    // A season line is the games', a condition nobody can read hangs on
    // nothing, a role with no number is a word, a football plan too.
    let title = PlanRead {
        read: PromiseRead {
            kind: "fact".into(),
            fact: Some(FactRead { key: "season".into(), arg: "title".into(), ..FactRead::default() }),
            ..PromiseRead::default()
        },
        ..plan("fact", "")
    };
    let mut feel = plan("start", "");
    feel.read.condition_words = "if it feels right".into();
    for x in [title, feel, plan("role", ""), plan("captain", "")] {
        assert_eq!(plans::tell(&mut w, him, Some(&x), &format!("the {} plan", x.read.kind)), None, "{x:?}");
        assert!(!plans::counts(&w, him, &x));
    }
    plans::tell(&mut w, him, None, "blitz a lot more");
    assert!(w.folk.plans.iter().all(|x| x.what.is_none()));
    w.today = w.today.add(30);
    morning(&mut w);
    assert!(
        plans::on_his_mind(&w, PromiseTo::Player(him)).iter().any(|x| x.words == "blitz a lot more"),
        "he remembers it"
    );
    assert_eq!(w.people[i].trust, 0.6);
    // A year on, it's gone.
    w.today = w.today.add(400);
    morning(&mut w);
    assert!(w.folk.plans.is_empty());
}

#[test]
fn your_word_or_a_newer_plan_on_the_same_thing_takes_its_place() {
    let (mut w, _, i, him, _) = room();
    let k = plans::tell(&mut w, him, Some(&plan("start", "")), "I see you starting").unwrap();
    assert_eq!(plans::tell(&mut w, him, Some(&plan("start", "")), "you're starting in my book"), Some(k), "said again");
    talks::promise(&mut w, PromiseTo::Player(him), PromiseKind::Start, 0);
    let trust = w.people[i].trust;
    morning(&mut w);
    assert_eq!(end(&w, k), Some(End::Closed), "the promise is what counts now");
    assert_eq!(w.people[i].trust, trust);
    assert_eq!(plans::tell(&mut w, him, Some(&plan("start", "")), "still starting"), None, "covered by your word");
}

#[test]
fn told_to_his_face_that_it_changed_costs_half() {
    let (mut w, _, i, him, _, k) = told(&plan("start", "next_season"));
    let line = plans::changed(&mut w, k).unwrap();
    assert!(line.contains("a starting job"), "{line}");
    assert_eq!(plans::changed(&mut w, k), None, "once");
    let face = 0.6 - w.people[i].trust;
    let (mut cut, ..) = told(&plan("start", "next_season"));
    let team = Team::seat(&cut).unwrap();
    talks::he_left(&mut cut, him, team, Exit::Dismissed);
    let full = 0.6 - cut.people[i].trust;
    assert!(face > 0.0 && (face / full - 0.5).abs() < 0.05, "{face} against {full}");
}

#[test]
fn a_planned_move_is_judged_on_the_spot_you_named() {
    let (mut w, _, _, him, _) = room();
    let mut x = plan("position", "");
    assert_eq!(plans::tell(&mut w, him, Some(&x), "a new spot for you"), None, "no spot named");
    x.read.position = Some(Position::S.index() as u8);
    let (mut w, _, i, _, _, k) = told(&x);
    let what = plans::about(w.folk.plans[k].what.as_ref().unwrap());
    assert_eq!(what, "a move to safety");
    let (mut moved, ..) = told(&x);
    moved.people[i].player.position = Position::S;
    judge(&mut moved, k);
    assert_eq!((end(&moved, k), moved.people[i].trust), (Some(End::Done), 0.6));
    judge(&mut w, k);
    assert_eq!(end(&w, k), Some(End::Broken));
}

#[test]
fn a_coach_you_said_would_stay_breaks_it_only_when_you_let_him_go() {
    let (w, ..) = room();
    let team = Team::seat(&w).unwrap();
    let me = w.career.as_ref().unwrap().coach;
    let c = facts::assistants(&w, team).into_iter().map(|x| x.0).find(|&c| c != me).unwrap();
    let mut x = plan("fact", "");
    x.read.fact = Some(FactRead { key: "coach_job".into(), coach: Some(c as u32), ..FactRead::default() });
    let (mut w, _, i, _, _, k) = told(&x);
    let t = w.people[i].trust;
    staffing::fire(&mut w, c, "results");
    assert_eq!(end(&w, k), Some(End::Broken));
    assert!(w.people[i].trust < t);
    // He took another job himself.
    let (mut own, ..) = told(&x);
    crate::world::staff::leave(&mut own, c, "took another job");
    own.today = own.today.add(1);
    morning(&mut own);
    assert_eq!(end(&own, k), Some(End::Closed));
    assert_eq!(own.people[i].trust, 0.6);
}

#[test]
fn a_plan_stays_with_the_job_you_told_it_at_and_in_the_save() {
    let (mut w, _, i, _, _, k) = told(&plan("start", "next_season"));
    let back: Vec<plans::Plan> = serde_json::from_str(&serde_json::to_string(&w.folk.plans).unwrap()).unwrap();
    assert_eq!(format!("{back:?}"), format!("{:?}", w.folk.plans));
    plans::job_lost(&mut w);
    assert_eq!((end(&w, k), w.people[i].trust), (Some(End::Closed), 0.6));
}

/// A number you planned for him goes on your game plan like a promised one
/// (`usage::keep` read the promises only, so your staff broke your plan and
/// he blamed you), from the day it starts until it ends.
#[test]
fn your_staff_keeps_the_snaps_you_planned() {
    use crate::game::roster::{Counted, Quota};
    use crate::world::folk::usage::{self, Usage, What};
    let term = Usage { what: What::Snaps, n: 30.0, ..Usage::default() };
    let x = |by: &str| {
        let mut x = plan("usage", by);
        x.read.usage = Some(term);
        x
    };
    let (mut w, p, _, him, other, k) = told(&x(""));
    let his = Quota { id: him, what: Counted::Snaps, n: 30.0, share: false, most: false };
    assert_eq!(usage::keep(&w).counts, vec![his]);
    // Behind on it, your staff says so before the next game, and not that
    // he has to be with the ones.
    let day = w.today;
    game(&mut w, p, day.add(5), &[(him, 6), (other, 64)], &[]);
    w.today = day.add(9);
    let said = usage::warnings(&w);
    assert!(said.iter().any(|x| x.contains("behind on")) && !said.iter().any(|x| x.contains("the ones")), "{said:?}");
    // Over, it sets nothing.
    w.folk.plans[k].end = Some((End::Closed, w.today));
    assert!(usage::keep(&w).counts.is_empty());
    // Next season's isn't this season's.
    let (w, ..) = told(&x("next_season"));
    assert!(usage::keep(&w).counts.is_empty());
    // More of the snaps, with no number: the share it is judged on.
    let (mut w, _, _, him, _) = room();
    if plans::tell(&mut w, him, Some(&plan("snaps", "")), "you'll see more snaps").is_some() {
        let k = usage::keep(&w).counts;
        assert!(k.len() == 1 && k[0].share && k[0].n >= 0.25, "{k:?}");
    }
}

/// Your program's game with `of` of their dropbacks, `n` of them blitzed.
fn blitzed(w: &mut World, p: usize, d: Date, n: usize, of: usize) {
    use crate::game::stats::{PlayRecord, PlayType};
    game(w, p, d, &[], &[]);
    let plays = (0..of).map(|k| {
        let mut r = PlayRecord::new(1, 1, 600.0, 1, PlayType::Pass);
        r.blitz = k < n;
        r
    });
    w.seat_games.last_mut().unwrap().stats.plays = plays.collect();
}

fn more_blitz() -> PlanRead {
    use crate::world::folk::usage::{BLITZ, Usage};
    let mut x = plan("usage", "");
    x.read.usage = Some(Usage::style(BLITZ, true));
    x.words = "we're going to blitz a lot more".into();
    x
}

/// "We'll blitz more" (gap found with PR 1393: a plan for the team's
/// football was only remembered): held against what your team had been
/// playing, leaned on by your staff, and judged on the season's plays.
#[test]
fn the_football_you_planned_is_played_and_judged() {
    use crate::world::folk::usage;
    let before = |w: &mut World, p: usize| {
        for n in 0..4 {
            blitzed(w, p, w.today.add(-60 + 7 * n), 8, 40);
        }
    };
    let (mut w, p, _, him, _) = room();
    before(&mut w, p);
    let k = plans::tell(&mut w, him, Some(&more_blitz()), "we're going to blitz a lot more").expect("he counts on it");
    let u = w.folk.plans[k].what.as_ref().unwrap().terms.usage.unwrap();
    assert!((u.n - 0.225).abs() < 1e-3, "half a step past the 20% they played: {}", u.n);
    let push = usage::styles(&w)[0];
    assert!(push > 0.05, "{push}");
    // A linebacker holds you to the defense, not to the offense's football.
    let mut run = more_blitz();
    run.read.usage = Some(usage::Usage::style(usage::RUN, true));
    assert!(!plans::counts(&w, him, &run));
    // The games fall short: your staff pushes harder, and he sees it.
    let made = w.today;
    blitzed(&mut w, p, made.add(5), 8, 40);
    w.today = made.add(6);
    assert!(usage::styles(&w)[0] > push);
    assert_eq!(plans::state(&w, &w.folk.plans[k]), Some(crate::world::folk::promise::State::Behind));
    // Over the season: never done, and done.
    let season = |n: usize| {
        let (mut w, p, i, him, _) = room();
        before(&mut w, p);
        let k = plans::tell(&mut w, him, Some(&more_blitz()), "we're going to blitz a lot more").unwrap();
        let made = w.today;
        blitzed(&mut w, p, made.add(5), 8, 40);
        for g in 1..5 {
            blitzed(&mut w, p, made.add(5 + 7 * g), n, 40);
        }
        judge(&mut w, k);
        (end(&w, k), w.people[i].trust)
    };
    let (short, done) = (season(8), season(13));
    assert_eq!((short.0, done.0), (Some(End::Broken), Some(End::Done)));
    assert!(short.1 < 0.6 && done.1 == 0.6, "{short:?} {done:?}");
    // No game since: nothing to judge.
    let (mut none, p, i, him, _) = room();
    before(&mut none, p);
    let k = plans::tell(&mut none, him, Some(&more_blitz()), "we'll blitz more").unwrap();
    judge(&mut none, k);
    assert_eq!((end(&none, k), none.people[i].trust), (Some(End::Closed), 0.6));
}

/// Told to a room, each man it is about counts on it, for less, and you
/// hear of it once.
#[test]
fn a_plan_told_to_a_room_is_every_mans_in_it() {
    use crate::world::folk::persona::Them;
    let fail = |w: &mut World, p: usize, k: usize| {
        let made = w.today;
        for n in 0..4 {
            blitzed(w, p, made.add(5 + 7 * n), 2, 40);
        }
        judge(w, k);
    };
    let (mut w, p, i, him, other) = room();
    let men = [Them::Player(him), Them::Player(other)];
    assert_eq!(plans::tell_room(&mut w, &men, &more_blitz()), 2);
    // Nobody's in particular is nobody's.
    assert_eq!(plans::tell_room(&mut w, &men, &plan("start", "")), 0);
    let notes = w.folk.log.len();
    fail(&mut w, p, 0);
    assert!(blamed(&w, him) && blamed(&w, other));
    let said: Vec<&str> = w.folk.log[notes..].iter().map(|x| x.text.as_str()).filter(|x| x.contains("plan")).collect();
    assert!(said.len() == 1 && said[0].contains("2 of your men"), "{said:?}");
    let (mut alone, p, j, him, _) = room();
    plans::tell(&mut alone, him, Some(&more_blitz()), "we'll blitz more").unwrap();
    fail(&mut alone, p, 0);
    assert!(0.6 - alone.people[j].trust > 0.6 - w.people[i].trust, "said to him alone, it costs more");
    // One man named in front of the rest: his own.
    let (mut one, ..) = room();
    assert_eq!(plans::tell_room(&mut one, &men[..1], &plan("start", "")), 1);
    assert!(!one.folk.plans[0].room);
}

/// What you tell a recruit is held from the day he is on your team.
#[test]
fn a_recruit_holds_you_to_your_plan_once_he_is_here() {
    let away = || {
        let (mut w, p, i, him, other) = room();
        w.programs[p].roster.retain(|&j| j != i);
        w.people[i].stage = Stage::HighSchool;
        w.people[i].college = None;
        (w, p, i, him, other)
    };
    let (mut w, p, i, him, other) = away();
    let x = plan("start", "next_season");
    let k = plans::tell_ahead(&mut w, him, &x).expect("kept");
    assert!(plans::counts(&w, him, &x));
    assert!(w.folk.plans[k].what.is_none());
    // Told again it takes the older one's place.
    let k2 = plans::tell_ahead(&mut w, him, &x).expect("kept");
    assert_eq!((end(&w, k), end(&w, k2)), (Some(End::Closed), None));
    w.today = w.today.add(200);
    morning(&mut w);
    let k = w.folk.plans.iter().position(|x| x.end.is_none()).unwrap();
    assert!(w.folk.plans[k].what.is_none(), "not here yet");
    w.people[i].stage = Stage::College;
    w.people[i].college = Some(p);
    w.programs[p].roster.push(i);
    morning(&mut w);
    let due = w.folk.plans[k].what.as_ref().expect("held from today").due;
    assert!(w.today.days_to(due) <= 400, "his first season with you, not the one after");
    season(&mut w, p, k, him, other, false);
    assert_eq!(end(&w, k), Some(End::Broken));
    assert!(blamed(&w, him));
    // He signed elsewhere: past it.
    let (mut gone, p, i, him, _) = away();
    plans::tell_ahead(&mut gone, him, &x).expect("kept");
    gone.people[i].stage = Stage::College;
    gone.people[i].college = Some((p + 1) % gone.programs.len());
    gone.today = gone.today.add(300);
    morning(&mut gone);
    assert!(gone.folk.plans.iter().all(|x| x.end.is_some()));
    assert!(!blamed(&gone, him));
}

/// A coach on your staff holds you to what you told him about his job.
#[test]
fn a_coach_holds_you_to_your_plan() {
    let (mut w, p, ..) = room();
    let c = w.programs[p].dc.or(w.programs[p].oc).expect("a coordinator");
    let words = "I see myself here for the long haul";
    assert!(plans::coach_counts(&w, c, &plan("contract", "")));
    assert!(!plans::coach_counts(&w, c, &plan("start", "")));
    let k = plans::tell_coach(&mut w, c, Some(&plan("contract", "")), words).expect("he counts on it");
    let key = crate::world::folk::coach_key(c);
    let was = w.folk.mine.trust_of(key).unwrap_or(0.5);
    judge(&mut w, k);
    assert_eq!(end(&w, k), Some(End::Broken), "no raise came");
    let cost = was - w.folk.mine.trust_of(key).unwrap();
    assert!(cost > 0.01 && cost < 0.2, "less than a promise: {cost}");
}
