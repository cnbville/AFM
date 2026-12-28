//! Who changes FBS conference, measured (big leagues invite the right
//! schools, 2026-12-23): a world on the stand-in played on, then every FBS
//! school whose conference differs from its season before, from 2027, with
//! what it brought from its last three seasons: its record read against who
//! it played (`season_share`), that as a percentile of every FBS school's,
//! its fans against the league it joined. Grouped as `realign_real.py`
//! groups the real moves of 2005-2025 (`data/real-world/realign_real.json`):
//! into a power league from below, power to power, and below the power
//! leagues.
//!
//! Then the levels below the FBS (`world::lower`): who changed league or
//! level, which colleges dropped football or began it, and which leagues
//! ended or were founded, a season, beside the real rates of 2005-2026
//! (`data/real-world/small_college_moves.json`), each with its own reason.
//! Usage: realign_check [seed] [history_years] [future_years] [scale]
//! (`AFM_LOAD=<world file>` reads a world instead, `AFM_PLAY=1` plays it on
//! `future_years`, `AFM_QUICK=1` runs only its colleges' moves on, with
//! made-up results and no games: seconds a season; `AFM_DRAWS=<n>` other
//! draws for a quick run; `AFM_BUILT=<file>` writes the world as built and
//! `AFM_SAVE=<file>` as played; `AFM_READS=1` prints each league's best
//! reads; `AFM_ROWS=<file>` writes every move below the FBS as a row).

use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::program::{Program, season_share};
use afm_engine::world::{World, WorldOptions};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(743);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let future: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(10);
    let scale: f64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.02);
    let w = match std::env::var("AFM_LOAD") {
        Ok(path) => {
            let mut w = afm_engine::save::read_world(std::path::Path::new(&path)).expect("read the world");
            // Read before anything moves.
            if std::env::var("AFM_READS").is_ok() {
                afm_engine::debug::lower_years(&mut w, 0);
                reads(&w);
            }
            // AFM_QUICK=1: the colleges' moves alone, without the games.
            if std::env::var("AFM_QUICK").is_ok() {
                if let Some(n) = std::env::var("AFM_DRAWS").ok().and_then(|x| x.parse::<u32>().ok()) {
                    w.options.seed ^= n.wrapping_mul(0x9E37_79B9);
                }
                afm_engine::debug::lower_years(&mut w, future);
            }
            // AFM_PLAY=1: play the loaded world on `future` seasons.
            if std::env::var("AFM_PLAY").is_ok() {
                for _ in 0..future {
                    w.advance_year();
                    eprintln!("season {} played", w.year - 1);
                }
            }
            w
        }
        Err(_) => {
            let opts = WorldOptions {
                seed,
                history_years: years,
                keep_game_log: false,
                scale,
                engine_from: Some(2100),
                ..Default::default()
            };
            let mut w = World::new_watched(opts, |w, secs| eprintln!("season {} built in {secs:.0}s", w.year - 1));
            // AFM_BUILT=<file>: the world as built, before it plays on.
            if let Ok(path) = std::env::var("AFM_BUILT") {
                afm_engine::save::write_world(&w, std::path::Path::new(&path), "realign_check", "built", None)
                    .expect("write the world");
            }
            for _ in 0..future {
                w.advance_year();
                eprintln!("season {} played", w.year - 1);
            }
            if let Ok(path) = std::env::var("AFM_SAVE") {
                afm_engine::save::write_world(&w, std::path::Path::new(&path), "realign_check", "now", None)
                    .expect("write the world");
            }
            w
        }
    };
    report(&w);
    below(&w);
    if std::env::var("AFM_READS").is_ok() {
        reads(&w);
    }
}

/// One line of the report below the FBS: what happened, the season it took
/// effect in, the levels before and after (the same inside a level).
struct Row {
    kind: &'static str,
    season: i32,
    from: Division,
    to: Division,
    name: String,
    was: String,
    now: String,
    why: String,
}

/// The levels below the FBS: moves, stops, starts and leagues after 2026.
fn below(w: &World) {
    use afm_engine::world::program::division_era_name;
    let levels = [Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO];
    let last = w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).max().unwrap_or(0);
    if last < 2027 {
        return;
    }
    let seasons = (last - 2026) as f64;
    // Why, from its own page: what was said the summer before.
    let said = |p: &Program, year: i32, words: &[&str]| {
        p.story
            .iter()
            .rev()
            .find(|s| s.0 == year && words.iter().any(|x| s.1.contains(x)))
            .map_or(String::new(), |s| s.1.clone())
    };
    let mut rows: Vec<Row> = Vec::new();
    for p in &w.programs {
        for y in 2027..=last {
            let (Some((was, wd)), Some((now, nd))) = (conf_of(p, y - 1), conf_of(p, y)) else { continue };
            if (wd == Division::FBS && nd == Division::FBS) || (was == now && wd == nd) {
                continue;
            }
            let kind = if nd < wd {
                "up"
            } else if nd > wd {
                "down"
            } else if was.contains("Independent") {
                "joins"
            } else if now.contains("Independent") {
                "alone"
            } else {
                "league"
            };
            let why = said(p, y - 1, &["next season", "first season of games"]);
            rows.push(Row { kind, season: y, from: wd, to: nd, name: p.real_name.clone(), was, now, why });
        }
    }
    for s in &w.lower.stops {
        rows.push(Row {
            kind: if s.closes { "closes" } else { "drops" },
            season: s.last,
            from: s.division,
            to: s.division,
            name: w.programs[s.program].real_name.clone(),
            was: s.conference.clone(),
            now: String::new(),
            why: s.why.join("; "),
        });
    }
    for n in w.new_teams.programs.iter().filter(|n| (2027..=last).contains(&n.first)) {
        let p = &w.programs[n.program];
        let (now, d) = conf_of(p, n.first).unwrap_or((p.conference.clone(), p.division));
        rows.push(Row {
            kind: if n.restart { "restarts" } else { "starts" },
            season: n.first,
            from: d,
            to: d,
            name: p.real_name.clone(),
            was: String::new(),
            now,
            why: String::new(),
        });
    }
    for l in &w.lower.leagues {
        rows.push(Row {
            kind: if l.founded { "founded" } else { "folds" },
            season: l.season,
            from: l.division,
            to: l.division,
            name: l.name.clone(),
            was: String::new(),
            now: String::new(),
            why: String::new(),
        });
    }
    rows.sort_by(|a, b| (a.season, a.from, a.kind, &a.name).cmp(&(b.season, b.from, b.kind, &b.name)));
    let rate = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count() as f64 / seasons;
    println!("\nBelow the FBS over {seasons} seasons, a season (real beside it):");
    // Real a season (`small_college_moves.json`): league moves inside the
    // level, one school at a time and with the leagues that began and ended;
    // stops 2016-2025 and how many of them closed.
    let real = [
        ("3.7 to 3.9", "0.10, none closed"),
        ("3.8 to 5.9", "1.50, 0.50 closed"),
        ("2.0 to 4.6", "0.80 to 1.0, 0.40 closed"),
        ("5.5 to 6.7", "1.30, 0.80 closed"),
        ("only California's regular new leagues", "1.70, 0.20 closed"),
    ];
    for (k, &d) in levels.iter().enumerate() {
        let at = |kinds: &[&str]| rate(&|r: &Row| r.from == d && r.to == d && kinds.contains(&r.kind));
        println!(
            "  {:<24} league to league {:.2}, joins one {:.2}, goes alone {:.2} (real {}); stops {:.2}, {:.2} of them closed (real {}); starts {:.2}; leagues end {:.2}, begin {:.2}",
            division_era_name(d, last),
            at(&["league"]),
            at(&["joins"]),
            at(&["alone"]),
            real[k].0,
            at(&["closes", "drops"]),
            at(&["closes"]),
            real[k].1,
            at(&["starts", "restarts"]),
            at(&["folds"]),
            at(&["founded"]),
        );
    }
    println!("  between levels:");
    let real = [
        (Division::FCS, Division::FBS, "1.0, 1.6 since 2022"),
        (Division::D2, Division::FCS, "0.95, 1.2 since 2018"),
        (Division::D3, Division::FCS, "0.05"),
        (Division::NAIA, Division::D2, "1.3, 0.65 since 2016"),
        (Division::D3, Division::D2, "0.33 to 0.45"),
        (Division::JUCO, Division::D2, "0.3 to 0.5 to any four-year level"),
        (Division::JUCO, Division::NAIA, "as above"),
        (Division::JUCO, Division::D3, "as above"),
        (Division::FCS, Division::D2, "0.1"),
        (Division::FCS, Division::D3, "0.05"),
        (Division::D2, Division::NAIA, "0.1"),
        (Division::D2, Division::D3, "0.12"),
        (Division::NAIA, Division::D3, "0.23 to 0.33"),
        (Division::D3, Division::NAIA, "0.4"),
    ];
    for (a, b, real) in real {
        let n = rate(&|r: &Row| r.from == a && r.to == b && matches!(r.kind, "up" | "down"));
        println!("    {a:?} to {b:?}: {n:.2} (real {real})");
    }
    for d in levels {
        let mut leagues: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for p in w.programs.iter().filter(|p| p.division == d && p.fields_games(w.year)) {
            *leagues.entry(if p.conference.contains("Independent") { "alone" } else { &p.conference }).or_insert(0) +=
                1;
        }
        let n: usize = leagues.values().sum();
        let list = leagues.iter().map(|(c, n)| format!("{c} {n}")).collect::<Vec<_>>().join(", ");
        println!("  {} in {}: {n} teams: {list}", division_era_name(d, w.year), w.year);
    }
    println!("\nevery move below the FBS:");
    for r in &rows {
        let what = match r.kind {
            "up" | "down" => format!("{} {:?} to {:?}, {} -> {}", r.kind, r.from, r.to, r.was, r.now),
            "league" | "joins" | "alone" => format!("{:?}, {} -> {}", r.from, r.was, r.now),
            "closes" | "drops" => format!("{} ({:?}, {})", r.kind, r.from, r.was),
            _ => format!(
                "{} ({:?}{})",
                r.kind,
                r.from,
                if r.now.is_empty() { String::new() } else { format!(", {}", r.now) }
            ),
        };
        println!(
            "  {} {}: {what}{}",
            r.season,
            r.name,
            if r.why.is_empty() { String::new() } else { format!(". {}", r.why) }
        );
    }
    if let Ok(path) = std::env::var("AFM_ROWS") {
        let q = |s: &str| format!("\"{}\"", s.replace('"', "'"));
        let mut out = String::from("kind,season,from,to,name,was,now,why\n");
        for r in &rows {
            out += &format!(
                "{},{},{:?},{:?},{},{},{},{}\n",
                r.kind,
                r.season,
                r.from,
                r.to,
                q(&r.name),
                q(&r.was),
                q(&r.now),
                q(&r.why)
            );
        }
        std::fs::write(&path, out).expect("write the rows");
    }
}

/// Each league's best reads today: the five schools its members read
/// best, with the parts (`AFM_READS=1`).
fn reads(w: &World) {
    use afm_engine::world::finance::realign;
    below_reads(w);
    // How the two levels' last three seasons meet: the Group of 5's best
    // against the power leagues' worst.
    let mut g5: Vec<(f64, &str)> = Vec::new();
    let mut p4: Vec<(f64, &str)> = Vec::new();
    for (p, x) in w.programs.iter().enumerate() {
        if x.division != Division::FBS || !x.plays(w.year) {
            continue;
        }
        let f = realign::form(x);
        if afm_engine::world::finance::college::tier(w, p, w.year) == 0 {
            p4.push((f, &x.real_name));
        } else {
            g5.push((f, &x.real_name));
        }
    }
    g5.sort_by(|a, b| b.0.same_cmp(&a.0));
    p4.sort_by(|a, b| a.0.same_cmp(&b.0));
    let show =
        |v: &[(f64, &str)]| v.iter().take(8).map(|x| format!("{} {:.2}", x.1, x.0)).collect::<Vec<_>>().join(", ");
    println!("\nlast three seasons' form, the Group of 5's best: {}", show(&g5));
    println!("the power leagues' worst: {}", show(&p4));
    println!("\nthe leagues' best reads in {}:", w.year);
    for d in &w.finance.deals {
        let mut r: Vec<(f64, usize, realign::Case)> = (0..w.programs.len())
            .filter(|&p| {
                let x = &w.programs[p];
                // As the league shops: a power school only for a power league.
                let power_school = afm_engine::world::finance::college::tier(w, p, w.year) == 0;
                x.division == Division::FBS
                    && x.conference != d.conference
                    && x.plays(w.year)
                    && (!power_school || power(&d.conference, w.year))
            })
            .filter_map(|p| realign::case(w, p, &d.conference, w.year).map(|c| (c.read, p, c)))
            .collect();
        r.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        println!("  {}:", d.conference);
        // The FCS schools the leagues outside the power four could call up.
        if !power(&d.conference, w.year) {
            let mut up: Vec<(f64, &str, f64)> = (0..w.programs.len())
                .filter(|&p| w.programs[p].division == Division::FCS && w.programs[p].stadium >= 10_000)
                .filter_map(|p| {
                    let c = realign::case(w, p, &d.conference, w.year)?;
                    Some((c.read, w.programs[p].real_name.as_str(), c.draw))
                })
                .collect();
            up.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(b.1)));
            let show: Vec<String> =
                up.iter().take(6).map(|x| format!("{} {:.2} (draw {:.2})", x.1, x.0, x.2)).collect();
            println!("    from the FCS: {}", show.join(", "));
        }
        // A power league's best from below too.
        let below: Vec<&(f64, usize, realign::Case)> = r
            .iter()
            .filter(|x| power(&d.conference, w.year) && afm_engine::world::finance::college::tier(w, x.1, w.year) != 0)
            .take(4)
            .collect();
        for (_, p, c) in r.iter().take(6).chain(below) {
            println!(
                "    {} ({}): read {:.2} bar {:.2}, draw {:.2}, form {:.2}{}, schooling -{:.2}, {:.0} mi, ties {}, turf {}",
                w.programs[*p].real_name,
                w.programs[*p].conference,
                c.read,
                c.bar,
                c.draw,
                c.form,
                if c.above_lowest { "" } else { " (under the lowest)" },
                c.schooling,
                c.miles,
                c.ties,
                c.turf
            );
        }
    }
}

fn power(c: &str, y: i32) -> bool {
    match c {
        "SEC" | "Big Ten" | "Big 12" | "ACC" => true,
        "Pac-12" => y <= 2023,
        _ => false,
    }
}

fn season_of(p: &Program, y: i32) -> Option<&afm_engine::world::program::ProgramSeason> {
    p.seasons.iter().find(|s| s.year == y)
}

fn conf_of(p: &Program, y: i32) -> Option<(String, Division)> {
    let s = season_of(p, y)?;
    Some((s.conference.clone()?, s.division?))
}

/// The mean share of its three seasons before `y` (FBS seasons only).
fn last3(p: &Program, y: i32) -> Option<f64> {
    let s: Vec<f64> = (y - 3..y)
        .filter_map(|z| season_of(p, z))
        .filter(|s| s.division == Some(Division::FBS) && s.wins + s.losses > 0)
        .map(season_share)
        .collect();
    (!s.is_empty()).then(|| s.iter().sum::<f64>() / s.len() as f64)
}

/// A group of moves: its name, which moves are in it, the real line.
type Group = (&'static str, Box<dyn Fn(&Move) -> bool>, &'static str);

struct Move {
    year: i32,
    name: String,
    from: String,
    to: String,
    from_power: bool,
    to_power: bool,
    share3: Option<f64>,
    pct3: Option<f64>,
    fans_vs: f64,
    above_low: Option<bool>,
}

fn report(w: &World) {
    let last = w.programs.iter().flat_map(|p| p.seasons.iter().map(|s| s.year)).max().unwrap_or(0);
    let mut moves: Vec<Move> = Vec::new();
    for y in 2027..=last {
        let all3: Vec<f64> = w
            .programs
            .iter()
            .filter(|p| conf_of(p, y - 1).is_some_and(|c| c.1 == Division::FBS))
            .filter_map(|p| last3(p, y))
            .collect();
        for p in &w.programs {
            let (Some((was, wd)), Some((now, nd))) = (conf_of(p, y - 1), conf_of(p, y)) else { continue };
            if was == now || nd != Division::FBS {
                continue;
            }
            let mates: Vec<&Program> = w
                .programs
                .iter()
                .filter(|q| q.id != p.id)
                .filter(|q| conf_of(q, y).is_some_and(|c| c.0 == now) && conf_of(q, y - 1).is_some_and(|c| c.0 == now))
                .collect();
            let share3 = last3(p, y);
            let pct3 = share3.map(|s| all3.iter().filter(|&&a| a <= s).count() as f64 / all3.len().max(1) as f64);
            let low = mates.iter().filter_map(|q| last3(q, y)).fold(f64::INFINITY, f64::min);
            let fans = mates.iter().map(|q| q.fans).sum::<f64>() / mates.len().max(1) as f64;
            moves.push(Move {
                year: y,
                name: p.real_name.clone(),
                from: if wd == Division::FBS { was.clone() } else { format!("{was} ({wd:?})") },
                to: now.clone(),
                from_power: wd == Division::FBS && power(&was, y - 1),
                to_power: power(&now, y),
                share3,
                pct3,
                fans_vs: p.fans / fans.max(0.01),
                above_low: share3.filter(|_| low.is_finite()).map(|s| s >= low),
            });
        }
    }
    let seasons = (last - 2026).max(1);
    println!(
        "FBS moves {} over {seasons} seasons: {:.2} a season (real 2005-2025: 4.14)",
        moves.len(),
        moves.len() as f64 / seasons as f64
    );
    let groups: [Group; 3] = [
        (
            "into a power league from below",
            Box::new(|m| m.to_power && !m.from_power),
            "real 14 in 21 seasons, share3 0.717, pct 0.826, under half 0.071, under the league's lowest 0.0, crowd vs league 0.70",
        ),
        (
            "power to power",
            Box::new(|m| m.to_power && m.from_power),
            "real 21 in 21 seasons, share3 0.549, pct 0.570, under half 0.381, under the lowest 0.19, crowd 0.88",
        ),
        (
            "below the power leagues",
            Box::new(|m| !m.to_power),
            "real 50 in 21 seasons, share3 0.414, pct 0.368, under half 0.64, under the lowest 0.26, crowd 0.77",
        ),
    ];
    for (name, f, real) in groups.iter() {
        let ms: Vec<&Move> = moves.iter().filter(|m| f(m)).collect();
        let mean = |v: Vec<f64>| if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 };
        let share = mean(ms.iter().filter_map(|m| m.share3).collect());
        let pcts: Vec<f64> = ms.iter().filter_map(|m| m.pct3).collect();
        let pct = mean(pcts.clone());
        let under = mean(pcts.iter().map(|&p| if p < 0.5 { 1.0 } else { 0.0 }).collect());
        let low = mean(ms.iter().filter_map(|m| m.above_low).map(|a| if a { 0.0 } else { 1.0 }).collect());
        let mut fans: Vec<f64> = ms.iter().map(|m| m.fans_vs).collect();
        fans.sort_by(f64::same_cmp);
        let fans = fans.get(fans.len() / 2).copied().unwrap_or(f64::NAN);
        println!(
            "{name}: {} ({:.2} a season), share3 {share:.3}, pct {pct:.3}, under half {under:.3}, under the league's lowest {low:.3}, fans vs league {fans:.2}",
            ms.len(),
            ms.len() as f64 / seasons as f64
        );
        println!("  {real}");
    }
    println!("\nevery move:");
    for m in &moves {
        println!(
            "  {} {}: {} -> {} (share3 {}, pct {}, fans {:.2})",
            m.year,
            m.name,
            m.from,
            m.to,
            m.share3.map_or("-".into(), |s| format!("{s:.2}")),
            m.pct3.map_or("-".into(), |s| format!("{s:.2}")),
            m.fans_vs
        );
    }
    let mut confs: Vec<(String, usize)> = Vec::new();
    for p in w.programs.iter().filter(|p| p.division == Division::FBS && p.plays(w.year)) {
        match confs.iter_mut().find(|c| c.0 == p.conference) {
            Some(c) => c.1 += 1,
            None => confs.push((p.conference.clone(), 1)),
        }
    }
    confs.sort();
    println!("\nFBS leagues now: {}", confs.iter().map(|c| format!("{} {}", c.0, c.1)).collect::<Vec<_>>().join(", "));
    let dead: Vec<&str> = w
        .finance
        .deals
        .iter()
        .filter(|d| {
            !w.programs.iter().any(|p| p.conference == d.conference && p.division == Division::FBS && p.plays(w.year))
        })
        .map(|d| d.conference.as_str())
        .collect();
    println!("deals with no team playing: {}", if dead.is_empty() { "none".to_string() } else { dead.join(", ") });
}

/// How the colleges below the FBS read their leagues this summer: what
/// theirs is worth to them, and what the best other one that would have
/// them is.
fn below_reads(w: &World) {
    let all = afm_engine::debug::league_reads(w);
    println!("\nhow the levels below read their leagues in {}:", w.year);
    for d in [Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO] {
        let mut mine: Vec<&afm_engine::debug::LeagueRead> =
            all.iter().filter(|r| w.programs[r.program].division == d).collect();
        let n = mine.len().max(1);
        let gain = |r: &afm_engine::debug::LeagueRead| r.best.as_ref().map_or(-9.0, |b| b.1 - r.now);
        let over = |g: f64| mine.iter().filter(|r| gain(r) >= g).count();
        let mut now: Vec<f64> = mine.iter().map(|r| r.now).collect();
        now.sort_by(f64::same_cmp);
        println!(
            "  {} ({n}): worth {:.2} at the 10th, {:.2} in the middle, {:.2} at the 90th percentile; a better \
             league by 0 {}, 0.05 {}, 0.1 {}, 0.15 {}, 0.2 {}, 0.3 {}",
            d.name(),
            now[n / 10],
            now[n / 2],
            now[n * 9 / 10],
            over(0.0),
            over(0.05),
            over(0.1),
            over(0.15),
            over(0.2),
            over(0.3),
        );
        mine.sort_by(|a, b| gain(b).same_cmp(&gain(a)).then(a.program.cmp(&b.program)));
        for r in mine.iter().take(14) {
            let p = &w.programs[r.program];
            let (name, v) = r.best.clone().unwrap_or_default();
            println!("    {} ({}, {:.0} miles): {:.2}, the {name} {v:.2}", p.real_name, p.conference, r.miles, r.now);
        }
        mine.sort_by(|a, b| b.miles.same_cmp(&a.miles).then(a.program.cmp(&b.program)));
        let trip = |r: &&afm_engine::debug::LeagueRead| {
            let p = &w.programs[r.program];
            format!("{} {:.0} ({})", p.real_name, r.miles, p.conference)
        };
        println!("    the longest trips: {}", mine.iter().take(8).map(trip).collect::<Vec<_>>().join(", "));
    }
    let stops = afm_engine::debug::stop_reads(w);
    println!("\nwhose boards are closest to ending football in {} (a yearly chance: closing + dropping it):", w.year);
    for d in [Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO] {
        let mut mine: Vec<&afm_engine::debug::StopRead> =
            stops.iter().filter(|r| w.programs[r.program].division == d).collect();
        mine.sort_by(|a, b| (b.closes + b.cuts).same_cmp(&(a.closes + a.cuts)).then(a.program.cmp(&b.program)));
        let sum = |f: &dyn Fn(&afm_engine::debug::StopRead) -> f64| mine.iter().map(|r| f(r)).sum::<f64>();
        println!("  {}: {:.2} close and {:.2} drop it a season", d.name(), sum(&|r| r.closes), sum(&|r| r.cuts));
        let line = |r: &afm_engine::debug::StopRead| {
            let p = &w.programs[r.program];
            println!(
                "    {:.1}% + {:.1}% {} ({}, {} students, {} seats): {}",
                100.0 * r.closes,
                100.0 * r.cuts,
                p.real_name,
                p.conference,
                p.enrollment,
                p.crowd_seats(),
                r.why.join("; ")
            );
        };
        let asked = sum(&|r| afm_engine::world::lower::stops::asks(r.closes + r.cuts));
        println!("    {asked:.1} of {} boards put football on their table in a summer", mine.len());
        mine.iter().take(12).for_each(|r| line(r));
        println!(
            "    the safest: {}",
            mine.iter().rev().take(8).map(|r| w.programs[r.program].real_name.as_str()).collect::<Vec<_>>().join(", ")
        );
    }
}
