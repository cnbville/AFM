//! Money check (later extras topic 1): builds a world and prints the books
//! against real targets, year by year: NFL revenue, attendance, sellouts
//! and blackouts, club values; college department totals by tier,
//! attendance and realignment; high school budgets; the betting lines'
//! accuracy and the upsets they call; and how far apart the Power 4's,
//! the Group of 5's and the FCS's departments spend against the NCAA's own
//! figures (logic lane L2; `AFM_SPREAD_CSV=<file>` also writes every
//! Division I school's opening books).
//! The House revenue-sharing cap year by year beside the Power 4's Pool
//! Revenue and what each level pays its players (`cap_report`).
//! `AFM_ACT=YYYY` plays the world with the college sports law signed on
//! 1 January of that year.
//! `AFM_LOAD=<world>` reads a world written with `AFM_SAVE=<file>` instead of
//! building one, `AFM_REOPEN=1` works its open year's books out again and
//! `AFM_PLAY=n` plays it on n seasons first.
//! Usage: finance_check [seed] [history_years] [future_years] [scale]

use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::finance::{college, hs, nfl};
use afm_engine::world::{World, WorldOptions};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2026);
    let years: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(4);
    let future: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let scale: f64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.1);
    let engine_from = std::env::var("AFM_ENGINE_FROM").ok().and_then(|v| v.parse().ok());
    // AFM_LOAD: read a world saved by AFM_SAVE and print only the college
    // books (AFM_REOPEN=1 first works this money year's books out again, so
    // a change to how they are sized shows without building the world).
    if let Ok(path) = std::env::var("AFM_LOAD") {
        let mut w = afm_engine::save::read_world(std::path::Path::new(&path)).expect("read the world");
        if std::env::var("AFM_REOPEN").is_ok() {
            let year = w.finance.college.iter().map(|d| d.budget.year).max().unwrap_or(0);
            for p in 0..w.programs.len() {
                if w.finance.college[p].budget.year == year && year != 0 {
                    college::open_year(&mut w, p, year);
                }
            }
        }
        // AFM_PLAY=n plays it on n seasons and prints the whole check, so two
        // builds can be read from one built world.
        if let Some(n) = std::env::var("AFM_PLAY").ok().and_then(|v| v.parse::<u32>().ok()) {
            for _ in 0..n {
                w.advance_year();
                println!("season {} played", w.year - 1);
            }
            if let Ok(path) = std::env::var("AFM_SAVE") {
                afm_engine::save::write_world(&w, std::path::Path::new(&path), "finance_check", "now", None)
                    .expect("write the world");
            }
        }
        nfl_report(&w);
        college_report(&w);
        drift_report(&w);
        pay_report(&w);
        share_lines(&w);
        spread_report(&w);
        return;
    }
    let opts =
        WorldOptions { seed, history_years: years, keep_game_log: false, scale, engine_from, ..Default::default() };
    let mut w = World::new_watched(opts, |w, secs| println!("season {} built in {secs:.0}s", w.year - 1));
    if let Some(y) = std::env::var("AFM_ACT").ok().and_then(|v| v.parse::<i32>().ok()) {
        w.act_signed = Some(afm_engine::calendar::Date::ymd(y, 1, 1));
    }
    for _ in 0..future {
        w.advance_year();
        println!("season {} played", w.year - 1);
    }
    if let Ok(path) = std::env::var("AFM_SAVE") {
        afm_engine::save::write_world(&w, std::path::Path::new(&path), "finance_check", "now", None)
            .expect("write the world");
    }
    nfl_report(&w);
    college_report(&w);
    drift_report(&w);
    hs_report(&w);
    lines_report(&w);
    pay_report(&w);
    spread_report(&w);
    cap_report(&w);
}

/// The revenue-sharing cap by money year: the world's cap (resets and
/// rulings), the settlement's 4% path without them, the Power 4's average
/// Pool Revenue (the lines a reset reads) and the cap as its share, then
/// each level's average revenue-sharing line and its net (revenue less
/// costs), so a cap that runs away from the money shows.
fn cap_report(w: &World) {
    use afm_engine::calendar::ChangeState;
    use afm_engine::world::finance::college as c;
    let pool = [c::CONFERENCE, c::POSTSEASON, c::TICKETS, c::NCAA, c::LICENSING, c::GUARANTEES_IN, c::OTHER_SPORTS];
    println!("\n== Revenue-sharing cap by money year ($M) ==");
    println!("rulings: {:?}  resets: {:?}", w.changes.revenue_rulings, w.changes.revenue_resets);
    println!(
        "{:<6} {:>7} {:>7} {:>8} {:>6} | {:>7} {:>7} {:>7} | {:>7} {:>7} | {:>6}",
        "year", "cap", "4% only", "P4 pool", "share", "P4 rev", "P4 shr", "P4 net", "G5 shr", "G5 net", "FCS sh"
    );
    let plain = ChangeState::default();
    let last = w.finance.college.iter().flat_map(|d| d.years.iter().map(|b| b.year)).max().unwrap_or(0);
    for y in 2023..=last + 2 {
        // (count, revenue, pool, revenue-sharing line, net) by tier.
        let mut t = [(0usize, 0.0f64, 0.0f64, 0.0f64, 0.0f64); 3];
        for (p, d) in w.finance.college.iter().enumerate() {
            let Some(prog) = w.programs.get(p) else { continue };
            let Some(b) = d.years.iter().find(|b| b.year == y) else { continue };
            let k = match prog.division {
                Division::FBS if prog.power_four() => 0,
                Division::FBS => 1,
                Division::FCS => 2,
                _ => continue,
            };
            let r = c::Dept::revenue(b);
            t[k].0 += 1;
            t[k].1 += r;
            t[k].2 += pool.iter().map(|&i| b.l[i] as f64).sum::<f64>();
            t[k].3 += b.l[c::REV_SHARE] as f64;
            t[k].4 += r - c::Dept::costs(b);
        }
        let m = |k: usize, v: f64| if t[k].0 > 0 { v / t[k].0 as f64 / 1e6 } else { f64::NAN };
        let cap = w.changes.revenue_cap(y).unwrap_or(0.0) / 1e6;
        let pool_avg = m(0, t[0].2);
        println!(
            "{:<6} {:>7.2} {:>7.2} {:>8.1} {:>5.1}% | {:>7.1} {:>7.2} {:>7.1} | {:>7.2} {:>7.1} | {:>6.2}{}",
            y,
            cap,
            plain.revenue_cap(y).unwrap_or(0.0) / 1e6,
            pool_avg,
            100.0 * cap / pool_avg,
            m(0, t[0].1),
            m(0, t[0].3),
            m(0, t[0].4),
            m(1, t[1].3),
            m(1, t[1].4),
            m(2, t[2].3),
            if afm_engine::world::ncaa::cap_reset(y) { "  reset" } else { "" },
        );
    }
    // This money year's player money by level, the cap's reach.
    let mut b = [(0usize, 0.0f64, 0.0f64); 3];
    for prog in &w.programs {
        let k = match prog.division {
            Division::FBS if prog.power_four() => 0,
            Division::FBS => 1,
            Division::FCS => 2,
            _ => continue,
        };
        b[k].0 += 1;
        b[k].1 += prog.collective.school;
        b[k].2 += prog.collective.budget;
    }
    for (k, name) in ["Power 4", "Group of 5", "FCS"].iter().enumerate() {
        let n = b[k].0.max(1) as f64;
        println!("{name}: school share {:.2}M, whole NIL budget {:.2}M a program", b[k].1 / n / 1e6, b[k].2 / n / 1e6);
    }
}

/// How far apart a level's departments spend (logic lane L2, Group of 5
/// spending): each school's whole budget this money year in today's
/// dollars against the NCAA's own figures for fiscal 2023 (the 2024
/// Division I revenues and expenses report), moved to today's dollars by
/// the books' index for that year. The Group of 5 reads against the FBS
/// nonautonomy schools (median $45.3M, range $21.1-115.6M; the FBS expense
/// quartiles 3 and 4 are its upper and lower halves), the FCS against its
/// expense quartiles. Each group of schools shows where its money comes
/// from: generated, student fees and the university.
fn spread_report(w: &World) {
    use afm_engine::world::finance::college as c;
    use afm_engine::world::finance::data::college_index;
    let fy23 = college_index(2022);
    // Real groups (fiscal 2023 $M): name, total expenses, generated, total
    // revenue; and the real shares of revenue (generated, fees, university).
    type Group = (&'static str, f64, f64, f64);
    struct Real {
        t: u8,
        name: &'static str,
        quantiles: [f64; 5],
        groups: &'static [Group],
        shares: [f64; 3],
    }
    let levels = [
        Real {
            t: 0,
            name: "Power 4 (real: FBS autonomy)",
            quantiles: [90.9, 0.0, 146.98, 0.0, 274.9],
            groups: &[
                ("lower half (FBS quartile 2)", 125.72, 108.11, 127.03),
                ("upper half (quartile 1)", 182.22, 171.14, 192.22),
            ],
            shares: [91.0, 1.0, 8.0],
        },
        Real {
            t: 1,
            name: "Group of 5 and independents (real: FBS nonautonomy)",
            quantiles: [21.1, 36.46, 45.27, 62.42, 115.6],
            groups: &[
                ("lower half (FBS quartile 4)", 36.46, 13.12, 35.71),
                ("upper half (quartile 3)", 62.42, 28.59, 59.55),
            ],
            shares: [46.0, 15.0, 39.0],
        },
        Real {
            t: 2,
            name: "FCS",
            quantiles: [4.8, 0.0, 23.31, 0.0, 74.7],
            groups: &[
                ("lowest quarter (quartile 4)", 15.16, 4.09, 14.69),
                ("quartile 3", 19.70, 5.19, 20.01),
                ("quartile 2", 28.08, 6.32, 28.39),
                ("top quarter (quartile 1)", 42.21, 10.80, 42.28),
            ],
            shares: [30.0, 12.0, 58.0],
        },
    ];
    let m = |x: f64| x / fy23;
    // AFM_SPREAD_CSV: every Division I school's books at the opening, in the
    // books' dollars, for sizing the support offline.
    if let Ok(path) = std::env::var("AFM_SPREAD_CSV") {
        let mut out =
            String::from("tier,school,conference,index,income,fees,football,support,other,total,enrollment,earned");
        for line in &c::LINES {
            out += &format!(",{}", line.name.replace(',', " "));
        }
        out.push('\n');
        for (p, prog) in w.programs.iter().enumerate() {
            let d = &w.finance.college[p];
            let b = &d.budget;
            if !prog.plays(w.year) || !matches!(prog.division, Division::FBS | Division::FCS) || b.year == 0 {
                continue;
            }
            let other = (b.l[c::OTHER_COSTS] + b.l[c::ADMIN]) as f64;
            out += &format!(
                "{},{},{},{:.4},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{},{:.0}",
                c::tier(w, p, b.year),
                prog.real_name.replace(',', " "),
                prog.conference.replace(',', " "),
                college_index(b.year),
                b.sum(0..c::INCOME) - b.l[c::SUPPORT] as f64,
                b.l[c::STUDENT_FEES],
                b.sum(c::INCOME..c::N) - other,
                b.l[c::SUPPORT],
                other,
                c::Dept::costs(b),
                prog.enrollment,
                c::earned(b, d)
            );
            for v in b.l {
                out += &format!(",{v:.0}");
            }
            out.push('\n');
        }
        std::fs::write(&path, out).expect("write the spread rows");
    }
    for real in &levels {
        // Each school: budget, generated, fees, university, other sports and
        // offices, enrollment ($ today).
        let mut rows: Vec<(String, String, [f64; 6])> = Vec::new();
        for (p, prog) in w.programs.iter().enumerate() {
            if !prog.plays(w.year) || !matches!(prog.division, Division::FBS | Division::FCS) {
                continue;
            }
            let d = &w.finance.college[p];
            let b = &d.budget;
            if b.year == 0 || c::tier(w, p, b.year) != real.t {
                continue;
            }
            let idx = college_index(b.year);
            let fees = b.l[c::STUDENT_FEES] as f64;
            let support = b.l[c::SUPPORT] as f64;
            let earned = c::earned(b, d);
            let other = (b.l[c::OTHER_COSTS] + b.l[c::ADMIN]) as f64;
            let total = c::Dept::costs(b);
            rows.push((
                prog.real_name.clone(),
                prog.conference.clone(),
                [total / idx, (earned - fees) / idx, fees / idx, support / idx, other / idx, prog.enrollment as f64],
            ));
        }
        if rows.is_empty() {
            continue;
        }
        rows.sort_by(|a, b| a.2[0].same_cmp(&b.2[0]));
        let n = rows.len();
        let quant = |v: &mut Vec<f64>, f: f64| {
            v.sort_by(f64::same_cmp);
            v[((v.len() as f64 - 1.0) * f).round() as usize]
        };
        let q = |i: usize, f: f64| quant(&mut rows.iter().map(|r| r.2[i]).collect(), f);
        let med = q(0, 0.5);
        println!("\n== {}: whole budgets this money year, today's $M (NCAA fiscal 2023 / {fy23:.2})", real.name);
        println!(
            "  world n {n}: min {:.1} | p10 {:.1} | p25 {:.1} | median {:.1} | p75 {:.1} | p90 {:.1} | max {:.1}   p25/median {:.2}  p75/median {:.2}  max/min {:.1}",
            q(0, 0.0) / 1e6,
            q(0, 0.1) / 1e6,
            q(0, 0.25) / 1e6,
            med / 1e6,
            q(0, 0.75) / 1e6,
            q(0, 0.9) / 1e6,
            q(0, 1.0) / 1e6,
            q(0, 0.25) / med,
            q(0, 0.75) / med,
            q(0, 1.0) / q(0, 0.0).max(1.0)
        );
        let r = real.quantiles;
        let p25 = if r[1] > 0.0 { format!(" | p25 {:.1}", m(r[1])) } else { String::new() };
        let p75 = if r[3] > 0.0 { format!(" | p75 {:.1}", m(r[3])) } else { String::new() };
        println!(
            "  real: min {:.1}{p25} | median {:.1}{p75} | max {:.1}   max/min {:.1}",
            m(r[0]),
            m(r[2]),
            m(r[4]),
            r[4] / r[0]
        );
        // The schools in budget order, split into the real groups.
        let k = real.groups.len();
        println!(
            "  by budget, medians $M        world: budget generated fees university  |  real: budget generated allocated"
        );
        for (g, (label, exp, made, rev)) in real.groups.iter().enumerate() {
            let part = &rows[g * n / k..(g + 1) * n / k];
            let gm = |i: usize| quant(&mut part.iter().map(|r| r.2[i]).collect(), 0.5) / 1e6;
            println!(
                "    {label:<28} {:>6.1} {:>9.1} {:>4.1} {:>10.1}  |  {:>12.1} {:>9.1} {:>9.1}",
                gm(0),
                gm(1),
                gm(2),
                gm(3),
                m(*exp),
                m(*made),
                m(rev - made)
            );
        }
        let share = |i: usize| rows.iter().map(|r| r.2[i]).sum::<f64>() / rows.iter().map(|r| r.2[0]).sum::<f64>();
        println!(
            "  where it comes from (share of all spending): generated {:.0}% | student fees {:.0}% | university {:.0}%   (real share of revenue: {:.0}% | {:.0}% | {:.0}%)",
            100.0 * share(1),
            100.0 * share(2),
            100.0 * share(3),
            real.shares[0],
            real.shares[1],
            real.shares[2]
        );
        println!(
            "  medians $M: generated {:.1} | fees {:.1} | university {:.1} | other sports and offices {:.1}",
            q(1, 0.5) / 1e6,
            q(2, 0.5) / 1e6,
            q(3, 0.5) / 1e6,
            q(4, 0.5) / 1e6
        );
        if real.t != 1 {
            continue;
        }
        let mut conf: std::collections::BTreeMap<&str, Vec<&[f64; 6]>> = Default::default();
        for r in &rows {
            conf.entry(r.1.as_str()).or_default().push(&r.2);
        }
        println!("  conference        n   budget  (min-max)       generated  fees  university  other sports");
        for (k, v) in &conf {
            let m = v.len() as f64;
            let a = |i: usize| v.iter().map(|r| r[i]).sum::<f64>() / m / 1e6;
            let lo = v.iter().map(|r| r[0]).fold(f64::MAX, f64::min) / 1e6;
            let hi = v.iter().map(|r| r[0]).fold(0.0, f64::max) / 1e6;
            println!(
                "  {k:<16} {:>2}  {:>6.1}  ({lo:>5.1}-{hi:<5.1})   {:>8.1}  {:>4.1}  {:>10.1}  {:>12.1}",
                v.len(),
                a(0),
                a(1),
                a(2),
                a(3),
                a(4)
            );
        }
        println!("  every school, lowest first ($M: budget, generated, fees, university, other sports; enrollment):");
        for (name, cf, r) in &rows {
            println!(
                "    {name:<24} {cf:<14} {:>6.1} {:>6.1} {:>5.1} {:>6.1} {:>6.1}  {:>6.0}",
                r[0] / 1e6,
                r[1] / 1e6,
                r[2] / 1e6,
                r[3] / 1e6,
                r[4] / 1e6,
                r[5]
            );
        }
    }
}

/// Coach pay by conference against the department's earned money (realism
/// audit item 9 on the seed 321 world): the mean of each rung's pay a year
/// now, in today's dollars.
fn pay_report(w: &World) {
    use afm_engine::world::coach::{Employer, Role};
    use afm_engine::world::folk::hiring::pay_now;
    println!(
        "\n== Coach pay by conference (real 2024 head coaches, USA Today, partly from memory: SEC 7.5, Big Ten 6.9, Big 12 5.0, ACC 5.0, American 2.3, Mountain West 1.6, Sun Belt 1.0, Conference USA 0.9, MAC 0.8 millions)"
    );
    let idx = afm_engine::world::finance::data::college_index(w.year);
    let coaches = afm_engine::world::finance::data::coach_index(w.year);
    let mut rows: std::collections::BTreeMap<String, Vec<[f64; 6]>> = Default::default();
    for (p, prog) in w.programs.iter().enumerate() {
        if !prog.plays(w.year) {
            continue;
        }
        let d = &w.finance.college[p];
        let earned = college::earned(&d.budget, d) / idx;
        let mut r = [earned, 0.0, 0.0, 0.0, 0.0, college::Dept::costs(&d.budget) / idx];
        let (mut nc, mut np) = (0.0, 0.0);
        for (c, co) in w.coaches.iter().enumerate() {
            let Some(j) = co.job else { continue };
            if j.employer != Employer::College(p) {
                continue;
            }
            match j.role {
                Role::HeadCoach => r[1] = pay_now(w, c) / coaches,
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => {
                    r[2] += pay_now(w, c) / coaches;
                    nc += 1.0;
                }
                Role::PositionCoach(_) => {
                    r[3] += pay_now(w, c) / coaches;
                    np += 1.0;
                }
            }
        }
        r[2] /= f64::max(nc, 1.0);
        r[3] /= f64::max(np, 1.0);
        r[4] = prog.prestige;
        let key =
            if prog.division == Division::FBS { prog.conference.clone() } else { format!("({:?})", prog.division) };
        rows.entry(key).or_default().push(r);
    }
    // Each level's earned money (today's dollars): where its jobs sit.
    for dv in [Division::FBS, Division::FCS, Division::D2, Division::NAIA, Division::D3, Division::JUCO] {
        let mut v: Vec<f64> = (0..w.programs.len())
            .filter(|&p| w.programs[p].division == dv && w.programs[p].plays(w.year))
            .map(|p| college::earned(&w.finance.college[p].budget, &w.finance.college[p]) / idx)
            .collect();
        if v.is_empty() {
            continue;
        }
        v.sort_by(f64::same_cmp);
        let q = |f: f64| m2(v[((v.len() as f64 - 1.0) * f) as usize]);
        println!(
            "{dv:?} earned: n {} | min {} | p10 {} | median {} | p90 {} | max {}",
            v.len(),
            q(0.0),
            q(0.1),
            q(0.5),
            q(0.9),
            q(1.0)
        );
    }
    income_lines(w, idx);
    println!(
        "conference            n  budget  earned/school  head coach  min-max          coordinator  position  prestige"
    );
    for (k, v) in &rows {
        let n = v.len() as f64;
        let avg = |i: usize| v.iter().map(|r| r[i]).sum::<f64>() / n;
        let lo = v.iter().map(|r| r[1]).fold(f64::MAX, f64::min);
        let hi = v.iter().map(|r| r[1]).fold(0.0, f64::max);
        println!(
            "{k:<20} {:>3}  {:>6}  {:>13}  {:>10}  {:>6}-{:<8}  {:>11}  {:>8}  {:>8.2}",
            v.len(),
            m2(avg(5)),
            m2(avg(0)),
            m2(avg(1)),
            m2(lo),
            m2(hi),
            m2(avg(2)),
            m2(avg(3)),
            avg(4)
        );
    }
}

/// Each FBS conference's average income line on this year's books, in
/// today's dollars, millions (the books against real conference money:
/// USA Today's NCAA finances, Knight-Newhouse).
fn income_lines(w: &World, idx: f64) {
    use afm_engine::world::finance::college as c;
    let cols: [(&str, usize); 8] = [
        ("conf", c::CONFERENCE),
        ("tickets", c::TICKETS),
        ("seats", c::SEAT_DONATIONS),
        ("gifts", c::GIFTS),
        ("licens", c::LICENSING),
        ("sports", c::OTHER_SPORTS),
        ("fees", c::STUDENT_FEES),
        ("ncaa", c::NCAA),
    ];
    let mut rows: std::collections::BTreeMap<String, Vec<[f64; 17]>> = Default::default();
    for (p, prog) in w.programs.iter().enumerate() {
        if prog.division != Division::FBS || !prog.plays(w.year) {
            continue;
        }
        let d = &w.finance.college[p];
        let b = &d.budget;
        let mut r = [0.0; 17];
        for (i, &(_, k)) in cols.iter().enumerate() {
            r[i] = b.l[k] as f64 / idx;
        }
        r[8] = college::earned(b, d) / idx;
        r[9] = b.l[c::SUPPORT] as f64 / idx;
        r[10] = college::Dept::costs(b) / idx;
        r[11] = college::Dept::revenue(b) / idx;
        r[12] = prog.fans;
        r[13] = college::media_value(w, p);
        r[14] = d.hoops as f64;
        r[15] = prog.collective.boosters();
        r[16] = prog.enrollment as f64;
        rows.entry(prog.conference.clone()).or_default().push(r);
    }
    println!(
        "FBS income lines by conference (today's $M a school): conf tickets seats gifts licens sports fees ncaa | earned support costs revenue | fans media hoops boosters$M enroll(k)"
    );
    for (k, v) in &rows {
        let n = v.len() as f64;
        let a = |i: usize| v.iter().map(|r| r[i]).sum::<f64>() / n / 1.0e6;
        println!(
            "{k:<16} {:>3}  {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} {:>5.1} | {:>5.1} {:>5.1} {:>5.1} {:>5.1} | {:>5.2} {:>5.2} {:>5.2} {:>5.1} {:>5.1}",
            v.len(),
            a(0),
            a(1),
            a(2),
            a(3),
            a(4),
            a(5),
            a(6),
            a(7),
            a(8),
            a(9),
            a(10),
            a(11),
            a(12) * 1.0e6,
            a(13) * 1.0e6,
            a(14) * 1.0e6,
            a(15),
            a(16) * 1000.0
        );
    }
}

/// Football's revenue share by conference: the budget read off the books
/// against the old guess by prestige (realism audit item 10), the median
/// Group of 5 school's pot in $M.
fn share_lines(w: &World) {
    use afm_engine::world::{ncaa, staff};
    println!(
        "revenue share, Group of 5 and FCS by conference ($M): books | old prestige guess | athletic budget today (books | guess)"
    );
    let mut rows: std::collections::BTreeMap<String, Vec<[f64; 4]>> = Default::default();
    for (p, prog) in w.programs.iter().enumerate() {
        if !prog.plays(w.year) || !matches!(prog.division, Division::FBS | Division::FCS) || prog.power_four() {
            continue;
        }
        let books = staff::program_earned(w, p);
        // The old inputs, at the old constants: a budget guessed from
        // prestige, $1M x (it / $80M)^3 and 2.5% of it.
        let guess = match prog.division {
            Division::FBS => 30.0e6 * (250.0f64 / 30.0).same_powf(prog.prestige.clamp(0.0, 1.0)),
            _ => 8.0e6 * (35.0f64 / 8.0).same_powf(prog.prestige.clamp(0.0, 1.0)),
        };
        let old = match prog.division {
            Division::FBS => (1.0e6 * (guess / 80.0e6).same_powi(3)).clamp(0.3e6, 3.0e6),
            _ => (0.025 * guess).clamp(0.1e6, 1.0e6),
        };
        let key = if prog.division == Division::FBS { prog.conference.clone() } else { "(FCS)".to_string() };
        rows.entry(key).or_default().push([
            ncaa::revenue_share(prog, w.year, books, &w.changes) / 1.0e6,
            old / 1.0e6,
            books / 1.0e6,
            guess / 1.0e6,
        ]);
    }
    for (k, v) in &rows {
        let n = v.len() as f64;
        let a = |i: usize| v.iter().map(|r| r[i]).sum::<f64>() / n;
        println!("{k:<16} {:>3}  {:>5.2} | {:>5.2} | {:>6.1} | {:>6.1}", v.len(), a(0), a(1), a(2), a(3));
    }
}

fn m(x: f64) -> String {
    format!("{:.0}M", x / 1.0e6)
}

fn m2(x: f64) -> String {
    format!("{:.2}M", x / 1.0e6)
}

fn nfl_report(w: &World) {
    println!(
        "\n== NFL (real 2024: revenue about $23B, $720M a club; 2010 about $8.5B; attendance about 69,000; Forbes 2024 average value $5.9B)"
    );
    let mut by_year: std::collections::BTreeMap<i32, Vec<(f64, f64, &nfl::Season)>> = Default::default();
    for c in &w.finance.nfl {
        for (b, s) in c.years.iter().zip(&c.seasons) {
            by_year.entry(b.year).or_default().push((nfl::Club::revenue(b), nfl::Club::costs(b), s));
        }
    }
    println!("year clubs  revenue/club (min-max)   costs/club  attendance  sellouts  blackouts  value/club  renew");
    for (y, rows) in &by_year {
        let n = rows.len() as f64;
        let rev: Vec<f64> = rows.iter().map(|r| r.0).collect();
        let games: f64 = rows.iter().map(|r| r.2.home_games as f64).sum();
        let att: f64 = rows.iter().map(|r| r.2.attendance as f64).sum::<f64>() / games.max(1.0);
        let sell: f64 = rows.iter().map(|r| r.2.sellouts as f64).sum::<f64>() / games.max(1.0);
        let black: u32 = rows.iter().map(|r| r.2.blackouts as u32).sum();
        let value = rows.iter().map(|r| r.2.value as f64).sum::<f64>() / n;
        let renew = rows.iter().map(|r| r.2.renewal as f64).sum::<f64>() / n;
        println!(
            "{y} {:>5}  {:>6} ({}-{})   {:>8}  {:>9.0}  {:>7.0}%  {:>9}  {:>9}  {:>4.0}%",
            rows.len(),
            m(rev.iter().sum::<f64>() / n),
            m(rev.iter().cloned().fold(f64::MAX, f64::min)),
            m(rev.iter().cloned().fold(0.0, f64::max)),
            m(rows.iter().map(|r| r.1).sum::<f64>() / n),
            att,
            100.0 * sell,
            black,
            m(value),
            100.0 * renew
        );
    }
    // The last year's lines, the league's average club.
    if let Some(last) = by_year.keys().last() {
        let books: Vec<_> = w.finance.nfl.iter().filter_map(|c| c.years.iter().find(|b| b.year == *last)).collect();
        println!("{last} lines, the average club:");
        for (k, line) in nfl::LINES.iter().enumerate() {
            let v = books.iter().map(|b| b.l[k] as f64).sum::<f64>() / books.len().max(1) as f64;
            println!("  {:<34} {:>8}", line.name, m(v));
        }
    }
    let moves: Vec<_> = w.finance.nfl.iter().enumerate().filter_map(|(t, c)| c.city.as_ref().map(|x| (t, x))).collect();
    println!("relocated clubs: {moves:?}");
    let p = &w.finance.projects;
    let nfl_p = p.iter().filter(|x| matches!(x.owner, afm_engine::world::finance::Owner::Nfl(_))).count();
    let col_p = p.iter().filter(|x| matches!(x.owner, afm_engine::world::finance::Owner::College(_))).count();
    println!("projects: NFL {nfl_p}, college {col_p}; report cards {}", w.finance.cards.len());
}

/// A school's year: revenue, university support, crowd a game, guarantees in.
type Row = (f64, f64, f64, f64);

/// Whether money drifts: each closed money year from 2020 on by tier, the
/// middle school's revenue, costs and what is left, what its university gives
/// and its coaches cost, and the reserves it has piled up, in millions of
/// that year's dollars.
fn drift_report(w: &World) {
    println!("\n== College money by year: medians in $M (reserves: the middle, the poorest and the richest tenth)");
    println!("year tier    n  revenue   costs     net  gen'd  univ+fees  coaches  sharing | reserves     p10     p90");
    let mut rows: std::collections::BTreeMap<(i32, u8), Vec<[f64; 8]>> = Default::default();
    for (p, d) in w.finance.college.iter().enumerate() {
        if !matches!(w.programs[p].division, Division::FBS | Division::FCS) {
            continue;
        }
        for (b, s) in d.years.iter().zip(&d.seasons).filter(|(b, _)| b.year >= 2020) {
            let (income, cost) = (college::Dept::revenue(b), college::Dept::costs(b));
            let given = (b.l[college::SUPPORT] + b.l[college::STUDENT_FEES]) as f64;
            rows.entry((b.year, college::tier(w, p, b.year))).or_default().push([
                income,
                cost,
                income - cost,
                income - given,
                given,
                b.l[college::COACHES] as f64,
                b.l[college::REV_SHARE] as f64,
                s.reserves as f64,
            ]);
        }
    }
    for ((y, t), v) in &rows {
        let at = |k: usize, q: f64| {
            let mut c: Vec<f64> = v.iter().map(|r| r[k]).collect();
            c.sort_by(f64::same_cmp);
            c[(q * (c.len() - 1) as f64) as usize] / 1.0e6
        };
        println!(
            "{y} {:<5} {:>3} {:>8.1} {:>7.1} {:>7.2} {:>6.1} {:>10.1} {:>8.2} {:>8.2} | {:>8.1} {:>7.1} {:>7.1}",
            ["power", "G5", "FCS"][(*t).min(2) as usize],
            v.len(),
            at(0, 0.5),
            at(1, 0.5),
            at(2, 0.5),
            at(3, 0.5),
            at(4, 0.5),
            at(5, 0.5),
            at(6, 0.5),
            at(7, 0.5),
            at(7, 0.1),
            at(7, 0.9),
        );
    }
}

fn college_report(w: &World) {
    println!(
        "\n== College (real 2023: SEC schools about $150-250M, Big Ten similar; G5 $40-70M with big university support; FCS $15-35M; FBS attendance about 41,000 a game)"
    );
    let mut by_tier: std::collections::BTreeMap<(i32, String), Vec<Row>> = Default::default();
    for (p, d) in w.finance.college.iter().enumerate() {
        let prog = &w.programs[p];
        for (b, s) in d.years.iter().zip(&d.seasons) {
            let tier = match college::tier(w, p, b.year) {
                0 => "power",
                1 => "group of five",
                _ if prog.division == Division::FCS => "FCS",
                _ => "smaller",
            };
            let games = s.home_games.max(1) as f64;
            by_tier.entry((b.year, tier.to_string())).or_default().push((
                college::Dept::revenue(b),
                b.l[college::SUPPORT] as f64,
                s.attendance as f64 / games,
                b.l[college::GUARANTEES_IN] as f64,
            ));
        }
    }
    println!("year tier            n   revenue/school  university support  attendance  guarantees in");
    for ((y, t), rows) in &by_tier {
        let n = rows.len() as f64;
        let avg = |f: &dyn Fn(&Row) -> f64| rows.iter().map(f).sum::<f64>() / n;
        println!(
            "{y} {t:<14} {:>4}  {:>14}  {:>18}  {:>10.0}  {:>13}",
            rows.len(),
            m(avg(&|r| r.0)),
            m(avg(&|r| r.1)),
            avg(&|r| r.2),
            m(avg(&|r| r.3))
        );
    }
    let moves = w.calendar.all().filter(|e| e.rule == college::MOVE_RULE).count();
    println!("conference moves posted on 1 July this year: {moves}");
    for e in w.calendar.all().filter(|e| e.rule == college::MOVE_RULE).take(8) {
        println!("  {}", e.text);
    }
    for d in &w.finance.deals {
        println!("  deal: {} {} a school to {}", d.conference, m(d.per_school as f64), d.until);
    }
}

fn hs_report(w: &World) {
    println!(
        "\n== High school (real: a typical public program spends $25-60K beyond stipends; big Texas programs $150K+)"
    );
    let mut rows: Vec<(f64, f64, u32, u16)> = w
        .finance
        .hs
        .iter()
        .map(|s| {
            let b = &s.budget;
            (b.sum(0..hs::INCOME), b.sum(hs::INCOME..hs::N) - b.l[hs::STIPENDS] as f64, s.crowd, s.fee)
        })
        .collect();
    rows.sort_by(|a, b| a.0.same_cmp(&b.0));
    let n = rows.len();
    if n == 0 {
        return;
    }
    for q in [0.1, 0.5, 0.9, 0.99] {
        let r = rows[((n as f64 * q) as usize).min(n - 1)];
        println!(
            "  p{:.0}: income ${:.0}K, spending beyond stipends ${:.0}K, crowd {}, fee ${}",
            q * 100.0,
            r.0 / 1e3,
            r.1 / 1e3,
            r.2,
            r.3
        );
    }
    let fees = rows.iter().filter(|r| r.3 > 0).count();
    println!("  schools charging a fee: {:.0}%", 100.0 * fees as f64 / n as f64);
}

fn lines_report(w: &World) {
    println!(
        "\n== Lines (real: NFL closing lines miss the margin by about 10.5 points on average, the favorite wins about 66%)"
    );
    let [n, c] = afm_engine::world::finance::lines::accuracy(w);
    println!("  NFL {} games: mean miss {:.1}, favorites won {:.0}%", n.0, n.1, 100.0 * n.2);
    println!(
        "  college {} games: mean miss {:.1} (real about 12.5), favorites won {:.0}% (real about 75%)",
        c.0,
        c.1,
        100.0 * c.2
    );
    let mut ats: Vec<(&usize, &[u16; 3])> = w.finance.ats.iter().collect();
    ats.sort_by_key(|x| (std::cmp::Reverse(x.1[0] + x.1[1]), x.0));
    for (coach, r) in ats.iter().take(5) {
        println!("  coach {coach}: {}-{}-{} against the spread", r[0], r[1], r[2]);
    }
    let upsets = w.calendar.all().filter(|e| e.rule == "betting: the line").count();
    println!("  upsets by the line in the news this year: {upsets}");
}
