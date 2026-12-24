//! What everybody reads in place of a hidden ceiling in an open career:
//! only what anyone can see goes in.

use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::open_learning::teachable;
use crate::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use crate::rng::Rng;
use crate::roots::{Road, start};
use crate::training::close_year;
use crate::world::background::Bloodline;

/// A receiver of 17 in an open career, between two football years.
fn senior(id: u32) -> Player {
    let opts = ProspectOptions { id: Some(id), position: Some(Position::WR), age: Some(17), talent_z: Some(0.8) };
    let mut p = generate_prospect(&mut Rng::new(format!("outlook-{id}")), opts);
    p.learning = Some(Default::default());
    p
}

/// His first college year opened under a teacher and in a role.
fn opened(mut p: Player, coaching: f64, role: PlayingTime) -> Player {
    let mut ctx = SeasonContext::new(Level::FBS, coaching, role);
    ctx.defer = true;
    let id = p.id;
    develop_season(&mut p, &ctx, &mut Rng::new(format!("outlook-year-{id}")));
    assert!(p.train.pending());
    p.slump = None;
    p
}

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let (sum, n) = xs.fold((0.0, 0.0), |(s, n), x| (s + x, n + 1.0));
    sum / n
}

/// The points the drilled skills that count at his spot still have ahead.
fn ahead_of(p: &Player) -> f64 {
    let then = p.outlook_ratings();
    crate::roots::craft(p.position, &then) - crate::roots::craft(p.position, &p.attributes)
}

#[test]
fn a_standard_career_still_reads_the_ceilings() {
    let mut p = senior(1);
    p.learning = None;
    assert_eq!(p.outlook_ratings(), p.ceilings);
    assert_eq!(p.outlook(), p.potential());
}

#[test]
fn nothing_hidden_goes_into_a_forecast() {
    for id in 0..20 {
        for p in [senior(id), opened(senior(id), 14.0, PlayingTime::Starter)] {
            let read = p.outlook_ratings();
            for hidden in [20.0, 99.0] {
                let mut q = p.clone();
                for a in Attr::ALL {
                    q.ceilings.set(a, hidden);
                }
                assert_eq!(q.outlook_ratings(), read);
            }
        }
    }
}

#[test]
fn what_anyone_can_see_moves_it() {
    let of = |f: &dyn Fn(u32) -> f64| mean((0..40).map(f));
    let typical = of(&|id| ahead_of(&opened(senior(id), 14.0, PlayingTime::Rotation)));
    // His coaches and his snaps, for as long as he keeps them.
    let taught = of(&|id| ahead_of(&opened(senior(id), 18.0, PlayingTime::Rotation)));
    let plays = of(&|id| ahead_of(&opened(senior(id), 14.0, PlayingTime::Starter)));
    assert!(taught > typical + 0.5 && plays > typical + 0.3, "{typical:.2}, {taught:.2} taught, {plays:.2} plays");
    // Twice the hours of his own for three years, not for life.
    let works = of(&|id| {
        let mut p = opened(senior(id), 14.0, PlayingTime::Rotation);
        let usual = worth(natural(&p.personality, Tier::College));
        p.learning.as_mut().unwrap().keep_own(usual * worth(2f64.ln()));
        ahead_of(&p)
    });
    assert!((1.1..1.5).contains(&(works / typical)), "{works:.2} of {typical:.2}");
    // The same ratings four years later have less ahead of them.
    let older = of(&|id| {
        let mut p = opened(senior(id), 14.0, PlayingTime::Rotation);
        p.age += 4;
        ahead_of(&p)
    });
    assert!(older < 0.6 * typical, "{older:.2} of {typical:.2}");
}

/// Two men are as good today, and one got there last season. A new position
/// or a slump says nothing about his pace.
#[test]
fn a_man_on_the_rise_is_read_as_one() {
    let read = |id: u32, start: f64, change: &dyn Fn(&mut Player)| {
        let mut p = opened(senior(id), 14.0, PlayingTime::Rotation);
        let (overall, row) = (p.overall(), p.history.last().unwrap().clone());
        let last = crate::player::SeasonRecord { age: 17, level: Level::HS, overall_start: overall - start, ..row };
        p.history.insert(0, last);
        change(&mut p);
        ahead_of(&p)
    };
    let gap = |change: &dyn Fn(&mut Player)| mean((0..20).map(|id| read(id, 5.0, change) - read(id, 0.0, change)));
    let rises = gap(&|_| {});
    assert!((1.0..4.0).contains(&rises), "{rises:.2}");
    assert_eq!(gap(&|p| p.history[0].position = Position::CB), 0.0);
}

/// The same ratings at 14 from three years less football go further.
#[test]
fn a_late_start_is_read_as_one() {
    let read = |culture: f64| {
        mean((0..200).map(|id| {
            let mut p = generate_prospect(
                &mut Rng::new(format!("outlook-late-{id}")),
                ProspectOptions { id: Some(id), position: Some(Position::LB), age: Some(14), talent_z: Some(0.0) },
            );
            let ratings = p.attributes;
            start(&mut p, culture, Bloodline::None, Road::Football);
            p.attributes = ratings;
            ahead_of(&p)
        }))
    };
    let (late, early) = (read(-1.0), read(1.0));
    assert!(late > early + 2.0, "{late:.2} late, {early:.2} early");
}

#[test]
fn a_slump_is_read_as_passing() {
    let p = opened(senior(3), 14.0, PlayingTime::Starter);
    let before = p.outlook();
    let (mut hurt, mut losses) = (p.clone(), p.attributes);
    for a in Attr::ALL {
        losses.set(a, if teachable(a) { 3.0 } else { 0.0 });
        hurt.attributes.set(a, p.attributes.get(a) - losses.get(a));
    }
    let without = hurt.outlook();
    hurt.slump = crate::open_learning::Slump::book(&p.attributes, &losses);
    assert!(hurt.outlook() > before - 0.2 && without < before - 1.0, "{before} {without} {}", hurt.outlook());
}

/// The typical man's stays put while he goes through the year it reads.
#[test]
fn it_holds_steady_through_a_year() {
    let men: Vec<Player> = (0..300).map(senior).collect();
    let read = |men: &[Player]| mean(men.iter().map(|p| p.outlook()));
    let before = read(&men);
    // The typical freshman sits.
    let mut men: Vec<Player> = men.into_iter().map(|p| opened(p, 14.0, PlayingTime::Backup)).collect();
    let open = read(&men);
    for p in &mut men {
        close_year(p, None);
    }
    let after = read(&men);
    assert!((open - before).abs() < 1.0 && (after - before).abs() < 1.2, "{before:.2}, {open:.2}, {after:.2}");
}
