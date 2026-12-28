//! Hard workers and hard players go together a little (Cain, 2026-12-26,
//! "Effort and work go together a bit more than today. [...] Exceptions stay
//! common"): work ethic against Motor, in both kinds of career.

use crate::attributes::Attr;
use crate::career::{CohortOptions, watch_cohort};
use crate::player::{Level, Player, ProspectOptions, generate_prospect};
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::Rng;
use crate::roots::{Road, start};
use crate::same::Same;
use crate::training::sports::Sports;
use crate::world::background::Bloodline;

/// A man's spot, how good he is, his work ethic and his Motor.
type Man = (Position, f64, f64, f64);

fn man(p: &Player) -> Man {
    (p.position, p.overall(), p.personality.work_ethic, p.attributes.get(Attr::Motor))
}

fn spread(xs: impl Iterator<Item = f64> + Clone) -> (f64, f64) {
    let n = xs.clone().count() as f64;
    let mean = xs.clone().sum::<f64>() / n;
    (mean, (xs.map(|x| (x - mean).same_powi(2)).sum::<f64>() / n).sqrt())
}

/// How many spreads each man's work ethic and Motor stand over the usual man
/// of his spot among them.
fn beside(men: &[Man]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for k in 0..POSITION_COUNT {
        let his: Vec<_> = men.iter().filter(|m| m.0.index() == k).collect();
        if his.len() < 20 {
            continue;
        }
        let (work, motor) = (spread(his.iter().map(|m| m.2)), spread(his.iter().map(|m| m.3)));
        out.extend(his.iter().map(|m| ((m.2 - work.0) / work.1, (m.3 - motor.0) / motor.1)));
    }
    out
}

fn together(men: &[(f64, f64)]) -> f64 {
    men.iter().map(|m| m.0 * m.1).sum::<f64>() / men.len() as f64
}

fn boys(n: u32) -> Vec<Player> {
    let mut rng = Rng::new("work-and-effort");
    (0..n).map(|id| generate_prospect(&mut rng, ProspectOptions { id: Some(id), ..Default::default() })).collect()
}

/// The tie is there from 14, and no spot gets lazier or harder workers by
/// it: every spot's work ethic stays at 10 and 3.5, and its Motor in an open
/// career where a standard one has it.
#[test]
fn a_boys_work_and_his_effort_go_together_and_no_spot_moves() {
    let standard = boys(60_000);
    let open: Vec<_> = standard
        .iter()
        .map(|p| {
            let mut p = p.clone();
            start(&mut p, 0.0, Bloodline::None, Sports::default(), Road::Football);
            p
        })
        .collect();
    let [was, now] = [&standard, &open].map(|ps| ps.iter().map(man).collect::<Vec<_>>());
    for men in [&was, &now] {
        let r = together(&beside(men));
        assert!((0.22..0.42).contains(&r), "{r}");
    }
    for pos in Position::ALL {
        let of = |men: &[Man], f: fn(&Man) -> f64| {
            let his: Vec<f64> = men.iter().filter(|m| m.0 == pos).map(f).collect();
            (his.len(), spread(his.iter().copied()))
        };
        let (n, work) = of(&was, |m| m.2);
        if n < 600 {
            continue;
        }
        assert!((work.0 - 10.0).abs() < 0.5 && (work.1 - 3.5).abs() < 0.25, "{pos:?} works {work:?}");
        let (motor, open) = (of(&was, |m| m.3).1, of(&now, |m| m.3).1);
        assert!((motor.0 - open.0).abs() < 2.0 && (motor.1 - open.1).abs() < 2.5, "{pos:?} {motor:?} {open:?}");
    }
}

/// It holds among the best men, who are picked for both: about one in ten of
/// the best at a spot is high in both and as many are low in both, where it
/// was one in sixteen, and one in thirty in an open career. A man who works
/// all week and coasts on Sunday still exists.
#[test]
fn the_best_men_show_it_and_the_exceptions_stay() {
    for open in [false, true] {
        let mut opts = CohortOptions::new(120_000, "work-and-effort");
        opts.open = open;
        let mut men: Vec<Man> = Vec::new();
        watch_cohort(opts, &mut |l| {
            if l.level == Level::FBS && l.player.age >= 20 {
                men.push(man(l.player));
            }
        });
        let mut best = Vec::new();
        for k in 0..POSITION_COUNT {
            let mut his: Vec<Man> = men.iter().filter(|m| m.0.index() == k).copied().collect();
            his.sort_by(|a, b| b.1.same_cmp(&a.1));
            his.truncate(his.len() / 2);
            best.extend(his);
        }
        let best = beside(&best);
        let share = |f: fn(f64, f64) -> bool| best.iter().filter(|m| f(m.0, m.1)).count() as f64 / best.len() as f64;
        let both = share(|work, motor| work > 0.7 && motor > 0.7);
        let neither = share(|work, motor| work < -0.7 && motor < -0.7);
        let split = share(|work, motor| work * motor < 0.0 && work.abs() > 0.7 && motor.abs() > 0.7);
        let r = together(&best);
        println!("open {open}: {} men, r {r:.2}, both {both:.3}, neither {neither:.3}, split {split:.3}", best.len());
        assert!((0.15..0.5).contains(&r), "open {open}: {r}");
        assert!((0.06..0.14).contains(&both), "open {open}: {both}");
        assert!((0.06..0.14).contains(&neither), "open {open}: {neither}");
        assert!((0.03..0.10).contains(&split), "open {open}: {split}");
    }
}
