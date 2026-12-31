//! Where a boy starts at 14: his past, his body and his feel, and nothing
//! hidden.

use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::open_learning::{FocusHistory, lived};
use crate::player::{Level, PlayingTime};
use crate::same::Same;
use crate::training::sports::draw;

fn boys(n: u32) -> Vec<Player> {
    let mut rng = Rng::new("roots");
    (0..n).map(|id| generate_prospect(&mut rng, ProspectOptions { id: Some(id), ..Default::default() })).collect()
}

fn football(began: u32) -> Past {
    Past::new(began, 0.0, Bloodline::None, Sports::default())
}

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = xs.fold((0.0, 0.0), |(s, n), x| (s + x, n + 1.0));
    sum / n
}

#[test]
fn a_past_reads_back_as_it_was_kept() {
    assert_eq!(size_of::<Option<FocusHistory>>(), 24);
    assert!(!Past::default().known() && !Past::default().works_as_he_plays());
    assert_eq!((Past::default().at_start(), Past::default().catches_up(14)), (0.0, 0.0));
    let fathers = [Bloodline::None, Bloodline::CollegePlayer, Bloodline::NflPlayer];
    let winters = [None, Some(Sport::Basketball), Some(Sport::Wrestling)];
    let springs = [None, Some(Sport::Track), Some(Sport::Throws), Some(Sport::Baseball)];
    for began in 5..=20 {
        for sports in winters.into_iter().flat_map(|w| springs.map(|s| Sports::of(w, s))) {
            for father in fathers {
                for coaches in [-1.5, -0.4, 0.0, 0.7, 1.5] {
                    let past = Past::new(began, coaches, father, sports);
                    let bytes = rmp_serde::to_vec_named(&past).unwrap();
                    let past: Past = crate::save::from_bytes(&bytes).unwrap();
                    assert!(past.known());
                    assert_eq!((past.began(), past.father(), past.sports()), (began, father, sports));
                    assert!((past.coaches() - coaches).abs() < 1e-9);
                    // A boy made today is told from one in an older save, and
                    // reads back the same otherwise.
                    let new: Past = crate::save::from_bytes(&rmp_serde::to_vec_named(&past.made()).unwrap()).unwrap();
                    assert!(new.known() && new.works_as_he_plays() && !past.works_as_he_plays());
                    assert_eq!((new.began(), new.father(), new.sports()), (began, father, sports));
                    assert_eq!(new.coaches(), past.coaches());
                }
            }
        }
    }
}

/// Cain, 2026-12-24: "A boy who begins at 14 is about 7 points behind one
/// who began at 7. By 21 it's about 2."
#[test]
fn a_late_starter_catches_up() {
    let (early, late) = (football(7), football(14));
    let gap = |age: f64| early.left(age) - late.left(age);
    assert_eq!(gap(14.0), 7.0);
    assert!((gap(21.0) - 2.0).abs() < 0.05, "{}", gap(21.0));
    // The basics come first, and a year's work brings what the years left
    // say it does.
    assert!(late.catches_up(14) > 2.0 * late.catches_up(18));
    let brought: f64 = (14..21).map(|age| late.catches_up(age) - early.catches_up(age)).sum();
    assert!((brought - (gap(14.0) - gap(21.0))).abs() < 1e-9);
    // A boy who began past 14 missed what the others learned there too.
    assert!(football(16).at_start() < late.left(16.0) - 3.0);
}

#[test]
fn everything_that_sets_his_start_is_known() {
    let boys = boys(3000);
    let made = |p: &Player, culture, father| {
        let mut p = p.clone();
        start(&mut p, culture, father, Sports::default(), Road::Football);
        p
    };
    let past = |p: &Player| p.learning.unwrap().past();
    let (mut fathers, mut states) = (Vec::new(), Vec::new());
    for p in &boys {
        let plain = made(p, 0.0, Bloodline::None);
        assert_eq!(plain, made(p, 0.0, Bloodline::None));
        assert_eq!((&plain.ceilings, plain.body), (&p.ceilings, p.body));
        for a in Attr::ALL.into_iter().filter(|&a| !teachable(a)) {
            assert_eq!(plain.attributes.get(a), p.attributes.get(a), "{a:?} is his body's");
        }
        let son = made(p, 0.0, Bloodline::NflPlayer);
        fathers.push(craft(son.position, &son.attributes) - craft(plain.position, &plain.attributes));
        let texan = made(p, 0.5, Bloodline::None);
        assert!(past(&texan).began() <= past(&plain).began());
        states.push(craft(texan.position, &texan.attributes) - craft(plain.position, &plain.attributes));
        let began = past(&plain).began();
        assert!((YOUNGEST..=LATEST).contains(&began));
        assert!(began < LATEST || past(&plain).coaches() == 0.0);
    }
    // A father in the NFL is worth two points and his eye for the game, a
    // state that lives for football about as much.
    let (father, state) = (mean(fathers.into_iter()), mean(states.into_iter()));
    assert!((2.0..2.6).contains(&father), "{father}");
    assert!((1.4..2.4).contains(&state), "{state}");
    // Most began before 12, as in real football.
    let early = boys.iter().filter(|p| past(&made(p, 0.0, Bloodline::None)).began() < 12).count();
    assert!((0.62..0.76).contains(&(early as f64 / 3000.0)), "{early} of 3000");
}

/// The typical boy is as good as in a standard class, the best of them stand
/// further out, and the six no drill moves are higher in a boy who is ahead.
#[test]
fn an_open_class_stands_where_a_standard_one_does() {
    let boys = boys(20_000);
    let skill = |p: &Player| craft(p.position, &p.attributes);
    let open: Vec<_> = boys
        .iter()
        .map(|p| {
            let mut p = p.clone();
            let sports = draw(&p, 1);
            start(&mut p, 0.0, Bloodline::None, sports, Road::Football);
            p
        })
        .collect();
    // The typical boy pays for as many other sports as a class plays.
    let sports = mean(open.iter().map(|p| p.learning.unwrap().past().sports().all().count() as f64));
    assert!((sports * SPORT_COSTS - TYPICAL_COST).abs() < 0.05, "{sports}");
    let spread = |ps: &[Player]| {
        let m = mean(ps.iter().map(skill));
        (m, mean(ps.iter().map(|p| (skill(p) - m).same_powi(2))).sqrt())
    };
    let (was, now) = (spread(&boys), spread(&open));
    assert!((was.0 - now.0).abs() < 1.0, "{was:?} {now:?}");
    assert!((0.3..2.0).contains(&(now.1 - was.1)), "{was:?} {now:?}");
    for a in Attr::ALL.into_iter().filter(|&a| lived(a)) {
        let of = |ahead: bool| mean(open.iter().filter(|p| (skill(p) > now.0) == ahead).map(|p| p.attributes.get(a)));
        let gap = of(true) - of(false);
        assert!((2.0..12.0).contains(&gap), "{a:?} {gap}");
    }
}

/// The boy who throws the farthest gets the ball and the one with the
/// biggest leg gets the tee, so the gift and the skill come together, as in
/// a standard class.
#[test]
fn a_big_arm_and_a_big_leg_start_ahead() {
    let boys = boys(60_000);
    for (spot, power) in
        [(Position::QB, Attr::ArmStrength), (Position::K, Attr::KickPower), (Position::P, Attr::PuntPower)]
    {
        let his: Vec<(f64, f64)> = boys
            .iter()
            .filter(|p| p.position == spot)
            .map(|p| {
                let mut p = p.clone();
                start(&mut p, 0.0, Bloodline::None, Sports::default(), Road::Football);
                (p.attributes.get(power), craft(spot, &p.attributes))
            })
            .collect();
        let (x, y) = (mean(his.iter().map(|h| h.0)), mean(his.iter().map(|h| h.1)));
        let with = |f: fn(f64, f64) -> f64| mean(his.iter().map(|h| f(h.0 - x, h.1 - y)));
        let meet = with(|a, b| a * b) / (with(|a, _| a * a) * with(|_, b| b * b)).sqrt();
        assert!((0.4..0.75).contains(&meet), "{spot:?} {meet} of {}", his.len());
    }
}

#[test]
fn another_sport_gives_and_takes() {
    let boys = boys(1);
    let as_he = |sports| {
        let mut p = boys[0].clone();
        p.age = 16;
        start(&mut p, 0.0, Bloodline::None, sports, Road::Other);
        p
    };
    let plays = Sports::of(Some(Sport::Basketball), None);
    let (soccer, hoops) = (as_he(Sports::default()), as_he(plays));
    let past = hoops.learning.unwrap().past();
    assert_eq!((past.began(), past.coaches(), past.sports()), (16, 0.0, plays));
    for a in Attr::ALL.into_iter().filter(|&a| drilled(a)) {
        let gives = if shares(Sport::Basketball, a) { SPORT_TEACHES - SPORT_COSTS } else { -SPORT_COSTS };
        let moved = hoops.attributes.get(a) - soccer.attributes.get(a);
        assert!((moved - gives).abs() < 1e-6 || hoops.attributes.get(a) == MIN_RATING, "{a:?} {moved}");
    }
}

/// A man who already plays keeps his ratings, and the better he is for his
/// age the earlier he is likely to have begun, less so the older he is.
#[test]
fn a_grown_players_past_fits_him() {
    let boys = boys(4000);
    let stands = stand(boys.iter());
    assert!(mean(stands.iter().copied()).abs() < 1e-9);
    let began = |age: u32, stands: f64| {
        mean(boys.iter().map(|p| {
            let mut p = p.clone();
            p.age = age;
            let old = p.clone();
            recall(&mut p, 0.0, Bloodline::None, Sports::default(), stands);
            let past = p.learning.take().unwrap().past();
            assert_eq!(p, old);
            f64::from(past.began())
        }))
    };
    let gap = |age| began(age, -4.0) - began(age, 4.0);
    assert!(gap(15) > 1.5, "{}", gap(15));
    assert!((0.0..0.5).contains(&gap(27)), "{}", gap(27));
}

/// A boy in high school when the career starts has what a standard one still
/// had coming in his skills, most of it before his first season, and his
/// seasons so far move with him. His body stays as it is, and a man past
/// high school too.
#[test]
fn a_boy_in_school_keeps_what_was_to_come() {
    let boys = boys(2000);
    let stands = stand(boys.iter());
    let spread = |xs: &[f64]| (xs.iter().map(|x| x * x).sum::<f64>() / xs.len() as f64).sqrt();
    let apart = |age: u32| {
        let now: Vec<f64> = boys
            .iter()
            .zip(&stands)
            .map(|(old, &stands)| {
                let mut p = old.clone();
                p.age = age;
                keep_promise(&mut p, stands);
                assert_eq!(body(p.position, &p.attributes), body(p.position, &old.attributes));
                stands + craft(p.position, &p.attributes) - craft(p.position, &old.attributes)
            })
            .collect();
        spread(&now) / spread(&stands)
    };
    for (age, more) in [(14, 0.55), (15, 0.33), (16, 0.16), (17, 0.045), (18, 0.0), (20, 0.0)] {
        assert!((apart(age) - 1.0 - more).abs() < 0.03, "{age}: {}", apart(age));
    }
    let mut p = boys[0].clone();
    let year = SeasonContext::new(Level::HS, 12.0, PlayingTime::Starter);
    develop_season(&mut p, &year, &mut Rng::new("promise"));
    let (before, last) = (p.overall(), p.history.last().unwrap().clone());
    keep_promise(&mut p, 10.0);
    let (moved, now) = (p.overall() - before, p.history.last().unwrap());
    assert!(moved > 1.0, "{moved}");
    assert!((now.overall_start - last.overall_start - moved).abs() < 1e-9);
    assert!((now.overall - last.overall - moved).abs() < 1e-9);
}
