//! Group of 5 against the power leagues: what each FBS program's team is
//! made of, for the gap "the best Group of 5 teams are never as good as real
//! ones" (2026-12-23). One CSV row per FBS program, then a row per program
//! and recorded season.
//!
//! Usage: g5_check <world file> <out folder> [days to play on first]
//!        (writes programs.csv, seasons.csv, players.csv and portal.csv)
//!        g5_check build <seed> <history years> <scale> <world out>
//!        g5_check probe <world file> <days> <out folder>: every FBS
//!          entrant's race on the last days played (probe.csv, market_<day>.csv)
//!        g5_check market <world file> <out.csv>: every college player's
//!          market read against his overall
//!        g5_check classes <world file> <out.csv>: every FBS signee of the
//!          last ten classes
//! `AFM_WHOLE_FBS_BAR=1` reads the portal's bar on all of FBS as one level,
//! as before 2026-12-23, for a before and after on one build.
use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World, WorldOptions};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // The portal's bar on all of FBS as one level, as before the tiers.
    afm_engine::debug::whole_fbs_bar(std::env::var("AFM_WHOLE_FBS_BAR").is_ok_and(|v| v == "1"));
    if args.get(1).map(String::as_str) == Some("build") {
        let seed = args[2].parse().unwrap();
        let years = args[3].parse().unwrap();
        let scale = args[4].parse().unwrap();
        let w = World::new(WorldOptions {
            seed,
            history_years: years,
            scale,
            engine_from: Some(2100),
            hs_engine_years: Some(0),
            ..WorldOptions::default()
        });
        afm_engine::save::write_world(&w, std::path::Path::new(&args[5]), "g5_check", "g5_check", None).expect("write");
        println!("built {:?}", w.today);
        return;
    }
    if args.get(1).map(String::as_str) == Some("classes") {
        let w = afm_engine::save::read_world(std::path::Path::new(&args[2])).expect("read the world");
        classes(&w, std::path::Path::new(&args[3]));
        return;
    }
    if args.get(1).map(String::as_str) == Some("market") {
        let w = afm_engine::save::read_world(std::path::Path::new(&args[2])).expect("read the world");
        market(&w, std::path::Path::new(&args[3]));
        return;
    }
    if args.get(1).map(String::as_str) == Some("probe") {
        let mut w = afm_engine::save::read_world(std::path::Path::new(&args[2])).expect("read the world");
        let days: u32 = args[3].parse().unwrap();
        let out = std::path::Path::new(&args[4]);
        std::fs::create_dir_all(out).unwrap();
        for d in 0..days {
            w.advance_day();
            if d + 1 == days || ((d + 1) % 7 == 0 && d + 15 > days) {
                probe(&w, out, d + 1);
                market(&w, &out.join(format!("market_{}.csv", d + 1)));
            }
        }
        return;
    }
    let mut w = afm_engine::save::read_world(std::path::Path::new(&args[1])).expect("read the world");
    for d in 0..args.get(3).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0) {
        w.advance_day();
        if d % 30 == 29 {
            eprintln!("day {} {:?}", d + 1, w.today);
        }
    }
    let out = std::path::Path::new(&args[2]);
    std::fs::create_dir_all(out).unwrap();
    report(&w, out);
}

fn report(w: &World, out: &std::path::Path) {
    let year = w.year;
    let n = w.programs.len();
    // per program: starters [n, overall, seasons, transfers in, from power, stars, signed here],
    // roster [n, overall], top 22 overall
    let mut st = vec![[0.0f64; 11]; n];
    let mut ro: Vec<Vec<f64>> = vec![Vec::new(); n];
    // men who started a college career here and play elsewhere now, and where
    let mut left = vec![[0.0f64; 4]; n];
    for p in &w.people {
        if p.stage != Stage::College {
            continue;
        }
        let Some(j) = p.college else { continue };
        if p.player.position.is_specialist() {
            continue;
        }
        let ov = p.player.overall();
        ro[j].push(ov);
        let path = &p.later.path;
        if let Some(&first) = path.first()
            && first != j
        {
            let l = &mut left[first];
            l[0] += 1.0;
            l[1] += ov;
            if w.programs[j].power_conference(year) {
                l[2] += 1.0;
            }
            if p.last_role == Some(PlayingTime::Starter) {
                l[3] += 1.0;
            }
        }
        if p.last_role != Some(PlayingTime::Starter) {
            continue;
        }
        let s = &mut st[j];
        s[0] += 1.0;
        s[1] += ov;
        s[2] += p.later.college_seasons as f64;
        let moved = path.len() > 1 || p.later.transfers > 0;
        s[3] += moved as u8 as f64;
        let from_power = path.iter().any(|&k| k != j && w.programs[k].power_conference(year));
        s[4] += from_power as u8 as f64;
        s[5] += p.stars as f64;
        s[6] += (!moved) as u8 as f64;
        s[7] += p.later.juco as u8 as f64;
        // where he came in: his first college season's opening overall
        let entry = p.player.history.iter().find(|h| h.level.is_college()).map_or(ov, |h| h.overall_start);
        s[8] += entry;
        s[9] += p.player.age as f64;
        s[10] += p.player.history.iter().filter(|h| h.level.is_college()).count() as f64;
    }
    // every portal decision kept: who left where for where
    let mut f = std::fs::File::create(out.join("portal.csv")).unwrap();
    writeln!(f, "year,from_div,from_power,to_div,to_power,role,why,returned,id,entered_m,decided_m").unwrap();
    let tier = |j: usize, y: i32| {
        let p = &w.programs[j];
        let c = p
            .seasons
            .iter()
            .find(|s| s.year == y)
            .and_then(|s| s.conference.clone())
            .unwrap_or_else(|| p.conference.clone());
        (p.real_name == "Notre Dame"
            || ["SEC", "Big Ten", "Big 12", "ACC"].contains(&c.as_str())
            || (c == "Pac-12" && y <= 2023)) as u8
    };
    for r in &w.recruiting_log.portal {
        writeln!(
            f,
            "{},{:?},{},{:?},{},{:?},{},{},{},{},{}",
            r.year,
            r.from,
            tier(r.from_program, r.year - 1),
            r.to,
            r.to_program.map_or(9, |t| tier(t, r.year - 1)),
            r.role,
            r.why.to_string().replace(',', " "),
            r.returned as u8,
            r.id,
            r.entered.month(),
            r.decided.month()
        )
        .unwrap();
    }
    // every college player at an FBS school: who he is and where he came from
    let mut f = std::fs::File::create(out.join("players.csv")).unwrap();
    writeln!(f, "program,power,pos,role,overall,entry,age,seasons,stars,path_len,first_power,first_fbs,juco").unwrap();
    for p in &w.people {
        if p.stage != Stage::College || p.player.position.is_specialist() {
            continue;
        }
        let Some(j) = p.college else { continue };
        if w.programs[j].division != Division::FBS {
            continue;
        }
        let path = &p.later.path;
        let first = path.first().copied().unwrap_or(j);
        let entry =
            p.player.history.iter().find(|h| h.level.is_college()).map_or(p.player.overall(), |h| h.overall_start);
        writeln!(
            f,
            "{},{},{:?},{:?},{:.2},{:.2},{},{},{},{},{},{},{}",
            j,
            w.programs[j].power_conference(year) as u8,
            p.player.position,
            p.last_role,
            p.player.overall(),
            entry,
            p.player.age,
            p.later.college_seasons,
            p.stars,
            path.len(),
            w.programs[first].power_conference(year) as u8,
            (w.programs[first].division == Division::FBS) as u8,
            p.later.juco as u8
        )
        .unwrap();
    }
    let mut f = std::fs::File::create(out.join("programs.csv")).unwrap();
    writeln!(
        f,
        "name,conf,power,prestige,roster,top22,starters,st_overall,st_seasons,st_moved,st_from_power,st_stars,st_home,st_juco,st_entry,st_age,st_records,left_n,left_overall,left_to_power,left_starting,calling"
    )
    .unwrap();
    for (j, p) in w.programs.iter().enumerate() {
        if p.division != Division::FBS {
            continue;
        }
        let s = st[j];
        let k = s[0].max(1.0);
        let mut r = ro[j].clone();
        r.sort_by(|a, b| b.total_cmp(a));
        let top22 = r.iter().take(22).sum::<f64>() / r.len().clamp(1, 22) as f64;
        let l = left[j];
        let calling = p.head_coach.map_or(f64::NAN, |c| w.coaches[c].calling());
        writeln!(
            f,
            "{},{},{},{:.3},{},{:.2},{},{:.2},{:.2},{:.3},{:.3},{:.2},{:.3},{:.3},{:.2},{:.2},{:.2},{},{:.2},{},{},{:.2}",
            p.real_name.replace(',', " "),
            p.conference,
            p.power_conference(year) as u8,
            p.prestige,
            r.len(),
            top22,
            s[0],
            s[1] / k,
            s[2] / k,
            s[3] / k,
            s[4] / k,
            s[5] / k,
            s[6] / k,
            s[7] / k,
            s[8] / k,
            s[9] / k,
            s[10] / k,
            l[0],
            l[1] / l[0].max(1.0),
            l[2],
            l[3],
            calling
        )
        .unwrap();
    }
    let mut f = std::fs::File::create(out.join("seasons.csv")).unwrap();
    writeln!(f, "name,year,conf,division,power,wins,losses,strength,share").unwrap();
    for p in &w.programs {
        for s in &p.seasons {
            let div = s.division.unwrap_or(p.division);
            if div != Division::FBS {
                continue;
            }
            let conf = s.conference.clone().unwrap_or_else(|| p.conference.clone());
            let power = conf == "SEC"
                || conf == "Big Ten"
                || conf == "Big 12"
                || conf == "ACC"
                || (conf == "Pac-12" && s.year <= 2023)
                || (conf == "Big East" && s.year <= 2013)
                || p.real_name == "Notre Dame";
            writeln!(
                f,
                "{},{},{},{:?},{},{},{},{:.3},{:.4}",
                p.real_name.replace(',', " "),
                s.year,
                conf,
                div,
                power as u8,
                s.wins,
                s.losses,
                s.strength,
                s.share.unwrap_or(f64::NAN)
            )
            .unwrap();
        }
    }
    println!("{:?} year {}: wrote {}", w.today, year, out.display());
}

fn tier(w: &World, j: usize) -> String {
    let p = &w.programs[j];
    if p.division == Division::FBS {
        if p.power_conference(w.year) { "P4".into() } else { "G5".into() }
    } else {
        format!("{:?}", p.division)
    }
}

/// Every FBS entrant in the portal today and every school in his race.
fn probe(w: &World, out: &std::path::Path, day: u32) {
    let path = out.join("probe.csv");
    let new = !path.exists();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    if new {
        writeln!(f, "day,date,id,from,pos,overall,perf,stars,why,role,rank,to,util,nil,to_role").unwrap();
    }
    for (i, p) in w.people.iter().enumerate() {
        let Some(e) = p.cal.portal.as_ref() else { continue };
        let Some(c) = p.college else { continue };
        if w.programs[c].division != Division::FBS {
            continue;
        }
        let perf = afm_engine::world::nil_bid::market_read_one(w, p);
        let race = afm_engine::debug::portal_race_with(w, i, None);
        let head = format!(
            "{day},{:?},{},{},{:?},{:.2},{:.2},{},{},{:?}",
            w.today,
            p.player.id,
            tier(w, c),
            p.player.position,
            p.player.overall(),
            perf,
            p.stars,
            e.why.to_string(),
            p.last_role
        );
        if race.is_empty() {
            writeln!(f, "{head},-1,none,0,0,").unwrap();
        }
        for (r, (j, u, nil, role)) in race.iter().enumerate() {
            writeln!(f, "{head},{r},{},{:.3},{:.0},{:?}", tier(w, *j), u, nil, role).unwrap();
        }
    }
}

/// Every FBS player's market read against his overall.
fn market(w: &World, path: &std::path::Path) {
    let mut f = std::fs::File::create(path).unwrap();
    writeln!(f, "id,tier,pos,role,overall,perf,season_read,last_perf,stars,seasons,rows,played_rows").unwrap();
    for p in &w.people {
        if p.stage != Stage::College {
            continue;
        }
        let Some(c) = p.college else { continue };
        if p.player.position.is_specialist() {
            continue;
        }
        let rows: Vec<_> = p.player.history.iter().filter(|h| h.level.is_college()).collect();
        writeln!(
            f,
            "{},{},{:?},{:?},{:.2},{:.2},{},{},{},{},{},{}",
            p.player.id,
            tier(w, c),
            p.player.position,
            p.last_role,
            p.player.overall(),
            afm_engine::world::nil_bid::market_read_one(w, p),
            afm_engine::world::nil_bid::season_read(w, p).map_or(String::new(), |x| format!("{x:.2}")),
            p.last_performance.get().map_or(String::new(), |x| format!("{x:.2}")),
            p.stars,
            p.later.college_seasons,
            rows.len(),
            rows.iter().filter(|h| h.performance.get().is_some()).count()
        )
        .unwrap();
    }
}

/// Every FBS signee of the last ten classes: his signing school, stars and
/// the services' read, his hidden potential and where he is now.
fn classes(w: &World, path: &std::path::Path) {
    let mut f = std::fs::File::create(path).unwrap();
    writeln!(f, "class,id,first,first_name,first_tier,walk_on,stars,service,potential,overall,stage,college,path_len")
        .unwrap();
    for p in &w.people {
        if p.class_of < w.year - 10 {
            continue;
        }
        let Some((j, walk_on)) =
            p.cal.signed.map(|x| (x.program, x.walk_on)).or_else(|| p.path.first().map(|&j| (j, p.walk_on)))
        else {
            continue;
        };
        if w.programs[j].division != Division::FBS {
            continue;
        }
        writeln!(
            f,
            "{},{},{},\"{}\",{},{},{},{},{:.2},{:.2},{:?},{},{}",
            p.class_of,
            p.player.id,
            j,
            w.programs[j].real_name,
            tier(w, j),
            walk_on as u8,
            p.stars,
            p.cal.service_read.get().map_or(String::new(), |x| format!("{x:.2}")),
            afm_engine::debug::person_potential(p),
            p.player.overall(),
            p.stage,
            p.college.map_or(String::new(), |c| c.to_string()),
            p.path.len()
        )
        .unwrap();
    }
}
