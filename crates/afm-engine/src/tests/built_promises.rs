//! The built promise kinds on the catalogue (custom promises lane PW3,
//! `docs/design/custom-promises.md`, section 11): every kind is a part
//! over a catalogue fact and comes back to its kind; every built promise on
//! a small world is judged the same through the catalogue's one door
//! (`parts::built::verdict`, `talks::kept`) as through P1's old one, frozen
//! here as it stood the day PW3 moved it (section 13, "The same results");
//! and the one kind that changes, a college man's money promise, is what
//! the school pays him next season, so it can be kept.

use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::game::stats::{GameStats, StatLine};
use crate::player::PlayingTime;
use crate::positions::{POSITION_COUNT, Position};
use crate::world::folk::cast::{self, CastRef, Role, Want};
use crate::world::folk::parts::built;
use crate::world::folk::parts::catalogue::Fact;
use crate::world::folk::promise::{self, Verdict};
use crate::world::folk::talks::{self, Promise, PromiseKind, PromiseTo};
use crate::world::folk::{self, Team, pledge};
use crate::world::seat::SeatGame;
use crate::world::{Stage, World};

// ---------------------------------------------------------------------------
// P1's old door, frozen (the body of `talks::kept` and the judging in
// `talks::check_promises` at af4d799, before lane PW3).

fn old_path(w: &World, p: &Promise) -> Verdict {
    if talks::lapsed(w, p) {
        return Verdict::Lapsed;
    }
    if talks::sent_away(w, p) {
        return Verdict::Broken(1.0);
    }
    promise::judge(w, p).unwrap_or_else(|| if old_kept(w, p) { Verdict::Kept } else { Verdict::Broken(1.0) })
}

fn old_kept(w: &World, p: &Promise) -> bool {
    // You're still at the team where you said you'd stay (`job_taken`
    // judges it the day you start somewhere else).
    let stayed = |w: &World| match p.team {
        Some(t) => Team::seat(w) == Some(t),
        None => w.folk.mine.since.is_some_and(|s| s <= p.made),
    };
    match (p.to, p.kind) {
        (PromiseTo::Player(id), kind) => {
            let Some(i) = folk::person(w, id) else { return true };
            let pp = &w.people[i];
            if pp.stage == Stage::Done {
                return true;
            }
            // What he sees, never your chart (the promises design, section 2).
            let here = Team::seat(w).is_some_and(|t| t.roster(w).contains(&i));
            match kind {
                PromiseKind::Start => folk::seen::starter(w, i),
                PromiseKind::Snaps | PromiseKind::Touches => {
                    folk::seen::starter(w, i) || promise::share_now(w, i) >= promise::ROLE_SHARE
                }
                PromiseKind::Position(pos) => here && pp.player.position as u8 == pos,
                PromiseKind::Place(r) => {
                    // His place as he sees it: 0 a starter, 1 a real role,
                    // 2 any other place on the team.
                    let seen = if folk::seen::starter(w, i) {
                        0
                    } else if promise::share_now(w, i) >= promise::ROLE_SHARE {
                        1
                    } else {
                        2
                    };
                    here && (r >= 2 || seen <= r)
                }
                PromiseKind::Join(r) => {
                    let mine = Team::seat(w).and_then(|t| match t {
                        Team::College(c) => Some(c as u32),
                        _ => None,
                    });
                    let line = w
                        .tallies
                        .players
                        .get(crate::world::tally::Level::College, id)
                        .filter(|s| Some(s.team) == mine && w.tallies.season == w.dates.season);
                    let (games, starts) = line.map_or((0, 0), |s| (s.games, s.starts));
                    here && if r == 0 {
                        starts > 0 || folk::seen::with_the_ones(w, id)
                    } else {
                        games >= 8 || starts >= 3
                    }
                }
                PromiseKind::Recruit(k, pos) => {
                    let mine = Team::seat(w).and_then(|t| match t {
                        Team::College(c) => Some(c as u32),
                        _ => None,
                    });
                    let line = w
                        .tallies
                        .players
                        .get(crate::world::tally::Level::College, id)
                        .filter(|s| Some(s.team) == mine && w.tallies.season == w.dates.season);
                    let (games, starts) = line.map_or((0, 0), |s| (s.games, s.starts));
                    here && folk::pledge::kept(w, i, k, pos, games as u32, starts as u32)
                }
                PromiseKind::Contract => {
                    pp.pro.as_ref().and_then(|c| c.contract.as_ref()).is_some_and(|k| {
                        k.signed >= w.year && k.signed > p.made.year() - 1 && p.made.days_to(w.today) > 0
                    })
                }
                PromiseKind::Stay => stayed(w),
                PromiseKind::Draft(r) => talks::draft_call(w, i, r, p.made) == talks::DraftCall::Kept,
                PromiseKind::Help(pos) => talks::help_kept(w, pos),
                PromiseKind::Captain => {
                    here && Team::seat(w).is_some_and(|t| folk::takeover::captains_of(w, t).contains(&i))
                }
                PromiseKind::Work(k) => here && talks::work_kept(w, id, k),
                _ => true,
            }
        }
        (_, PromiseKind::Stay) => stayed(w),
        (_, PromiseKind::Booster(want)) => folk::backers::kept(w, p.to, p.made, want),
        (PromiseTo::Coach(c), PromiseKind::Raise) => w.folk.staff.raised_since(c, p.made),
        _ => true,
    }
}

// ---------------------------------------------------------------------------

/// Every built kind, so a new one must be added here (and to the
/// catalogue) before it compiles.
fn every_kind(pos: u8) -> Vec<PromiseKind> {
    let named = |k: PromiseKind| match k {
        PromiseKind::Start
        | PromiseKind::Snaps
        | PromiseKind::Contract
        | PromiseKind::Stay
        | PromiseKind::Booster(_)
        | PromiseKind::Raise
        | PromiseKind::Place(_)
        | PromiseKind::Join(_)
        | PromiseKind::Recruit(..)
        | PromiseKind::Touches
        | PromiseKind::Position(_)
        | PromiseKind::Move(_)
        | PromiseKind::Usage
        | PromiseKind::Draft(_)
        | PromiseKind::Help(_)
        | PromiseKind::Captain
        | PromiseKind::Work(_)
        | PromiseKind::Parts => true,
    };
    assert!(named(PromiseKind::Start));
    let other = ((pos as usize + 1) % POSITION_COUNT) as u8;
    let mut v = vec![
        PromiseKind::Start,
        PromiseKind::Snaps,
        PromiseKind::Touches,
        PromiseKind::Place(0),
        PromiseKind::Place(1),
        PromiseKind::Place(2),
        PromiseKind::Join(0),
        PromiseKind::Join(1),
        PromiseKind::Position(pos),
        PromiseKind::Position(other),
        PromiseKind::Usage,
        PromiseKind::Draft(1),
        PromiseKind::Draft(7),
        PromiseKind::Help(pos),
        PromiseKind::Help(u8::MAX),
        PromiseKind::Captain,
        PromiseKind::Work(0),
        PromiseKind::Work(1),
        PromiseKind::Work(2),
        PromiseKind::Work(3 + other),
        PromiseKind::Stay,
        PromiseKind::Contract,
    ];
    for k in pledge::Kind::ALL {
        v.push(PromiseKind::Recruit(k as u8, pos));
        v.push(PromiseKind::Recruit(k as u8, other));
    }
    v.push(PromiseKind::Recruit(pledge::USAGE, pos));
    v
}

#[test]
fn every_built_kind_is_a_catalogue_fact_and_comes_back_to_its_kind() {
    let w = seat("college");
    let mut kinds = every_kind(Position::LB as u8);
    kinds.extend(Want::ALL.iter().map(|&x| PromiseKind::Booster(x)));
    kinds.push(PromiseKind::Raise);
    kinds.push(PromiseKind::Draft(3));
    kinds.push(PromiseKind::Move(Position::S as u8));
    for kind in kinds {
        let p = Promise { made: w.today, due: w.today.add(30), ..Promise::blank(PromiseTo::Player(1), kind) };
        let f = built::fact_of(&w, &p).unwrap_or_else(|| panic!("{kind:?} has no fact"));
        let part = built::part(&w, &p).unwrap();
        assert_eq!(part.fact, f);
        assert_eq!(built::kind_of(&part), Some(kind), "{kind:?} doesn't come back from its part");
        assert_eq!(part.when == crate::world::folk::parts::When::Games, promise::over_games(kind), "{kind:?}");
        assert_eq!(f, Fact::of(f.code()).unwrap(), "{kind:?}: its code is stable");
    }
    let mut p = Promise { made: w.today, due: w.today, ..Promise::blank(PromiseTo::Player(1), PromiseKind::Parts) };
    assert!(built::fact_of(&w, &p).is_none());
    // A money promise is the school's pay at a college, a contract at a club.
    p.kind = PromiseKind::Contract;
    assert_eq!(built::fact_of(&w, &p), Some(Fact::SchoolPay));
    p.team = Some(Team::Nfl(0));
    assert_eq!(built::fact_of(&w, &p), Some(Fact::ProContract));
}

/// One of your games on `d`: each man's snaps on his side (a start is
/// most of the most snaps there, `seen::Game::started`).
fn game(w: &mut World, level: Level, team: usize, d: Date, lines: &[(u32, u32)]) {
    let opp = if team == 0 { 1 } else { 0 };
    let mut stats = GameStats::default();
    for &(who, snaps) in lines {
        stats.players[0].insert(
            who,
            StatLine {
                snaps_def: snaps,
                snaps_off: snaps,
                games: 1,
                rush: snaps / 8,
                targets: snaps / 10,
                ..Default::default()
            },
        );
    }
    w.seat_games.push(SeatGame {
        date: d,
        level,
        teams: [team, opp],
        names: ["Us".into(), "Them".into()],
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

/// How many of each verdict a comparison saw: kept, broken (in part or
/// whole), released and lapsed.
#[derive(Default, Debug)]
struct Seen {
    kept: usize,
    broken: usize,
    released: usize,
    lapsed: usize,
}

/// Every open built promise judged today through both doors (its day set
/// to today), and what each holds now; returns how many it compared. A
/// college man's money promise is the one that differs, on purpose.
fn compare(w: &mut World, what: &str, seen: &mut Seen) -> usize {
    let today = w.today;
    let mut n = 0;
    for k in 0..w.folk.promises.len() {
        if w.folk.promises[k].kept.is_some() || w.folk.promises[k].kind == PromiseKind::Parts {
            continue;
        }
        let mut p = w.folk.promises[k].clone();
        p.due = today;
        if built::school_pay(w, &p) {
            continue;
        }
        // The old door read a condition only on a promise judged over his
        // games: since a promised move (2026-12-23) one judged on its day
        // releases you too when he missed what it hung on.
        let on_day = matches!(p.to, PromiseTo::Player(_)) && !promise::over_games(p.kind);
        let missed = match p.to {
            PromiseTo::Player(id) => folk::person(w, id).and_then(|i| promise::cond_now(w, i, &p)) == Some(false),
            _ => false,
        };
        let old = match old_path(w, &p) {
            Verdict::Broken(_) if on_day && missed && !talks::sent_away(w, &p) => Verdict::Released(0.0),
            x => x,
        };
        let new = built::verdict(w, &p, today).unwrap();
        assert_eq!(old, new, "{what}: {:?} to {:?} judged differently", p.kind, p.to);
        match new {
            Verdict::Kept => seen.kept += 1,
            Verdict::Broken(_) => seen.broken += 1,
            Verdict::Released(_) => seen.released += 1,
            Verdict::Lapsed => seen.lapsed += 1,
        }
        assert_eq!(old_kept(w, &p), talks::kept(w, &p), "{what}: {:?} to {:?} holds differently now", p.kind, p.to);
        n += 1;
    }
    n
}

/// Your college: `n` men here since last year, at linebacker and running
/// back, with every built kind promised to each, and a booster's every
/// want and a raise for each assistant.
fn college(n: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    let arrived = w.today.add(-300);
    for (x, &i) in v.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some([PlayingTime::Backup, PlayingTime::Starter, PlayingTime::Rotation][x % 3]);
        q.player.position = if x % 2 == 0 { Position::LB } else { Position::RB };
        q.walk_on = false;
        q.cal.nil_paid = 40_000.0 * x as f32;
        let id = q.player.id;
        w.programs[p].roster.push(i);
        w.training.arrived.push((id, arrived));
    }
    promise_all(&mut w, &v);
    // Two men's promises carry a condition they won't meet (50 tackles a
    // game), so the doors are tested on a release too.
    let held: Vec<u32> = v.iter().skip(4).take(2).map(|&i| w.people[i].player.id).collect();
    for x in w.folk.promises.iter_mut() {
        if matches!(x.to, PromiseTo::Player(id) if held.contains(&id)) {
            x.terms.cond = promise::Cond::Stat;
            x.terms.stat = promise::Stat::Tackles;
            x.terms.bar = 50.0;
        }
    }
    (w, p, v)
}

fn promise_all(w: &mut World, v: &[usize]) {
    for &i in v {
        let id = w.people[i].player.id;
        let pos = w.people[i].player.position as u8;
        for kind in every_kind(pos) {
            talks::promise(w, PromiseTo::Player(id), kind, 0);
        }
    }
    let team = Team::seat(w).unwrap();
    if cast::has(w, team, Role::Booster) {
        let b = cast::get(w, CastRef::new(team, Role::Booster, 0));
        for want in Want::ALL {
            talks::promise(w, PromiseTo::Cast(b.r, b.term), PromiseKind::Booster(want), 1);
        }
    }
    for (c, _) in folk::parts::catalogue::staff(w, team) {
        talks::promise(w, PromiseTo::Coach(c), PromiseKind::Raise, 0);
        talks::promise(w, PromiseTo::Coach(c), PromiseKind::Stay, 0);
    }
}

#[test]
fn every_built_promise_is_judged_the_same_through_the_catalogue_at_a_college() {
    let (mut w, prog, v) = college(9);
    let total = w.folk.promises.len();
    assert!(total > 9 * 30, "{total} promises");
    let mut seen = Seen::default();
    let mut n = compare(&mut w, "the day you said them", &mut seen);

    // A month of games: starters, backups and men who sat.
    let today = w.today;
    for g in 0..8 {
        let lines: Vec<(u32, u32)> = v
            .iter()
            .enumerate()
            .map(|(x, &i)| {
                let snaps = [60, 12, 0, 45, 30][(x + g) % 5];
                (w.people[i].player.id, snaps)
            })
            .collect();
        game(&mut w, Level::College, prog, today.add(1 + 7 * g as i32), &lines);
    }
    w.today = today.add(60);
    n += compare(&mut w, "after eight games", &mut seen);

    // A man moved to safety, a man gone to another school, one hurt for
    // good, one done with football.
    w.people[v[0]].player.position = Position::S;
    let other = (0..w.programs.len()).find(|&x| x != prog).unwrap();
    w.programs[prog].roster.retain(|&x| x != v[1]);
    w.people[v[1]].college = Some(other);
    w.programs[other].roster.push(v[1]);
    w.programs[prog].roster.retain(|&x| x != v[2]);
    w.people[v[2]].stage = Stage::Done;
    w.people[v[3]].walk_on = true;
    n += compare(&mut w, "after the moves", &mut seen);
    assert!(n > 3 * 9 * 30, "{n} compared");
    // Every way a promise comes out, so the doors are tested on each.
    assert!(seen.kept > 20 && seen.broken > 20 && seen.released > 0 && seen.lapsed > 20, "{seen:?}");

    // Through the real day: each judged and landed by the one door.
    let due: Vec<usize> = (0..w.folk.promises.len()).filter(|&k| w.folk.promises[k].kept.is_none()).collect();
    for &k in &due {
        w.folk.promises[k].due = w.today;
    }
    let today = w.today;
    talks::check_promises(&mut w, today);
    let left = due
        .iter()
        .filter(|&&k| w.folk.promises[k].kept.is_none() && w.folk.promises[k].kind != PromiseKind::Parts)
        .count();
    assert_eq!(left, 0, "every built promise judged on its day");
}

#[test]
fn every_built_promise_is_judged_the_same_through_the_catalogue_at_a_pro_club() {
    let mut w = seat("nfl");
    let Some(Team::Nfl(club)) = Team::seat(&w) else { panic!("an NFL seat") };
    let v: Vec<usize> = w.clubs[club].roster.iter().copied().take(10).collect();
    promise_all(&mut w, &v);
    // A college man before the draft, and one who declared.
    let prospects: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::College).take(2).collect();
    for &i in &prospects {
        let id = w.people[i].player.id;
        for r in [1, 4, 7] {
            talks::promise(&mut w, PromiseTo::Player(id), PromiseKind::Draft(r), 0);
        }
    }
    if let Some(&i) = prospects.get(1) {
        w.people[i].stage = Stage::Declared;
    }
    let mut seen = Seen::default();
    let mut n = compare(&mut w, "the day you said them", &mut seen);
    let today = w.today;
    for g in 0..6 {
        let lines: Vec<(u32, u32)> = v
            .iter()
            .enumerate()
            .map(|(x, &i)| {
                let snaps = [55, 20, 0, 50][(x + g) % 4];
                (w.people[i].player.id, snaps)
            })
            .collect();
        game(&mut w, Level::Nfl, club, today.add(1 + 7 * g as i32), &lines);
    }
    w.today = today.add(45);
    n += compare(&mut w, "after six games", &mut seen);
    // Your club cuts a man.
    talks::let_go(&mut w, v[0], club);
    w.clubs[club].roster.retain(|&x| x != v[0]);
    if let Some(c) = w.people[v[0]].pro.as_mut() {
        c.team = None;
    }
    n += compare(&mut w, "after a cut", &mut seen);
    assert!(n > 2 * 10 * 30, "{n} compared");
    assert!(seen.kept > 20 && seen.broken > 20 && seen.lapsed > 0, "{seen:?}");
}

#[test]
fn a_college_mans_money_promise_is_what_the_school_pays_him_next_season() {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(3).collect();
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.cal.nil_paid = 100_000.0;
        w.programs[p].roster.push(i);
    }
    let ids: Vec<u32> = v.iter().map(|&i| w.people[i].player.id).collect();
    for &id in &ids {
        talks::promise(&mut w, PromiseTo::Player(id), PromiseKind::Contract, 0);
    }
    let money = w.dates.money_year;
    let next = if money > w.today { money } else { money.add(365) };
    let k0 = w.folk.promises.len() - 3;
    let pr = w.folk.promises[k0].clone();
    assert_eq!(pr.due, next.add(1), "judged the day after next money year starts");
    let part = built::part(&w, &pr).unwrap();
    assert_eq!(part.fact, Fact::SchoolPay);
    assert!((part.base - 100_000.0).abs() < 1.0 && (part.n - 110_000.0).abs() < 1.0, "{part:?}");
    assert!(pr.words().contains("the school pays him at least $110K"), "{}", pr.words());
    assert!(!talks::kept(&w, &pr), "nothing to read before the money year");

    // On the day: a raise, the same pay, and a pay cut.
    w.today = pr.due;
    for (x, pay) in [130_000.0, 100_000.0, 60_000.0].into_iter().enumerate() {
        w.people[v[x]].cal.nil_paid = pay;
    }
    let got: Vec<Verdict> = (0..3).map(|x| built::verdict(&w, &w.folk.promises[k0 + x], w.today).unwrap()).collect();
    assert_eq!(got, vec![Verdict::Kept, Verdict::Broken(1.0), Verdict::Broken(1.0)]);
    // P1's door judged it on a pro contract he can never sign: always broken.
    for x in 0..3 {
        assert_eq!(old_path(&w, &w.folk.promises[k0 + x]), Verdict::Broken(1.0));
    }
    let trust = w.people[v[0]].trust;
    let today = w.today;
    talks::check_promises(&mut w, today);
    assert_eq!(w.folk.promises[k0].kept, Some(true), "kept, at last");
    assert_eq!(w.folk.promises[k0 + 2].kept, Some(false));
    assert!(w.people[v[0]].trust > trust);

    // A man with nothing from the school yet: any pay keeps it.
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    w.people[i].stage = Stage::College;
    w.people[i].college = Some(p);
    w.people[i].cal.nil_paid = 0.0;
    w.people[i].nil_income = 0.0;
    w.people[i].cal.nil_school = 0.0;
    w.programs[p].roster.push(i);
    let id = w.people[i].player.id;
    talks::promise(&mut w, PromiseTo::Player(id), PromiseKind::Contract, 0);
    let pr = w.folk.promises.last().unwrap().clone();
    assert!(pr.words().starts_with("that the school pays him in the money year"), "{}", pr.words());
    w.today = pr.due;
    w.people[i].cal.nil_paid = 15_000.0;
    assert_eq!(built::verdict(&w, &pr, w.today), Some(Verdict::Kept));

    // A pro's contract talk is still a new contract by its day.
    let mut w = seat("nfl");
    let Some(Team::Nfl(club)) = Team::seat(&w) else { panic!() };
    let i = w.clubs[club].roster[0];
    let id = w.people[i].player.id;
    talks::promise(&mut w, PromiseTo::Player(id), PromiseKind::Contract, 0);
    let pr = w.folk.promises.last().unwrap().clone();
    assert!(pr.shape.is_none() && pr.due == w.today.add(150));
    assert_eq!(built::part(&w, &pr).unwrap().fact, Fact::ProContract);
}
