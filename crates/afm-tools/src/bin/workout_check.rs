//! How the public's boards move on workouts (thread "Move public draft ranks
//! after workouts", 2026-12-25; `scouting::workouts`): a world played on day
//! by day (games on the stand-in) through the combine, the pro days and the
//! draft, with where the public had each man the morning of the combine, a
//! week after it, two weeks before the draft and on draft morning, beside
//! the real consensus boards' movers (`data/real-world/workout_stock.json`).
//! Then the public's top 100 against the picks, with and without the
//! workouts.
//! Usage: workout_check <world file> [drafts] [off] (1 draft by default; start
//! it before the combine; `off` keeps every workout from the public, for how
//! far its boards move without them)

use afm_engine::same::Same;
use std::collections::BTreeMap;

use afm_engine::world::scouting::{board, med_news, public, workouts};
use afm_engine::world::{Stage, World};

type Ranks = BTreeMap<u32, usize>;

/// The public's ranks in the players' own order, so sums come out the same each run.
fn ranked(w: &World) -> Ranks {
    board::public_ranks(w).into_iter().collect()
}

/// The public's order on its scores alone, best first: the class today.
fn order(w: &World) -> Vec<(f64, u32)> {
    let pool = public::prospects(w);
    let reading = public::Reading::standing(w, &pool);
    let mut v: Vec<(f64, u32)> = pool
        .into_iter()
        .filter(|&i| w.people[i].stage == Stage::Declared)
        .filter_map(|i| Some((reading.score(w, i)?, w.people[i].player.id)))
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    v
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::same_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

fn spread(v: &[f64]) -> (f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, (v.iter().map(|x| (x - m).same_powi(2)).sum::<f64>() / n).sqrt())
}

/// What a log place is worth on the public's scale: the slope of its scores
/// on ln(place), by stretch of the board.
fn scale(w: &World) {
    let v = order(w);
    println!("\n## The public's scores down the board (points to a log place; `workouts::POINTS`)");
    for (a, b) in [(1usize, 32usize), (10, 100), (32, 260), (1, 260)] {
        let row: Vec<(f64, f64)> =
            v.iter().enumerate().take(b).skip(a - 1).map(|(k, x)| (((k + 1) as f64).same_ln(), x.0)).collect();
        let n = row.len().max(1) as f64;
        let (mx, my) = (row.iter().map(|r| r.0).sum::<f64>() / n, row.iter().map(|r| r.1).sum::<f64>() / n);
        let up: f64 = row.iter().map(|r| (r.0 - mx) * (r.1 - my)).sum();
        let down: f64 = row.iter().map(|r| (r.0 - mx).same_powi(2)).sum();
        println!("places {a:>3} to {b:<3}  {:.2}", -up / down.max(1e-9));
    }
}

/// Everyone's move between two mornings, for men who worked out there.
fn moves(w: &World, off: bool, title: &str, from: &Ranks, to: &Ranks) {
    println!("\n## {title}");
    println!("places before    men  median move  a fifth or more  a half or more  spread (log; real top 40 about 0.4)");
    for (a, b) in [(1usize, 10usize), (11, 40), (41, 100), (101, 260)] {
        let row: Vec<f64> = from
            .iter()
            .filter(|(id, r)| (a..=b).contains(&(**r + 1)) && (off || workouts::of(w, **id).is_some()))
            .filter_map(|(id, r)| Some((((r + 1) as f64) / ((to.get(id)? + 1) as f64)).same_ln()))
            .collect();
        let over = |x: f64| 100.0 * row.iter().filter(|m| m.abs() >= x).count() as f64 / row.len().max(1) as f64;
        println!(
            "{a:>4} to {b:<4}  {:>7}  {:>10.0}%  {:>14.0}%  {:>13.0}%  {:>6.2}",
            row.len(),
            100.0 * (median(row.iter().map(|m| m.abs()).collect()).same_exp() - 1.0),
            over(0.182),
            over(0.405),
            spread(&row).1
        );
    }
}

/// The biggest movers of the top 40, as the real reports list them.
fn movers(w: &World, from: &Ranks, after: &Ranks, two: &Ranks, last: &Ranks) {
    println!(
        "\n## The top 40's biggest movers after the combine (real top-three risers climb 8 to 27, fallers drop 5 to 13)"
    );
    let mut v: Vec<(f64, u32)> = from
        .iter()
        .filter_map(|(id, r)| {
            let to = *after.get(id)?;
            (*r < 40 || to < 40).then(|| (((r + 1) as f64 / (to + 1) as f64).same_ln(), *id))
        })
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let n = v.len();
    for (k, (_, id)) in v.iter().enumerate() {
        if k >= 6 && k + 6 < n {
            continue;
        }
        let at = |r: &Ranks| r.get(id).map_or("-".to_string(), |x| (x + 1).to_string());
        let p = &w.people[w.person_at(*id).expect("a prospect")];
        println!(
            "{:<4} {:<24} {:>3} -> {:>3} -> {:>3} -> {:>3}  {}{}",
            p.player.position.name(),
            p.name,
            at(from),
            at(after),
            at(two),
            at(last),
            workouts::words(w, *id).map_or("no talk of a workout".into(), |x| x.1),
            if med_news::heard(w, *id).0 > 0 { " (medical news)" } else { "" }
        );
    }
}

/// Every desk's board as it reads the class this morning: a world file may
/// hold boards an older build drew.
fn redraw(w: &mut World) {
    let pool = public::prospects(w);
    let week = w.today.0 / 7;
    for k in 0..w.scouting.public.boards.len() {
        let desk = w.scouting.desks[w.scouting.public.boards[k].0 as usize].clone();
        w.scouting.public.boards[k].2 = public::big_board(w, &desk, &pool, week);
    }
    if let Some(last) = w.scouting.public.weekly.last_mut() {
        last.1.clear();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let file = args.get(1).expect("workout_check <world file> [drafts]");
    let drafts: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::open_world(std::path::Path::new(file)).expect("read the world");
    w.options.engine_from = Some(2100);
    println!("{file}: {}", w.today);
    let off = args.get(3).is_some_and(|s| s == "off");
    let mut done = 0;
    let mut mornings: Vec<Ranks> = Vec::new();
    // The class on its scores alone a week after the combine, without the
    // workouts and with them: the workouts' own part, no desk's noise in it.
    let mut own: Vec<Ranks> = Vec::new();
    while done < drafts {
        let (combine, draft) = (w.dates.combine_end, w.dates.draft[0].date);
        if w.today == combine {
            scale(&w);
            redraw(&mut w);
            mornings = vec![ranked(&w)];
        }
        if mornings.len() == 1 && w.today == combine.add(8) || mornings.len() == 2 && w.today == draft.add(-14) {
            if mornings.len() == 1 {
                let ranks = |w: &World| order(w).into_iter().enumerate().map(|(k, x)| (x.1, k)).collect::<Ranks>();
                let with = ranks(&w);
                let kept = std::mem::take(&mut w.scouting.predraft.workouts);
                own = vec![ranks(&w), with];
                w.scouting.predraft.workouts = kept;
            }
            mornings.push(ranked(&w));
        }
        if w.today == draft && mornings.len() == 3 {
            let last = ranked(&w);
            let [from, after, two] = &mornings[..] else { unreachable!() };
            let days: Vec<_> = w.scouting.predraft.workouts.values().collect();
            let at_combine: Vec<f64> = days.iter().filter(|x| !x.pro_day).map(|x| x.stock).collect();
            let at_school: Vec<f64> = days.iter().filter(|x| x.pro_day).map(|x| x.stock).collect();
            let ((m, s), (m2, s2)) = (spread(&at_combine), spread(&at_school));
            println!(
                "\n# {} draft: {} worked out at the combine, stock {m:+.2} on average, spread {s:.2}",
                w.year,
                at_combine.len()
            );
            println!("{} at a pro day, stock {m2:+.2}, spread {s2:.2}", at_school.len());
            moves(&w, off, "The workouts' own part a week after the combine, on the public's scores", &own[0], &own[1]);
            moves(&w, off, "The combine and the week after it, men who worked out", from, after);
            moves(&w, off, "The combine to draft morning", from, &last);
            movers(&w, from, after, two, &last);

            // The same morning's order with the workouts and without them.
            let with: Vec<u32> = order(&w).into_iter().take(100).map(|x| x.1).collect();
            let kept = std::mem::take(&mut w.scouting.predraft.workouts);
            let without: Vec<u32> = order(&w).into_iter().take(100).map(|x| x.1).collect();
            w.scouting.predraft.workouts = kept;
            let sick: Vec<u32> =
                with.iter().chain(&without).copied().filter(|&id| med_news::heard(&w, id).0 > 0).collect();
            let end = w.dates.draft[2].date;
            while w.today <= end {
                w.advance_day();
            }
            let year = w.year;
            let picked = |id: &u32| {
                w.person_at(*id)
                    .is_some_and(|i| w.people[i].pro.as_ref().and_then(|c| c.draft).is_some_and(|d| d.0 == year))
            };
            println!("\n## The public's top 100 on draft morning against the picks");
            for (name, v) in [("with workouts", &with), ("without", &without)] {
                let out: Vec<&u32> = v.iter().filter(|id| !picked(id)).collect();
                let known = out.iter().filter(|id| sick.contains(id)).count();
                println!("{name:<14} {} undrafted, {known} of them with medical news out", out.len());
            }
            done += 1;
            mornings.clear();
            println!("\n{:.0} s in", t0.elapsed().as_secs_f64());
        }
        w.advance_day();
        if off {
            w.scouting.predraft.workouts.clear();
        }
    }
}
