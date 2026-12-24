//! The kicking game (engine gaps lane EG3): the staff's field goal estimate
//! moves with the distance and the weather as the kick does, and the coach's
//! punt value reads where a real punt from there leaves the ball.

use crate::game::Conditions;
use crate::game::calling::punt_start;
use crate::game::flow::fg_make_in;
use crate::game::kicking::{fg_all_out, fg_reach, posts_half};
use crate::game::synthetic::synthetic_league;
use crate::player::Level;
use crate::positions::Position;

fn windy(wind: f64) -> Conditions {
    Conditions { wind, ..Conditions::default() }
}

/// The estimate falls with the distance, and a 15 mph wind in his face
/// costs him reach and makes against the same wind at his back and against
/// a calm day (engine gaps items 11 and 14).
#[test]
fn the_field_goal_estimate_reads_distance_and_wind() {
    for level in [Level::HS, Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 2, 7);
        let k = teams[0].players.iter().find(|p| p.position == Position::K).expect("a kicker");
        let calm = Conditions::default();
        let make: Vec<f64> = [25.0, 40.0, 50.0, 58.0].iter().map(|&d| fg_make_in(k, d, 0.0, &calm, 0.0)).collect();
        assert!(make.windows(2).all(|w| w[0] > w[1]), "{level:?}: estimate by distance {make:?}");
        let blow = windy(15.0);
        let into = fg_make_in(k, 50.0, 0.0, &blow, -1.0);
        let behind = fg_make_in(k, 50.0, 0.0, &blow, 1.0);
        assert!(
            into < behind && into < make[2],
            "{level:?}: 50 yards into {into:.3}, calm {:.3}, behind {behind:.3}",
            make[2]
        );
        assert!(fg_reach(k, &blow, -1.0) < fg_reach(k, &calm, 0.0), "{level:?}: a headwind shortens his reach");
    }
}

/// The coach's punt value starts the other team where a punt from there
/// really leaves them (nflverse 2024-25): a 41-yard net from deep in his
/// end, and about 88 yards out once he punts from their side of midfield,
/// not a touchback.
#[test]
fn the_punt_value_starts_where_punts_land() {
    assert_eq!(punt_start(40.0), 88.0);
    assert_eq!(punt_start(53.0), 88.0);
    assert_eq!(punt_start(70.0), 71.0);
    assert!(punt_start(80.0) < punt_start(60.0));
}

/// The rush on a field goal sells out more often the longer the kick, as
/// real blocks rise with the distance; it stays a minority call.
#[test]
fn the_field_goal_rush_sells_out_more_on_long_kicks() {
    assert!(fg_all_out(25.0) < fg_all_out(40.0) && fg_all_out(40.0) < fg_all_out(55.0));
    assert!(fg_all_out(70.0) <= 0.7 && fg_all_out(10.0) >= 0.03);
}

/// A kickoff fair caught inside the 25 (college from 2018) is the deep
/// man's catch: the line names him, and it is no return in his book
/// (sanity check, small bugs: "Returned 0 yards by #0").
#[test]
fn a_kickoff_fair_catch_names_its_catcher_and_is_no_return() {
    use crate::game::{PlayType, quick_game};
    let teams = synthetic_league(Level::FBS, 24, 77);
    let mut fair = 0;
    for g in 0..12 {
        let res = quick_game(&teams[2 * g], &teams[2 * g + 1], Level::FBS, 4_400_000 + g as u64);
        let kicks: Vec<_> = res.stats.plays.iter().filter(|r| r.kind == PlayType::Kickoff).collect();
        for r in &kicks {
            assert!(!r.why.contains("#0"), "{}", r.why);
            if r.fair_catch {
                fair += 1;
                let id = r.returner.expect("a fair catch is the deep man's");
                assert!(r.why.starts_with(&format!("Fair catch by #{id} ")), "{}", r.why);
                assert!(!r.touchback && r.return_yards == 0.0, "{}", r.why);
            }
        }
        // His book counts the kicks he brought out, never one he fair caught.
        let booked: u32 = res.stats.players.iter().flat_map(|t| t.values()).map(|l| l.kr).sum();
        let returned = kicks.iter().filter(|r| r.returner.is_some() && !r.fair_catch).count() as u32;
        assert_eq!(booked, returned);
    }
    assert!(fair > 0, "no kickoff was fair caught in 12 games");
}

/// A returner fields the punts he can get under, so where a punt lands
/// decides what comes of it (college kicking, 2026-12-24): college punts end
/// every way real ones do, a fair share of them never fielded, and college
/// kickers seldom miss an extra point.
#[test]
fn college_kicks_end_every_way_real_ones_do() {
    use crate::game::{PlayType, quick_game};
    let teams = synthetic_league(Level::FBS, 32, 23);
    let (mut punts, mut back, mut fair, mut bounced, mut out, mut tb) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut tries, mut good) = (0.0, 0.0);
    for g in 0..120u64 {
        let h = (g as usize * 7) % 32;
        let a = (g as usize * 11 + 3) % 32;
        let a = if a == h { (a + 1) % 32 } else { a };
        let res = quick_game(&teams[h], &teams[a], Level::FBS, 4_600_000 + g);
        for p in res.stats.plays.iter().filter(|p| !p.nullified && !p.blocked) {
            if p.kind == PlayType::ExtraPoint {
                tries += 1.0;
                good += f64::from(u8::from(p.kick_good));
            }
            if p.kind != PlayType::Punt || p.tend.muffed {
                continue;
            }
            punts += 1.0;
            match () {
                _ if p.touchback => tb += 1.0,
                _ if p.fair_catch => fair += 1.0,
                _ if p.why.contains("out of bounds") => out += 1.0,
                _ if p.returner.is_some() => back += 1.0,
                _ => bounced += 1.0,
            }
        }
    }
    let share = |x: f64| x / punts;
    // This league's scaled men cover worse than a world's (0.49 come back and
    // 0.15 are fair caught, against 0.34 and 0.28 on a world's own teams), so
    // the bands are wide; every punt outside the 10 used to be fielded and
    // none went out.
    assert!((0.25..0.6).contains(&share(back)), "{:.3} of punts returned", share(back));
    assert!((0.08..0.42).contains(&share(fair)), "{:.3} fair caught", share(fair));
    assert!((0.12..0.4).contains(&share(bounced)), "{:.3} downed", share(bounced));
    assert!(share(out) > 0.02 && share(tb) > 0.01, "{:.3} out, {:.3} touchbacks", share(out), share(tb));
    assert!(good / tries > 0.93, "{:.3} of extra points made", good / tries);
}

/// The posts look narrower from the hash, and the more so the shorter the
/// kick.
#[test]
fn the_hash_takes_some_of_the_posts() {
    let part = |d: f64| posts_half(d, 6.67) / posts_half(d, 0.0);
    assert!(part(20.0) < part(35.0) && part(35.0) < part(50.0) && part(50.0) < 1.0);
    assert!(part(20.0) > 0.85);
}

/// A muffed punt is a live ball (engine gaps, the muff): the punting team
/// falls on some and the return team keeps others, the punting team never
/// runs with one, and a muff keeps its loose ball on the play log without
/// being a fumble in the box score.
#[test]
fn a_muffed_punt_is_a_live_ball() {
    use crate::game::sim::FumbleHow;
    use crate::game::{PlayType, quick_game};
    let (mut muffs, mut kept, mut lost) = (0, 0, 0);
    for level in [Level::NFL, Level::FBS] {
        let teams = synthetic_league(level, 32, 21);
        for g in 0..100u64 {
            let h = (g as usize * 7) % 32;
            let a = (g as usize * 11 + 3) % 32;
            let a = if a == h { (a + 1) % 32 } else { a };
            let res = quick_game(&teams[h], &teams[a], level, 4_500_000 + g);
            for p in res.stats.plays.iter().filter(|p| p.kind == PlayType::Punt && p.tend.muffed && !p.nullified) {
                muffs += 1;
                let note = p.fumble.expect("a muff keeps its loose ball");
                assert_eq!(note.how, FumbleHow::Muff, "{}", p.why);
                assert!(p.fumbled.is_none() && !p.fair_catch, "{}", p.why);
                assert!(p.why.contains("muffed"), "{}", p.why);
                match p.recovered.map(|id| p.side_of(id) == Some(p.offense)) {
                    Some(true) => {
                        lost += 1;
                        assert_eq!(note.ran, 0.0, "the punting team ran with a muff: {}", p.why);
                    }
                    Some(false) => kept += 1,
                    None => {}
                }
            }
        }
    }
    assert!(muffs >= 15, "only {muffs} muffed punts in 200 games");
    assert!(lost >= 3 && kept >= 3, "the punting team fell on {lost} of {muffs} muffs, the return team on {kept}");
}

/// The staff's kickoff call reads its returner, its leg, the book and its
/// habit: a dangerous returner gets the touchback more often, a leg that
/// can't reach the end zone drops it short with hang, a book where the fair
/// catch is the spot of the catch makes the hang kick worth more, and a
/// staff that likes it kicks it more (engine gaps item 19's follow-on).
#[test]
fn the_staffs_kickoff_call_reads_the_returner_the_leg_and_the_book() {
    use crate::attributes::Attr;
    use crate::game::Rules;
    use crate::game::kicking::{KickTeams, kick_call};
    use crate::game::sim::Mood;
    use crate::rng::Rng;
    let teams = synthetic_league(Level::FBS, 2, 31);
    let kicker = teams[0].players.iter().position(|p| p.position == Position::K).expect("a kicker");
    let mut kick_on = vec![kicker];
    kick_on.extend((0..teams[0].players.len()).filter(|&i| i != kicker).take(10));
    let ret_on: Vec<usize> = (0..11).collect();
    let energy = [vec![1.0; teams[0].players.len()], vec![1.0; teams[1].players.len()]];
    let hurt = [vec![None; teams[0].players.len()], vec![None; teams[1].players.len()]];
    let placed = |kick: &[crate::game::GamePlayer], ret: &[crate::game::GamePlayer], year: i32, lean: f64| {
        let k = KickTeams {
            kick,
            ret,
            kick_on: kick_on.clone(),
            ret_on: ret_on.clone(),
            snapper: 0,
            holder: 0,
            energy: [&energy[0], &energy[1]],
            hurt: [&hurt[0], &hurt[1]],
            mood: Mood::default(),
            kick_deep: 0.0,
            style: 0,
            surprise: false,
        };
        let rules = Rules::for_year(Level::FBS, year, false);
        let mut rng = Rng::new(5);
        let n = 4000;
        (0..n).filter(|_| kick_call(&k, &rules, &Conditions::default(), 0.0, lean, false, &mut rng) != 1).count() as f64
            / n as f64
    };
    let (kick, ret) = (&teams[0].players[..], &teams[1].players[..]);
    let base = placed(kick, ret, 2025, 0.0);
    let mut fast = ret.to_vec();
    for a in [Attr::Speed, Attr::Elusiveness] {
        let v = fast[0].attrs.get(a);
        fast[0].attrs.set(a, (v + 20.0).min(99.0));
    }
    let mut weak = kick.to_vec();
    weak[kicker].attrs.set(Attr::KickPower, 20.0);
    let danger = placed(kick, &fast, 2025, 0.0);
    let short_leg = placed(&weak, ret, 2025, 0.0);
    let spot_rule = placed(kick, ret, 2017, 0.0);
    let likes = placed(kick, ret, 2025, 2.0);
    assert!(base > 0.1 && base < 0.7, "typical staff places {base:.3}");
    assert!(danger < base, "a dangerous returner: {danger:.3} against {base:.3}");
    assert!(short_leg > 0.9, "a leg that can't reach the end zone: {short_leg:.3}");
    assert!(spot_rule > base, "fair catch at the spot: {spot_rule:.3} against {base:.3}");
    assert!(likes > base, "a staff that likes the hang kick: {likes:.3} against {base:.3}");
}

/// Where a kickoff comes down by the book (kickoff lane, 2026-12-09): in
/// high school (NFHS) a kick that breaks the plane of the goal line is dead
/// for a touchback, so nobody returns one out of the end zone, where a
/// college returner may; and the weaker high school leg comes down short of
/// the college one.
#[test]
fn kickoffs_follow_each_levels_book() {
    use crate::game::{PlayType, quick_game};
    let mut length = [0.0f64; 2];
    for (n, level) in [Level::HS, Level::FBS].into_iter().enumerate() {
        // 16 games: 12 gave about 100 kickoffs, right at the bar, so any
        // change to scoring tipped it (realism audit item 16's fewer flags
        // gave 100).
        let teams = synthetic_league(level, 32, 91);
        let (from, mut kicks, mut deep) = (if level == Level::HS { 40.0 } else { 35.0 }, 0, 0);
        for g in 0..16 {
            let res = quick_game(&teams[2 * g], &teams[2 * g + 1], level, 4_600_000 + g as u64);
            let mut after_safety = false;
            for p in res.stats.plays.iter().filter(|p| !p.nullified) {
                let free = std::mem::replace(&mut after_safety, p.safety);
                if p.kind != PlayType::Kickoff || free || p.call != "kickoff" {
                    continue;
                }
                kicks += 1;
                length[n] += p.kick_distance;
                // Where it landed by the usual spot, only to count the deep
                // ones: a foul on a score is marked off on the kickoff (the
                // 25 after a celebration penalty), and the record doesn't
                // carry the spot, so the rule reads the kick's own landing:
                // a returner's call on a kick into the end zone
                // (`deep_kick`) is one a high school returner never gets.
                if 100.0 - from - p.kick_distance < -0.5 {
                    deep += 1;
                }
                if level == Level::HS {
                    assert!(p.tend.deep_kick.is_none(), "a high school kick into the end zone came out: {}", p.why);
                }
            }
        }
        assert!(kicks > 100 && deep > 0, "{level:?}: {kicks} kickoffs, {deep} into the end zone");
        length[n] /= kicks as f64;
    }
    assert!(length[0] + 8.0 < length[1], "high school kicks {:.1} yards, college {:.1}", length[0], length[1]);
}
