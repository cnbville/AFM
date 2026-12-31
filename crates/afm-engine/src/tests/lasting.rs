//! Who lasts: the body he was born with, his build, his injuries and his
//! habits (`lasting`).

use super::mean;
use crate::attributes::Attr;
use crate::body::combine_size;
use crate::development::{SeasonContext, develop_season};
use crate::lasting::{self, Usual};
use crate::player::{
    DevelopmentEvent, GameTraits, Level, Player, PlayingTime, ProspectOptions, Trait, generate_prospect,
};
use crate::positions::Position;
use crate::rng::Rng;

fn at(pos: Position, n: usize, seed: &str) -> Vec<Player> {
    let mut rng = Rng::new(seed);
    (1..=n as u32)
        .map(|id| {
            let opts = ProspectOptions { id: Some(id), position: Some(pos), ..Default::default() };
            let mut p = generate_prospect(&mut rng, opts);
            // A grown man at a grown man's weight, not a boy's.
            p.age = 23;
            let (_, _, usual, spread) = combine_size(pos);
            p.body.weight = rng.normal(usual, spread);
            p
        })
        .collect()
}

/// The same, beside men who live as he does.
fn alike(p: &mut Player, n: usize, rng: &mut Rng) {
    let own = lasting::habits(p);
    seasons(p, own, n, rng);
}

/// Plays him on in the NFL beside the usual man's habits.
fn seasons(p: &mut Player, usual: f64, n: usize, rng: &mut Rng) {
    for _ in 0..n {
        let ctx =
            SeasonContext { usual_habits: Some(usual), ..SeasonContext::new(Level::NFL, 12.0, PlayingTime::Starter) };
        develop_season(p, &ctx, rng);
    }
}

fn habits_at(p: &mut Player, v: f64) {
    p.personality.work_ethic = v;
    p.personality.traits.set(Trait::Professionalism, v);
}

/// The usual man lasts as long as before and the rare bodies are as rare:
/// only who lasts has changed.
#[test]
fn the_parts_add_up_to_the_old_spread_around_the_usual_man() {
    let mut men = at(Position::S, 4000, "lasting-spread");
    let mut usual = Usual::default();
    for p in &men {
        usual.add(&Player { age: 27, ..p.clone() });
    }
    let usual = usual.get(Position::S).unwrap();
    let mut rng = Rng::new("lasting-spread-years");
    men.iter_mut().for_each(|p| seasons(p, usual, 5, &mut rng));
    let years: Vec<f64> = men.iter().map(lasting::years).collect();
    let m = mean(&years);
    let sd = mean(&years.iter().map(|y| (y - m) * (y - m)).collect::<Vec<_>>()).sqrt();
    println!("years {m:.2} ± {sd:.2}");
    assert!(m.abs() < 0.35, "the usual man moved {m}");
    assert!((sd - 1.3).abs() < 0.2, "spread {sd}");
    // Luck stays the biggest part.
    let born: Vec<f64> = men.iter().map(lasting::born).collect();
    let share = mean(&born.iter().map(|y| y * y).collect::<Vec<_>>()) / (sd * sd);
    assert!((0.45..0.75).contains(&share), "luck's share {share}");
}

#[test]
fn habits_take_years_to_show_and_years_to_undo() {
    let mut rng = Rng::new("lasting-habits");
    let mut p = at(Position::RB, 1, "lasting-one").remove(0);
    habits_at(&mut p, 5.0);
    seasons(&mut p, 0.6, 1, &mut rng);
    let first = lasting::care(&p);
    assert!(first < -0.5, "a careless rookie brings it with him: {first}");
    habits_at(&mut p, 18.0);
    seasons(&mut p, 0.6, 1, &mut rng);
    let next = lasting::care(&p);
    habits_at(&mut p, 18.0);
    seasons(&mut p, 0.6, 7, &mut rng);
    let full = lasting::care(&p);
    assert!(next < 0.5 && full > 0.8, "{next} then {full}");
    habits_at(&mut p, 5.0);
    seasons(&mut p, 0.6, 2, &mut rng);
    let after = lasting::care(&p);
    assert!(after < full && after > -0.5, "two careless years don't undo eight: {after}");
}

#[test]
fn injuries_and_weight_bring_the_fade_forward() {
    let men = at(Position::S, 300, "lasting-fade");
    let fade = |change: &dyn Fn(&mut Player)| {
        let mut rng = Rng::new("lasting-fade-years");
        let v: Vec<f64> = men
            .iter()
            .map(|p| {
                let mut p = p.clone();
                p.age = 26;
                p.longevity = 0.0;
                p.body.weight = combine_size(Position::S).2;
                alike(&mut p, 1, &mut rng);
                change(&mut p);
                let before = p.attributes.get(Attr::Speed);
                alike(&mut p, 3, &mut rng);
                before - p.attributes.get(Attr::Speed)
            })
            .collect();
        mean(&v)
    };
    let hurt = |n: usize| {
        move |p: &mut Player| {
            for _ in 0..n {
                // Years behind him: the season after one gives some of it back.
                let mut row = p.history.last().unwrap().clone();
                row.games_missed = 17;
                p.history.insert(0, row);
            }
        }
    };
    let (none, two) = (fade(&|_| ()), fade(&hurt(2)));
    let heavy = fade(&|p| p.body.weight += 2.0 * combine_size(Position::S).3);
    println!("speed lost in three years: {none:.2}, after injuries {two:.2}, heavy {heavy:.2}");
    assert!(two > none + 0.3 && heavy > none + 0.3);
}

/// An injury in high school is behind him, and a man with no league to be
/// read beside keeps what his body has.
#[test]
fn only_grown_years_count() {
    let mut p = at(Position::LB, 1, "lasting-hs").remove(0);
    p.age = 16;
    let mut rng = Rng::new("lasting-hs-years");
    let ctx = SeasonContext::new(Level::HS, 12.0, PlayingTime::Starter);
    develop_season(&mut p, &ctx, &mut rng);
    p.history.last_mut().unwrap().games_missed = 10;
    assert_eq!(lasting::lost_seasons(&p), 0);
    assert_eq!(p.game.cared, None);
    let mut usual = Usual::default();
    usual.add(&p);
    assert_eq!(usual.get(Position::LB), None, "a boy isn't the usual pro");
    p.age = 27;
    usual.add(&p);
    assert_eq!(usual.get(Position::LB), Some(lasting::habits(&p)));
    assert_eq!(usual.get(Position::CB), None);
}

/// A year counts as lost by the games it cost him, as the real men's did: a
/// broken bone in December takes months to heal and no season.
#[test]
fn a_late_injury_is_no_lost_season() {
    let mut p = at(Position::WR, 1, "lasting-late").remove(0);
    let ctx = SeasonContext::new(Level::NFL, 12.0, PlayingTime::Starter);
    develop_season(&mut p, &ctx, &mut Rng::new("lasting-late-year"));
    let mut row = p.history.pop().unwrap();
    p.history.clear();
    row.events.add(DevelopmentEvent::MajorInjury);
    row.games_missed = 3;
    p.history.push(row.clone());
    assert_eq!(lasting::lost_seasons(&p), 0);
    row.games_missed = 9;
    p.history.push(row);
    assert_eq!(lasting::lost_seasons(&p), 1);
}

/// Men packed before the account existed read back (`world::stored`).
#[test]
fn older_men_have_no_account_yet() {
    let old = rmp_serde::to_vec(&(9.0f64, 10.0f64, 11.0f64)).unwrap();
    let t: GameTraits = crate::save::from_bytes(&old).unwrap();
    assert_eq!((t.consistency, t.recovery, t.cared), (9.0, 11.0, None));
    let t = GameTraits { cared: Some(0.5), ..t };
    let back: GameTraits = crate::save::from_bytes(&rmp_serde::to_vec(&t).unwrap()).unwrap();
    assert_eq!(back, t);
}

/// The age on the screen is the one real men start to slip at.
#[test]
fn the_usual_age_is_the_real_one() {
    use crate::world::scouting::lasts::usual_age;
    assert_eq!(usual_age(Position::RB, false), 27);
    assert_eq!(usual_age(Position::WR, false), 27);
    assert!((32..=35).contains(&usual_age(Position::QB, false)));
}
