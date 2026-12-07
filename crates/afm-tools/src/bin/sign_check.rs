//! Signing day measured (sanity check J15): a small world, its history's
//! recruiting counts by year, then its next cycle played on to February's
//! signing day. On the morning of December's early period and of February's
//! signing day it reads every FBS program's class against the board's places
//! (`counts::places_left`), and the day after, where each of the morning's
//! commitments signed: with his school, elsewhere, or not yet. Run it on two
//! builds and compare.
//!
//! `sign_check [scale] [history_years] [seed]` (defaults 0.05, 3, 401).

use afm_engine::calendar::Date;
use afm_engine::world::data::Division;
use afm_engine::world::front_office::college as desk;
use afm_engine::world::{World, WorldOptions, counts};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// The morning's read: each FBS program's (aid committed, places left,
/// plan places), and every commitment of the class (player id, program,
/// walk-on): ids, since the world's people move overnight.
struct Morning {
    day: Date,
    year: i32,
    programs: Vec<(usize, usize, usize, usize)>,
    commits: Vec<(u32, usize, bool)>,
}

fn fbs(w: &World) -> Vec<usize> {
    (0..w.programs.len()).filter(|&j| w.programs[j].division == Division::FBS && w.programs[j].plays(w.year)).collect()
}

fn morning(w: &World) -> Morning {
    let year = desk::next_class(w);
    let programs = fbs(w)
        .into_iter()
        .map(|j| {
            let c = counts::class(w, j, year);
            let left = counts::places_left(w, j);
            let o = desk::outlook(w, j);
            (j, c.aid_committed(), left.open, o.slots)
        })
        .collect();
    let commits = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.cal.signed.is_none())
        .filter_map(|(_, p)| p.cal.commit.map(|c| (p.player.id, c.0, c.2)))
        .filter(|&(_, j, _)| w.programs[j].division == Division::FBS)
        .collect();
    Morning { day: w.today, year, programs, commits }
}

fn after(w: &World, m: &Morning) {
    println!("\n== {:?}, class of {} (FBS) ==", m.day, m.year);
    let over: Vec<_> = m.programs.iter().filter(|p| p.1 > p.3).collect();
    let extra: usize = over.iter().map(|p| p.1 - p.3).sum();
    let committed: usize = m.programs.iter().map(|p| p.1).sum();
    let left: usize = m.programs.iter().map(|p| p.2).sum();
    println!(
        "morning: {} programs, {committed} scholarship commitments, {left} places left on the boards, {} classes over their places by {extra}",
        m.programs.len(),
        over.len()
    );
    let over_at: std::collections::HashSet<usize> = over.iter().map(|p| p.0).collect();
    let (mut kept, mut lost_over, mut lost_room, mut open) = (0, 0, 0, 0);
    let mut walk = [0usize; 3];
    let at: std::collections::HashMap<u32, usize> =
        w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    for &(id, j, walk_on) in &m.commits {
        let Some(&i) = at.get(&id) else { continue };
        let p = &w.people[i];
        let k = match p.cal.signed {
            Some(s) if s.program == j => 0,
            Some(_) => 1,
            None if p.cal.commit.is_some_and(|c| c.0 == j) => 2,
            None => 1,
        };
        if walk_on {
            walk[k] += 1;
            continue;
        }
        match k {
            0 => kept += 1,
            1 if over_at.contains(&j) => lost_over += 1,
            1 => lost_room += 1,
            _ => open += 1,
        }
    }
    println!(
        "scholarship commitments: {kept} signed with their school, {} went elsewhere ({lost_over} from a class over its places, {lost_room} from one with room), {open} still committed and unsigned",
        lost_over + lost_room
    );
    println!("walk-on commitments: {} signed there, {} elsewhere, {} unsigned", walk[0], walk[1], walk[2]);
    let mut sizes: Vec<usize> = m
        .programs
        .iter()
        .map(|&(j, ..)| {
            let c = counts::class(w, j, m.year);
            c.aid.iter().map(|x| x[1] + x[2]).sum()
        })
        .collect();
    sizes.sort_unstable();
    let n = sizes.len().max(1);
    let sum: usize = sizes.iter().sum();
    println!(
        "scholarship signees by program: total {sum}, mean {:.1}, low {}, median {}, high {}",
        sum as f64 / n as f64,
        sizes.first().copied().unwrap_or(0),
        sizes[n / 2],
        sizes.last().copied().unwrap_or(0)
    );
    print!("by program (index:signees):");
    for &(j, ..) in &m.programs {
        let c = counts::class(w, j, m.year);
        let s: usize = c.aid.iter().map(|x| x[1] + x[2]).sum();
        print!(" {j}:{s}");
    }
    println!();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let history: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let seed: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(401);
    let t = std::time::Instant::now();
    let mut w =
        World::new(WorldOptions { seed, scale, history_years: history, engine_from: Some(2100), ..Default::default() });
    eprintln!("built in {:.0} s, {:?}", t.elapsed().as_secs_f64(), w.today);
    println!("== history: recruiting counts by year ==");
    println!(
        "year commits decommits no_place pushed flips signed_early signed_late fbs_before_feb fbs_feb fcs_before_feb fcs_feb"
    );
    for l in &w.log_history {
        let d = l.signed_by_division;
        println!(
            "{} {} {} {} {} {} {} {} {} {} {} {}",
            l.year,
            l.commits,
            l.decommits,
            l.no_place,
            l.commits_pushed,
            l.flips,
            l.signed_early,
            l.signed_late,
            d[0][0],
            d[0][1],
            d[1][0],
            d[1][1]
        );
    }
    let (early, final_day) = (w.dates.early_signing, w.dates.signing_day);
    let mut pending: Option<Morning> = None;
    for _ in 0..400 {
        if let Some(m) = pending.take() {
            after(&w, &m);
        }
        if Some(w.today) == early || w.today == final_day {
            pending = Some(morning(&w));
        }
        if w.today > final_day {
            break;
        }
        w.advance_day();
    }
    eprintln!("done in {:.0} s", t.elapsed().as_secs_f64());
}
