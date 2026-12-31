//! What everybody reads in place of a hidden ceiling in an open career:
//! only what anyone can see goes in.

use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::open_learning::teachable;
use crate::player::{Level, PlayingTime, ProspectOptions, generate_prospect};
use crate::rng::Rng;
use crate::roots::{Road, start};
use crate::same::Same;
use crate::training::close_year;
use crate::training::hours::{usual_worth, worth};
use crate::training::sports::Sports;
use crate::world::background::Bloodline;

/// A receiver of 17 in an open career, between two football years.
fn senior(id: u32) -> Player {
    let opts = ProspectOptions { id: Some(id), position: Some(Position::WR), age: Some(17), talent_z: Some(0.8) };
    let mut p = generate_prospect(&mut Rng::new(format!("outlook-{id}")), opts);
    p.learning = Some(Default::default());
    p
}

/// His first college year opened under a teacher and in a role.
fn opened(p: Player, coaching: f64, role: PlayingTime) -> Player {
    opened_at(p, Level::FBS, coaching, role)
}

fn opened_at(mut p: Player, level: Level, coaching: f64, role: PlayingTime) -> Player {
    let mut ctx = SeasonContext::new(level, coaching, role);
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
    // Twice the hours of his own for three years, not for life. They teach
    // him about seven tenths more in his first college years and half more in
    // the next (`hours::pays`), and what fades stays the same, so what he
    // gains in the end is a little more than that.
    let works = of(&|id| {
        let mut p = opened(senior(id), 14.0, PlayingTime::Rotation);
        let usual = usual_worth(&p.personality, Level::FBS);
        p.learning.as_mut().unwrap().keep_own(usual * worth(2f64.same_ln()));
        ahead_of(&p)
    });
    assert!((1.5..1.9).contains(&(works / typical)), "{works:.2} of {typical:.2}");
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
            start(&mut p, culture, Bloodline::None, Sports::default(), Road::Football);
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

/// A level's typical coaches (`open_learning::teaching`).
fn usual_coaches(level: Level) -> f64 {
    match level {
        Level::HS => 10.4,
        Level::FBS => 15.0,
        Level::FCS => 13.6,
        Level::SmallCollege => 12.8,
        Level::NFL => 16.4,
    }
}

/// The typical man's stays put while he goes through the year it reads: a
/// freshman who sits, a man at a small college, a young pro.
#[test]
fn it_holds_steady_through_a_year() {
    use Level::{FBS, NFL, SmallCollege};
    let read = |men: &[Player]| mean(men.iter().map(|p| p.outlook()));
    let cases: [(&[Level], Level, PlayingTime); 3] = [
        (&[], FBS, PlayingTime::Backup),
        (&[SmallCollege; 2], SmallCollege, PlayingTime::Rotation),
        (&[FBS, FBS, FBS, FBS, NFL], NFL, PlayingTime::Rotation),
    ];
    for (been, level, role) in cases {
        let mut men: Vec<Player> = (0..300).map(senior).collect();
        for (k, &at) in been.iter().enumerate() {
            let ctx = SeasonContext::new(at, usual_coaches(at), PlayingTime::Rotation);
            for p in &mut men {
                let id = p.id;
                develop_season(p, &ctx, &mut Rng::new(format!("outlook-been-{id}-{k}")));
                p.slump = None;
            }
        }
        let before = read(&men);
        let mut men: Vec<Player> = men.into_iter().map(|p| opened_at(p, level, usual_coaches(level), role)).collect();
        let open = read(&men);
        for p in &mut men {
            close_year(p, None);
        }
        let after = read(&men);
        let told = format!("{level:?} {role:?}: {before:.2}, {open:.2}, {after:.2}");
        println!("{told}");
        assert!((open - before).abs() < 1.0 && (after - before).abs() < 1.2, "{told}");
    }
}
