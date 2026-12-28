//! What every college staff makes of the men in the portal, against what
//! they are (final college pass, piece 29; `world/recruiting/portal_files.rs`).
//!
//! A world plays on, its games on the stand-in. Every morning each man who
//! decides that day is set beside what his season says, what each staff that
//! watched him makes of him and what he is; at night, where he landed and the
//! role he was told. At the end, the place each transfer has on the chart.
//!
//! `portal_check <world file> <days> [world file to write]`
//! `AFM_PORTAL_TAPE=off` leaves every staff on the public read, as before;
//! `film` grades by the tape alone. Real: the NCAA's transfer dashboard,
//! December 2026: of about 500 men who moved from the Group of Six to the
//! Power Four, 60% played fewer games than the year before, 16% more and one
//! in ten not at all; of all FBS transfers 46% played more, 36% fewer.

use afm_engine::same::Same;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::time::Instant;

use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const TIERS: [&str; 5] = ["Power 4", "rest of FBS", "FCS", "Division II and below", "junior college"];

fn tier(w: &World, j: usize) -> usize {
    let p = &w.programs[j];
    match p.division {
        Division::FBS if p.power_four() => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        Division::JUCO => 4,
        _ => 3,
    }
}

/// The errors of a read: how many, their mean, their spread about it and how
/// far off the read itself thinks it may be.
#[derive(Default, Clone, Copy)]
struct Err {
    n: usize,
    sum: f64,
    sq: f64,
    said: f64,
}

impl Err {
    fn add(&mut self, x: f64, said: f64) {
        self.said += said;
        self.n += 1;
        self.sum += x;
        self.sq += x * x;
    }
    fn mean(&self) -> f64 {
        self.sum / self.n.max(1) as f64
    }
    fn sd(&self) -> f64 {
        (self.sq / self.n.max(1) as f64 - self.mean().same_powi(2)).max(0.0).sqrt()
    }
}

impl std::fmt::Display for Err {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:+.1} ± {:.1}, says {:.1} ({})", self.mean(), self.sd(), self.said / self.n.max(1) as f64, self.n)
    }
}

/// A man on the morning of his decision: what he is, his season's read and
/// each staff's grade.
struct Morning {
    truth: f64,
    play: f64,
    off: f64,
    reads: HashMap<usize, (f64, f64)>,
}

/// A man who landed.
struct Landed {
    from: usize,
    to: usize,
    before: Option<PlayingTime>,
    told: Option<PlayingTime>,
}

fn rank(r: Option<PlayingTime>) -> usize {
    match r {
        Some(PlayingTime::Starter) => 0,
        Some(PlayingTime::Rotation) => 1,
        Some(PlayingTime::Backup) => 2,
        _ => 3,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u32 = args[2].parse().expect("days");
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    println!("{:?}, {} people", w.today, w.people.len());

    // The public read's errors by how much of a season he has shown (its own
    // `off`), the staffs' by their school's level, the winner's by his.
    let mut public: BTreeMap<i32, Err> = BTreeMap::new();
    let mut staffs: BTreeMap<(usize, u8), Err> = BTreeMap::new();
    let mut winner: BTreeMap<usize, (Err, Err)> = BTreeMap::new();
    let mut watchers: BTreeMap<usize, (usize, usize, usize)> = BTreeMap::new();
    let mut ends: BTreeMap<usize, [usize; 6]> = BTreeMap::new();
    let mut after: BTreeMap<usize, (usize, usize, usize)> = BTreeMap::new();
    let mut landed: HashMap<u32, Landed> = HashMap::new();
    // Every man a staff has watched since the start, and one in ten of the
    // men it was after on their first decision day.
    let mut tapes: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); w.programs.len()];
    let mut courted: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); w.programs.len()];
    let mut seen_records = w.recruiting_log.portal.len();
    let mut times: Vec<(String, f64, usize)> = Vec::new();
    for _ in 0..days {
        let today = w.today;
        let men = afm_engine::debug::portal_men(&w);
        let mut morning: HashMap<u32, Morning> = HashMap::new();
        for m in &men {
            let p = &w.people[m.person];
            for r in &m.reads {
                tapes[r.0].insert(p.player.id);
            }
            let due = p.cal.portal.is_some_and(|e| e.decide_by <= today);
            let (Some(c), true) = (p.college, due) else { continue };
            let looking = p.cal.portal.is_some_and(|e| e.looking);
            let t = tier(&w, c);
            if !looking {
                public.entry((m.off * 2.0).round() as i32).or_default().add(m.play - m.truth, m.off);
                for &(j, grade, sd, looks) in &m.reads {
                    staffs.entry((tier(&w, j), looks)).or_default().add(grade - m.truth, sd);
                }
                let e = watchers.entry(t).or_default();
                e.0 += 1;
                e.1 += m.reads.len();
                e.2 += m.reads.is_empty() as usize;
                // One man in ten: his race counts every roster again.
                if p.player.id.is_multiple_of(10) {
                    let race = afm_engine::debug::portal_race_with(&w, m.person, None);
                    let a = after.entry(t).or_default();
                    a.0 += 1;
                    a.1 += race.len();
                    a.2 += race.is_empty() as usize;
                    for r in &race {
                        courted[r.0].insert(p.player.id);
                    }
                }
            }
            morning.insert(
                p.player.id,
                Morning {
                    truth: m.truth,
                    play: m.play,
                    off: m.off,
                    reads: m.reads.iter().map(|r| (r.0, (r.1, r.2))).collect(),
                },
            );
        }
        let pending = men.len();
        if pending > 0 && w.today.weekday() == afm_engine::calendar::Weekday::Fri {
            let lists = afm_engine::debug::portal_lists(&w);
            for (t, name) in TIERS.iter().enumerate() {
                let mut v: Vec<(usize, usize)> =
                    (0..lists.len()).filter(|&j| tier(&w, j) == t && lists[j].0 > 0).map(|j| lists[j]).collect();
                v.sort_unstable();
                if let (Some(m), Some(top)) = (v.get(v.len() / 2), v.last()) {
                    println!(
                        "{today}, {name}: {} worth a tape at the middle staff, {} unwatched; {} at most",
                        m.0, m.1, top.0
                    );
                }
            }
        }
        let s = Instant::now();
        w.advance_day();
        let took = s.elapsed().as_secs_f64();
        if pending > 0 {
            times.push((format!("{today}"), took, pending));
        }
        let at: HashMap<u32, usize> = if w.recruiting_log.portal.len() > seen_records {
            w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect()
        } else {
            HashMap::new()
        };
        let new: Vec<_> = w.recruiting_log.portal[seen_records.min(w.recruiting_log.portal.len())..].to_vec();
        seen_records = w.recruiting_log.portal.len();
        for r in new {
            let t = tier(&w, r.from_program);
            let to = r.to_program.filter(|_| !r.returned).map(|j| tier(&w, j));
            ends.entry(t).or_default()[to.unwrap_or(5)] += 1;
            let (Some(j), Some(&i)) = (r.to_program.filter(|_| !r.returned), at.get(&r.id)) else { continue };
            if let Some(m) = morning.get(&r.id) {
                let e = winner.entry(tier(&w, j)).or_default();
                e.0.add(m.play - m.truth, m.off);
                if let Some(&(grade, sd)) = m.reads.get(&j) {
                    e.1.add(grade - m.truth, sd);
                }
            }
            let told = w.people[i].cal.nil_role.map(|x| x.0);
            landed.insert(r.id, Landed { from: t, to: tier(&w, j), before: r.role, told });
        }
    }

    println!("\n== a man's season against what he is, by how far off it may be ==");
    for (off, e) in &public {
        println!("may be off {:.1}: {e}", *off as f64 / 2.0);
    }
    println!("\n== a staff's grade against what he is, on the morning of his decision ==");
    for ((t, looks), e) in &staffs {
        println!("{}, {looks} look(s): {e}", TIERS[*t]);
    }
    println!("\n== the men who landed: their season's read, and the grade of the staff that got them ==");
    for (t, e) in &winner {
        println!("to {}: {}; {}", TIERS[*t], e.0, e.1);
    }
    println!("\n== who watched him and who is after him, on his first decision day ==");
    for (t, (n, looks, none)) in &watchers {
        let a = after.get(t).copied().unwrap_or_default();
        println!(
            "from {}: {n} men, {:.1} staffs watched each, {none} watched by none; of {}, {:.1} after each, {} with none",
            TIERS[*t],
            *looks as f64 / *n as f64,
            a.0,
            a.1 as f64 / a.0.max(1) as f64,
            a.2
        );
    }
    println!(
        "\n== how many men a staff watched, and ten times the one in ten of those it was after (lowest, a tenth, middle, nine tenths, most) =="
    );
    for (what, times, sets) in [("watched", 1, &tapes), ("after", 10, &courted)] {
        let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (j, t) in sets.iter().enumerate().filter(|x| !x.1.is_empty()) {
            by.entry(tier(&w, j)).or_default().push(times * t.len());
        }
        for (t, v) in &mut by {
            v.sort_unstable();
            let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
            println!(
                "{}, {what}: {} staffs; {}, {}, {}, {}, {}",
                TIERS[*t],
                v.len(),
                at(0.0),
                at(0.1),
                at(0.5),
                at(0.9),
                at(1.0)
            );
        }
    }
    println!("\n== where they went (Power 4, rest of FBS, FCS, below, junior college, none or back) ==");
    for (t, x) in &ends {
        println!("from {}: {x:?}", TIERS[*t]);
    }
    // The place each has now on his new school's chart, against the one he
    // was told he would have and the one he had.
    let chart: HashMap<u32, PlayingTime> =
        afm_engine::debug::college_chart(&w).into_iter().map(|(i, r)| (w.people[i].player.id, r)).collect();
    let on: HashMap<u32, usize> =
        w.people.iter().enumerate().filter(|(_, p)| p.stage == Stage::College).map(|(i, p)| (p.player.id, i)).collect();
    println!("\n== the place he has now, against the one he was told and the one he had ==");
    let mut rows: BTreeMap<(usize, usize), [usize; 8]> = BTreeMap::new();
    for (id, l) in &landed {
        if !on.contains_key(id) {
            continue;
        }
        let now = rank(chart.get(id).copied());
        let x = rows.entry((l.from, l.to)).or_default();
        x[0] += 1;
        if l.told == Some(PlayingTime::Starter) {
            x[1] += 1;
            x[2] += (now == 0) as usize;
            x[3] += (now >= 2) as usize;
        }
        let had = rank(l.before);
        x[4] += (now < had) as usize;
        x[5] += (now > had) as usize;
        x[6] += (now == 0) as usize;
        x[7] += (now >= 3) as usize;
    }
    for ((from, to), x) in &rows {
        let of = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
        println!(
            "{} to {}: {} men; told he'd start {}, {:.0}% of them do, {:.0}% are backups or less; a bigger role than before {:.0}%, a smaller one {:.0}%; starters now {:.0}%, off the chart {:.0}%",
            TIERS[*from],
            TIERS[*to],
            x[0],
            x[1],
            of(x[2], x[1]),
            of(x[3], x[1]),
            of(x[4], x[0]),
            of(x[5], x[0]),
            of(x[6], x[0]),
            of(x[7], x[0])
        );
    }
    println!("\n== the days with men in the portal ==");
    for (d, s, n) in times.iter().take(40) {
        println!("{d}: {s:.2} s, {n} in the portal");
    }
    let all: f64 = times.iter().map(|x| x.1).sum();
    println!("{} days in {all:.0} s", times.len());
    if let Some(out) = args.get(3) {
        afm_engine::save::write_world(&w, Path::new(out), "local", "", None).expect("write the world");
    }
}
