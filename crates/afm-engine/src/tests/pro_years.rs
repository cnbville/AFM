//! What a pro of a standard career makes of himself after the draft
//! (`docs/trials/undrafted-stars-standard.md`): his work, his knack and how
//! he takes to his club move his craft for as long as it is open, so men who
//! came in alike end up apart and the draft's order loosens.

use super::mean;
use crate::attributes::Attr;
use crate::development::{SeasonContext, USUAL_PRO_ETHIC, craft_open, develop_season, take_why};
use crate::player::{Level, Player, PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::rng::Rng;
use crate::same::Same;

/// Pros of 22 with the usual pro's work ethic, `n` of them.
fn rookies(position: Position, n: u32) -> Vec<Player> {
    let mut rng = Rng::new("pro-years");
    (1..=n)
        .map(|id| {
            let who = ProspectOptions { id: Some(id), position: Some(position), ..Default::default() };
            let mut p = generate_prospect(&mut rng, who);
            while p.age < 22 {
                let level = if p.age < 18 { Level::HS } else { Level::FBS };
                develop_season(&mut p, &SeasonContext::new(level, 12.0, PlayingTime::Starter), &mut rng);
            }
            p.personality.work_ethic = USUAL_PRO_ETHIC;
            p
        })
        .collect()
}

/// What `years` seasons as a rotation man in the NFL did to each man's overall.
fn gains(men: &[Player], years: u32, change: impl Fn(&mut Player)) -> Vec<f64> {
    men.iter()
        .map(|p| {
            let (mut p, mut rng) = (p.clone(), Rng::new(p.id));
            change(&mut p);
            let before = p.overall();
            for _ in 0..years {
                develop_season(&mut p, &SeasonContext::new(Level::NFL, 12.0, PlayingTime::Rotation), &mut rng);
            }
            p.overall() - before
        })
        .collect()
}

fn spread(v: &[f64]) -> f64 {
    let m = mean(v);
    mean(&v.iter().map(|x| (x - m).same_powi(2)).collect::<Vec<_>>()).sqrt()
}

#[test]
fn men_who_came_in_alike_end_up_apart() {
    for position in [Position::WR, Position::LB, Position::OT, Position::S] {
        let men = rookies(position, 400);
        let as_he_is = gains(&men, 5, |_| {});
        let hard = gains(&men, 5, |p| p.personality.work_ethic = 18.0);
        let lazy = gains(&men, 5, |p| p.personality.work_ethic = 8.0);
        let (apart, work) = (spread(&as_he_is), mean(&hard) - mean(&lazy));
        println!("{position:?}: {:+.2} ± {apart:.2} in five years, work {work:.2}", mean(&as_he_is));
        assert!(apart > 3.0, "{position:?}: spread {apart:.2}");
        // Work tells, and never decides alone.
        assert!(work > 1.5 && work < 3.0 * apart, "{position:?}: work {work:.2}");
    }
}

#[test]
fn an_open_career_has_no_such_year() {
    for mut p in rookies(Position::CB, 40) {
        let ctx = SeasonContext::new(Level::NFL, 12.0, PlayingTime::Starter);
        develop_season(&mut p.clone(), &ctx, &mut Rng::new(1));
        let why = take_why().unwrap();
        assert!(why.pro_luck != 0.0);
        p.learning = Some(Default::default());
        develop_season(&mut p, &ctx, &mut Rng::new(1));
        let why = take_why().unwrap();
        assert_eq!((why.pro_own, why.pro_luck), (0.0, 0.0));
    }
}

#[test]
fn craft_stays_open_by_position() {
    let open = |p, age| craft_open(p, 0.0, Attr::ZoneCoverage, age);
    assert_eq!(open(Position::S, 24.0), 1.0);
    let mut last = 1.0;
    for age in 22..40 {
        let now = open(Position::S, age as f64);
        assert!(now <= last, "it only closes");
        last = now;
    }
    assert_eq!(last, 0.0);
    // A back is what he is before a receiver, and a receiver before a tackle.
    let at = |p| craft_open(p, 0.0, Attr::FootballIq, 29.0);
    assert!(at(Position::RB) <= at(Position::WR) && at(Position::WR) <= at(Position::OT));
}

#[test]
fn for_some_the_game_slows_down() {
    let men: Vec<Player> =
        [Position::WR, Position::CB, Position::IOL].into_iter().flat_map(|p| rookies(p, 400)).collect();
    let (mut seasons, mut years, mut late) = (0, 0, 0);
    let mut leaps = Vec::new();
    for p in &men {
        let (mut p, mut rng) = (p.clone(), Rng::new(p.id));
        let mut last = 0.0;
        for n in 0..5 {
            let before = p.overall();
            develop_season(&mut p, &SeasonContext::new(Level::NFL, 12.0, PlayingTime::Backup), &mut rng);
            let why = take_why().unwrap();
            seasons += 1;
            if why.pro_click > last + 1.0 {
                years += 1;
                late += usize::from(n > 0);
                leaps.push(p.overall() - before);
            }
            last = why.pro_click;
        }
    }
    let share = 100.0 * years as f64 / seasons as f64;
    println!("{share:.1} of 100 seasons, {:+.1} that year", mean(&leaps));
    assert!((0.8..3.0).contains(&share), "one or two of 100 pros a year: {share:.1}");
    assert!(late > years / 2, "in any of his first seasons");
    assert!(mean(&leaps) > 2.5, "{:.1}", mean(&leaps));
}
