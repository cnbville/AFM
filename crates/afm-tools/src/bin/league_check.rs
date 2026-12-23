//! The test league against a world's own teams (`docs/match-engine.md`,
//! "The test league is built like a world"): are the men the engine's sizes
//! are measured on built like the ones a career plays with?
//!
//! `league_check read <nfl|fbs|fcs|d2|naia|d3|juco|hs> <world file> <teams file>`
//! writes a world's teams at a level as a teams file (what `match_check`
//! keeps with AFM_TEAMS), so the world is read once.
//!
//! `league_check men <level> <teams file> [seed] [old]`: every position at
//! each place on the depth chart, the world's men against the test league's
//! (32 teams on `seed`; `old` the league scaled off the elite shapes, before
//! 2026-12-22): overall, body, know-how, then each rating, habit and piece
//! of craft further apart than AFM_GAP (2 points by default), and how far
//! apart the men are there. The last line sums it up: the mean gap over every
//! watched rating of every starter, in points.
//!
//! `league_check typical <file>`: the typical men the engine reads players
//! about at every level (`game::synthetic::Typical`), measured on the test
//! league's kind of teams; `crates/afm-engine/data/typical_men.csv` is this
//! file. With `<level> <teams file...>` after it, on those worlds' teams, to
//! compare.
//!
//! `league_check table <level> <teams file...>`: a level's chart for
//! `league_chart.rs`, measured on those worlds' teams: how each place on the
//! depth chart is rated, the men a team carries, its staff and what it runs.

use afm_engine::attributes::Attr;
use afm_engine::game::GameTeam;
use afm_engine::game::roster::{GamePlayer, depth_chart, starters};
use afm_engine::game::synthetic::{LEVELS, Typical};
use afm_engine::player::Level;
use afm_engine::positions::{Position, overall_for, raw_weight};
use afm_engine::tendencies::Tend;
use afm_tools::league::{STAFF, staff_rows};

/// A column of the table: its name and how a man reads on it.
type Read = (String, Box<dyn Fn(&GamePlayer) -> f64>);

/// Something read off a team.
type Of<'a, T> = &'a dyn Fn(&GameTeam) -> T;

fn division(name: &str) -> (Level, &'static str) {
    match name {
        "fbs" => (Level::FBS, "FBS"),
        "fcs" => (Level::FCS, "FCS"),
        "d2" => (Level::SmallCollege, "D2"),
        "naia" => (Level::SmallCollege, "NAIA"),
        "d3" => (Level::SmallCollege, "D3"),
        "juco" => (Level::SmallCollege, "JUCO"),
        "hs" => (Level::HS, "HS"),
        _ => (Level::NFL, "NFL"),
    }
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / n).sqrt())
}

/// The men at each position's places on the depth charts.
fn by_place(teams: &[GameTeam], level: Level, pos: Position) -> Vec<Vec<&GamePlayer>> {
    let margin = if level == Level::HS { 4.0 } else { 99.0 };
    let mut out: Vec<Vec<&GamePlayer>> = Vec::new();
    for t in teams {
        for (k, &i) in depth_chart(t, margin).list(pos).iter().enumerate() {
            if t.players[i].position != pos {
                continue;
            }
            if out.len() <= k {
                out.resize_with(k + 1, Vec::new);
            }
            out[k].push(&t.players[i]);
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |k: usize| args.get(k).map(String::as_str).unwrap_or("");
    let (level, div) = division(word(1));
    match word(0) {
        "read" => {
            let t = match level {
                Level::NFL => afm_tools::ab::world_nfl_teams(word(2)),
                Level::HS => afm_tools::ab::world_hs(word(2)),
                _ => afm_tools::ab::world_college(word(2), div),
            };
            std::fs::write(word(3), serde_json::to_vec(&t).unwrap()).expect("write the teams file");
            println!("{} teams, {} games", t.0.len(), t.2.len());
        }
        "table" => {
            table(level, &mut worlds(&args[2..]));
        }
        "typical" => {
            let mut out = Typical::header();
            if args.len() > 2 {
                let level = division(word(2)).0;
                out += &Typical::measure(level, &worlds(&args[3..])).rows(level);
            } else {
                for level in LEVELS {
                    out += &Typical::measure(level, afm_tools::league::typical_league(level)).rows(level);
                }
            }
            std::fs::write(word(1), out).expect("write the typical men");
        }
        "men" => {
            let world: afm_tools::ab::CollegeTeams =
                serde_json::from_slice(&std::fs::read(word(2)).expect("a teams file")).expect("a teams file");
            let seed = word(3).parse().unwrap_or(1);
            let test = if word(4) == "old" {
                afm_engine::game::synthetic::synthetic_league(level, 32, seed)
            } else {
                afm_tools::league::test_league(level, 32, seed)
            };
            men(level, &world.0, &test);
        }
        _ => eprintln!(
            "league_check read <level> <world file> <teams file> | men <level> <teams file> [seed] [old] | typical <file> [<level> <teams file...>] | table <level> <teams file...>"
        ),
    }
}

/// The teams in teams files.
fn worlds(files: &[String]) -> Vec<GameTeam> {
    files
        .iter()
        .flat_map(|f| {
            let t: afm_tools::ab::CollegeTeams =
                serde_json::from_slice(&std::fs::read(f).expect("a teams file")).expect("a teams file");
            t.0
        })
        .collect()
}

fn men(level: Level, world: &[GameTeam], test: &[GameTeam]) {
    let gap = std::env::var("AFM_GAP").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(2.0);
    let (mut sum, mut n, mut sds) = (0.0, 0.0, 0.0);
    for pos in Position::ALL {
        let mut reads: Vec<Read> = vec![
            ("overall".into(), Box::new(move |p| overall_for(pos, &p.attrs))),
            ("height".into(), Box::new(|p| p.height)),
            ("weight".into(), Box::new(|p| p.weight)),
            ("arm".into(), Box::new(|p| p.arm)),
            ("age".into(), Box::new(|p| p.age as f64)),
            ("know".into(), Box::new(|p| p.knowledge)),
            ("exp".into(), Box::new(|p| p.experience)),
            ("trust".into(), Box::new(|p| p.trust)),
            ("chem".into(), Box::new(|p| p.chem as f64)),
            ("prep".into(), Box::new(|p| p.prep as f64)),
            ("soft".into(), Box::new(|p| p.soft as f64)),
            ("fresh legs".into(), Box::new(|p| p.injury_proneness)),
        ];
        let head = reads.len();
        for a in Attr::ALL {
            reads.push((format!("{a:?}"), Box::new(move |p| p.attrs.get(a))));
        }
        let rated = reads.len();
        for t in Tend::ALL {
            reads.push((format!("~{}", t.key()), Box::new(move |p| p.tend.get(t))));
        }
        for c in afm_engine::craft::Craft::ALL {
            reads.push((format!("+{c:?}"), Box::new(move |p| p.craft.pts(c, 0.0))));
        }
        let (w, t) = (by_place(world, level, pos), by_place(test, level, pos));
        for k in 0..w.len().max(t.len()).min(starters(pos) + 3) {
            let empty = Vec::new();
            let (a, b) = (w.get(k).unwrap_or(&empty), t.get(k).unwrap_or(&empty));
            println!(
                "{pos:?} {} | men a team {:.2} / {:.2}",
                k + 1,
                a.len() as f64 / world.len() as f64,
                b.len() as f64 / test.len() as f64
            );
            if a.is_empty() || b.is_empty() {
                continue;
            }
            let mut far = String::new();
            for (i, (name, f)) in reads.iter().enumerate() {
                let (ma, sa) = mean_sd(&a.iter().map(|p| f(p)).collect::<Vec<_>>());
                let (mb, sb) = mean_sd(&b.iter().map(|p| f(p)).collect::<Vec<_>>());
                if i < head {
                    far += &format!("{name} {ma:.1}±{sa:.1} / {mb:.1}±{sb:.1}  ");
                    continue;
                }
                if i < rated && k < starters(pos) && raw_weight(pos, Attr::ALL[i - head]) > 0.0 {
                    sum += (mb - ma).abs();
                    sds += (sb - sa).abs();
                    n += 1.0;
                }
                let far_now = match name.as_bytes()[0] {
                    b'~' => (mb - ma).abs() >= 1.0,
                    b'+' => (mb - ma).abs() >= 0.3,
                    _ => (mb - ma).abs() >= gap,
                };
                if far_now {
                    if name.starts_with(['~', '+']) || !far.contains("\n") {
                        far += "\n   ";
                    }
                    far += &format!("{name} {ma:.1}±{sa:.1} / {mb:.1}±{sb:.1} ({:+.1})  ", mb - ma);
                }
            }
            println!("   {far}");
        }
    }
    let staff = |t: &[GameTeam], f: &dyn Fn(&GameTeam) -> f64| mean_sd(&t.iter().map(f).collect::<Vec<_>>());
    let rows: [(&str, Of<f64>); 14] = [
        ("dressed", &|t| t.players.len() as f64),
        ("offense reads", &|t| t.staff.offense.reading),
        ("offense adapts", &|t| t.staff.offense.adaptation),
        ("offense aggressive", &|t| t.staff.offense.aggressiveness),
        ("defense reads", &|t| t.staff.defense.reading),
        ("defense adapts", &|t| t.staff.defense.adaptation),
        ("defense aggressive", &|t| t.staff.defense.aggressiveness),
        ("game management", &|t| t.staff.game_management),
        ("strictness", &|t| t.staff.strictness),
        ("film study", &|t| t.staff.film_study),
        ("playbook", &|t| t.staff.playbook),
        ("install", &|t| t.staff.install),
        ("line chemistry", &|t| t.line_chem),
        ("week", &|t| t.week),
    ];
    for (name, f) in rows {
        let ((a, b), (c, d)) = (staff(world, f), staff(test, f));
        println!("staff {name}: {a:.2}±{b:.2} / {c:.2}±{d:.2}");
    }
    let share = |t: &[GameTeam], f: &dyn Fn(&GameTeam) -> String| {
        let mut m = std::collections::BTreeMap::new();
        for x in t {
            *m.entry(f(x)).or_insert(0.0) += 100.0 / t.len() as f64;
        }
        m.iter().map(|(k, v)| format!("{k} {v:.0}%")).collect::<Vec<_>>().join(", ")
    };
    let kinds: [(&str, Of<String>); 3] = [
        ("offense", &|t| format!("{:?}", t.staff.off_scheme)),
        ("front", &|t| format!("{:?}", t.staff.front)),
        ("shell", &|t| format!("{:?}", t.staff.shell)),
    ];
    for (name, f) in kinds {
        println!("{name}: {} / {}", share(world, f), share(test, f));
    }
    println!(
        "gap over the starters' watched ratings: {:.2} points in the mean, {:.2} in the spread",
        sum / f64::max(n, 1.0),
        sds / f64::max(n, 1.0)
    );
}

/// The level's row of `league_chart.rs`: each place's mean overall, and the
/// team's, the room's and the man's own share of how far apart they are
/// (the covariance between two positions' first men, between two places of
/// one room, and what is left).
fn table(level: Level, teams: &mut [GameTeam]) {
    let staff: Vec<[f64; STAFF.len()]> = teams.iter_mut().map(|t| staff_rows(t).map(|x| *x)).collect();
    let teams = &*teams;
    let n = teams.len() as f64;
    let mut rooms = Vec::new();
    for pos in Position::ALL {
        let mut per: Vec<Vec<f64>> = Vec::new();
        for t in teams {
            let margin = if level == Level::HS { 4.0 } else { 99.0 };
            let mut v: Vec<f64> = depth_chart(t, margin)
                .list(pos)
                .iter()
                .filter(|&&i| t.players[i].position == pos)
                .map(|&i| overall_for(pos, &t.players[i].attrs))
                .collect();
            v.sort_by(|a, b| b.total_cmp(a));
            per.push(v);
        }
        rooms.push((pos, per));
    }
    let cov = |a: &dyn Fn(usize) -> Option<f64>, b: &dyn Fn(usize) -> Option<f64>| {
        let v: Vec<(f64, f64)> = (0..teams.len()).filter_map(|t| Some((a(t)?, b(t)?))).collect();
        let m = v.len().max(1) as f64;
        let (ma, mb) = (v.iter().map(|x| x.0).sum::<f64>() / m, v.iter().map(|x| x.1).sum::<f64>() / m);
        v.iter().map(|x| (x.0 - ma) * (x.1 - mb)).sum::<f64>() / m
    };
    let (mut team, mut k) = (0.0, 0.0);
    for (i, (p, a)) in rooms.iter().enumerate() {
        for (q, b) in &rooms[i + 1..] {
            if !p.is_specialist() && !q.is_specialist() {
                team += cov(&|t| a[t].first().copied(), &|t| b[t].first().copied());
                k += 1.0;
            }
        }
    }
    let team = f64::max(team / k, 0.0);
    println!("    // {level:?}\n    Chart {{\n        team: {:.1},\n        rooms: &[", team.sqrt());
    for (pos, per) in &rooms {
        let dressed = (per.iter().map(Vec::len).sum::<usize>() as f64 / n).round() as usize;
        let place = |k: usize| {
            let v: Vec<f64> = per.iter().filter_map(|x| x.get(k).copied()).collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        let var: f64 =
            (0..dressed.min(3)).map(|k| cov(&|t| per[t].get(k).copied(), &|t| per[t].get(k).copied())).sum::<f64>()
                / dressed.clamp(1, 3) as f64;
        let room = if dressed > 1 {
            (cov(&|t| per[t].first().copied(), &|t| per[t].get(1).copied()) - team).max(0.0)
        } else {
            0.0
        };
        let man = (var - team - room).max(0.0);
        let places: Vec<String> = (0..dressed).map(|k| format!("{:.1}", place(k))).collect();
        let chem: Vec<f64> =
            teams.iter().flat_map(|t| t.players.iter().filter(|p| p.position == *pos).map(|p| p.chem as f64)).collect();
        let (cm, cs) = mean_sd(&chem);
        println!(
            "            r(Position::{pos:?}, &[{}], {:.1}, {:.1}, ({cm:.2}, {cs:.2})),",
            places.join(", "),
            room.sqrt(),
            man.sqrt()
        );
    }
    println!("        ],\n        staff: &[");
    for (k, (name, _)) in STAFF.iter().enumerate() {
        let (m, sd) = mean_sd(&staff.iter().map(|r| r[k]).collect::<Vec<_>>());
        println!("            ({m:.2}, {sd:.2}), // {name}");
    }
    let share = |f: &dyn Fn(&GameTeam) -> String| {
        let mut m = std::collections::BTreeMap::new();
        for t in teams {
            *m.entry(f(t)).or_insert(0.0) += 1.0 / n;
        }
        m
    };
    println!("        ],\n        schemes: &[");
    for (s, v) in share(&|t| format!("{:?}", t.staff.off_scheme)) {
        println!("            (OffScheme::{s}, {v:.2}),");
    }
    println!("        ],\n        shells: &[");
    for (s, v) in share(&|t| format!("{:?}", t.staff.shell)) {
        println!("            (Shell::{s}, {v:.2}),");
    }
    println!("        ],\n    }},");
    // How much a caller's ratings go together, for `league::CALLER_SHARED`.
    let c = |a: usize, b: usize| {
        let v: Vec<(f64, f64)> = staff.iter().map(|r| (r[a], r[b])).collect();
        let (ma, sa) = mean_sd(&v.iter().map(|x| x.0).collect::<Vec<_>>());
        let (mb, sb) = mean_sd(&v.iter().map(|x| x.1).collect::<Vec<_>>());
        v.iter().map(|x| (x.0 - ma) * (x.1 - mb)).sum::<f64>() / n / (sa * sb)
    };
    println!(
        "    // caller: skill-reading {:.2}, skill-adapts {:.2}, reading-creates {:.2}; offense-defense skill {:.2}",
        c(0, 1),
        c(0, 3),
        c(1, 4),
        c(0, 7)
    );
}
