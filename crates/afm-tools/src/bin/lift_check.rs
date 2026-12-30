//! What lifting does for strength (upper and lower body), position by
//! position: the same college men (or pros, or high schoolers) through one
//! football year on the calendar's own weeks, each with the same coaches and
//! the same luck, once on a neutral week and once each on a week with more or
//! less in the weight room, on a year he skips the winter's and the summer's
//! lifting, with extra lifting on his own and with a focus on his strength or
//! his legs. Prints how many rating points the year gave the usual man, how
//! many of them by 1 January, and what each other way of lifting adds or
//! takes. With `open` the same for an Open development career.
//!
//! `missed` is the same man with the sessions he misses taken out
//! (`training::attend`): beside the usual year it should be 0, since how
//! often a man like him misses is in his yearly rate. `one` is one lift more
//! missed every fourth week, `home` a year with a parent seriously ill.
//!
//! The usual man's year is the same whatever carries it: the yearly step
//! without a calendar stands beside it (`at once`).
//!
//! Usage: lift_check [men a position] [seed] [open], or
//! lift_check world [world file or scale] [history years] [seed] [days]
//! [world file to write]: what head coaches' rules on lifts do in a world
//! played on (`afm_tools::lift_rule`).

use afm_engine::attributes::Attr;
use afm_engine::calendar::{Date, Weekday, YearDates};
use afm_engine::development::{Focus, SeasonContext, develop_season};
use afm_engine::player::{ProspectOptions, generate_prospect};
use afm_engine::training::attend::{self, Shape};
use afm_engine::training::plan::{Kind, Week, neutral};
use afm_engine::training::prep;
use afm_engine::training::rules::{Block, Frame, Tier, weekly_base};
use afm_engine::training::seat::{Place, Plan, focus_minutes, own_week};
use afm_engine::training::week::{block_of_week, staff_week, usual_games};
use afm_engine::training::work::{Role, ratio, share, week_work};
use afm_engine::training::{FAMILIES, close_year, cover, land};
use afm_engine::{Level, Player, PlayingTime, Position, Rng};
use rayon::prelude::*;

/// How a man lifts through the year.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    Usual,
    /// The staff's weight room periods this many times as long.
    Room(f64),
    /// He does a third of the winter's and the summer's work.
    Skips,
    /// Extra lifting on his plan, and he really does it.
    Extra,
    Focus(Attr),
    /// The days he misses by his makeup.
    Missed,
    /// The same with one more lift missed every fourth week.
    One,
    /// The same with trouble at home all year, at its worst.
    Home,
}

const WAYS: [(&str, Way); 10] = [
    ("usual", Way::Usual),
    ("heavy", Way::Room(1.5)),
    ("light", Way::Room(0.5)),
    ("skips", Way::Skips),
    ("extra", Way::Extra),
    ("focus up", Way::Focus(Attr::Strength)),
    ("focus leg", Way::Focus(Attr::LowerBody)),
    ("missed", Way::Missed),
    ("one", Way::One),
    ("home", Way::Home),
];

/// One week of the calendar as every man of a role lives it.
struct Monday {
    day: Date,
    block: Block,
    base: [f64; FAMILIES],
    week: Week,
}

fn calendar(tier: Tier) -> Vec<Monday> {
    let frame = |y: i32| {
        let d = YearDates::new(y);
        if tier == Tier::Pro { Frame::pro(&d, false) } else { Frame::college(&d, d.conference_championships, true) }
    };
    let frames = [frame(2026), frame(2027)];
    let first = Date::ymd(2026, 8, 1).on_or_after(Weekday::Mon);
    (0..52)
        .map(|k| {
            let day = first.add(7 * k);
            let f = if day > frames[0].end { &frames[1] } else { &frames[0] };
            let block = block_of_week(f, day);
            let games = usual_games(tier, block, day);
            let week = staff_week(tier, f, day, &games, false, "", false, &|slot| neutral(tier, slot));
            Monday { day, block, base: weekly_base(f, &f.weeks(), block), week }
        })
        .collect()
}

fn level_at(age: u32) -> Level {
    match age {
        0..=17 => Level::HS,
        18..=21 => Level::FBS,
        _ => Level::NFL,
    }
}

/// One year from 1 August to the next: how far his upper body and his legs
/// stand above where he began, on 1 January and at the end.
fn year(p: &Player, way: Way, weeks: &[Monday], luck: u32) -> [[f64; 2]; 2] {
    let mut p = p.clone();
    let (was, role) = (lifts(&p), Role::of(p.position, Some(PlayingTime::Starter)));
    let mut ctx = SeasonContext::new(level_at(p.age), 12.0, PlayingTime::Starter);
    ctx.defer = true;
    develop_season(&mut p, &ctx, &mut Rng::new(luck));
    let mut by_january = [0.0; 2];
    for (k, m) in weeks.iter().enumerate() {
        let camp = m.block == Block::Camp;
        let mut mine = m.week.clone();
        let mut focus = None;
        match way {
            Way::Room(times) => {
                for x in mine.days.iter_mut().flat_map(|d| &mut d.periods).filter(|x| x.kind == Kind::WeightRoom) {
                    x.min = (f64::from(x.min) * times).round() as _;
                }
            }
            Way::Extra => mine = own_week(&m.week, &Plan { extra: 4, ..Default::default() }, false, true),
            Way::Focus(a) => {
                let minutes = focus_minutes(&m.week, &m.week, &m.week, role, camp, Place::of(a), None);
                focus = Some(Focus::new(a, minutes));
            }
            Way::Usual | Way::Skips | Way::Missed | Way::One | Way::Home => {}
        }
        let mut r = ratio(&week_work(&mine, role, camp, 1.0), &week_work(&m.week, role, camp, 1.0));
        if way == Way::Skips && matches!(m.block, Block::Winter | Block::Summer | Block::Break | Block::Phase1) {
            r = [0.33; FAMILIES];
        }
        let mut gone = None;
        if matches!(way, Way::Missed | Way::One | Way::Home) {
            let shape = Shape::of(&m.week, role, camp, 1.0);
            let c = attend::ordinary(&p);
            let c = attend::Chance { now: if way == Way::Home { c.usual + attend::HOME * 0.3 } else { c.now }, ..c };
            let mut went = attend::roll(p.id, c, shape.on, shape.lifts, prep::key(u64::from(luck), m.day));
            if way == Way::One && k % 4 == 0 && shape.lifts != 0 {
                went.missed |= 1 << shape.lifts.trailing_zeros();
            }
            gone = Some((shape, went, c.usual));
        }
        let passed = cover(&mut p.train, &m.base);
        let mut s = share(&passed, &r, 1.0);
        if let Some((shape, went, usual)) = gone {
            shape.charge(&mut s, went, usual);
        }
        land(&mut p, &s, focus, u64::from(luck ^ (k as u32 + 1).wrapping_mul(0x85EB_CA51)));
        if m.day < Date::ymd(2027, 1, 1) {
            by_january = gain(&p, was);
        }
    }
    close_year(&mut p, None);
    [by_january, gain(&p, was)]
}

fn lifts(p: &Player) -> [f64; 2] {
    [p.attributes.get(Attr::Strength), p.attributes.get(Attr::LowerBody)]
}

fn gain(p: &Player, was: [f64; 2]) -> [f64; 2] {
    let now = lifts(p);
    [now[0] - was[0], now[1] - was[1]]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "world") {
        return afm_tools::lift_rule::run(&args[1..]);
    }
    let men: u32 = args.first().and_then(|s| s.parse().ok()).unwrap_or(400);
    let seed: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(97);
    let open = args.get(2).is_some_and(|s| s == "open");
    println!("{} career, {men} men a position", if open { "An Open development" } else { "A standard" });
    for (label, age, tier) in [
        ("College, his first year (18)", 18, Tier::College),
        ("College, his third year (20)", 20, Tier::College),
        ("NFL, 23", 23, Tier::Pro),
    ] {
        let weeks = calendar(tier);
        println!("\n{label}: rating points in a year, upper body / legs; the ways beside the usual man's year");
        print!("{:<4} {:>11} {:>11} {:>11}", "", "at once", "usual", "by 1 Jan");
        WAYS[1..].iter().for_each(|(name, _)| print!(" {name:>11}"));
        println!();
        let mut all = vec![[0.0; 2]; WAYS.len() + 2];
        for pos in Position::ALL {
            let rows: Vec<Vec<[f64; 2]>> = (0..men)
                .into_par_iter()
                .map(|i| {
                    let id = 900_000 + i + 10_000 * pos.index() as u32;
                    let mut rng = Rng::new(seed ^ id.wrapping_mul(0x9E37_79B9));
                    let z = 1.6 + 0.5 * rng.normal(0.0, 1.0);
                    let mut p = generate_prospect(
                        &mut rng,
                        ProspectOptions { id: Some(id), position: Some(pos), age: Some(14), talent_z: Some(z) },
                    );
                    if open {
                        p.learning = Some(Default::default());
                    }
                    while p.age < age {
                        let ctx = SeasonContext::new(level_at(p.age), 12.0, PlayingTime::Starter);
                        develop_season(&mut p, &ctx, &mut rng);
                    }
                    let luck = seed ^ id;
                    let mut once = p.clone();
                    let ctx = SeasonContext::new(level_at(p.age), 12.0, PlayingTime::Starter);
                    develop_season(&mut once, &ctx, &mut Rng::new(luck));
                    let ways: Vec<_> = WAYS.iter().map(|&(_, way)| year(&p, way, &weeks, luck)).collect();
                    let mut row = vec![gain(&once, lifts(&p)), ways[0][1], ways[0][0]];
                    row.extend(ways[1..].iter().map(|w| [w[1][0] - ways[0][1][0], w[1][1] - ways[0][1][1]]));
                    row
                })
                .collect();
            print!("{:<4}", pos.name());
            for (k, sum) in all.iter_mut().enumerate() {
                let mean = [0, 1].map(|x| rows.iter().map(|r| r[k][x]).sum::<f64>() / f64::from(men));
                for x in 0..2 {
                    sum[x] += mean[x] / Position::ALL.len() as f64;
                }
                cell(k, mean);
            }
            println!();
        }
        print!("{:<4}", "All");
        all.iter().enumerate().for_each(|(k, &mean)| cell(k, mean));
        println!();
    }
}

fn cell(k: usize, [up, leg]: [f64; 2]) {
    let text = if k < 3 { format!("{up:.2}/{leg:.2}") } else { format!("{up:+.2}/{leg:+.2}") };
    print!(" {text:>11}");
}
