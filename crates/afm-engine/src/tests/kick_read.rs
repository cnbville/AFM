//! What the league reads off a kicker's kicks (realism audit item 18): his
//! field goals and extra points made over the league's rate at their
//! distances count with his rating in every club's view of him, the
//! market's and the league table's.

use crate::game::kicking;
use crate::game::sim::Conditions;
use crate::positions::Position;
use crate::same::Same;
use crate::world::pro::kicks::{self, KICK_SEASONS, KICK_SLOPE, KICK_TRUST, KickRates};
use crate::world::pro::{self, Status, market};
use crate::world::{World, WorldOptions};

fn world() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// A man at a position on a club's roster, and his club.
fn on_a_club(w: &World, pos: Position) -> (usize, usize) {
    (0..w.people.len())
        .find_map(|i| {
            let p = &w.people[i];
            let c = p.pro.as_ref()?;
            (p.player.position == pos && c.status == Status::Roster).then_some((i, c.team?))
        })
        .expect("a man at the position on a club")
}

/// His season line's kicks: (tries, made) in each field goal band, then
/// extra points.
fn kicks_in(w: &mut World, i: usize, year: i32, fg: [(u32, u32); 4], xp: (u32, u32)) {
    let s = w.people[i].pro.as_mut().unwrap().season_mut(year);
    for b in 0..4 {
        s.stats.fg_att[b] = fg[b].0;
        s.stats.fg_made[b] = fg[b].1;
    }
    s.stats.xp_att = xp.0;
    s.stats.xp_made = xp.1;
}

const RATES: [f64; 4] = [0.95, 0.9, 0.8, 0.6];

#[test]
fn a_kickers_kicks_count_with_his_rating() {
    let mut w = world();
    let year = w.year;
    let (i, t) = on_a_club(&w, Position::K);
    w.people[i].pro.as_mut().unwrap().seasons.clear();
    // The season before last: 2 makes under the league's rate in 20 tries.
    kicks_in(&mut w, i, year - 2, [(5, 4), (5, 4), (5, 3), (5, 2)], (30, 30));
    // Last season: 1.1 kicks over it in 34 field goal tries.
    kicks_in(&mut w, i, year - 1, [(10, 10), (10, 9), (10, 7), (4, 2)], (40, 40));
    // Without the league's rates his kicks read nothing.
    let before = (kicks::seen(&w, i), pro::grade(&w, t, i), market::consensus(&w, i));
    assert_eq!(before.0, w.people[i].player.overall(), "kicks without the league's rates read nothing");
    w.market.kick_rates = (1..=2).map(|b| KickRates { year: year - b, fg: RATES, xp: 0.95 }).collect();
    let before_last = (4.0 + 4.0 + 3.0 + 2.0) - 5.0 * RATES.iter().sum::<f64>() + 30.0 * 0.05;
    let last = 28.0 - (10.0 * 0.95 + 10.0 * 0.9 + 10.0 * 0.8 + 4.0 * 0.6) + 40.0 * 0.05;
    let over = KICK_SEASONS[1] * last + KICK_SEASONS[2] * before_last;
    let tries = KICK_SEASONS[1] * 34.0 + KICK_SEASONS[2] * 20.0;
    let want = 100.0 * KICK_SLOPE * over / (tries + KICK_TRUST);
    let read = kicks::read(&w, i);
    assert!((read - want).abs() < 1e-9, "read {read}, want {want}");

    // Every view of him moves by the read: his club's, the market's, and
    // the league table's depth chart, which each club's need reads.
    assert!((kicks::seen(&w, i) - before.0 - read).abs() < 1e-9);
    assert!((pro::grade(&w, t, i) - before.1 - read).abs() < 1e-9);
    assert!((market::consensus(&w, i) - before.2 - read).abs() < 1e-9);
    pro::mirror(&mut w);
    let id = Some(i as u32);
    let m = w.nfl[t].depth[Position::K.index()].iter().find(|m| m.id == id).expect("him on the club's chart");
    assert!((m.rating - kicks::seen(&w, i)).abs() < 1e-9);

    // A bad season reads him down, and at the same rate over fewer tries,
    // less far.
    kicks_in(&mut w, i, year - 1, [(10, 8), (10, 8), (10, 6), (4, 2)], (40, 36));
    let bad = kicks::read(&w, i);
    assert!(bad < -10.0, "a season 7 kicks under the league's rate reads {bad}");
    kicks_in(&mut w, i, year - 1, [(5, 4), (5, 4), (5, 3), (2, 1)], (20, 18));
    let half = kicks::read(&w, i);
    assert!(half < 0.0 && half > bad, "half the tries at the same rate reads {half}, the whole season {bad}");

    // This season's kicks count with last season's.
    kicks_in(&mut w, i, year, [(4, 4), (4, 4), (4, 4), (2, 2)], (12, 12));
    assert!(kicks::read(&w, i) > half);
}

#[test]
fn only_a_kickers_kicks_are_read() {
    let mut w = world();
    let year = w.year;
    w.market.kick_rates = vec![KickRates { year: year - 1, fg: RATES, xp: 0.95 }];
    // A punter who kicked field goals reads nothing: his job is the punt.
    let (p, _) = on_a_club(&w, Position::P);
    kicks_in(&mut w, p, year - 1, [(10, 2), (10, 2), (10, 2), (10, 2)], (10, 5));
    assert_eq!(kicks::read(&w, p), 0.0);
    assert_eq!(kicks::seen(&w, p), w.people[p].player.overall());
    // Nor do kicks from a season the league kept no rates for (the
    // stand-in's, or before these were kept).
    let (k, _) = on_a_club(&w, Position::K);
    w.people[k].pro.as_mut().unwrap().seasons.clear();
    w.market.kick_rates.clear();
    kicks_in(&mut w, k, year - 1, [(10, 2), (10, 2), (10, 2), (10, 2)], (10, 5));
    assert_eq!(kicks::read(&w, k), 0.0);
}

#[test]
fn the_league_rates_come_from_the_seasons_lines() {
    let mut w = world();
    let year = w.year;
    let kickers: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            w.people[i].player.position == Position::K
                && w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster)
        })
        .take(2)
        .collect();
    assert_eq!(kickers.len(), 2);
    for &i in &kickers {
        w.people[i].pro.as_mut().unwrap().seasons.clear();
    }
    // A season on the stand-in books no kicks: no rates.
    kicks::set_rates(&mut w);
    assert!(w.market.kick_rates.is_empty());
    kicks_in(&mut w, kickers[0], year, [(10, 10), (10, 9), (10, 8), (4, 3)], (40, 39));
    kicks_in(&mut w, kickers[1], year, [(10, 9), (10, 8), (10, 7), (6, 3)], (30, 29));
    kicks::set_rates(&mut w);
    let r = w.market.kick_rates.iter().find(|r| r.year == year).expect("the season's rates");
    assert_eq!(r.fg, [19.0 / 20.0, 17.0 / 20.0, 15.0 / 20.0, 6.0 / 10.0]);
    assert_eq!(r.xp, 68.0 / 70.0);
    // Kept once a season, three seasons back at most.
    kicks::set_rates(&mut w);
    assert_eq!(w.market.kick_rates.iter().filter(|r| r.year == year).count(), 1);
    w.market.kick_rates.push(KickRates { year: year - 5, ..Default::default() });
    kicks::set_rates(&mut w);
    assert!(w.market.kick_rates.iter().all(|r| r.year > year - KICK_SEASONS.len() as i32));
}

/// `KICK_SLOPE` is the engine's own: a point of accuracy moves an NFL
/// kicker's make rate about 0.58 of a point at the league's mix of
/// distances (the real NFL's 2021-25 tries: about a quarter under 30
/// yards, 27% from 30-39, 29% from 40-49 and a fifth from 50 on).
#[test]
fn the_slope_is_the_engines() {
    let cond = Conditions { wind: 0.0, ..Default::default() };
    let make = |d: f64, acc: f64| {
        let sd = kicking::fg_spread(d, acc, 70.0, &cond);
        let posts = (3.083_f64 / d).same_atan().to_degrees();
        // The miss is normal in its angle: twice the normal's area out to the posts.
        2.0 * normal_cdf(posts / sd) - 1.0
    };
    let mix = [(25.0, 0.24), (35.0, 0.27), (45.0, 0.29), (53.0, 0.20)];
    let per_point: f64 = mix.iter().map(|&(d, s)| s * (make(d, 80.5) - make(d, 79.5))).sum();
    let slope = 1.0 / (100.0 * per_point);
    assert!(
        (slope - KICK_SLOPE).abs() < 0.25,
        "the engine's slope reads {slope:.2} rating points a point of make rate"
    );
}

fn normal_cdf(z: f64) -> f64 {
    // Abramowitz and Stegun 7.1.26 on the error function.
    let x = z.abs() / 2f64.sqrt();
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let y = 1.0
        - (((((1.061_405_429 * t - 1.453_152_027) * t) + 1.421_413_741) * t - 0.284_496_736) * t + 0.254_829_592)
            * t
            * (-x * x).same_exp();
    if z >= 0.0 { 0.5 * (1.0 + y) } else { 0.5 * (1.0 - y) }
}
