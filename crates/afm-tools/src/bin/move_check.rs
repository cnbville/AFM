//! How far coaches move for a job (local high school hires, 2026-12-24),
//! read from the coaches' own stints in a world file: who takes high school
//! head jobs and coordinators' seats, and small colleges' jobs, how far his
//! last job was, how often a head coach hires a man of his own tree, and how
//! settled coaches' households are.
//! Usage: move_check <world file> [first year] [last year] [days] [out]
//! With `days` it plays the world on first (stand-in games), and with `out`
//! writes it. `data/real-world/hs_coach_moves.json` has real head coach
//! hires to set beside it.

use afm_engine::same::Same;
use std::collections::BTreeMap;
use std::path::Path;

use afm_engine::world::World;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::data::Division;
use afm_engine::world::folk::coach_life::household;
use afm_engine::world::staff::moves;

/// One hire: the job he took, the one he had before (none for a new man),
/// and whether he left it for this one.
struct Hire {
    coach: usize,
    to: (Employer, Role),
    from: Option<(Employer, Role)>,
    sitting: bool,
    year: i32,
}

fn hires(w: &World) -> Vec<Hire> {
    let mut v = Vec::new();
    for (c, co) in w.coaches.iter().enumerate() {
        let mut jobs: Vec<(Employer, Role, i32, bool)> =
            co.history.iter().map(|s| (s.employer, s.role, s.from, s.ended == "left for another job")).collect();
        jobs.extend(co.job.map(|j| (j.employer, j.role, j.since, false)));
        for (i, &(e, r, y, _)) in jobs.iter().enumerate() {
            let last = i.checked_sub(1).map(|k| jobs[k]);
            v.push(Hire {
                coach: c,
                to: (e, r),
                from: last.map(|x| (x.0, x.1)),
                sitting: last.is_some_and(|x| x.3),
                year: y,
            });
        }
    }
    v
}

fn pct(n: usize, of: usize) -> f64 {
    100.0 * n as f64 / of.max(1) as f64
}

/// A row on how far the outside hires among `list` came.
fn row(w: &World, name: &str, list: &[&Hire]) {
    let mut miles: Vec<f64> = Vec::new();
    let mut other_state = 0;
    for h in list {
        let Some((from, _)) = h.from.filter(|f| f.0 != h.to.0) else { continue };
        let (Some(a), Some(b)) = (moves::spot(w, from, h.year), moves::spot(w, h.to.0, h.year)) else { continue };
        miles.push(moves::miles(a, b));
        other_state += usize::from(a.state != b.state);
    }
    miles.sort_by(f64::same_cmp);
    let n = miles.len();
    let within = |lo: f64, hi: f64| pct(miles.iter().filter(|&&m| m > lo && m <= hi).count(), n);
    println!(
        "{name:<44}{n:>7}  to 25 {:>4.0}%  25-50 {:>4.0}%  50-75 {:>4.0}%  past 75 {:>4.0}%  median {:>4.0} mi  other state {:>3.0}%",
        within(-1.0, 25.0),
        within(25.0, 50.0),
        within(50.0, 75.0),
        within(75.0, 1e9),
        miles.get(n / 2).copied().unwrap_or(0.0),
        pct(other_state, n),
    );
}

/// Why high school head jobs came open in the span, and where the men who
/// left for another job went.
fn openings(w: &World, y0: i32, y1: i32) {
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    for co in &w.coaches {
        for (i, s) in co.history.iter().enumerate() {
            if !matches!(s.employer, Employer::HighSchool(_)) || s.role != Role::HeadCoach || !(y0..=y1).contains(&s.to)
            {
                continue;
            }
            let next = co.history.get(i + 1).map(|n| (n.employer, n.role)).or(co.job.map(|j| (j.employer, j.role)));
            let to = match next {
                Some((Employer::HighSchool(_), Role::HeadCoach)) => "a high school head job",
                Some((Employer::HighSchool(_), _)) => "a high school staff",
                Some(_) => "college or pro",
                None => "nothing yet",
            };
            let key =
                if s.ended == "left for another job" { format!("{}: {to}", s.ended) } else { s.ended.to_string() };
            *why.entry(key).or_default() += 1;
        }
    }
    let schools = (y1 - y0 + 1) as usize * w.high_schools.len();
    let all: Vec<String> = why.iter().map(|(k, n)| format!("{k} {n} ({:.1}%)", pct(*n, schools))).collect();
    println!("  why they came open: {}", all.join(", "));
}

/// Who took the jobs, by how the man before left (`staff::carry_on`: after a
/// man who went on his own a school carries on with its staff), and who the
/// men who left on their own were (`staff::teachers`).
fn after(w: &World, y0: i32, y1: i32) {
    use afm_engine::world::staff::teachers;
    let mut took: BTreeMap<&str, [usize; 4]> = BTreeMap::new();
    let mut ages: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    let mut last: BTreeMap<(usize, i32), &str> = BTreeMap::new();
    for co in &w.coaches {
        for s in co.history.iter().filter(|s| s.role == Role::HeadCoach && (y0..=y1).contains(&s.to)) {
            let Employer::HighSchool(h) = s.employer else { continue };
            let how = match s.ended {
                x if x.starts_with("fired") || x.contains("interim") => "let go",
                x if x.starts_with("retired") => "retired",
                teachers::ADMINISTRATION => "to administration",
                x if x.starts_with("stepped away") => "stepped down",
                _ => "another job",
            };
            last.insert((h, s.to), how);
            ages.entry(how).or_default().push(co.age.saturating_sub((w.year - s.to) as u32));
        }
    }
    for co in &w.coaches {
        let Some(j) = co.job.filter(|j| j.role == Role::HeadCoach && (y0..=y1).contains(&j.since)) else { continue };
        let Employer::HighSchool(h) = j.employer else { continue };
        let Some(how) = last.get(&(h, j.since)) else { continue };
        let was = co.history.last();
        let k = match was {
            Some(s) if s.employer == j.employer => 0,
            Some(s) if s.role == Role::HeadCoach => 1,
            Some(_) => 2,
            None => 3,
        };
        took.entry(how).or_default()[k] += 1;
    }
    for (how, n) in &took {
        let of = n.iter().sum();
        let a = ages.get_mut(how).unwrap();
        a.sort_unstable();
        println!(
            "  after a man {how} ({of}, ages {} / {} / {}): own staff {:.0}%, a head coach elsewhere {:.0}%, another coach {:.0}%, new men {:.0}%",
            a[a.len() / 10],
            a[a.len() / 2],
            a[a.len() * 9 / 10],
            pct(n[0], of),
            pct(n[1], of),
            pct(n[2], of),
            pct(n[3], of)
        );
    }
    // What this winter would do to the men in the chair today.
    let mut sum = [0.0; 3];
    let (mut stress, mut n) = (Vec::new(), 0);
    for (h, s) in w.high_schools.iter().enumerate() {
        let Some((c, j)) = s.coach.and_then(|c| w.coaches[c].job.map(|j| (c, j))) else { continue };
        let k = teachers::chances(w, c, h, j);
        (0..3).for_each(|i| sum[i] += k[i]);
        stress.push(w.coaches[c].strain.carried());
        n += 1;
    }
    stress.sort_by(f32::same_cmp);
    let at = |q: f64| stress[((n as f64 - 1.0) * q) as usize];
    println!(
        "  the next winter's chances, a head coach: pension {:.2}%, administration {:.2}%, stepping down {:.2}%; stress carried {:.2} / {:.2} / {:.2} (10th, 50th, 90th)",
        100.0 * sum[0] / n as f64,
        100.0 * sum[1] / n as f64,
        100.0 * sum[2] / n as f64,
        at(0.1),
        at(0.5),
        at(0.9)
    );
}

/// Whether coach `c` worked under `m` before `year`: both at one place at
/// one time.
fn worked_for(w: &World, c: usize, m: usize, year: i32) -> bool {
    let now = w.coaches[m].job.map(|j| (j.employer, j.since, i32::MAX));
    let his: Vec<(Employer, i32, i32)> =
        w.coaches[m].history.iter().map(|s| (s.employer, s.from, s.to)).chain(now).collect();
    w.coaches[c]
        .history
        .iter()
        .filter(|s| s.from < year)
        .any(|s| his.iter().any(|h| h.0 == s.employer && h.1 < s.to && s.from < h.2))
}

fn report(w: &World, y0: i32, y1: i32) {
    let all = hires(w);
    let span: Vec<&Hire> = all.iter().filter(|h| (y0..=y1).contains(&h.year)).collect();
    println!("\nHires {y0}-{y1}, world standing {:?}", w.today);
    let hs = |h: &&&Hire| matches!(h.to.0, Employer::HighSchool(_));
    let heads: Vec<&Hire> = span.iter().filter(hs).filter(|h| h.to.1 == Role::HeadCoach).copied().collect();
    let n = heads.len();
    let own = heads.iter().filter(|h| h.from.is_some_and(|f| f.0 == h.to.0)).count();
    let was = |r: fn(Role) -> bool, sitting: bool| {
        heads.iter().filter(|h| h.sitting == sitting && h.from.is_some_and(|f| f.0 != h.to.0 && r(f.1))).count()
    };
    println!(
        "high school head jobs filled: {n} ({:.0} a year, {:.1}% of schools); own staff {:.0}%, sitting head coaches {:.0}%, sitting assistants {:.0}%, out of work {:.0}%, new men {:.0}%",
        n as f64 / (y1 - y0 + 1) as f64,
        pct(n, (y1 - y0 + 1) as usize * w.high_schools.len()),
        pct(own, n),
        pct(was(|r| r == Role::HeadCoach, true), n),
        pct(was(|r| r != Role::HeadCoach, true), n),
        pct(was(|_| true, false), n),
        pct(heads.iter().filter(|h| h.from.is_none()).count(), n),
    );
    openings(w, y0, y1);
    after(w, y0, y1);
    row(w, "HS head coaches from another job", &heads);
    let from_head: Vec<&Hire> =
        heads.iter().filter(|h| h.sitting && h.from.is_some_and(|f| f.1 == Role::HeadCoach)).copied().collect();
    row(w, "  who were sitting head coaches", &from_head);
    for code in ["TX", "GA", "OH", "CA"] {
        let Some(st) = w.states.iter().position(|s| *s.code == *code) else { continue };
        let here: Vec<&Hire> = heads
            .iter()
            .filter(|h| matches!(h.to.0, Employer::HighSchool(s) if w.high_schools[s].state == st))
            .copied()
            .collect();
        row(w, &format!("  {code}"), &here);
    }
    let coords: Vec<&Hire> = span.iter().filter(hs).filter(|h| h.to.1 != Role::HeadCoach).copied().collect();
    let new = coords.iter().filter(|h| h.from.is_none()).count();
    println!("high school coordinators hired: {} ({:.0}% new men)", coords.len(), pct(new, coords.len()));
    row(w, "HS coordinators from another job", &coords);
    for (name, divs) in [
        ("FBS staffs", &[Division::FBS][..]),
        ("FCS staffs", &[Division::FCS][..]),
        ("Division II staffs", &[Division::D2][..]),
        ("Division III and NAIA staffs", &[Division::D3, Division::NAIA][..]),
        ("junior college staffs", &[Division::JUCO][..]),
    ] {
        let here: Vec<&Hire> = span
            .iter()
            .filter(|h| matches!(h.to.0, Employer::College(p) if divs.contains(&w.programs[p].division)))
            .copied()
            .collect();
        row(w, name, &here);
    }
    // This year's coordinators who had learned under a head coach before:
    // his own man again? The mentor is the first head coach he worked for.
    let (mut again, mut his, mut known) = (0, 0, 0);
    for h in coords.iter().filter(|h| h.year == y1 && w.coaches[h.coach].job.is_some_and(|j| j.since == y1)) {
        let Employer::HighSchool(s) = h.to.0 else { continue };
        let Some(m) = w.coaches[h.coach].mentor.filter(|&m| worked_for(w, h.coach, m, h.year)) else { continue };
        again += 1;
        known += usize::from(w.coaches[m].job.is_some_and(|j| j.role == Role::HeadCoach));
        his += usize::from(w.high_schools[s].coach == Some(m));
    }
    println!(
        "coordinators hired in {y1} who had worked for their mentor before: {again}; {known} of the mentors are head coaches today, {his} men work for him again"
    );
    // The households.
    let (mut mood, mut moved, mut k) = (0.0, 0, 0);
    for c in 0..w.coaches.len() {
        if w.coaches[c].job.is_some_and(|j| matches!(j.employer, Employer::HighSchool(_) | Employer::College(_))) {
            let h = household(w, c);
            mood += h.mood as f64;
            moved += h.moves;
            k += 1;
        }
    }
    println!(
        "households: mean mood {:.3}, {:.2} moves a man, {k} men",
        mood / k.max(1) as f64,
        moved as f64 / k.max(1) as f64
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    let year = |i: usize, or: i32| a.get(i).and_then(|x| x.parse().ok()).unwrap_or(or);
    if let Some(days) = a.get(4).and_then(|x| x.parse::<u32>().ok()) {
        w.options.engine_from = Some(2100);
        // A season already open in the file set its games when it opened.
        afm_engine::debug::hs_stand_in(&mut w);
        let t = std::time::Instant::now();
        for _ in 0..days {
            w.advance_day();
        }
        eprintln!("played {days} days in {:.0} s, to {:?}", t.elapsed().as_secs_f64(), w.today);
        if let Some(out) = a.get(5) {
            afm_engine::save::write_world(&w, Path::new(out), "move_check", "move_check", None)
                .expect("write the world");
        }
    }
    let last = year(3, w.year);
    report(&w, year(2, last - 9), last);
}
