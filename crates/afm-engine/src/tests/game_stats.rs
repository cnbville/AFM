//! The game's stat book.

use rayon::prelude::*;
use std::collections::HashSet;

use crate::game::quick_game;
use crate::game::synthetic::synthetic_league;
use crate::player::Level;

/// Every player's line lands on his own team, so no player shows up on
/// both sides of a box score. Interception returns used to book the
/// defense's return blockers (and the offense men they blocked, and an
/// offense man forcing the returner's fumble) on the wrong team: about
/// three lines a game, and in the world 2% of season rows named the
/// opponent.
#[test]
fn player_lines_stay_on_their_own_team() {
    for level in [Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 32, 7);
        let mut ints = 0;
        for g in 0..60 {
            let h = (g * 7) % 32;
            let a = (g * 13 + 5) % 32;
            let a = if a == h { (a + 1) % 32 } else { a };
            let res = quick_game(&teams[h], &teams[a], level, 7_000_003 + g as u64);
            let s = &res.stats;
            ints += s.plays.iter().filter(|r| r.interception).count();
            let roster = [&teams[h], &teams[a]].map(|t| t.players.iter().map(|p| p.id).collect::<HashSet<u32>>());
            for side in 0..2 {
                for id in s.players[side].keys() {
                    assert!(
                        !s.players[1 - side].contains_key(id),
                        "{level:?} game {g}: player {id} has a line on both sides"
                    );
                    assert!(roster[side].contains(id), "{level:?} game {g}: player {id} booked for the other team");
                }
            }
        }
        // The case that broke it has to come up.
        assert!(ints >= 20, "{level:?}: only {ints} interceptions in 60 games");
    }
}

/// Chemistry (X5): the same offense completes more with its receivers in
/// step with the quarterback than with a cold group, by a few points, and a
/// cold secondary gives up more. Typical chemistry changes nothing.
/// Measured over four leagues, since the gap depends on the roster: over
/// 8 leagues (2026-11-16) it ran 2.0 to 3.5 points with the 99 wall and
/// -0.3 to 4.1 without it (mean 2.1), once elite men's ratings came out as
/// uneven as anyone's. One league tests its own quarterback and receivers
/// more than chemistry. Read on 8 leagues: on 40 (2026-12-09, over engine
/// gaps item 23) the gap ran 0.07 to 3.9 points a league, mean 2.1 and
/// spread 1.0, so 4 leagues put the 1-point floor only two of their spreads
/// under the mean, and a change that only moves the random stream read 0.95
/// on seeds 31-34 (8 read 1.5). Read on 24 leagues since 2026-12-30: nearly
/// all of a league's spread is the luck of its 240 games, so 8 leagues were
/// sure to 0.35 points and read 0.85 where 40 others read 1.74 (24 are sure
/// to 0.2).
#[test]
fn chemistry_moves_completions_a_little() {
    use crate::positions::Position;
    let level = Level::NFL;
    let with = |chem: f32, pos: &[Position], t: &crate::game::roster::GameTeam| {
        let mut t = t.clone();
        for p in t.players.iter_mut().filter(|p| pos.contains(&p.position) || p.position == Position::QB) {
            p.chem = chem;
        }
        t
    };
    let rate = |off: &crate::game::roster::GameTeam, def: &crate::game::roster::GameTeam| {
        let (mut c, mut a) = (0u32, 0u32);
        for g in 0..120u64 {
            let res = quick_game(off, def, level, 91_000 + g);
            for r in res.stats.plays.iter().filter(|r| r.offense == 0 && r.target.is_some()) {
                a += 1;
                c += r.complete as u32;
            }
        }
        c as f64 / a.max(1) as f64
    };
    let recv = [Position::WR, Position::TE, Position::RB];
    let leagues = 24;
    let (warm, cold) = (31..31 + leagues)
        .into_par_iter()
        .map(|seed| {
            let teams = synthetic_league(level, 2, seed);
            (rate(&with(0.95, &recv, &teams[0]), &teams[1]), rate(&with(0.05, &recv, &teams[0]), &teams[1]))
        })
        .collect::<Vec<_>>()
        .iter()
        .fold((0.0, 0.0), |(w, c), (x, y)| (w + x / leagues as f64, c + y / leagues as f64));
    let gap = warm - cold;
    assert!(gap > 0.01 && gap < 0.08, "warm {warm:.3} cold {cold:.3}");
}

/// Tackles and tackles for loss go in the book the way a box score keeps
/// them (realism audit item 3). A tackle is one man's or two men's: one man
/// has a solo, two have an assist each and no solo. A tackle for loss is a
/// loss of half a yard or more, since yards go in the book whole. Every
/// man in the pile used to get credit, the first man a solo, and any loss
/// counted, even an inch: with the block's straight read of a rating gap
/// that made a 196-tackle season and one of 52.7 tackles for loss.
///
/// The pro book has a second way to write two men, a tackle with an assist
/// (the front seven's share): the first man keeps his tackle and the second
/// has an assist. It is written for the helper a runner fell into in his
/// block (`PlayRecord::helped`) and for a shared loss, where the first man
/// also has the whole tackle for loss. The college book has one form and
/// no helper (`rules::helper_form`).
#[test]
fn tackles_and_losses_are_kept_like_a_box_score() {
    use crate::game::stats::PlayType;
    for level in [Level::FBS, Level::NFL] {
        let pro = crate::game::rules::helper_form(level);
        let teams = synthetic_league(level, 32, 7);
        let (mut shared, mut inches, mut helpers, mut shared_losses) = (0, 0, 0, 0);
        for g in 0..48 {
            let h = (g * 7) % 32;
            let a = (g * 13 + 5) % 32;
            let a = if a == h { (a + 1) % 32 } else { a };
            let res = quick_game(&teams[h], &teams[a], level, 7_400_003 + g as u64);
            let s = &res.stats;
            let (mut solo, mut assists, mut losses) = (0u32, 0u32, 0.0f64);
            // The whole tackles for loss the first men of shared losses have.
            let mut whole: std::collections::HashMap<u32, f64> = Default::default();
            // A play called back and a try are in the log, not in the book.
            for r in s.plays.iter().filter(|r| !r.nullified && r.kind != PlayType::TwoPoint) {
                let n = r.tacklers.len();
                assert!(n <= 2, "{level:?} game {g}: {n} men credited with one tackle");
                let loss = matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Scramble) && r.lost();
                // A helper is the second of two men, and only in a book
                // with a line for him; the tackle is the first man's.
                assert!(!r.helped || (pro && n == 2), "{level:?} game {g}: a helper on a tackle by {n}");
                assert_eq!(r.tackled_by().len(), n - r.helped as usize, "{level:?} game {g}");
                helpers += r.helped as u32;
                if n == 1 {
                    solo += 1;
                } else if n == 2 && pro && (r.helped || loss) {
                    // A tackle with an assist.
                    solo += 1;
                    assists += 1;
                    shared += 1;
                    if loss {
                        shared_losses += 1;
                        *whole.entry(r.tacklers[0]).or_default() += 1.0;
                    }
                } else {
                    assists += n as u32;
                    shared += (n == 2) as u32;
                }
                // A sack is a tackle for loss for the men who share it; any
                // other loss on a scrimmage play is one for its tacklers.
                if !r.sackers.is_empty() {
                    losses += 1.0;
                }
                if matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Scramble) && n > 0 {
                    losses += r.lost() as u32 as f64;
                    inches += (r.yards < 0.0 && !r.lost()) as u32;
                }
            }
            let lines = || s.players.iter().flat_map(|side| side.values());
            assert_eq!(lines().map(|l| l.tackles).sum::<u32>(), solo, "{level:?} game {g}: solo tackles");
            assert_eq!(lines().map(|l| l.assists).sum::<u32>(), assists, "{level:?} game {g}: assists");
            let booked: f64 = lines().map(|l| l.tfl).sum();
            assert!((booked - losses).abs() < 1e-6, "{level:?} game {g}: {booked} tackles for loss, {losses} losses");
            // The first man of a shared loss has all of it in the pro book.
            for (id, n) in whole {
                let got: f64 = s.players.iter().filter_map(|side| side.get(&id)).map(|l| l.tfl).sum();
                assert!(got >= n - 1e-6, "{level:?} game {g}: {got} tackles for loss for the first man of {n} shared");
            }
        }
        // Both cases have to come up.
        assert!(shared >= 400, "{level:?}: only {shared} shared tackles in 48 games");
        assert!(inches >= 20, "{level:?}: only {inches} losses under half a yard in 48 games");
        // The pro book names helpers and writes its shared losses; the
        // college book has neither.
        if pro {
            assert!(helpers >= 120, "{level:?}: only {helpers} helpers in 48 games");
            // About 21 of them; 24 games gave as few as 4.
            assert!(shared_losses >= 10, "{level:?}: only {shared_losses} shared losses in 48 games");
        } else {
            assert_eq!(helpers, 0, "{level:?}: a helper in a book with no line for him");
        }
    }
}

/// A pressure is a hurry, a hit or a sack on a man's line, as the NFL's
/// charters keep it, and a rush snap is once a dropback he rushed, blocked
/// or not (realism audit item 3, the pass rush lane). The book counted only
/// the men first near the passer as pressures, and a rush snap a pass block,
/// so a blitzer nobody blocked had no rush.
#[test]
fn a_sack_or_a_hit_is_a_pressure_on_his_line() {
    use crate::game::stats::PlayType;
    use std::collections::HashMap;
    let teams = synthetic_league(Level::NFL, 32, 7);
    let mut late = 0;
    let mut free = 0;
    // 12 games until the FBS passing lane: a screen's free rushers no longer
    // count as hits, so the case comes up less often.
    for g in 0..18 {
        let h = (g * 7) % 32;
        let a = (g * 13 + 5) % 32;
        let a = if a == h { (a + 1) % 32 } else { a };
        let res = quick_game(&teams[h], &teams[a], Level::NFL, 7_500_003 + g as u64);
        let s = &res.stats;
        let mut want: HashMap<u32, u32> = HashMap::new();
        let mut rushes: HashMap<u32, u32> = HashMap::new();
        for r in s.plays.iter().filter(|r| !r.nullified && r.kind != PlayType::TwoPoint) {
            // A rush snap: once a dropback for every man who rushed, blocked
            // or not.
            let mut rush: Vec<u32> = r.on_field[1]
                .iter()
                .take(16)
                .enumerate()
                .filter(|&(k, _)| (r.rushed >> k) & 1 == 1)
                .map(|(_, &id)| id)
                .collect();
            free += rush.iter().filter(|&&id| !r.blocks.iter().any(|b| b.1 == id && b.2)).count();
            rush.extend(r.blocks.iter().filter(|b| b.2).map(|b| b.1));
            rush.sort_unstable();
            rush.dedup();
            for id in rush {
                *rushes.entry(id).or_default() += 1;
            }
            let mut men: Vec<u32> =
                r.pressures.iter().chain(&r.hits).chain(r.sackers.iter().take(2)).copied().collect();
            men.sort_unstable();
            men.dedup();
            late += men.iter().filter(|id| !r.pressures.contains(id)).count();
            for id in men {
                *want.entry(id).or_default() += 1;
            }
        }
        for (id, l) in s.players.iter().flat_map(|side| side.iter()) {
            assert_eq!(l.pressures, want.get(id).copied().unwrap_or(0), "game {g}: pressures of {id}");
            assert!(l.sacks <= l.pressures as f64, "game {g}: {id} has {} sacks on {} pressures", l.sacks, l.pressures);
            assert_eq!(l.rush_snaps, rushes.get(id).copied().unwrap_or(0), "game {g}: rush snaps of {id}");
            assert!(l.rush_wins <= l.rush_snaps, "game {g}: {id} won {} of {} rushes", l.rush_wins, l.rush_snaps);
        }
    }
    // The cases have to come up.
    assert!(late >= 30, "only {late} hits or sacks by a man not first near the passer in 18 games");
    assert!(free >= 30, "only {free} rushes nobody blocked in 18 games");
}

/// Every block is on the play log however it ended: each rep the line chart
/// draws has its row. The log kept only the blocks a man shed and those
/// still on at the whistle, so a stalk block the carrier ran past, a screen
/// blocker's release, a block on a man who went down and a combination
/// block a man climbed off were on no record.
#[test]
fn every_block_is_on_the_play_log() {
    use crate::game::chart::Rep;
    use crate::game::{GameSetup, play_game};
    let teams = synthetic_league(Level::NFL, 4, 41);
    let (mut reps, mut help, mut climbs) = (0, 0, 0);
    for g in 0..2u64 {
        let mut s = GameSetup::new(&teams[g as usize], &teams[g as usize + 1], Level::NFL, 5_100 + g);
        s.keep = true;
        for r in &play_game(&s).stats.plays {
            let Some(chart) = &r.line else { continue };
            let row = |b: u32, d: u32, pass: bool, secs: f64| (b, d, pass, Rep::tenths(secs));
            let mut rows: Vec<_> = r.blocks.iter().map(|b| row(b.0, b.1, b.2, b.4)).collect();
            for x in &chart.reps {
                let at = rows.iter().position(|&y| y == (x.blocker, x.defender, x.pass(), x.t));
                let at = at.unwrap_or_else(|| panic!("game {g} play {}: {x:?} is on no record, {rows:?}", r.n));
                rows.swap_remove(at);
            }
            reps += chart.reps.len();
            // The second man of a double team has a row of his own, and the
            // one who climbs off it to a linebacker has both blocks.
            help += r.help.len();
            climbs += r.help.iter().filter(|h| r.blocks.iter().any(|b| b.0 == h.0 && b.1 != h.1)).count();
        }
    }
    assert!(reps > 1_000 && help > 50 && climbs > 5, "{reps} blocks, {help} on a double team, {climbs} climbs");
}

/// A man's snap counts once however many men he blocked in turn, as
/// charting counts it: a block a man climbs off to lose the next is a lost
/// snap, a pass block that lasts 2.5 seconds is won, and a pressure is
/// charged once and to the man whose rusher it was, not to his help.
#[test]
fn a_blocking_snap_counts_once() {
    use crate::game::stats::{BlockRep, GameStats, PlayRecord, PlayType};
    let (lg, lt, rb, dt, lb, edge) = (50, 51, 52, 60, 61, 62);
    let play = |kind: PlayType| {
        let mut r = PlayRecord::new(1, 1, 600.0, 0, kind);
        r.on_field = [vec![lg, lt, rb], vec![dt, lb, edge]];
        r
    };
    let line = |r: &PlayRecord, side: usize, id: u32| {
        let mut s = GameStats::default();
        s.book(r);
        s.players[side].get(&id).cloned().unwrap_or_default()
    };

    // A combination block on a run: he has the tackle, then loses the
    // linebacker. His help on the end is a snap of its own man's.
    let mut r = play(PlayType::Run);
    r.carrier = Some(rb);
    r.yards = 6.0;
    r.blocks = vec![(lg, dt, false, true, 1.0, false), (lg, lb, false, false, 0.8, false)];
    r.help = vec![(lt, dt, false, true, 1.0, false)];
    let (g, t) = (line(&r, 0, lg), line(&r, 0, lt));
    assert_eq!((g.rb_snaps, g.rb_wins, t.rb_snaps, t.rb_wins), (1, 0, 1, 1));
    assert_eq!(
        (r.beat_block(dt, false), r.beat_block(lb, false), r.beat_block(edge, false)),
        (Some(false), Some(true), None)
    );
    // The man he has makes the stop at the line anyway: neither won it.
    r.yards = 1.0;
    r.tacklers = vec![dt];
    assert_eq!((line(&r, 0, lt).rb_wins, r.beat_block(dt, false)), (0, Some(true)));

    // A rusher beats a double team and sacks him; the tackle held the end
    // three seconds before he came off and hurried it too.
    let mut r = play(PlayType::Sack);
    r.sackers = vec![dt];
    r.pressures = vec![dt, edge];
    r.rushed = 0b101;
    r.blocks = vec![(lg, dt, true, false, 1.9, true), (lt, edge, true, false, 3.0, true)];
    r.help = vec![(rb, dt, true, false, 1.9, false)];
    let lost = BlockRep { held: false, win: false, pressure: true, hit: false, sack: true };
    assert_eq!(r.block_rep(lg, true), Some(lost));
    assert_eq!(r.block_rep(rb, true), Some(BlockRep { pressure: false, sack: false, ..lost }));
    assert_eq!(r.block_rep(lt, true), Some(BlockRep { sack: false, ..lost }));
    let at = |id: u32| {
        let l = line(&r, 0, id);
        (l.pb_snaps, l.pb_wins, l.pressures_allowed, l.sacks_allowed)
    };
    assert_eq!([at(lg), at(rb), at(lt)], [(1, 0, 1, 1.0), (1, 0, 0, 0.0), (1, 0, 1, 0.0)]);
    let rush = |id: u32| {
        let l = line(&r, 1, id);
        (l.rush_snaps, l.rush_wins, l.pressures)
    };
    assert_eq!([rush(dt), rush(edge)], [(1, 1, 1), (1, 0, 1)]);
    // Held to 2.5 seconds with nobody home, the snap is his.
    r.pressures.clear();
    assert_eq!(
        r.block_rep(lt, true),
        Some(BlockRep { held: false, win: true, pressure: false, hit: false, sack: false })
    );
}

/// The unlock (developer's loop DL12): the block that sprang a long
/// designed run is an offensive man's on a run of 10 yards or more, double
/// teams and chips are drawn only on dropbacks, and each man's line adds up
/// to the play log.
#[test]
fn the_unlock_is_on_the_play_log_and_the_lines() {
    use crate::game::stats::{PlayType, SPRUNG_RUN};
    use crate::positions::Position;
    use std::collections::HashMap;
    let teams = synthetic_league(Level::NFL, 32, 7);
    let (mut sprung, mut long, mut doubles, mut chips) = (0, 0, 0, 0);
    let mut by_pos: HashMap<Position, u32> = HashMap::new();
    for g in 0..12 {
        let h = (g * 7) % 32;
        let a = (g * 13 + 5) % 32;
        let a = if a == h { (a + 1) % 32 } else { a };
        let res = quick_game(&teams[h], &teams[a], Level::NFL, 7_700_003 + g as u64);
        let pos: HashMap<u32, Position> =
            teams[h].players.iter().chain(&teams[a].players).map(|p| (p.id, p.position)).collect();
        let s = &res.stats;
        let mut want: HashMap<u32, [u32; 3]> = HashMap::new();
        for r in &s.plays {
            let run = r.kind == PlayType::Run && !r.nullified && r.yards >= SPRUNG_RUN;
            long += run as u32;
            if let Some(b) = r.sprung {
                assert!(run, "game {g} play {}: sprung on a {:?} of {:.1} yards", r.n, r.kind, r.yards);
                assert!(
                    r.on_field[0].contains(&b) && r.carrier != Some(b),
                    "game {g} play {}: {b} isn't a blocker",
                    r.n
                );
                want.entry(b).or_default()[0] += 1;
                *by_pos.entry(pos[&b]).or_default() += 1;
                sprung += 1;
            }
            assert!(r.rushed != 0 || r.doubles | r.chips == 0, "game {g} play {}: a double or chip with no rush", r.n);
            if r.nullified || r.kind == PlayType::TwoPoint {
                continue;
            }
            for id in r.defenders_in(r.doubles) {
                want.entry(id).or_default()[1] += 1;
                doubles += 1;
            }
            for id in r.defenders_in(r.chips) {
                want.entry(id).or_default()[2] += 1;
                chips += 1;
            }
        }
        for (id, l) in s.players.iter().flat_map(|side| side.iter()) {
            let w = want.get(id).copied().unwrap_or_default();
            assert_eq!([l.sprung, l.doubles, l.chips], w, "game {g}: sprung, doubles and chips of {id}");
        }
    }
    eprintln!("{sprung} of {long} runs of 10+ sprung, by {by_pos:?}; {doubles} doubles, {chips} chips");
    // The cases have to come up, and some long runs are the back's own.
    assert!(sprung >= 10 && sprung < long, "{sprung} of {long} runs of 10+ sprung in 12 games");
    assert!(doubles >= 30, "only {doubles} double teams in 12 games");
    assert!(chips > 0, "no chips in 12 games");
}

/// A throw is charged to the man responsible in the coverage, as the
/// charters chart it: in man coverage the man on the target however far
/// he trails, so a beaten defender stays in the book (the heavy Mike lane:
/// a slow-turning linebacker dropped out of it past 4 yards and looked
/// thrown at less). Nearly every man-coverage throw to a receiver has its
/// man; the rest are a bust's free man found by the nearest defender.
#[test]
fn a_throw_is_charged_to_the_man_on_him() {
    let teams = synthetic_league(Level::NFL, 32, 11);
    let (mut man, mut man_charged, mut far) = (0, 0, 0);
    for g in 0..40 {
        let h = (g * 7) % 32;
        let a = (g * 13 + 5) % 32;
        let a = if a == h { (a + 1) % 32 } else { a };
        let res = quick_game(&teams[h], &teams[a], Level::NFL, 11_000_003 + g as u64);
        let roster = [&teams[h], &teams[a]].map(|t| t.players.iter().map(|p| p.id).collect::<HashSet<u32>>());
        for r in &res.stats.plays {
            if r.nullified || r.kind != crate::game::stats::PlayType::Pass || r.throw_away || r.target.is_none() {
                continue;
            }
            let home_off = roster[0].contains(&r.passer.unwrap_or(u32::MAX));
            let def = if home_off { &roster[1] } else { &roster[0] };
            if let Some(d) = r.defender {
                assert!(def.contains(&d), "a throw charged to a man of the offense");
            }
            if r.coverage_man && r.pbu.is_none() {
                man += 1;
                if r.defender.is_some() {
                    man_charged += 1;
                    if r.separation > 4.0 {
                        far += 1;
                    }
                }
            }
        }
    }
    let share = man_charged as f64 / man as f64;
    eprintln!("man-coverage throws {man}, charged {share:.3}, charged past 4 yards of separation {far}");
    assert!(man > 300, "{man} man-coverage throws");
    assert!(share > 0.9, "man-coverage throws charged {share:.3}");
    assert!(far > 0, "a man who trails past 4 yards is still charged");
}
