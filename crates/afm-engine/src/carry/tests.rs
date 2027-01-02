//! Skills that belong together (Cain, 2027-01-02): nobody is elite at a skill
//! without what it takes, and no body or nature forces a role on a man.

use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::player::{Level, Player, PlayingTime, ProspectOptions, generate_prospect};
use crate::rng::Rng;
use crate::training::jobs::{Count, Job, Log, jobs_at};

/// A freshman safety with these six in his body and nature, and every skill
/// of the spot at 45: his start, his change of direction, his top speed, how
/// strong, how physical and how tough he is.
fn freshman([start, turns, speed, strong, physical, tough]: [f64; 6]) -> Player {
    let how = ProspectOptions { id: Some(7), position: Some(Position::S), age: Some(18), ..Default::default() };
    let mut p = generate_prospect(&mut Rng::new("carried".to_string()), how);
    p.learning = Some(Default::default());
    // He works as the men who stay in the league do.
    (p.personality.work_ethic, p.personality.love_of_game, p.personality.competitiveness) = (14.0, 14.0, 14.0);
    for a in Attr::ALL.into_iter().filter(|&a| drilled(a)) {
        p.attributes.set(a, if weight(Position::S, a) > 0.0 { 45.0 } else { 25.0 });
    }
    use Attr::*;
    let body = [(Acceleration, start), (Agility, turns), (Speed, speed), (Strength, strong)];
    for (a, x) in body.into_iter().chain([(Physicality, physical), (Toughness, tough)]) {
        p.attributes.set(a, x);
    }
    for a in [Balance, Flexibility, LowerBody] {
        p.attributes.set(a, 75.0);
    }
    p
}

/// Four college seasons and five NFL ones as the safety his team sends on
/// blitzes.
fn blitzes(mut p: Player) -> Attributes {
    use Job::*;
    let jobs = [(Blitz, 0.06), (RunSnap, 0.45), (Tackle, 0.09), (ZoneCover, 0.35), (ManCover, 0.15), (BallInAir, 0.05)];
    let at = |job| jobs_at(Position::S).iter().position(|&j| j == job).expect("a safety's work");
    for year in 0..9 {
        let mut c = Count { snaps: 1000.0, ..Default::default() };
        jobs.iter().for_each(|&(job, share)| c.done[at(job)] = 1000.0 * share);
        Log::book(&mut p.jobs, Position::S, &c);
        let ctx = SeasonContext::new(if year < 4 { Level::FBS } else { Level::NFL }, 15.0, PlayingTime::Starter);
        develop_season(&mut p, &ctx, &mut Rng::new(format!("carried-{year}")));
        (0..52).for_each(|_| Log::week(&mut p.jobs));
    }
    p.attributes
}

/// Cain's safety: the same start, the same work, the same nine seasons. The
/// man with the whole package becomes a great blitzer and so does a small
/// one who wins by his start; the one who won't hit anybody gets better at
/// it and stops short of them.
#[test]
fn a_great_blitzer_brings_the_whole_package() {
    let whole = freshman([80.0, 77.0, 82.0, 70.0, 75.0, 74.0]);
    let small = freshman([90.0, 88.0, 88.0, 52.0, 62.0, 72.0]);
    let soft = freshman([70.0, 78.0, 73.0, 75.0, 35.0, 50.0]);
    let ends = [whole, small, soft].map(blitzes);
    for (name, r) in ["whole package", "small and fast", "won't hit"].iter().zip(&ends) {
        use Attr::*;
        let of = [Blitzing, Tackling, ZoneCoverage, PlayRecognition, Anticipation, Physicality, Acceleration];
        println!("{name}: {}", of.map(|a| format!("{} {:.0}", a.key(), r.get(a))).join(", "));
    }
    let [whole, small, soft] = ends.map(|r| r.get(Attr::Blitzing));
    assert!(whole > 80.0 && small > 80.0, "whole {whole:.1}, small {small:.1}");
    assert!(soft > 65.0 && soft < whole - 5.0 && soft < small - 5.0, "soft {soft:.1}");
}

/// Strength counts for Physicality (Cain, 2027-01-02) and doesn't make it:
/// the same seasons harden a strong man more than a weak one, and a strong
/// one who starts out avoiding contact stays short of a strong one who never
/// did.
#[test]
fn hits_make_more_of_a_strong_man() {
    let of = |strong: f64, physical: f64| {
        let mut p = freshman([78.0, 78.0, 78.0, strong, physical, 60.0]);
        p.attributes.set(Attr::LowerBody, strong);
        blitzes(p).get(Attr::Physicality)
    };
    let [strong, weak] = [85.0, 50.0].map(|x| of(x, 45.0));
    let shy = of(85.0, 25.0);
    println!("strong {strong:.1}, weak {weak:.1}, strong and shy {shy:.1}");
    assert!(strong > weak + 5.0, "strong {strong:.1}, weak {weak:.1}");
    assert!(shy < strong - 5.0, "shy {shy:.1}, strong {strong:.1}");
}

/// The usual man's lessons land as they are, a skill far ahead of what
/// carries it still learns something, and every part is a real rating.
#[test]
fn a_lesson_always_lands() {
    for pos in Position::ALL {
        for c in &CARRIERS[pos.index()] {
            assert!(!c.parts.is_empty() && c.parts.iter().all(|&(a, w)| a != c.skill && w > 0.0), "{pos:?}");
            let mut r = Attributes::filled(60.0);
            r.set(c.skill, 120.0);
            let lands = Carried::read(&r, pos, 25.0, &Uses::default()).lands(c.skill);
            assert!(lands > 0.1 && lands < 1.0, "{pos:?} {:?} {lands}", c.skill);
            r.set(c.skill, 20.0);
            assert!(Carried::read(&r, pos, 25.0, &Uses::default()).lands(c.skill) > 1.0, "{pos:?} {:?}", c.skill);
        }
    }
}
