//! Lifting builds strength at every spot: the body's year lands through what
//! a man does in the weight room, legs as well as his upper body, whether his
//! rating counts strength or not.

use crate::attributes::{Attr, AttributeGroup};
use crate::calendar::{Date, Weekday, YearDates};
use crate::development::{Focus, SeasonContext, develop_season, gap_before, grow_share, growth_age_factor};
use crate::player::{Level, Player, PlayingTime, ProspectOptions, generate_prospect};
use crate::positions::Position;
use crate::rng::Rng;
use crate::training::plan::{Week, neutral};
use crate::training::rules::{Block, Frame, Tier, weekly_base};
use crate::training::seat::{Place, focus_minutes};
use crate::training::week::{block_of_week, staff_week, usual_games};
use crate::training::work::{Role, share};
use crate::training::{FAMILIES, Family, body_after_load, close_year, cover, defers, family_of, land, prep};

const LIFTS: [Attr; 2] = [Attr::Strength, Attr::LowerBody];

fn body() -> impl Iterator<Item = Attr> {
    Attr::ALL.into_iter().filter(|a| a.profile().group == AttributeGroup::Physical)
}

/// Freshmen at one position.
fn freshmen(n: u32, pos: Position) -> Vec<Player> {
    let mut rng = Rng::new(format!("lifting-{pos}"));
    let made = |id| ProspectOptions { id: Some(id), position: Some(pos), age: Some(18), talent_z: Some(1.6) };
    (0..n).map(|k| generate_prospect(&mut rng, made(610_000 + k))).collect()
}

/// A college year's Mondays: the block, its reach and the neutral week.
fn year() -> Vec<(Block, [f64; FAMILIES], Week)> {
    let frames = [2026, 2027].map(|y| {
        let d = YearDates::new(y);
        Frame::college(&d, d.conference_championships, true)
    });
    let first = Date::ymd(2026, 8, 1).on_or_after(Weekday::Mon);
    (0..52)
        .map(|k| {
            let day = first.add(7 * k);
            let f = if day > frames[0].end { &frames[1] } else { &frames[0] };
            let block = block_of_week(f, day);
            let games = usual_games(Tier::College, block, day);
            let plan = |slot| neutral(Tier::College, slot);
            let week = staff_week(Tier::College, f, day, &games, false, "", false, &plan);
            (block, weekly_base(f, &f.weeks(), block), week)
        })
        .collect()
}

/// Opens a freshman's football year on 1 August.
fn opened(man: &Player) -> Player {
    let mut p = man.clone();
    let mut ctx = SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter);
    ctx.defer = true;
    develop_season(&mut p, &ctx, &mut Rng::new(man.id));
    p
}

/// His year from its opening, with `work` in the strength column each week
/// against the neutral one, and the strength it gave (upper body and legs).
fn lived(man: &Player, weeks: &[(Block, [f64; FAMILIES], Week)], work: impl Fn(Block) -> f64, on: Option<Attr>) -> f64 {
    let mut p = opened(man);
    for (k, (block, base, week)) in weeks.iter().enumerate() {
        let mut r = [1.0; FAMILIES];
        r[Family::Strength as usize] = work(*block);
        let focus = on.map(|a| {
            let camp = *block == Block::Camp;
            Focus::new(a, focus_minutes(week, week, week, Role::Starter, camp, Place::of(a), None))
        });
        let passed = cover(&mut p.train, base);
        land(&mut p, &share(&passed, &r, 1.0), focus, k as u64);
    }
    close_year(&mut p, None);
    LIFTS.iter().map(|&a| p.attributes.get(a) - man.attributes.get(a)).sum()
}

#[test]
fn every_body_rating_lands_through_the_strength_staffs_work() {
    for a in body() {
        let family = family_of(a);
        assert!(
            matches!(family, Family::Strength | Family::Speed | Family::Conditioning),
            "{a:?} grows with {family:?}"
        );
        for pos in Position::ALL {
            assert!(defers(pos, a), "{pos:?} {a:?}");
        }
    }
    assert_eq!(LIFTS.map(family_of), [Family::Strength; 2]);
}

#[test]
fn lifting_decides_who_gets_stronger_at_every_spot() {
    let weeks = year();
    let offseason = |b: Block| if matches!(b, Block::Winter | Block::Summer) { 0.33 } else { 1.0 };
    for pos in Position::ALL {
        let men: Vec<Player> = freshmen(40, pos);
        let mean = |f: &dyn Fn(&Player) -> f64| men.iter().map(f).sum::<f64>() / men.len() as f64;
        let usual = mean(&|p| lived(p, &weeks, |_| 1.0, None));
        let more = mean(&|p| lived(p, &weeks, |_| 1.5, None));
        let skips = mean(&|p| lived(p, &weeks, offseason, None));
        let legs = mean(&|p| lived(p, &weeks, |_| 1.0, Some(Attr::LowerBody)));
        println!("{pos:?}: usual {usual:.2}, more {more:.2}, skips the offseason {skips:.2}, legs focus {legs:.2}");
        assert!(more > usual + 0.03 && skips < usual - 0.03 && legs > usual + 0.03, "{pos:?}");
        // No strength for free: the usual man's year is what it always was.
        let at_once = mean(&|man| {
            let mut p = man.clone();
            let ctx = SeasonContext::new(Level::FBS, 12.0, PlayingTime::Starter);
            develop_season(&mut p, &ctx, &mut Rng::new(man.id));
            LIFTS.iter().map(|&a| p.attributes.get(a) - man.attributes.get(a)).sum()
        });
        assert!((usual - at_once).abs() < 0.35, "{pos:?}: {usual} through the year, {at_once} at once");
    }
}

#[test]
fn a_strength_focus_is_worked_in_winters_weight_room() {
    let weeks = year();
    let minutes = |a: Attr, on: Block| {
        let w = &weeks.iter().find(|w| w.0 == on).unwrap().2;
        focus_minutes(w, w, w, Role::Starter, false, Place::of(a), None)
    };
    for a in LIFTS {
        assert_eq!((minutes(a, Block::Winter), minutes(a, Block::Season)), (30.0, 30.0), "{a:?}");
    }
    assert_eq!(minutes(Attr::Speed, Block::Winter), 30.0);
    assert_eq!(minutes(Attr::Stamina, Block::Winter), 30.0);
    // Each of two points has half of its own place's time.
    let f = Focus::each(Attr::RouteRunning, Some(Attr::LowerBody), |a| if a == Attr::LowerBody { 30.0 } else { 0.0 });
    assert_eq!((f.minutes_on(Attr::RouteRunning), f.minutes_on(Attr::LowerBody)), (0.0, 15.0));
    for (block, _, w) in &weeks {
        let on = |a: Attr| focus_minutes(w, w, w, Role::Starter, *block == Block::Camp, Place::of(a), None);
        println!("{block:?}: legs {}, routes {}", on(Attr::LowerBody), on(Attr::RouteRunning));
    }
}

/// A save from before: spots that don't count strength had the year's paid
/// on 1 August, and legs grew with technique. Loaded, the part still ahead is
/// handed back, so the year gives the same strength and gives it once.
#[test]
fn an_older_save_pays_the_years_strength_once() {
    // A share of a year landed and taken back leaves the same gap.
    let (mut at, mut top) = (crate::Attributes::filled(40.0), crate::Attributes::filled(52.0));
    grow_share(&mut at, &mut top, Attr::Strength, 0.3, 0.4, 0.5, 0.0);
    let left = top.get(Attr::Strength) - at.get(Attr::Strength);
    assert!(left < 11.0 && (gap_before(left, 0.3, 0.4, 0.5) - 12.0).abs() < 1e-3, "{left}");
    let growth = |p: &Player, a: Attr| {
        let g = p.train.ctx(p, None, None);
        g.rate(a, growth_age_factor(p.train.development_age(), a.profile().growth_window))
    };
    for (pos, a) in [(Position::QB, Attr::Strength), (Position::CB, Attr::LowerBody), (Position::OT, Attr::LowerBody)] {
        for man in freshmen(20, pos) {
            let mut new = opened(&man);
            new.ceilings.set(a, new.attributes.get(a) + 12.0);
            let mut half = [0.0; FAMILIES];
            half[Family::Strength as usize] = 0.4;
            half[Family::Technique as usize] = 0.7;
            cover(&mut new.train, &half);
            // Where a save from before stands on the same day.
            let paid = if pos == Position::OT { 0.7 } else { 1.0 };
            let (mut old, rate) = (new.clone(), growth(&new, a));
            grow_share(&mut old.attributes, &mut old.ceilings, a, rate, paid, 0.0, 0.0);
            // And where the new rules would have him.
            grow_share(&mut new.attributes, &mut new.ceilings, a, rate, 0.4, 0.0, 0.0);
            body_after_load(&mut old);
            let (is, should) = (old.attributes.get(a), new.attributes.get(a));
            assert!((is - should).abs() < 0.15, "{pos:?} {a:?}: {is} loaded, {should} by the new rules");
        }
    }
}

#[test]
fn legs_never_rust_with_technique() {
    for pos in Position::ALL {
        assert!(!prep::technique(pos).contains(&Attr::LowerBody), "{pos:?}");
    }
    // A tackle's save from before, two points rusty: his legs come back.
    let mut man = freshmen(1, Position::DT).remove(0);
    man.train.rust = [0, 20];
    let ([_, second], was) = (prep::technique(Position::DT), man.attributes);
    man.ceilings.set(Attr::LowerBody, was.get(Attr::LowerBody) + 9.0);
    body_after_load(&mut man);
    assert_eq!(man.attributes.get(Attr::LowerBody), was.get(Attr::LowerBody) + 2.0);
    assert_eq!(man.attributes.get(second), was.get(second) - 2.0);
    prep::unrust(&mut man);
    assert!((man.attributes.get(second) - was.get(second)).abs() < 1e-9);
}
