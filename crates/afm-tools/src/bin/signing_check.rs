//! When the men whose NFL deals ran out sign, and what the deals look like,
//! on a world played on (`world::pro::market`):
//!   signing_check <world file> <springs> [standard|open] [stand-in|nfl] [rows.csv]
//! Every veteran free to go on the tag window's morning is written down and
//! followed to opening day: by his grade and by his share of last season's
//! snaps, how many are signed a week into the league year, by the draft, by
//! June 1 and by opening day, beside the real NFL's
//! (`data/real-world/nfl_free_agents.json`). Then each year's deals (what they
//! count in their first year of their yearly average, by size), the clubs'
//! books, pay at the top, the draft's first-round quarterbacks by whether the
//! club's passer of last season is still there, and, with `nfl`, points a game.
//! 0 springs stops on the first draft day. `AFM_SNAP=<name>` writes the world to
//! `<name>-<year>.afmworld` on each tag window's morning, `AFM_SNAP_MAY=<file>`
//! on May 31, `AFM_MEN=1` names the good men without a club and
//! `AFM_EXTENSIONS=1` writes each big extension year by year.
//! `stand-in` takes about 8 minutes a spring on a full-size world, `nfl` 20.

use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::pro::{self, money};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// A veteran whose deal ran out.
struct Man {
    i: usize,
    id: u32,
    pos: Position,
    age: u32,
    grade: f64,
    /// His price a year and his share of his side's snaps last season.
    price: f64,
    snaps: f64,
    club: usize,
    /// Days from the league year's first to his deal, the club, its yearly
    /// average, years and first year's hit (the cap as 1), and whether it is a tag.
    deal: Option<(i32, usize, f64, u32, f64, bool)>,
}

/// The real shares (Wikipedia's team pages, nflverse's snaps; `nfl_free_agents.json`).
const REAL: &str = "real, of the men who reach the market with 60% of the snaps: 64 a week in, 74 two weeks, 78 by the draft, 83 by June 1, 90 by opening day; 80% of the snaps: 68, 79, 81, 87, 91; paid 2% of the cap or more: 88, 94, 95, 99, 99";

fn runs_out(w: &World) -> Vec<Man> {
    let year = w.year;
    // The most snaps a man took for each club on each side.
    let mut most: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    let last = |i: usize| w.people[i].pro.as_ref().and_then(|c| c.seasons.iter().find(|s| s.year == year - 1));
    for i in 0..w.people.len() {
        if let Some(s) = last(i)
            && let Some(t) = s.team
        {
            for (side, &n) in s.snaps.iter().enumerate().take(2) {
                let m = most.entry((t, side)).or_default();
                *m = (*m).max(n);
            }
        }
    }
    let mut out = Vec::new();
    for t in 0..w.clubs.len() {
        for &i in &w.clubs[t].roster {
            let c = w.people[i].pro.as_ref().unwrap();
            let Some(k) = c.contract.as_ref() else { continue };
            if k.last_year() >= year || c.accrued < money::ufa_seasons(year) {
                continue;
            }
            let (grade, price, _) = afm_engine::debug::market_read(w, i);
            let snaps = last(i).and_then(|s| s.team.map(|t| (s, t))).map_or(0.0, |(s, t)| {
                (0..2)
                    .map(|k| s.snaps[k] as f64 / most.get(&(t, k)).copied().unwrap_or(1).max(1) as f64)
                    .fold(0.0, f64::max)
            });
            let p = &w.people[i].player;
            out.push(Man { i, id: p.id, pos: p.position, age: p.age, grade, price, snaps, club: t, deal: None });
        }
    }
    out
}

fn follow(w: &World, men: &mut [Man]) {
    let year = w.year;
    let cap = money::price_cap(year);
    for m in men.iter_mut().filter(|m| m.deal.is_none()) {
        // A man's place in the world can move with its list.
        if w.people.get(m.i).is_none_or(|p| p.player.id != m.id) {
            let Some(i) = w.people.iter().position(|p| p.player.id == m.id) else { continue };
            m.i = i;
        }
        let Some(c) = w.people[m.i].pro.as_ref() else { continue };
        let (Some(t), Some(k)) = (c.team, c.contract.as_ref()) else { continue };
        if k.signed == year && k.last_year() >= year {
            let tag = matches!(k.kind, money::Kind::Franchise | money::Kind::Transition);
            let day = w.dates.league_year.date.days_to(w.today) - 1;
            m.deal = Some((day, t, k.apy() / cap, k.real_years(), k.cap_hit(year) / cap, tag));
        }
    }
}

fn table(w: &World, men: &[Man]) {
    let day = |d| w.dates.league_year.date.days_to(d);
    let (draft, june, open) = (day(w.dates.draft[0].date), day(w.dates.june_1), day(w.dates.nfl_kickoff));
    let row = |name: &str, f: &dyn Fn(&Man) -> bool| {
        let v: Vec<&Man> = men.iter().filter(|m| f(m)).collect();
        let n = v.len().max(1) as f64;
        // Those his own club signed before the league year never reached it.
        let kept = v.iter().filter(|m| m.deal.is_some_and(|x| x.0 < 0)).count() as f64;
        let by = |d: i32| {
            let k = v.iter().filter(|m| m.deal.is_some_and(|x| x.0 < d)).count() as f64;
            (k - kept) / (n - kept).max(1.0) * 100.0
        };
        let own = v.iter().filter(|m| m.deal.is_some_and(|x| x.1 == m.club)).count() as f64 / n * 100.0;
        let ratio: Vec<f64> = v.iter().filter_map(|m| m.deal.map(|x| x.2 / m.price)).collect();
        println!(
            "SIGNED {} {name}: {} men, kept before the league year {:.0}% | of the rest signed a week in {:.0} | two weeks {:.0} | draft {:.0} | June 1 {:.0} | opening day {:.0} | own club {own:.0} | paid of his price {:.0}%",
            w.year,
            v.len(),
            kept / n * 100.0,
            by(8),
            by(16),
            by(draft),
            by(june),
            by(open),
            ratio.iter().sum::<f64>() / ratio.len().max(1) as f64 * 100.0
        );
    };
    if std::env::var("AFM_MEN").is_ok() {
        for m in men.iter().filter(|m| m.deal.is_none() && (m.grade >= 80.0 || m.snaps >= 0.6)) {
            let cap = money::price_cap(w.year);
            let id = w.people[m.i].pro.as_ref().and_then(|c| c.ideal);
            let ask = id.map_or(0.0, |k| k.apy) / cap * 100.0;
            println!(
                "  {:?} {} graded {:.0}, {:.0}% snaps, worth {:.1}, asks {ask:.2}",
                m.pos,
                m.age,
                m.grade,
                m.snaps * 100.0,
                m.price * 100.0
            );
        }
    }
    row("graded 80+", &|m| m.grade >= 80.0);
    row("graded 85+", &|m| m.grade >= 85.0);
    row("graded 72-80", &|m| (72.0..80.0).contains(&m.grade));
    row("60% of the snaps", &|m| m.snaps >= 0.6);
    row("80% of the snaps", &|m| m.snaps >= 0.8);
    row("60% of the snaps, graded 80+", &|m| m.snaps >= 0.6 && m.grade >= 80.0);
    row("paid 2% of the cap", &|m| m.deal.is_some_and(|x| x.2 >= 0.02));
    row("everyone", &|_| true);
}

/// Why the men without a club today have none.
fn why(w: &World, men: &[Man]) {
    let row = |name: &str, f: &dyn Fn(&Man) -> bool| {
        let mut why = [0u32; 5];
        let (mut n, mut price) = (0, 0.0);
        for m in men.iter().filter(|m| m.deal.is_none() && f(m)) {
            if w.people.get(m.i).is_some_and(|p| p.player.id == m.id && p.pro.is_some()) {
                let x = afm_engine::debug::market_read(w, m.i);
                (0..5).for_each(|k| why[k] += x.2[k]);
                n += 1;
                price +=
                    w.people[m.i].pro.as_ref().and_then(|c| c.ideal).map_or(x.1, |k| k.apy / money::price_cap(w.year));
            }
        }
        let k = n.max(1) as f64;
        let of = why.map(|x| format!("{:.1}", x as f64 / k));
        println!(
            "WHY {} {name}: {n} men without a club, asking {:.1}% of the cap; clubs a man: {} no place, {} price, {} no use, {} no room, {} would offer",
            w.today,
            price / k * 100.0,
            of[0],
            of[1],
            of[2],
            of[3],
            of[4]
        );
    };
    row("graded 80+", &|m| m.grade >= 80.0);
    row("60% of the snaps, graded under 80", &|m| m.grade < 80.0 && m.snaps >= 0.6);
    row("the others", &|m| m.grade < 80.0 && m.snaps < 0.6);
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// The deals signed this league year: what they count in their first years of
/// their yearly average, by its share of the cap. An extension's first year is
/// the one it is signed in, as real ones are read
/// (`data/real-world/nfl_deal_shape.json`, `extensions`): its new money starts
/// in the league year after (a tagged man's long-term deal is left out).
fn shapes(w: &World) {
    let year = w.year;
    let cap = money::price_cap(year);
    let mut s = String::new();
    for (name, kinds) in [("new deals", [money::Kind::Veteran]), ("extensions", [money::Kind::Extension])] {
        for (lo, hi) in [(0.01, 0.03), (0.03, 0.05), (0.05, 0.08), (0.08, 0.4)] {
            let v: Vec<_> = w
                .people
                .iter()
                .filter_map(|p| p.pro.as_ref()?.contract.as_ref())
                .filter(|k| kinds.contains(&k.kind) && k.real_years() >= 2)
                .filter(|k| k.new_from == year + (k.kind == money::Kind::Extension) as i32)
                .filter(|k| (lo..hi).contains(&(k.apy() / cap)))
                .collect();
            let h = |n: i32| {
                mean(
                    &v.iter()
                        .filter(|k| k.last_year() >= year + n)
                        .map(|k| k.cap_hit(year + n) / k.apy())
                        .collect::<Vec<_>>(),
                )
            };
            let cash: Vec<f64> = v.iter().map(|k| k.year(year).map_or(0.0, money::Year::cash) / k.apy()).collect();
            let _ = write!(
                s,
                " | {name} {:.0}-{:.0}%: {} deals, {:.1} years, {:.2} {:.2} {:.2} {:.2} (cash {:.2})",
                lo * 100.0,
                hi * 100.0,
                v.len(),
                mean(&v.iter().map(|k| k.real_years() as f64).collect::<Vec<_>>()),
                h(0),
                h(1),
                h(2),
                h(3),
                mean(&cash)
            );
        }
    }
    // Extensions at 3% of the cap or more, men off a rookie deal (no more than
    // four seasons since it) apart from veterans: the average deal.
    for (name, first) in [("off a rookie deal", true), ("veterans", false)] {
        let v: Vec<_> = w
            .people
            .iter()
            .filter_map(|p| p.pro.as_ref())
            .filter(|c| (c.credited <= 4) == first)
            .filter_map(|c| c.contract.as_ref())
            .filter(|k| k.kind == money::Kind::Extension && k.new_from == year + 1 && k.real_years() >= 2)
            .filter(|k| k.apy() >= cap * 0.03)
            .collect();
        let _ = write!(s, " | extensions, {name}: {} deals,", v.len());
        for n in 0..4 {
            let hits: Vec<f64> =
                v.iter().filter(|k| k.last_year() >= year + n).map(|k| k.cap_hit(year + n) / k.apy()).collect();
            let _ = write!(s, " {:.2}", mean(&hits));
        }
    }
    println!("SHAPES {year}{s}");
    // `AFM_EXTENSIONS=1`: every extension at 3% of the cap or more, year by
    // year, as shares of its yearly price: salary and roster pay + the bonus
    // counted, and the bonus paid that year.
    if std::env::var_os("AFM_EXTENSIONS").is_some() {
        for p in &w.people {
            let Some(k) = p.pro.as_ref().and_then(|c| c.contract.as_ref()) else { continue };
            if k.kind != money::Kind::Extension || k.new_from != year + 1 || k.apy() < cap * 0.03 {
                continue;
            }
            let k = k.laid_out();
            let rows: Vec<String> = k
                .years
                .iter()
                .filter(|y| y.year >= year)
                .map(|y| {
                    let part = |x: f64| x / k.apy();
                    format!(
                        "{:.2}+{:.2} ({:.2})",
                        part(y.cap_hit() - y.proration),
                        part(y.proration),
                        part(y.bonus_paid)
                    )
                })
                .collect();
            println!(
                "EXT {year} {} {:.1}% age {} season {} {} years: {}",
                p.player.position.name(),
                k.apy() / cap * 100.0,
                p.player.age,
                p.pro.as_ref().map_or(0, |c| c.credited) + 1,
                k.real_years(),
                rows.join(" | ")
            );
        }
    }
}

/// The clubs' books, as shares of the cap: least, middle and most.
fn books(w: &World, tag: &str) {
    let year = w.year;
    let cap = money::price_cap(year);
    let on: Vec<usize> = (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(w, t, year)).collect();
    let q = |f: &dyn Fn(usize) -> f64| {
        let mut v: Vec<f64> = on.iter().map(|&t| f(t) * 100.0).collect();
        v.sort_by(f64::same_cmp);
        format!("{:.0} {:.0} {:.0}", v[0], v[v.len() / 2], v[v.len() - 1])
    };
    let men = |t: usize| {
        w.clubs[t]
            .roster
            .iter()
            .filter_map(|&i| w.people[i].pro.as_ref()?.contract.as_ref())
            .filter(move |k| k.team == t && k.last_year() >= year)
    };
    println!(
        "BOOKS {year} {tag}: room {} | next year's {} | dead {} | brought in {} | yearly averages {} | hits {} | bonus shares {}",
        q(&|t| pro::cap_room(w, t, year) / cap),
        q(&|t| pro::cap_room(w, t, year + 1) / money::price_cap(year + 1)),
        q(&|t| w.clubs[t].dead_in(year) / cap),
        q(&|t| w.clubs[t].carryover / cap),
        q(&|t| men(t).map(|k| k.apy()).sum::<f64>() / cap),
        q(&|t| men(t).map(|k| k.cap_hit(year)).sum::<f64>() / cap),
        q(&|t| men(t).filter_map(|k| k.year(year)).map(|y| y.proration).sum::<f64>() / cap),
    );
}

/// Where the clubs' money sits: men a club and what they cost by their
/// yearly price, veterans and men on their first deals.
fn pay(w: &World, tag: &str) {
    let year = w.year;
    let cap = money::price_cap(year);
    let marks = [0.0, 0.0045, 0.01, 0.02, 0.04, 0.08, 1.0];
    let clubs = (0..w.clubs.len()).filter(|&t| afm_engine::world::franchise::active_in(w, t, year)).count() as f64;
    let men: Vec<(bool, f64, f64)> = w
        .people
        .iter()
        .filter_map(|p| {
            let c = p.pro.as_ref()?;
            let k = c.contract.as_ref()?;
            let first = matches!(k.kind, money::Kind::Rookie | money::Kind::Undrafted);
            (c.team == Some(k.team) && k.last_year() >= year).then(|| (first, k.apy() / cap, k.cap_hit(year) / cap))
        })
        .collect();
    for (name, first) in [("veterans", false), ("first deals", true)] {
        let mut s = String::new();
        for b in marks.windows(2) {
            let v: Vec<_> = men.iter().filter(|m| m.0 == first && m.1 >= b[0] && m.1 < b[1]).collect();
            let _ = write!(
                s,
                " | {:.2}%+ {:.1} men {:.3} hit {:.3}",
                b[0] * 100.0,
                v.len() as f64 / clubs,
                v.iter().map(|m| m.1).sum::<f64>() / clubs,
                v.iter().map(|m| m.2).sum::<f64>() / clubs
            );
        }
        println!("PAY {year} {tag}, {name}{s}");
    }
}

/// Pay at the top: the five biggest yearly averages at each position, over the cap.
fn top(w: &World) {
    let cap = money::price_cap(w.year);
    let mut s = format!("TOP {}:", w.year);
    let mut all = 0.0;
    for pos in Position::ALL {
        let mut v: Vec<f64> = w
            .people
            .iter()
            .filter(|p| p.player.position == pos)
            .filter_map(|p| {
                let c = p.pro.as_ref()?;
                c.team?;
                Some(c.contract.as_ref()?.apy() / cap)
            })
            .collect();
        v.sort_by(|a, b| b.same_cmp(a));
        let five = mean(&v.iter().take(5).copied().collect::<Vec<_>>()) * 100.0;
        all += v.iter().filter(|&&x| x > 0.02).sum::<f64>();
        let _ = write!(s, " {pos} {five:.1}");
    }
    println!("{s} | every deal over 2%: {:.2} caps a club", all / 32.0);
}

/// Each club's main passer of last season, and whether he is still there.
fn passers(w: &World) -> Vec<Option<bool>> {
    let year = w.year;
    (0..w.clubs.len())
        .map(|t| {
            w.people
                .iter()
                .filter(|p| p.player.position == Position::QB)
                .filter_map(|p| {
                    let c = p.pro.as_ref()?;
                    let s = c.seasons.iter().find(|s| s.year == year - 1 && s.team == Some(t))?;
                    Some(((s.snaps[0], s.starts), c.team == Some(t)))
                })
                .max_by_key(|x| x.0)
                .map(|x| x.1)
        })
        .collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    w.after_load();
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    w.options.nfl_engine = a.get(4).is_some_and(|x| x == "nfl");
    if a.get(3).is_some_and(|x| x == "open") {
        afm_engine::debug::open_career(&mut w);
    }
    let springs: i32 = a[2].parse().expect("springs");
    println!("stands {}, {:.0} s to read; {REAL}", w.today, t0.elapsed().as_secs_f64());
    let mut rows = String::from("year,id,pos,age,grade,price,snaps,club,day,to,apy,years,hit,tag\n");
    let mut men: Vec<Man> = Vec::new();
    let mut had: Vec<Option<bool>> = Vec::new();
    let first = w.today.year();
    let mut done = 0;
    while done < springs.max(1) {
        let y = w.dates.clone();
        let d = w.today;
        if d == y.tag_window_open {
            // A world to start from again: this spring, in a few minutes.
            if let Ok(f) = std::env::var("AFM_SNAP") {
                afm_engine::save::write_world(
                    &w,
                    Path::new(&format!("{f}-{}.afmworld", w.year)),
                    "signing_check",
                    "signing_check",
                    None,
                )
                .expect("snap");
            }
            men = runs_out(&w);
            pay(&w, "tag window");
        }
        // And one to start the summer's extensions from again.
        if d == y.june_1.add(-1)
            && let Ok(f) = std::env::var("AFM_SNAP_MAY")
        {
            afm_engine::save::write_world(&w, Path::new(&f), "signing_check", "signing_check", None).expect("snap");
        }
        if d == y.league_year.date {
            books(&w, "league year");
            pay(&w, "league year");
        }
        if d == y.draft[0].date {
            books(&w, "draft day");
            pay(&w, "draft day");
            had = passers(&w);
        }
        if d == y.draft[0].date || d == y.league_year.date.add(8) {
            why(&w, &men);
        }
        if d == y.draft[0].date && springs == 0 {
            table(&w, &men);
            return;
        }
        if d == y.draft[2].date.add(1) {
            let mut n = [0; 3];
            for p in w.people.iter().filter(|p| p.player.position == Position::QB) {
                if let Some(x) = p.pro.as_ref().and_then(|c| c.draft)
                    && x.0 == w.year
                    && x.1 == 1
                {
                    n[match had.get(x.3).copied().flatten() {
                        Some(true) => 0,
                        Some(false) => 1,
                        None => 2,
                    }] += 1;
                }
            }
            let gone = had.iter().filter(|x| **x != Some(true)).count();
            println!(
                "QBS {}: {} in round one: {} to clubs that still have last season's passer, {} where he left, {} where nobody is on file; {gone} clubs without him",
                w.year,
                n.iter().sum::<i32>(),
                n[0],
                n[1],
                n[2]
            );
        }
        if d == y.nfl_kickoff {
            table(&w, &men);
            shapes(&w);
            books(&w, "opening day");
            pay(&w, "opening day");
            top(&w);
            if let Some(m) = w.market.years.iter().find(|m| m.year == w.year) {
                println!(
                    "MOVES {}: signed {} re-signed {} tags {} extensions {} ({}) restructures {} cap cuts {} plan cuts {} trades {} topped {}",
                    m.year,
                    m.signed_new,
                    m.resigned,
                    m.tags,
                    m.extensions,
                    m.rookie_extensions,
                    m.restructures,
                    m.cap_cuts,
                    m.plan_cuts,
                    m.trades,
                    m.bids
                );
            }
            for m in &men {
                let x = m.deal.unwrap_or((-999, usize::MAX, 0.0, 0, 0.0, false));
                let _ = writeln!(
                    rows,
                    "{},{},{},{},{:.1},{:.4},{:.2},{},{},{},{:.4},{},{:.4},{}",
                    w.year, m.id, m.pos, m.age, m.grade, m.price, m.snaps, m.club, x.0, x.1 as i64, x.2, x.3, x.4, x.5
                );
            }
            if let Some(f) = a.get(5) {
                std::fs::write(f, &rows).expect("the rows");
            }
            done += 1;
            println!("({:.0} s)", t0.elapsed().as_secs_f64());
        }
        w.advance_day();
        if !men.is_empty() {
            follow(&w, &mut men);
        }
    }
    // The last season's games and its end, for the points.
    if w.options.nfl_engine {
        while w.today <= w.dates.super_bowl {
            w.advance_day();
        }
    }
    for year in first..=w.today.year() {
        let (games, points) =
            w.nfl_units.iter().filter(|x| x.0 == year).fold((0, 0), |a, x| (a.0 + x.2 as u32, a.1 + x.3 as u32));
        if games > 0 {
            println!("POINTS {year}: {:.2} a team game", points as f64 / games as f64);
        }
    }
    println!("{:.0} s", t0.elapsed().as_secs_f64());
}
