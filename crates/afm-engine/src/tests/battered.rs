//! A battered passer (Gen 2 decision D07): a sack or a hit as he throws
//! moves how long he holds the ball and what his caller sends in next, and
//! never a rating; it is gone two dropbacks later; and a year of it can
//! leave a young, shaky man one habit to work on (`world::battered`).

use crate::attributes::Attr;
use crate::calendar::Date;
use crate::craft::{self, Craft, SCARS};
use crate::game::OffScheme;
use crate::game::calling::{Memory, OffCtx, Situation, after_hit, call_offense};
use crate::game::flow::{quick_game, snap_rattled};
use crate::game::live::{Ask, Input, LiveGame, Params, Settings, StopMode, TossChoice};
use crate::game::playbook::*;
use crate::game::rules::{TRAIT_STEP, trait_norm};
use crate::game::synthetic::{synthetic_league, synthetic_team};
use crate::game::talk::{self, HIT_FELT, Pulse, RATTLE_KEEP, SACK_RATTLE, rattles};
use crate::game::{GameSetup, PlayType};
use crate::player::{Level, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::world::battered::{self, Book, Season, chance};
use crate::world::{World, WorldOptions};

fn gun() -> Formation {
    Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0)
}

fn four() -> DefCall {
    DefCall::new(DefPersonnel::Nickel, Coverage::Cover3, Pressure::Four)
}

fn sit(down: u8, togo: f64, yl: f64) -> Situation {
    Situation {
        down,
        togo,
        yardline_100: yl,
        score_diff: 0,
        quarter: 2,
        half_left: 600.0,
        game_left: 2400.0,
        timeouts: 3,
        opp_timeouts: 3,
        ease: 0.0,
        concede: false,
        def_ease: 0.0,
        def_concede: false,
        typical_ease: 0.0,
        typical_concede: false,
        college: false,
        school: false,
        lean: 0.0,
        weather: 0.0,
        half_go: false,
        fourth: Default::default(),
        trying: false,
        kick_reach: 0.0,
        for_kick: false,
    }
}

/// Large once, small twice, gone the third time; last week's part stays
/// under it all game.
#[test]
fn it_is_gone_two_dropbacks_later() {
    let mut p = Pulse::default();
    p.dropped_back(1.0, 1.0);
    assert_eq!(p.rattle, SACK_RATTLE);
    p.dropped_back(0.0, 1.0);
    assert!((p.rattle - SACK_RATTLE * RATTLE_KEEP).abs() < 1e-12);
    p.dropped_back(0.0, 1.0);
    assert!(p.rattle < 0.1 * SACK_RATTLE);
    // The snaps between his dropbacks don't touch it.
    p.dropped_back(HIT_FELT, 1.0);
    let was = p.rattle;
    p.keep = 0.9;
    (0..20).for_each(|_| p.fade());
    assert_eq!(p.rattle, was);
    // Last week's hits: always there, never faded away.
    let mut p = Pulse { rattle: 0.2, ..Pulse::default() };
    p.stand.rattle = 0.2;
    p.dropped_back(1.0, 1.0);
    (0..12).for_each(|_| p.dropped_back(0.0, 1.0));
    assert!((p.rattle - 0.2).abs() < 1e-6);
    // Composure: a steady man feels less of it, inside seven tenths and
    // thirteen.
    assert!(rattles(17.0) < rattles(10.0) && rattles(10.0) < rattles(5.0));
    assert_eq!((rattles(10.0), rattles(20.0), rattles(1.0)), (1.0, 0.7, 1.27));
}

/// The same snap, with and without a sack behind him: the ball comes out
/// sooner, for a man of Composure 5 more than for one of 17, and nothing
/// but his habit of holding it moved.
#[test]
fn he_gets_rid_of_it_sooner() {
    let level = Level::NFL;
    let (t, d) = (
        synthetic_team("A", level, 0.0, OffScheme::WestCoast, 11),
        synthetic_team("B", level, 0.0, OffScheme::WestCoast, 12),
    );
    // Many sacks' worth, so a few hundred snaps show it.
    let time = |rattle: f64| {
        let (mut sum, mut n) = (0.0, 0.0);
        for i in (0..PASS_CONCEPTS.len()).filter(|&k| pass_concept(k).depth == PassDepth::Medium) {
            for s in 0..60 {
                let call = OffCall::new(gun(), PlayKind::Pass(i), 1.0, false);
                let r = snap_rattled(&t, &d, level, call, four(), rattle, 900 + s).0;
                if r.kind == PlayType::Pass {
                    sum += r.time_to_throw;
                    n += 1.0;
                }
            }
        }
        sum / n
    };
    let (calm, steady, shaky) = (time(0.0), time(5.0 * rattles(17.0)), time(5.0 * rattles(5.0)));
    println!("out in {calm:.3} s, steady {steady:.3}, shaky {shaky:.3}");
    assert!(shaky < steady && steady < calm - 0.02, "{calm} {steady} {shaky}");
}

/// After a sack his caller sends in more screens and fewer deep drops,
/// after a hit as he threw half as much of it, and a run no less.
#[test]
fn his_caller_goes_short() {
    let by = |d, x| after_hit(d, x) - 1.0;
    assert!(by(PassDepth::Screen, 1.0) > by(PassDepth::Quick, 1.0) && by(PassDepth::Quick, 1.0) > 0.0);
    assert!(by(PassDepth::Deep, 1.0) < 0.0);
    for d in [PassDepth::Screen, PassDepth::Quick, PassDepth::Medium, PassDepth::Deep] {
        assert_eq!(by(d, 0.0), 0.0);
        // A hit as he threw is half a sack.
        assert!((by(d, HIT_FELT) - 0.5 * by(d, 1.0)).abs() < 1e-12);
    }
    assert_eq!(by(PassDepth::Medium, 1.0), 0.0);
    let t = synthetic_team("A", Level::NFL, 0.0, OffScheme::WestCoast, 21);
    let mem = Memory::default();
    let sit = sit(1, 10.0, 60.0);
    let count = |shaken: f64| {
        let ctx = OffCtx { shaken, ..OffCtx::plain() };
        let (mut screens, mut deep, mut runs, mut passes) = (0.0, 0.0, 0.0, 0.0);
        for s in 0..20_000 {
            let mut rng = crate::Rng::new(4_000 + s);
            match call_offense(&t.staff, &mem, &sit, &ctx, &mut rng).kind {
                PlayKind::Pass(i) => {
                    passes += 1.0;
                    screens += (pass_concept(i).depth == PassDepth::Screen) as u8 as f64;
                    deep += (pass_concept(i).depth == PassDepth::Deep) as u8 as f64;
                }
                k => runs += k.is_run() as u8 as f64,
            }
        }
        (screens / passes, deep / passes, runs)
    };
    let (calm, sacked) = (count(0.0), count(1.0));
    println!("calm {calm:?}, after a sack {sacked:?}");
    assert!(sacked.0 > 1.1 * calm.0 && sacked.1 < 0.85 * calm.1, "{calm:?} {sacked:?}");
    assert_eq!(calm.2, sacked.2);
}

/// A play you called is the play that is run, sack or no sack before it.
#[test]
fn your_call_stays_your_call() {
    let teams = synthetic_league(Level::NFL, 4, 26);
    let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
    let i = (0..PASS_CONCEPTS.len()).find(|&k| pass_concept(k).name == "four verticals").unwrap();
    let mine = OffCall::new(gun(), PlayKind::Pass(i), 1.0, false);
    let (mut after, mut as_called) = (0, 0);
    for seed in 0..10 {
        let setup = GameSetup::new(&teams[0], &teams[1], Level::NFL, 8_300 + seed);
        let mut live = LiveGame::new(teams[0].clone(), teams[1].clone(), Params::of(&setup), 0, settings);
        let mut step = live.run();
        while let Some(p) = step.pending.clone() {
            let call = p.ask == Ask::Snap && p.view.down < 4;
            let sacked = call && p.rattled.is_some_and(|r| r.sack);
            let before = step.result.stats.plays.len();
            step = live.answer(match p.ask {
                Ask::Toss => Input::Toss(TossChoice::Receive),
                _ if call => Input::Call { fourth: None, offense: Some(mine), defense: None },
                _ => Input::Staff,
            });
            if sacked && let Some(r) = step.result.stats.plays.get(before) {
                after += 1;
                as_called += (r.yours != 0 && r.call.contains("four verticals")) as u32;
            }
        }
    }
    println!("{as_called} of {after} calls after a sack were yours");
    assert!(after >= 4 && as_called == after, "{as_called} of {after}");
}

/// An interception moves his ratings for a few snaps and a sack his habit
/// of holding the ball: never both for one play, a strip sack included.
#[test]
fn an_interception_and_a_sack_move_different_things() {
    let level = Level::NFL;
    let t = synthetic_team("A", level, 0.0, OffScheme::AirRaid, 11);
    let d = synthetic_team("B", level, 8.0, OffScheme::WestCoast, 12);
    let deep: Vec<usize> = (0..PASS_CONCEPTS.len()).filter(|&k| pass_concept(k).depth == PassDepth::Deep).collect();
    let (mut picks, mut sacks, mut strips, mut hits) = (0, 0, 0, 0);
    for s in 0..2_400u64 {
        let call = OffCall::new(gun(), PlayKind::Pass(deep[s as usize % deep.len()]), 1.0, false);
        let (r, edge, rattle, shaken) = snap_rattled(&t, &d, level, call, four(), 0.0, 70_000 + s);
        // A flag, or a tackle he missed on the way back, has its own say.
        let missed = r.missed_tackles.iter().any(|m| Some(m.0) == r.passer);
        if r.nullified || missed || r.penalties.iter().any(|p| p.4) {
            continue;
        }
        let hit = r.kind == PlayType::Pass && !r.hits.is_empty();
        if r.kind == PlayType::Sack {
            sacks += 1;
            strips += (r.fumbled == r.passer) as u32;
            assert!(edge == 0.0 && rattle > 0.0 && shaken == 1.0, "a sack: {edge} {rattle} {shaken}");
        } else if hit {
            hits += 1;
            assert!(rattle > 0.0 && shaken == HIT_FELT, "a hit: {rattle} {shaken}");
        } else {
            assert_eq!((rattle, shaken), (0.0, 0.0), "{:?}", r.kind);
        }
        // A teammate's big hit or strip on the way back lifts the whole
        // offense, the passer with it (`fire_after`).
        let lifted = r.fire.spark.is_some_and(|id| r.on_field[0].contains(&id));
        if r.interception && !hit && !lifted {
            picks += 1;
            assert!(edge < 0.0, "an interception: {edge}");
        }
    }
    println!("{sacks} sacks ({strips} stripped), {hits} hits, {picks} interceptions");
    assert!(sacks > 50 && strips > 0 && hits > 50 && picks > 10);
}

/// The January rule: about one in ten of the young, shaky and most hit
/// pick up one habit, nobody outside the group does, and it is a flaw like
/// any other.
#[test]
fn a_beaten_up_year_leaves_a_habit_on_a_few() {
    let key = 0x5EA5_0000u64;
    let u = |n: u64, id: u64| crate::world::season::key_uniform(key ^ n, id);
    let mut left = 0;
    for id in 0..1_000u64 {
        // Anywhere in the top fifth, a Composure of 5 to 10.
        let (at, composure) = (0.8 + 0.2 * u(1, id), 5.0 + 5.0 * u(2, id));
        left += (u(3, id) < chance(at, composure)) as u32;
        assert_eq!(chance(0.79 * u(4, id), composure), 0.0);
        assert_eq!(chance(at, 10.0 + 10.0 * u(5, id)), 0.0);
    }
    println!("{left} of 1,000");
    assert!((60..=140).contains(&left), "{left}");
    // More the more he was hit, and the shakier he is.
    assert!(chance(1.0, 8.0) > chance(0.85, 8.0) && chance(0.9, 6.0) > chance(0.9, 9.0));

    let mut seen = [0; 3];
    for id in 0..300u32 {
        let mut p = generate_prospect(
            &mut crate::Rng::new(9_000 + id),
            ProspectOptions { id: Some(id), position: Some(Position::QB), age: Some(20), talent_z: Some(1.0) },
        );
        craft::ensure(&mut p);
        // Most college passers carry one of the three; every second man
        // here is clean of them.
        if id % 2 == 0 {
            SCARS.into_iter().for_each(|c| p.craft.set(c, 0.0));
        }
        let was = p.craft;
        let ratings = p.attributes;
        let held: Vec<Craft> = SCARS.into_iter().filter(|&c| was.sev(c) >= craft::GONE).collect();
        let Some(c) = craft::beaten_up(&mut p, [u(6, id as u64), u(7, id as u64)]) else { continue };
        assert_eq!(p.attributes, ratings, "a rating moved");
        let k = SCARS.iter().position(|&x| x == c).expect("one of the three");
        if held.is_empty() {
            seen[k] += 1;
            assert!((0.24..=0.41).contains(&p.craft.sev(c)), "mild: {}", p.craft.sev(c));
            assert_eq!(SCARS.into_iter().filter(|&c| p.craft.has(c)).count(), 1);
        } else {
            assert!(held.contains(&c) && p.craft.sev(c) > was.sev(c), "a step deeper");
            assert_eq!(held.len(), SCARS.into_iter().filter(|&c| p.craft.sev(c) >= craft::GONE).count());
        }
        // The tools he has stay his.
        assert_eq!(p.craft.tools(), was.tools());
        // Clean pockets: a third shallower.
        let deep = p.craft.sev(c);
        craft::clean_year(&mut p, c);
        assert!((p.craft.sev(c) - deep * 2.0 / 3.0).abs() < 0.01);
    }
    println!("eyes, back foot, first read: {seen:?}");
    assert!(seen.iter().all(|&n| n > 5), "{seen:?}");
}

/// Last week's hits are in his head for the next game and gone after a bye.
#[test]
fn a_beating_reaches_the_next_game() {
    let mut b = Book::default();
    let d = Date::ymd(2026, 10, 4);
    b.game(1, 2026, d, &[(7, [40, 6, 5]), (8, [2, 0, 0])]);
    let one = b.carried(7, d.add(7));
    assert!(one > 0.15 && one <= talk::carried(talk::CARRY_HITS), "{one}");
    assert_eq!((b.carried(8, d.add(7)), b.carried(9, d.add(7))), (0.0, 0.0));
    assert_eq!((b.carried(7, d), b.carried(7, d.add(14))), (0.0, 0.0));
    // A clean game after it clears it.
    b.game(1, 2026, d.add(7), &[(7, [35, 1, 1])]);
    assert_eq!(b.carried(7, d.add(14)), 0.0);
    assert_eq!((b.men[&7].taken(), b.men[&7].dropbacks), (13, 75));
    // Saved and loaded as it stood.
    let back: Book = crate::save::from_bytes(&rmp_serde::to_vec_named(&b).unwrap()).unwrap();
    assert_eq!(back, b);
    // He plays a little quicker and his caller a little shorter, no rating
    // of his moves, and his lines still add up.
    let teams = synthetic_league(Level::NFL, 2, 26);
    let mut beaten = teams[0].clone();
    for p in beaten.players.iter_mut().filter(|p| p.position == Position::QB) {
        p.battered = one as f32;
    }
    let s = quick_game(&beaten, &teams[1], Level::NFL, 31).stats;
    let hit: u32 = s.players[0].values().map(|l| l.hit_throwing).sum();
    let plays = s.plays.iter().filter(|r| r.offense == 0 && !r.nullified);
    assert_eq!(hit as usize, plays.filter(|r| r.kind == PlayType::Pass && !r.hits.is_empty()).count());
}

/// In the world: once the season is over nobody but the young, shaky and
/// most hit gets a habit, nobody a second one, and clean pockets later wear
/// his away.
#[test]
fn a_season_marks_one_man_once() {
    let options = WorldOptions { scale: 0.002, history_years: 0, start_year: 2037, ..Default::default() };
    let mut w = World::empty(options);
    for age in [17, 16, 15] {
        w.add_class_aged(age);
    }
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].player.position == Position::QB).collect();
    assert!(men.len() > 40, "{} passers", men.len());
    let (season, over) = (w.dates.season, w.dates.title_game.add(5));
    let level = Level::HS;
    let composure = |w: &World, i: usize| {
        let c = w.people[i].player.attributes.get(Attr::Composure);
        10.0 + (c - trait_norm(level, Attr::Composure)) / TRAIT_STEP
    };
    let (mut marked, mut worn) = (0, 0);
    for year in 0..60u64 {
        w.options.seed += 1;
        // This year's hits: man k is hit on 2 to 40 of 100 dropbacks.
        let place = |k: usize| (k as u64 * 7 + year * 13) % men.len() as u64;
        for (k, &i) in men.iter().enumerate() {
            craft::ensure(&mut w.people[i].player);
            let sacks = 4 + (76 * place(k) / men.len() as u64) as u32;
            let m = w.battered.men.entry(w.people[i].player.id).or_default();
            // Everybody stays in his first seasons, but for every fifth.
            let started = if k % 5 == 0 { 3 } else { 0 };
            *m = Season { season, dropbacks: 200, sacks, started, scar: m.scar, ..Season::default() };
        }
        let before: Vec<_> = men.iter().map(|&i| (w.people[i].player.craft, w.people[i].player.attributes)).collect();
        let had: Vec<_> = men.iter().map(|&i| w.battered.men[&w.people[i].player.id].scar).collect();
        battered::day(&mut w, over);
        for (k, &i) in men.iter().enumerate() {
            let (p, m) = (&w.people[i].player, w.battered.men[&w.people[i].player.id]);
            assert_eq!(p.attributes, before[k].1, "a rating moved");
            let at = place(k) as f64 / (men.len() - 1) as f64;
            match (had[k], m.scar) {
                (None, Some((c, _))) => {
                    marked += 1;
                    assert!(k % 5 != 0 && at > 0.75 && composure(&w, i) < 10.0, "man {k}, place {at}");
                    let c = Craft::from_index(c as usize).unwrap();
                    assert!(p.craft.sev(c) > before[k].0.sev(c));
                }
                (Some(a), b) => {
                    assert_eq!(Some(a), b, "one a man, ever");
                    let c = Craft::from_index(a.0 as usize).unwrap();
                    let (now, was) = (p.craft.sev(c), before[k].0.sev(c));
                    assert!(now <= was, "a second beating left more");
                    worn += (now < was) as u32;
                }
                (None, None) => assert_eq!(p.craft, before[k].0),
            }
        }
    }
    println!("{marked} marked, {worn} clean years that wore one away");
    assert!(marked > 10 && worn > 10, "{marked} {worn}");
}
