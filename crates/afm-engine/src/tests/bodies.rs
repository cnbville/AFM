//! Update 3, lane 1: bodies and the speed core.

use super::{mean, prospects};
use crate::attributes::Attr;
use crate::body::{Drills, body_now, combine_size, fill_share, forty_weight, play_speed};
use crate::development::{SeasonContext, declines, develop_season, unrelated};
use crate::player::{Level, Player, PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;

/// Fixed ids: a player's fill is drawn from his id, and an id left open comes
/// from a counter every test shares, so the men would change with the order
/// the tests run in.
fn at(pos: Position, n: usize, seed: &str) -> Vec<Player> {
    let mut rng = Rng::new(seed);
    (1..=n as u32)
        .map(|id| {
            generate_prospect(&mut rng, ProspectOptions { id: Some(id), position: Some(pos), ..Default::default() })
        })
        .collect()
}

fn shares(players: &[Player], age: f64) -> Vec<f64> {
    let mut v: Vec<f64> = players.iter().map(|p| fill_share(p, age)).collect();
    v.sort_by(f64::same_cmp);
    v
}

#[test]
fn fills_out_by_position_group_with_outliers() {
    let receivers = shares(&at(Position::WR, 4000, "fill-wr"), 18.0);
    let tackles = shares(&at(Position::OT, 4000, "fill-ot"), 18.0);
    let med = |v: &[f64]| v[v.len() / 2];
    // A12: receivers about 94% as freshmen, tackles about 96% (sizes item 3).
    assert!((med(&receivers) - 0.94).abs() < 0.01, "receivers {}", med(&receivers));
    assert!((med(&tackles) - 0.96).abs() < 0.01, "tackles {}", med(&tackles));
    // A13: most within 3 points (5 for linemen), a few far out both ways.
    let within = |v: &[f64], m: f64, d: f64| v.iter().filter(|&&x| (x - m).abs() <= d).count() as f64 / v.len() as f64;
    assert!(within(&receivers, 0.94, 0.03) > 0.8);
    assert!(within(&tackles, 0.96, 0.05) > 0.8);
    assert!(receivers.iter().filter(|&&x| x >= 0.98).count() > 20, "a Metcalf arrives near full");
    assert!(tackles.iter().filter(|&&x| x <= 0.88).count() > 10, "a late-growing tackle arrives light");
    // Full by 21, linemen by 22.
    assert!(shares(&at(Position::WR, 500, "fill-wr21"), 21.0).iter().all(|&x| x == 1.0));
    assert!(shares(&at(Position::OT, 500, "fill-ot22"), 22.0).iter().all(|&x| x == 1.0));
}

#[test]
fn being_lighter_stops_adding_speed_below_175() {
    assert_eq!(forty_weight(155.0), forty_weight(175.0));
    assert!(forty_weight(200.0) > forty_weight(175.0));
    assert!((forty_weight(220.0)).abs() < 1e-12);
}

#[test]
fn plays_fast_by_burst_and_speed_per_position() {
    let mix = |p| play_speed(p, 80.0, 90.0).unwrap();
    assert!((mix(Position::DT) - 87.0).abs() < 1e-9);
    assert!((mix(Position::EDGE) - 86.0).abs() < 1e-9);
    assert!((mix(Position::RB) - 85.0).abs() < 1e-9);
    assert!((mix(Position::WR) - 84.0).abs() < 1e-9);
    assert!(play_speed(Position::K, 80.0, 90.0).is_none());
}

#[test]
fn only_clearly_unrelated_skills_stop_growing() {
    assert!(unrelated(Position::OT, Attr::ManCoverage, false));
    assert!(!unrelated(Position::QB, Attr::Catching, false), "a quarterback can become a receiver");
    assert!(!unrelated(Position::OT, Attr::Elusiveness, false), "elusiveness is rated for his size");
    assert!(!unrelated(Position::OT, Attr::Speed, false));
    assert!(!unrelated(Position::IOL, Attr::LongSnapping, true), "high school snappers play another spot");
    assert!(unrelated(Position::IOL, Attr::LongSnapping, false));
    // A tackle's man coverage stays where it was at 14.
    let mut rng = Rng::new("unrelated");
    for mut p in at(Position::OT, 50, "unrelated-ot") {
        let before = p.attributes.get(Attr::ManCoverage);
        while p.age < 22 {
            let level = if p.age <= 17 { Level::HS } else { Level::FBS };
            develop_season(&mut p, &SeasonContext::new(level, 12.0, PlayingTime::Starter), &mut rng);
        }
        assert!(p.attributes.get(Attr::ManCoverage) <= before + 1e-6);
    }
}

/// Cain, 2026-12-26: "that feels like a way to early diminishing return".
/// A back's legs go when a receiver's do, elusiveness with them, as real
/// backs' do (`data/real-world/nfl_ageing.json`). The step on 1 August that
/// takes a man from 26 to 27 is for the season the screens call him 26 in.
#[test]
fn a_backs_quickness_holds_through_26() {
    for key in [Attr::Speed, Attr::Acceleration, Attr::Agility, Attr::Elusiveness] {
        assert!(!declines(Position::RB, 0.0, key, 26.0, false), "{key:?} still holds the season he is 26");
        assert!(declines(Position::RB, 0.0, key, 27.0, false), "{key:?} starts to go the season he is 27");
        assert!(declines(Position::WR, 0.0, key, 27.0, false), "as a receiver's {key:?} does");
    }
}

/// Workhorses, starting backs every season from 14 to 32, by the age on the
/// screens: how much quickness each has left beside his best by 24. Four points gone by
/// 26 is rare, 27 slips, 28 falls, and no year takes much more than the one
/// before, so a man whose body lasts still has his legs at 31.
#[test]
fn backs_age_as_real_ones_do_and_the_rare_bodies_last() {
    const QUICK: [Attr; 4] = [Attr::Speed, Attr::Acceleration, Attr::Agility, Attr::Elusiveness];
    let quick = |p: &Player| mean(&QUICK.map(|k| p.attributes.get(k)));
    let mut rng = Rng::new("backs-age");
    // How long each man's body lasts as he turns 27, his best by 24 and his
    // quickness at 21 to 32.
    let men: Vec<(f64, f64, Vec<f64>)> = at(Position::RB, 1200, "backs-age")
        .into_iter()
        .map(|mut p| {
            let (mut best, mut by, mut lasts) = (0.0f64, Vec::new(), 0.0);
            let luck = p.longevity;
            while p.age < 33 {
                // Most of these boys never weigh what a pro back does.
                crate::lasting::stand_in(&mut p, luck);
                let level = match p.age {
                    ..18 => Level::HS,
                    18..22 => Level::FBS,
                    _ => Level::NFL,
                };
                develop_season(&mut p, &SeasonContext::new(level, 12.0, PlayingTime::Starter), &mut rng);
                let shown = p.age - 1;
                if shown >= 21 {
                    by.push(quick(&p));
                }
                if shown == 26 {
                    lasts = crate::lasting::years(&p);
                }
                if shown <= 24 {
                    best = best.max(quick(&p));
                }
            }
            (lasts, best, by)
        })
        .collect();
    let lost = |age: usize, who: &dyn Fn(f64) -> bool| -> Vec<f64> {
        men.iter().filter(|m| who(m.0)).map(|m| m.1 - m.2[age - 21]).collect()
    };
    let all = |_: f64| true;
    let share = |v: &[f64]| v.iter().filter(|&&x| x >= 4.0).count() as f64 / v.len() as f64;
    let year = |age: usize| mean(&lost(age, &all)) - mean(&lost(age - 1, &all));
    for age in 25..=32 {
        println!(
            "{age}: lost {:.2}, that year {:.2}, 4 or more {:.3}",
            mean(&lost(age, &all)),
            year(age),
            share(&lost(age, &all))
        );
    }
    assert!(share(&lost(26, &all)) < 0.12, "4 points gone by 26 is rare: {:.3}", share(&lost(26, &all)));
    assert!(year(26) < 0.6, "26 hardly shows: {:.2}", year(26));
    assert!(year(27) < 1.5 && year(27) > year(26), "27 slips: {:.2}", year(27));
    assert!(year(28) > year(27), "28 falls: {:.2}", year(28));
    assert!(year(32) < 1.25 * year(30), "the fall levels off: {:.2} then {:.2}", year(30), year(32));
    // The rare bodies: a man in fifteen has a body made to last two years
    // longer, and at 31 he has lost less than the usual back has at 29.
    let mut lasts: Vec<f64> = men.iter().map(|m| m.0).collect();
    lasts.sort_by(|a, b| b.same_cmp(a));
    let bar = lasts[men.len() / 15];
    println!("the rare body lasts {bar:.2} years, the usual one {:.2}", mean(&lasts));
    assert!(bar > mean(&lasts) + 1.7, "{bar:.2} years beside {:.2}", mean(&lasts));
    let rare = |l: f64| l > bar;
    let kept = lost(31, &rare);
    println!("{} rare bodies, at 31 they have lost {:.2}", kept.len(), mean(&kept));
    assert!(kept.len() > 40, "{}", kept.len());
    assert!(mean(&kept) < mean(&lost(29, &all)), "{:.2} at 31", mean(&kept));
}

#[test]
fn every_season_played_wears_a_body() {
    let mut rng = Rng::new("wear");
    let mut back = at(Position::RB, 1, "wear-rb").remove(0);
    back.age = 24;
    develop_season(&mut back, &SeasonContext::new(Level::NFL, 12.0, PlayingTime::Starter), &mut rng);
    assert!(
        (back.wear - 1.0).abs() < 1e-9 || back.wear > 2.0,
        "a starting back's season adds 1.0 (plus 1.5 for a major injury)"
    );
    let mut kicker = at(Position::K, 1, "wear-k").remove(0);
    kicker.age = 24;
    let before = kicker.wear;
    develop_season(&mut kicker, &SeasonContext::new(Level::NFL, 12.0, PlayingTime::Starter), &mut rng);
    assert!(kicker.wear - before < 2.0);
    let mut backup = at(Position::LB, 1, "wear-lb").remove(0);
    backup.age = 20;
    develop_season(&mut backup, &SeasonContext::new(Level::FBS, 12.0, PlayingTime::Backup), &mut rng);
    assert!(backup.wear == 0.0 || backup.wear >= 1.5, "a backup's season adds none");
}

#[test]
fn the_weight_room_only_adds_weight() {
    let mut rng = Rng::new("weight-room");
    let mut gained = Vec::new();
    for mut p in at(Position::WR, 200, "weight-room-wr") {
        p.age = 18;
        let before = p.body.weight;
        develop_season(&mut p, &SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter), &mut rng);
        // Only the bad-weight event can add more than the room does; nothing takes weight off.
        assert!(p.body.weight >= before - 1e-9);
        gained.push(p.body.weight - before);
    }
    let mut light = at(Position::OT, 200, "weight-room-ot");
    for p in &mut light {
        p.body.weight -= 30.0;
        p.age = 18;
    }
    let before: Vec<f64> = light.iter().map(|p| p.body.weight).collect();
    for p in &mut light {
        develop_season(p, &SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter), &mut rng);
    }
    let after: Vec<f64> = light.iter().map(|p| p.body.weight).collect();
    assert!(mean(&after) - mean(&before) > 5.0, "light tackles bulk up: {}", mean(&after) - mean(&before));
    assert!(mean(&gained) < mean(&after) - mean(&before));
}

#[test]
fn a_senior_has_about_95_percent_of_his_top_speed() {
    let mut rng = Rng::new("senior-speed");
    let mut share = Vec::new();
    let mut late = Vec::new();
    for mut p in prospects(600, "senior-speed", 1.0) {
        while p.age < 18 {
            develop_season(&mut p, &SeasonContext::new(Level::HS, 10.0, PlayingTime::Starter), &mut rng);
        }
        let s = p.attributes.get(Attr::Speed) / p.ceilings.get(Attr::Speed);
        share.push(s);
        if p.bloom > 1.5 {
            late.push(s);
        }
    }
    assert!((mean(&share) - 0.95).abs() < 0.02, "seniors {}", mean(&share));
    assert!(mean(&late) < mean(&share), "late bloomers have less");
    // His body now carries his group's share.
    let p = &at(Position::WR, 1, "senior-body")[0];
    assert!(body_now(p).weight < p.body.weight);
}

#[test]
fn height_grows_on_the_real_curve_by_the_date() {
    // A15 and A16: a 6'2" man with an average bloom, by age and by the date.
    let mut p = generate_prospect(&mut Rng::new("height-curve"), ProspectOptions::default());
    p.body.height = 74.0;
    p.bloom = 0.0;
    let short = |p: &mut Player, age: u32, grow: f32| {
        p.age = age;
        p.grow = grow;
        74.0 - body_now(p).height
    };
    assert!((short(&mut p, 14, 0.0) - 5.6).abs() < 0.1);
    assert!((short(&mut p, 17, 0.0) - 0.58).abs() < 0.05, "about half an inch left at 17");
    assert!((short(&mut p, 18, 0.0) - 0.32).abs() < 0.05);
    let mid = short(&mut p, 17, 0.5);
    assert!(mid < short(&mut p, 17, 0.0) && mid > short(&mut p, 18, 0.0), "grows during the year");
    assert_eq!(short(&mut p, 20, 0.0), 0.0);
    // A late bloomer still grows in college.
    p.bloom = 2.0;
    assert!(short(&mut p, 19, 0.0) > 0.2);
}

#[test]
fn kickers_and_punters_weigh_what_real_ones_do() {
    // A19: grown on a draft prospect's program, from the combine's 197 and
    // 214 lb, lighter for the small frames most boys who kick have, never
    // the lean frame's 220-plus.
    let mut rng = Rng::new("kicker-weights");
    let all: Vec<Player> = (0..30_000).map(|_| generate_prospect(&mut rng, ProspectOptions::default())).collect();
    let weights = |pos: Position| {
        let w: Vec<f64> = all
            .iter()
            .filter(|p| p.position == pos)
            .map(|p| crate::athlete::playing_weight(p.body.frame_weight, pos))
            .collect();
        assert!(w.len() > 100, "{pos:?} {}", w.len());
        mean(&w)
    };
    let (k, p) = (weights(Position::K), weights(Position::P));
    for (pos, w) in [(Position::K, k), (Position::P, p)] {
        assert!((w - combine_size(pos).2).abs() < 10.0, "{pos:?} {w}");
    }
    assert!(p > k + 5.0, "punters {p}, kickers {k}");
}

#[test]
fn an_edge_who_bends_runs_a_fast_3_cone() {
    // S14: the drills spread as wide as the real combine, the average kept;
    // his knack for the drill (on test days only) takes a bender to 6.73.
    let edge = |agile: f64| {
        Drills {
            speed: 85.0,
            accel: agile,
            agility: agile,
            strength: 80.0,
            jumping: 80.0,
            flexibility: agile,
            weight: 260.0,
            arm: 34.0,
            pos: Position::EDGE,
            lift: 0.0,
            lower: 80.0,
        }
        .expected()
        .cone
    };
    assert!(edge(92.0) < 7.0, "a bender: {}", edge(92.0));
    // An 81 across the board is about the drafted edge's middle; the
    // position's offset (step 4b) puts the drafted edges' 3-cone on the
    // real 7.24, which takes the middle man to about 7.18 and a stiff
    // one to 7.50.
    assert!(edge(81.0) > 7.1 && edge(81.0) < 7.4, "the average edge: {}", edge(81.0));
    assert!(edge(70.0) > 7.4, "a stiff edge: {}", edge(70.0));
}

/// A man whose card says one spot and who plays another is still moved
/// (realism audit item 3). A boy out of another sport got his sport's spot
/// written over his position alone, so his card still read where he was
/// made: the staff's move back to it changed nothing and he played out of
/// position for life (a 6-0, 240 lb edge with 30 sacks a year). A move
/// writes the card once, and a move to where he already is changes nothing.
#[test]
fn a_man_playing_off_his_card_is_still_moved() {
    for mut p in at(Position::WR, 20, "off-card") {
        assert_eq!(p.position_history.last().map(|h| h.1), Some(Position::WR));
        let cards = p.position_history.len();
        // The old write: his position alone.
        p.position = Position::EDGE;
        crate::athlete::set_position(&mut p, Position::WR);
        assert_eq!(p.position, Position::WR);
        assert!(crate::spots::spots_of(Position::WR).contains(&p.spot), "his spot: {:?}", p.spot);
        assert_eq!(p.position_history.len(), cards, "his card already says receiver");
        // A real move: on his card once, with a spot there and its weight.
        let light = p.body.weight;
        crate::athlete::set_position(&mut p, Position::EDGE);
        assert_eq!(p.position, Position::EDGE);
        assert_eq!(p.position_history.last(), Some(&(p.age, Position::EDGE)));
        assert_eq!(p.position_history.len(), cards + 1);
        assert!(crate::spots::spots_of(Position::EDGE).contains(&p.spot), "his spot: {:?}", p.spot);
        assert!(p.body.weight >= light, "an edge is no lighter than a receiver: {} to {}", light, p.body.weight);
        // Already there: nothing changes.
        let (weight, spot) = (p.body.weight, p.spot);
        crate::athlete::set_position(&mut p, Position::EDGE);
        assert_eq!(p.position_history.len(), cards + 1);
        assert_eq!((p.body.weight, p.spot), (weight, spot));
    }
}
