//! Coach life lane CL7's world measure (`docs/design/coach-life.md`, CL7):
//! how many fewer AI coaches move to another state once their families pull
//! on the move. Builds a world with games on the stand-in and writes, to the
//! folder `out`:
//! - `offers.csv`: every offer an AI coach in a job weighed and every man
//!   deciding whether to follow a new head coach, with what his family weighs
//!   on it whether the switch applied it or not, his chance of yes with and
//!   without it, his roll and his answer (the engine writes it,
//!   `coach_life::note_offer`);
//! - `moves.csv`: every change of job in the coaches' records (stints and
//!   the job held), with both states, why the old job ended and his family
//!   that season;
//! - `years.csv`: each season a coach held a job through the carousel, with
//!   his family then and whether he left for a job in another state.
//!
//! Run it twice on one seed: `AFM_FAMILY_PULL=off` is the world before (no
//! family pull), the default the world after. `tools/coach_life/family_moves.py`
//! reads the two folders against real.
//! Usage: family_check [scale] [history_years] [seed] [out]
//! (defaults 0.05, 10, 529, `family-on` or `family-off`).

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::data::Division;
use afm_engine::world::folk::coach_life::{family_state, household};
use afm_engine::world::{World, WorldOptions};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let scale: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(0.05);
    let years: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    let seed: u32 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(529);
    let arm = std::env::var("AFM_FAMILY_PULL").unwrap_or_else(|_| "on".into());
    let out = PathBuf::from(a.get(4).cloned().unwrap_or_else(|| format!("family-{arm}")));
    std::fs::create_dir_all(&out).expect("make the folder");
    // SAFETY: set before any other thread starts; the engine reads it once.
    unsafe { std::env::set_var("AFM_OFFER_LOG", out.join("offers.csv")) };
    let t = Instant::now();
    let opts = WorldOptions {
        seed,
        scale,
        history_years: years,
        engine_from: Some(2100),
        hs_engine_years: Some(0),
        ..Default::default()
    };
    let w = World::new_logged(opts, None, |w, _| {
        eprintln!("season {} done, {:.0} s", w.year - 1, t.elapsed().as_secs_f64());
        true
    })
    .expect("never stopped");
    println!(
        "world: scale {scale}, {years} years of history, seed {seed}, family pull {arm}, built in {:.0} s",
        t.elapsed().as_secs_f64()
    );
    let first = w.year - years as i32;
    std::fs::write(out.join("moves.csv"), moves(&w)).expect("write moves");
    std::fs::write(out.join("years.csv"), seasons(&w, first)).expect("write years");
    println!("wrote {}", out.display());
}

fn level(w: &World, e: Employer) -> &'static str {
    match e {
        Employer::College(p) => match w.programs[p].division {
            Division::FBS => "FBS",
            Division::FCS => "FCS",
            Division::D2 => "D2",
            Division::D3 => "D3",
            Division::NAIA => "NAIA",
            Division::JUCO => "JUCO",
        },
        Employer::Nfl(_) => "NFL",
        Employer::HighSchool(_) => "HS",
        Employer::Other(_) => "Other",
    }
}

fn role(r: Role) -> &'static str {
    match r {
        Role::HeadCoach => "HC",
        Role::OffensiveCoordinator => "OC",
        Role::DefensiveCoordinator => "DC",
        Role::PositionCoach(_) => "PC",
    }
}

fn state(w: &World, e: Employer, year: i32) -> &str {
    family_state(w, e, year).map_or("", |s| &w.states[s].code)
}

/// One coach's jobs in order: employer, role, first season, last season
/// (none for the job he holds) and why it ended.
fn jobs(w: &World, c: usize) -> Vec<(Employer, Role, i32, Option<i32>, String)> {
    let co = &w.coaches[c];
    let mut v: Vec<_> =
        co.history.iter().map(|s| (s.employer, s.role, s.from, Some(s.to), s.ended.to_string())).collect();
    if let Some(j) = co.job {
        v.push((j.employer, j.role, j.since, None, String::new()));
    }
    v
}

/// His family in `year`: the oldest child at home's age (none without
/// one), married, how many children.
fn family(w: &World, c: usize, year: i32) -> (Option<i32>, bool, usize) {
    let h = household(w, c);
    let oldest = h.kids.iter().filter(|&&b| h.at_home(b, year)).map(|&b| year - b).max();
    (oldest, h.married, h.kids.len())
}

/// Every change of job in the record: `moved` is 1 when the employers
/// differ (0 for a new role with the same employer).
fn moves(w: &World) -> String {
    let mut s = String::from(
        "coach,season,age,from_level,from_role,from_state,to_level,to_role,to_state,ended,gap,moved,oldest_kid,married,kids\n",
    );
    for c in 0..w.coaches.len() {
        let js = jobs(w, c);
        for k in 1..js.len() {
            let (a, b) = (&js[k - 1], &js[k]);
            let season = b.2;
            let age = w.coaches[c].age as i32 - (w.year - season);
            let (oldest, married, kids) = family(w, c, season);
            let _ = writeln!(
                s,
                "{c},{season},{age},{},{},{},{},{},{},{},{},{},{},{},{kids}",
                level(w, a.0),
                role(a.1),
                state(w, a.0, season),
                level(w, b.0),
                role(b.1),
                state(w, b.0, season),
                a.4.replace(',', ";"),
                a.3.map_or(0, |t| season - t),
                u8::from(a.0 != b.0),
                oldest.unwrap_or(-1),
                u8::from(married),
            );
        }
    }
    s
}

/// Each season from `first` a coach held a job through the carousel that
/// follows it: where, his family then, and what the carousel did with him
/// (`left`: 1 to a job in another state, 2 to one in the same state, 3 to
/// another league; `fired` when the job ended any other way).
fn seasons(w: &World, first: i32) -> String {
    let mut s = String::from("coach,season,age,level,role,state,oldest_kid,married,left,ended\n");
    for c in 0..w.coaches.len() {
        let js = jobs(w, c);
        for (k, j) in js.iter().enumerate() {
            let last = j.3.unwrap_or(w.year - 1).min(w.year - 1);
            for season in (j.2 + 1).max(first)..=last {
                let ends_here = j.3 == Some(season);
                let next = js.get(k + 1).filter(|n| ends_here && n.2 == season);
                let left = match next {
                    Some(n) if j.4 == "left for another job" && n.0 != j.0 => {
                        match (family_state(w, j.0, season), family_state(w, n.0, season)) {
                            (_, None) => 3,
                            (x, y) if x != y => 1,
                            _ => 2,
                        }
                    }
                    _ => 0,
                };
                let ended = if ends_here { j.4.replace(',', ";") } else { String::new() };
                let age = w.coaches[c].age as i32 - (w.year - season);
                let (oldest, married, _) = family(w, c, season);
                let _ = writeln!(
                    s,
                    "{c},{season},{age},{},{},{},{},{},{left},{ended}",
                    level(w, j.0),
                    role(j.1),
                    state(w, j.0, season),
                    oldest.unwrap_or(-1),
                    u8::from(married),
                );
            }
        }
    }
    s
}
