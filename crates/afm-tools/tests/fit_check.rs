//! The scheme-fit check (lane SF0, `docs/design/scheme-fit.md`) on a tiny
//! run: it plays and reads back, a stopped run picks up where it was, an
//! arm changes only its own man, the same arm plays the same games every
//! time, a drawn man plays inside his band, every claim behind the repeat
//! table names a real arm and measure, the world's fit (lane SF11,
//! `systems::fits`) reads the shape of a man's game job by job, and the
//! value tables' machines (lane VM1, `fit::tables`) keep sums that add up
//! to one machine's and systems pool only when they agree, and the
//! starters' spread (lane VM2, `worth::spreads`) reads the typical men at the jobs,
//! and the nightly's prints (lane VM3, `tables::prints`) hold and tell.
//! Sizes are the tool's job (`cargo run --release --bin fit_check`), not
//! this test's.

use afm_engine::attributes::Attr;
use afm_engine::player::{Level, Player, ProspectOptions, generate_prospect};
use afm_engine::positions::{Position, overall_for};
use afm_engine::rng::Rng;
use afm_engine::spots::{SPOT_COUNT, Spot};
use afm_engine::world::systems::{JobNorm, SystemNorms, fit_job, fits, job_weights};
use afm_tools::ab::Part;
use afm_tools::fit::{self, ROLES, Setup, read};

fn arm<'a>(all: &'a [fit::Arm], id: &str) -> &'a fit::Arm {
    all.iter().find(|a| a.id == id).unwrap_or_else(|| panic!("no arm {id}"))
}

#[test]
fn a_tiny_run_plays_reads_and_picks_up() {
    let dir = std::env::temp_dir().join(format!("fit_check_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let all = fit::arms(Level::FBS);
    let words: Vec<String> =
        ["FS-wc-ZoneCoverage+15", "RB1-pg-heavy1", "CBS-wc-man-built"].iter().map(|s| s.to_string()).collect();
    let list = fit::pick(&all, &words);
    let ids: Vec<&str> = list.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["base-wc", "base-pg", "FS-wc-ZoneCoverage+15", "CBS-wc-man-built", "RB1-pg-heavy1"]);
    let setup = Setup { level: Level::FBS, games: 40, seed: 151 };
    fit::run(&setup, &dir, &list).expect("the run");
    let run = read::Run::load(&dir).expect("read it back");
    assert_eq!(run.arms.len(), list.len());
    let files = read::report(&run).expect("the report");
    for f in ["FS.md", "CBS.md", "RB1.md", "effects.csv", "_bases.md", "_compact.md", "_items.md", "_recruited.md"] {
        assert!(files.iter().any(|x| x == f), "{f} not written: {files:?}");
        assert!(std::fs::metadata(dir.join("report").join(f)).is_ok_and(|m| m.len() > 0), "{f} empty");
    }
    // The arm's effects read back: the free safety's own picks (40 games can
    // leave one man with none, and a count of none has no spread) and the
    // defense's, which never come that few.
    let eff = read::effects(&run);
    let picks = eff.get("FS-wc-ZoneCoverage+15", "INT/season").expect("picks a season");
    assert!(picks.base >= 0.0 && picks.diff.is_finite(), "{picks:?}");
    let team = eff.get("FS-wc-ZoneCoverage+15", "team INT/season").expect("the defense's picks");
    assert!(team.base > 0.0 && team.se > 0.0 && team.diff.is_finite(), "{team:?}");
    // The as-recruited draw found a man who plays inside his band.
    let drawn = run.arm("RB1-pg-heavy1").expect("the draw");
    let m = &drawn.men[0];
    assert!(m.drawn && (225.0..=231.0).contains(&m.weight), "{m:?}");
    // A stopped run picks up where it was: a kept arm isn't played again.
    std::fs::remove_file(dir.join("RB1-pg-heavy1.f32")).unwrap();
    let before = std::fs::metadata(dir.join("base-wc.f32")).unwrap().modified().unwrap();
    fit::run(&setup, &dir, &list).expect("picks up");
    assert_eq!(std::fs::metadata(dir.join("base-wc.f32")).unwrap().modified().unwrap(), before);
    let again = read::Run::load(&dir).expect("read it again");
    assert_eq!(again.arms.len(), list.len());
    assert_eq!(again.arm("RB1-pg-heavy1").unwrap().x, drawn.x, "the replayed arm plays the same games");
    // A folder holding another run's settings is refused, and so is a game
    // count that would give the blocks uneven games.
    assert!(fit::run(&Setup { seed: 152, ..setup }, &dir, &list).is_err());
    assert!(fit::run(&Setup { games: 100, ..setup }, &dir.join("uneven"), &list).is_err());
    assert!(!dir.join("uneven").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_arm_changes_its_man_and_replays_the_same_games() {
    let (base, _) = fit::league(Level::FBS, 151);
    let b = fit::base_team(&base[0], Level::FBS);
    let all = fit::arms(Level::FBS);
    let (typ, _) = fit::arm_team(&base, &b, arm(&all, "base-wc"), Level::FBS);
    let a = arm(&all, "FS-wc-ZoneCoverage+15");
    let (t, men) = fit::arm_team(&base, &b, a, Level::FBS);
    let fs = b.at[fit::role("FS")];
    assert_eq!(men.len(), 1);
    assert_eq!(men[0].role, "FS");
    for (k, (p, q)) in typ.players.iter().zip(&t.players).enumerate() {
        for x in Attr::ALL {
            let want =
                if k == fs && x == Attr::ZoneCoverage { (p.attrs.get(x) + 15.0).min(99.0) } else { p.attrs.get(x) };
            // Ratings are kept as f32.
            assert!((q.attrs.get(x) - want).abs() < 1e-4, "player {k} {x:?}: {} against {want}", q.attrs.get(x));
        }
    }
    let (x1, _) = fit::run_arm(&base, &b, a, Level::FBS, 40, 151);
    let (x2, _) = fit::run_arm(&base, &b, a, Level::FBS, 40, 151);
    assert_eq!(x1.len(), fit::NB * fit::width());
    assert!(x1 == x2, "the same arm played different games");
}

#[test]
fn a_drawn_man_plays_inside_his_band() {
    for (level, seed) in [(Level::FBS, 151), (Level::NFL, 161)] {
        let (base, _) = fit::league(level, seed);
        let b = fit::base_team(&base[0], level);
        let all = fit::arms(level);
        let mut drawn = 0;
        for bd in fit::bands(level) {
            let typical = {
                let p = &b.team.players[b.at[fit::role(bd.role)]];
                overall_for(p.position, &p.attrs)
            };
            for (side, subs) in &bd.sides {
                for (i, &(lo, hi)) in subs.iter().enumerate() {
                    let id = format!("{}-{}-{side}{}", bd.role, bd.ctx.name(), i + 1);
                    let (_, men) = fit::arm_team(&base, &b, arm(&all, &id), level);
                    let m = &men[0];
                    if !m.drawn {
                        continue;
                    }
                    drawn += 1;
                    let v = if bd.part == Part::Forty { m.forty } else { m.weight };
                    assert!((lo..=hi).contains(&v), "{level:?} {id}: plays at {v:.2}, band {lo}-{hi}");
                    assert!(
                        (m.overall - typical).abs() <= 3.0,
                        "{level:?} {id}: overall {:.1}, typical {typical:.1}",
                        m.overall
                    );
                }
            }
        }
        assert!(drawn >= 40, "{level:?}: only {drawn} of 48 draws found a man");
    }
}

#[test]
fn every_claim_names_an_arm_and_a_measure() {
    for level in [Level::FBS, Level::NFL, Level::HS] {
        let all = fit::arms(level);
        let mut seen = std::collections::HashSet::new();
        for a in &all {
            assert!(seen.insert(a.id.clone()), "{} twice", a.id);
        }
        let season = if level == Level::NFL { 17.0 } else { 12.0 };
        for (label, id, metric, _) in read::CLAIMS {
            let a = arm(&all, id);
            let role = if a.who.len() == 1 { ROLES[a.who[0]] } else { "CB1" };
            assert!(
                read::metrics_for(role, season).iter().any(|m| m.name == *metric),
                "{label}: {role} has no measure {metric}"
            );
        }
        for id in fit::REPEAT {
            arm(&all, id);
        }
        for (_, id, _, _) in read::CLAIMS {
            assert!(fit::REPEAT.contains(id), "{id} is behind the repeat table but not in the repeat set");
        }
        let repeat = fit::pick(&all, &["repeat".to_string()]);
        assert_eq!(repeat.iter().filter(|a| !a.is_base()).count(), fit::REPEAT.len());
    }
}

#[test]
fn the_fit_reads_the_shape_of_his_game() {
    let norms: SystemNorms = [JobNorm::default(); SPOT_COUNT];
    let mut rng = Rng::new(9u32);
    for (i, &pos) in Position::ALL.iter().enumerate() {
        for j in 0..20u32 {
            let p = generate_prospect(
                &mut rng,
                ProspectOptions {
                    id: Some(1_000 * i as u32 + j),
                    position: Some(pos),
                    age: Some(21),
                    talent_z: Some(-0.5 + 0.1 * j as f64),
                },
            );
            let f = fits(&p, pos, &norms);
            // Fit is against the average system of its kind (unless one is
            // held at the scale's end).
            for r in [0..5, 5..7, 7..11] {
                if r.clone().any(|s| f[s].abs() >= 1.5 - 1e-9) {
                    continue;
                }
                let mean = r.clone().map(|s| f[s]).sum::<f64>() / r.len() as f64;
                assert!(mean.abs() < 1e-9, "{pos:?} {r:?}: the kind's fits average {mean}");
            }
            // A man better by as much on every rating fits each system the
            // same: fit is the shape of his game, not his level.
            let mut q = p.clone();
            for a in Attr::ALL {
                q.attributes.add(a, 3.0);
            }
            let job = |x: &Player| fit_job(&x.attributes, x.body.weight, x.body.height, pos);
            if job(&p) == job(&q) {
                let g = fits(&q, pos, &norms);
                for s in 0..11 {
                    assert!((f[s] - g[s]).abs() < 1e-4, "{pos:?} slot {s}: {} against {}", f[s], g[s]);
                }
            }
        }
    }
    // Job by job (scheme-fit item 24): the free and strong safety, the
    // three linebackers and the outside and slot corner each read their own
    // weights.
    for (a, b) in [
        (Spot::FS, Spot::SS),
        (Spot::MLB, Spot::OLB),
        (Spot::MLB, Spot::SAM),
        (Spot::OLB, Spot::SAM),
        (Spot::CB, Spot::NB),
    ] {
        assert!((5..11).any(|s| job_weights(a, s) != job_weights(b, s)), "{a:?} and {b:?} read the same weights");
    }
    // Every job the systems ask about is weighed in each kind it plays in.
    for job in Spot::ALL {
        let pos = job.position();
        let ranges: &[(usize, usize)] = match pos {
            Position::K | Position::P | Position::LS => &[],
            Position::CB | Position::S => &[(7, 11)],
            Position::DT | Position::EDGE | Position::LB => &[(5, 7), (7, 11)],
            _ => &[(0, 5)],
        };
        for &(a, b) in ranges {
            assert!((a..b).any(|s| !job_weights(job, s).is_empty()), "{job:?} has no weights in slots {a}-{b}");
        }
    }
}

#[test]
fn the_value_tables_machines_sums_add_up() {
    use afm_tools::fit::tables::pool_column;
    use afm_tools::fit::worth::{HEAD, SideSums, layout, play_pairs, side_sums};
    let (base, _) = fit::league(Level::FBS, 151);
    let b = fit::base_team(&base[0], Level::FBS);
    let lay = layout(&b);
    let width = HEAD + lay.width;
    let offense = |k0: usize, k1: usize| {
        let rows = play_pairs(&base, &b, &lay, Level::FBS, 151, k0, k1);
        side_sums(&rows, width, HEAD..HEAD + lay.off, true, base.len(), k0)
    };
    // Two machines' twin pairs and one machine's same pairs.
    let mut first = offense(0, 2);
    let second = offense(2, 4);
    let one = offense(0, 4);
    // A machine's sums go to its file and come back the same.
    let mut bytes = Vec::new();
    second.write(&mut bytes);
    let mut at = 0;
    let back = SideSums::read(&bytes, &mut at).expect("the sums read back");
    assert_eq!(at, bytes.len());
    assert_eq!(back.groups, second.groups);
    for (a, c) in back.lin.iter().zip(&second.lin) {
        assert_eq!((&a.xx, &a.xy, a.yy, a.n), (&c.xx, &c.xy, c.yy, c.n));
    }
    first.merge(&back);
    // The straight sums add up to one machine's; the even sums are centered
    // machine by machine, so only their products are compared.
    let close =
        |a: &[f64], c: &[f64]| a.iter().zip(c).all(|(x, y)| (x - y).abs() <= 1e-9 * (1.0 + x.abs().max(y.abs())));
    assert_eq!(first.lin.len(), one.lin.len());
    for (a, c) in first.lin.iter().zip(&one.lin) {
        assert!(close(&a.xx, &c.xx) && close(&a.xy, &c.xy) && close(&[a.yy], &[c.yy]), "straight sums differ");
        assert_eq!(a.n, c.n);
    }
    assert!(close(&first.even.q, &one.even.q), "even sums' products differ");
    assert_eq!(first.even.n, one.even.n);
    // Systems that agree share one number; one far from the rest keeps its
    // own, pulled toward the middle by its noise.
    assert!(pool_column(&[1.0, 1.1, 0.9, 1.0, 1.05], &[0.2; 5]).is_none());
    let own = pool_column(&[0.0, 3.0, 0.0, 0.0, 0.0], &[0.2; 5]).expect("the systems differ");
    assert!(own[1].0 > 1.5 && own[1].0 < 3.0 && own[0].0 < 0.5, "{own:?}");
}

#[test]
fn the_starters_spread_reads_the_typical_starters() {
    // Lane VM2: `worth::spreads` reads the men who hold the value tables'
    // jobs on the league and depth charts the engine's typical men come
    // from, so its means are the typical man's at each of those places. The
    // men come out of the class sim, so a lane that changes how boys are made
    // or grow moves them off the file; past 3 points the file is stale
    // (`league_check typical` measures it again, and the engine with it).
    use afm_engine::game::synthetic::typical_at;
    use afm_tools::fit::worth::{Input, job_men, spreads};
    use afm_tools::league::TYPICAL_TEAMS;
    let rows = spreads(Level::HS);
    let mut rated = 0;
    for r in &rows {
        let k = job_men(r.pos);
        assert!(r.sd >= 0.0 && r.men == TYPICAL_TEAMS * k, "{:?} {}: {} men", r.pos, r.input.name(), r.men);
        if let Input::Rating(a) = r.input {
            let t = (0..k).map(|d| typical_at(Level::HS, r.pos, d).0[a.index()]).sum::<f64>() / k as f64;
            assert!((r.mean - t).abs() < 3.0, "{:?} {a:?}: {} against {t}", r.pos, r.mean);
            rated += 1;
        }
    }
    assert_eq!(rated, 11 * Attr::ALL.len());
}

#[test]
fn the_nightly_prints_hold_and_tell() {
    // Lane VM3: the nightly run measures a level again only when its prints
    // change, so a print must come out the same on every call and change
    // when the games do (here another seed's), and games come in twins.
    use afm_tools::fit::tables::prints;
    let dir = std::env::temp_dir().join(format!("fit_check_prints_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let read = |sub: &str| -> serde_json::Value {
        let t = std::fs::read_to_string(dir.join(sub).join("prints.json")).expect("the prints");
        serde_json::from_str(&t).expect("prints read back")
    };
    prints(Level::HS, 8, 151, &dir.join("a")).expect("prints");
    prints(Level::HS, 8, 151, &dir.join("b")).expect("prints again");
    prints(Level::HS, 8, 152, &dir.join("c")).expect("another seed's");
    let (a, b, c) = (read("a"), read("b"), read("c"));
    assert_eq!((&a["setup"], &a["rows"]), (&b["setup"], &b["rows"]), "the same games print the same");
    assert_eq!(a["setup"].as_str().map(str::len), Some(16));
    assert_ne!(a["rows"], c["rows"], "other games print otherwise");
    assert_eq!(a["games"], 8);
    assert!(prints(Level::HS, 7, 151, &dir.join("odd")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
