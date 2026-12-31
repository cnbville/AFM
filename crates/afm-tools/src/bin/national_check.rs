//! How far kids go and who finds the raw kids: the world measure of
//! national recruiting's NR15 and the developer's loop's DL6
//! (`docs/design/national-recruiting.md`, NR15; `docs/design/developer-loop.md`,
//! DL6). A stand-in world as `star_mix build` makes it, then its rows as
//! CSV for `tools/national/read.py`, which sets them against real
//! (`data/real-world/national_reach.json`, `data/real-world/scripts/national_reach.py`).
//!
//! Usage:
//!   national_check build <seed> <history years> <scale> <dir> [minutes] [years on]
//!   national_check resume <dir> [minutes] [years on]
//!   national_check read <dir> [years on]
//!
//! `build` plays the history on the stand-in (engine from 2100, no high
//! school games on the engine) to the morning after the last history Super
//! Bowl, when the start year's class has just signed, writes
//! `<dir>/world.afmworld` and reads it (below). Past `minutes` (default 330)
//! it stops at a season's end, writes `<dir>/half.afmworld` and exits 3, and
//! `resume` carries on from there. `read` loads `<dir>/world.afmworld` and
//! writes in `<dir>`:
//! - `programs_<year>.csv`: every program, its place, level, prestige by
//!   year and its staff's eyes (`Coach::evaluation`) and recruiting by
//!   position group, as its class signs;
//! - `signees.csv`: every player of the last eight classes who signed or
//!   enrolled anywhere: his home, his high school's town, stars, the
//!   services' projection, his true ceiling (debug) and where he went first;
//! - `class_<year>.csv`: the class that just signed: every senior who signed,
//!   holds 2 or more stars or has a ceiling near an FBS signee's, with his
//!   offers (the early ones dated), each program's first dated contact and
//!   his signing; then it plays `years on` years (default 1) and writes the
//!   next class and its programs the same way;
//! - `alumni.csv`: every player who left the world for the draft, picked or
//!   not, with his stars, home, colleges, pick and the staff that had him
//!   first.
//!
//! Only reads: the world plays as the game's would.

use afm_engine::same::Same;
use afm_engine::world::coach::Group;
use afm_engine::world::data::Division;
use afm_engine::world::{Person, Stage, World, WorldOptions, geo};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn arg<T: std::str::FromStr>(a: &[String], i: usize, or: T) -> T {
    a.get(i).and_then(|s| s.parse().ok()).unwrap_or(or)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("build") => {
            let opts = WorldOptions {
                seed: arg(&a, 2, 411u32),
                history_years: arg(&a, 3, 20u32),
                scale: arg(&a, 4, 1.0f64),
                engine_from: Some(2100),
                hs_engine_years: Some(0),
                ..WorldOptions::default()
            };
            let dir = PathBuf::from(a.get(5).map(String::as_str).unwrap_or("national"));
            std::fs::create_dir_all(&dir).expect("make the folder");
            println!("seed {}, {} years of history, scale {}", opts.seed, opts.history_years, opts.scale);
            let mut w = World::begin_recorded(opts, None, None);
            history(&mut w, &dir, arg(&a, 6, 330.0f64));
            read(&mut w, &dir, arg(&a, 7, 1u32));
        }
        Some("resume") => {
            let dir = PathBuf::from(&a[2]);
            let mut w = afm_engine::save::read_world(&dir.join("half.afmworld")).expect("read the half-built world");
            history(&mut w, &dir, arg(&a, 3, 330.0f64));
            read(&mut w, &dir, arg(&a, 4, 1u32));
        }
        Some("read") => {
            let dir = PathBuf::from(&a[2]);
            let mut w = afm_engine::save::open_world(&dir.join("world.afmworld")).expect("read the world");
            read(&mut w, &dir, arg(&a, 3, 1u32));
        }
        _ => {
            eprintln!("usage: national_check build <seed> <years> <scale> <dir> [minutes] [years on]");
            eprintln!("       national_check resume <dir> [minutes] [years on]");
            eprintln!("       national_check read <dir> [years on]");
            std::process::exit(2);
        }
    }
}

/// Plays the history's seasons left; past `minutes` it writes the half-built
/// world and exits 3 for `resume`.
fn history(w: &mut World, dir: &Path, minutes: f64) {
    let t0 = Instant::now();
    let done = w.play_history(|w, secs| {
        println!(
            "season {} in {:.0} s ({:.0} min so far), {} people",
            w.year - 1,
            secs,
            t0.elapsed().as_secs_f64() / 60.0,
            w.people.len()
        );
        t0.elapsed().as_secs_f64() < minutes * 60.0
    });
    if !done {
        let path = dir.join("half.afmworld");
        afm_engine::save::write_world(w, &path, "national_check", "half", None).expect("write the half-built world");
        println!(
            "stopped at {} after {:.0} min: resume from {}",
            w.today,
            t0.elapsed().as_secs_f64() / 60.0,
            path.display()
        );
        std::process::exit(3);
    }
    let t = Instant::now();
    afm_engine::save::write_world(w, &dir.join("world.afmworld"), "national_check", "world", None)
        .expect("write the world");
    println!("history done on {} ({:.0} s to write)", w.today, t.elapsed().as_secs_f64());
}

fn read(w: &mut World, dir: &Path, on: u32) {
    // Each class's last star rating as the services gave it, with the
    // stars its score alone gives, for the classes played on (the trace
    // "FBS classes lean on 2-stars").
    afm_engine::debug::keep_star_ratings(true);
    let t = Instant::now();
    let year = w.year;
    put(dir, &format!("programs_{year}.csv"), &programs(w));
    put(dir, "signees.csv", &signees(w, year - 7, year));
    put(dir, "alumni.csv", &alumni(w));
    put(dir, &format!("class_{year}.csv"), &class(w, year));
    println!("rows for {year} in {:.0} s", t.elapsed().as_secs_f64());
    for _ in 0..on {
        let t = Instant::now();
        w.advance_year();
        let year = w.year;
        println!("played on to {} in {:.0} s", w.today, t.elapsed().as_secs_f64());
        put(dir, &format!("programs_{year}.csv"), &programs(w));
        put(dir, &format!("class_{year}.csv"), &class(w, year));
        if let Some(r) = stars(year) {
            put(dir, &format!("stars_{year}.csv"), &r);
        }
    }
}

/// The class's last star rating (`debug::star_rating`): the services' order
/// down to the 20,000th and every kid owed a speed floor, with the score,
/// its offer sheet part, his floor, the stars he got and the stars the score
/// alone gives.
fn stars(year: i32) -> Option<String> {
    let (class, day, quotas, rows) = afm_engine::debug::star_rating(year)?;
    println!("  class {class}: last rating on day {day}, quotas {quotas:?}");
    let mut s = String::from("class,id,day,rank,score,sheet,film,projection,visibility,floor,stars,plain\n");
    for r in &rows {
        let _ = writeln!(
            s,
            "{class},{},{day},{},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{}",
            r.id, r.rank, r.score, r.sheet, r.film, r.projection, r.visibility, r.floor, r.stars, r.plain
        );
    }
    Some(s)
}

fn put(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).expect("write a table");
    println!("  {name}: {} rows", text.lines().count().saturating_sub(1));
}

fn code(w: &World, state: usize) -> &str {
    w.states.get(state).map_or("?", |s| s.code.as_str())
}

fn div(d: Division) -> &'static str {
    match d {
        Division::FBS => "FBS",
        Division::FCS => "FCS",
        Division::D2 => "D2",
        Division::NAIA => "NAIA",
        Division::D3 => "D3",
        Division::JUCO => "JUCO",
    }
}

/// A high school's town: (state code, latitude, longitude).
fn town(w: &World, hs: usize) -> (String, f64, f64) {
    match w.high_schools.get(hs) {
        Some(h) => {
            let (lat, lon) = geo::place(h.state, &h.town);
            (code(w, h.state).to_string(), lat, lon)
        }
        None => ("?".into(), f64::NAN, f64::NAN),
    }
}

/// The eye on a man at this group: 0.6 × the position coach's + 0.4 × the
/// head coach's, as a staff's board reads it (`recruiting.rs`, the noise).
fn eyes(w: &World, prog: usize) -> ([f64; 8], f64) {
    let p = &w.programs[prog];
    let ev = |c: Option<usize>| c.and_then(|c| w.coaches.get(c)).map(|c| c.evaluation());
    let hc = ev(p.head_coach);
    let mut g = [f64::NAN; 8];
    for (k, x) in g.iter_mut().enumerate() {
        let pc = ev(p.position_coaches[k]).or(hc);
        if let (Some(pc), Some(hc)) = (pc, hc.or(pc)) {
            *x = 0.6 * pc + 0.4 * hc;
        }
    }
    (g, hc.unwrap_or(f64::NAN))
}

fn programs(w: &World) -> String {
    let mut s = String::from(
        "id,name,division,conference,power,state,city,lat,lon,prestige,prestige_years,hc_eye,hc_recruiting,eye_qb,eye_rb,eye_rec,eye_ol,eye_dl,eye_lb,eye_db,eye_sp,rec_qb,rec_rb,rec_rec,rec_ol,rec_dl,rec_lb,rec_db,rec_sp\n",
    );
    for p in &w.programs {
        let (lat, lon) = geo::campus(p.state, &p.city);
        let years: Vec<String> =
            p.prestige_history.iter().filter(|x| x.0 >= w.year - 12).map(|x| format!("{}:{:.4}", x.0, x.1)).collect();
        let (g, hc) = eyes(w, p.id);
        let rec = |c: Option<usize>| {
            c.and_then(|c| w.coaches.get(c)).map_or(f64::NAN, |c| afm_engine::debug::coach_ability(c).recruiting())
        };
        let _ = write!(
            s,
            "{},\"{}\",{},\"{}\",{},{},\"{}\",{:.4},{:.4},{:.4},{},{:.2},{:.2}",
            p.id,
            p.real_name.replace('"', "'"),
            div(p.division),
            p.conference,
            p.power_conference(w.year - 1) as u8,
            code(w, p.state),
            p.city,
            lat,
            lon,
            p.prestige,
            years.join(";"),
            hc,
            rec(p.head_coach)
        );
        for x in g {
            let _ = write!(s, ",{x:.2}");
        }
        for &c in &p.position_coaches {
            let _ = write!(s, ",{:.2}", rec(c));
        }
        s.push('\n');
    }
    s
}

/// The program he signed with first and whether it was a walk-on place.
fn first(p: &Person) -> Option<(usize, bool)> {
    p.cal.signed.map(|x| (x.program, x.walk_on)).or_else(|| p.path.first().map(|&j| (j, p.walk_on)))
}

fn stage(s: Stage) -> &'static str {
    match s {
        Stage::HighSchool => "hs",
        Stage::PrepSchool => "prep",
        Stage::College => "college",
        _ => "other",
    }
}

fn path(p: &[usize]) -> String {
    p.iter().map(|j| j.to_string()).collect::<Vec<_>>().join(";")
}

fn signees(w: &World, from: i32, to: i32) -> String {
    let mut s = String::from(
        "class,id,stars,camp_stars,pos,group,home,hs_state,lat,lon,private,hs_prestige,potential,projection,overall,visibility,stay_home,first,walk_on,juco,stage,college,transfers,path,footprint\n",
    );
    for p in &w.people {
        if p.class_of < from || p.class_of > to {
            continue;
        }
        let Some((j, walk_on)) = first(p) else { continue };
        if !matches!(w.programs[j].division, Division::FBS | Division::FCS) {
            continue;
        }
        let (st, lat, lon) = town(w, p.hs);
        let h = w.high_schools.get(p.hs);
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{},{:.4},{:.4},{},{:.3},{:.2},{:.2},{:.2},{:.3},{:.3},{},{},{},{},{},{},{},{:.3}",
            p.class_of,
            p.player.id,
            p.stars,
            p.camp_stars,
            p.player.position,
            Group::of(p.player.position) as u8,
            code(w, p.home_state),
            st,
            lat,
            lon,
            h.is_some_and(|h| h.private) as u8,
            h.map_or(f64::NAN, |h| h.prestige),
            afm_engine::debug::person_potential(p),
            p.cal.service_read.get().unwrap_or(f64::NAN),
            p.player.overall(),
            afm_engine::debug::person_hidden(p).0,
            p.stay_home,
            j,
            walk_on as u8,
            p.juco as u8,
            stage(p.stage),
            p.college.map_or(-1, |c| c as i64),
            p.transfers,
            path(&p.path),
            w.programs[j].footprint[p.home_state.min(50)]
        );
    }
    s
}

/// The class that just signed: who signed, who is rated, who has the
/// ceiling of an FBS signee, with every offer and contact.
fn class(w: &World, year: i32) -> String {
    let fbs = |j: usize| w.programs[j].division == Division::FBS;
    let mut ceil: Vec<f64> = w
        .people
        .iter()
        .filter(|p| p.class_of == year && first(p).is_some_and(|(j, walk)| fbs(j) && !walk))
        .map(afm_engine::debug::person_potential)
        .collect();
    ceil.sort_by(f64::same_cmp);
    // Down to 3 points under the 10th percentile of the FBS scholarship
    // signees' ceilings: every raw kid a staff could have wanted.
    let bar = ceil.get(ceil.len() / 10).copied().unwrap_or(0.0) - 3.0;
    let mid = ceil.get(ceil.len() / 2).copied().unwrap_or(0.0);
    println!("  class {year}: {} FBS scholarship signees, ceiling bar {bar:.1}, median ceiling {mid:.1}", ceil.len());
    headline(w, year, mid);
    let mut s = String::from(
        "class,id,stars,camp_stars,pos,group,home,hs_state,lat,lon,private,hs_prestige,potential,projection,overall,visibility,stay_home,stage,signed,walk_on,early_enrollee,signed_day,committed_day,flipped,offers,early,contacts,path\n",
    );
    for p in &w.people {
        if p.class_of != year {
            continue;
        }
        let pot = afm_engine::debug::person_potential(p);
        let f = first(p);
        let division_one = f.is_some_and(|(j, _)| matches!(w.programs[j].division, Division::FBS | Division::FCS));
        if !division_one && p.stars < 2 && pot < bar {
            continue;
        }
        let (st, lat, lon) = town(w, p.hs);
        let h = w.high_schools.get(p.hs);
        let sg = p.cal.signed;
        let early: Vec<String> = p.cal.early_offers.iter().map(|(j, d)| format!("{j}@{}", d.0)).collect();
        let offers: Vec<String> = p.cal.offers.iter().map(|j| j.to_string()).collect();
        // Each program's first dated contact (a visit, a call, an evaluation).
        let mut seen: Vec<(usize, i32)> = Vec::new();
        for (j, d, _) in &p.cal.visits {
            match seen.iter_mut().find(|x| x.0 == *j) {
                Some(x) => x.1 = x.1.min(d.0),
                None => seen.push((*j, d.0)),
            }
        }
        seen.sort_by_key(|x| x.1);
        let contacts: Vec<String> = seen.iter().take(40).map(|(j, d)| format!("{j}@{d}")).collect();
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{},{:.4},{:.4},{},{:.3},{:.2},{:.2},{:.2},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{}",
            year,
            p.player.id,
            p.stars,
            p.camp_stars,
            p.player.position,
            Group::of(p.player.position) as u8,
            code(w, p.home_state),
            st,
            lat,
            lon,
            h.is_some_and(|h| h.private) as u8,
            h.map_or(f64::NAN, |h| h.prestige),
            pot,
            p.cal.service_read.get().unwrap_or(f64::NAN),
            p.player.overall(),
            afm_engine::debug::person_hidden(p).0,
            p.stay_home,
            stage(p.stage),
            f.map_or(-1, |x| x.0 as i64),
            f.is_some_and(|x| x.1) as u8,
            sg.is_some_and(|x| x.early_enrollee) as u8,
            sg.map_or(-1, |x| x.date.0),
            sg.and_then(|x| x.committed).or(p.cal.commit.map(|c| c.1)).map_or(-1, |d| d.0),
            sg.is_some_and(|x| x.flipped) as u8,
            offers.join(";"),
            early.join(";"),
            contacts.join(";"),
            path(&p.path)
        );
    }
    s
}

/// A first look in the log: the class's FBS scholarship signees from out of
/// state by prestige tier (the year before), and the raw kids (a ceiling
/// at the median FBS signee's or better with two stars or fewer).
fn headline(w: &World, year: i32, mid: f64) {
    let mut ranked: Vec<(f64, usize)> = w
        .programs
        .iter()
        .filter(|p| p.division == Division::FBS)
        .map(|p| (p.prestige_history.iter().find(|x| x.0 == year - 1).map_or(p.prestige, |x| x.1), p.id))
        .collect();
    ranked.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut tier = vec![usize::MAX; w.programs.len()];
    for (r, &(_, j)) in ranked.iter().enumerate() {
        tier[j] = match r {
            0..10 => 0,
            10..25 => 1,
            25..65 => 2,
            _ => 3,
        };
    }
    let mut acc = [[0usize; 2]; 4];
    let (mut raw, mut raw_fbs, mut raw_any) = (0usize, 0usize, 0usize);
    for p in w.people.iter().filter(|p| p.class_of == year) {
        let f = first(p);
        if let Some((j, false)) = f
            && tier[j] < 4
        {
            acc[tier[j]][0] += 1;
            acc[tier[j]][1] += (p.home_state != w.programs[j].state) as usize;
        }
        if p.stars <= 2 && !p.player.position.is_specialist() && afm_engine::debug::person_potential(p) >= mid {
            raw += 1;
            raw_any += f.is_some() as usize;
            raw_fbs += f.is_some_and(|(j, _)| w.programs[j].division == Division::FBS) as usize;
        }
    }
    for (t, name) in ["top 10", "11-25", "26-65", "66+"].iter().enumerate() {
        let [n, out] = acc[t];
        println!("    {name}: {n} scholarship signees, {:.0}% from out of state", 100.0 * out as f64 / n.max(1) as f64);
    }
    println!(
        "    raw kids (ceiling at the median FBS signee's or better, 2 stars or fewer): {raw}, {:.0}% signed at FBS, {:.0}% anywhere",
        100.0 * raw_fbs as f64 / raw.max(1) as f64,
        100.0 * raw_any as f64 / raw.max(1) as f64
    );
}

fn alumni(w: &World) -> String {
    let mut s = String::from(
        "class,year,stars,camp_stars,pos,group,home,hs_state,lat,lon,path,pick,overall,potential,visibility,juco,left,staff_year,staff_prog,hc_eye,pc_eye\n",
    );
    let ev = |c: Option<usize>| c.and_then(|c| w.coaches.get(c)).map_or(f64::NAN, |c| c.evaluation());
    for a in &w.alumni {
        let (st, lat, lon) = town(w, a.high_school);
        let staff = a.college_staff.first();
        let _ = writeln!(
            s,
            "{},{},{},{},{},{},{},{},{:.4},{:.4},{},{},{:.2},{:.2},{:.3},{},{},{},{},{:.2},{:.2}",
            a.class_of,
            a.year,
            a.stars,
            a.camp_stars,
            a.position,
            Group::of(a.position) as u8,
            code(w, a.home_state),
            st,
            lat,
            lon,
            path(&a.colleges),
            a.pick.map_or(-1, |k| k as i64),
            a.overall,
            afm_engine::debug::alumnus_potential(a),
            afm_engine::debug::alumnus_visibility(a),
            a.juco as u8,
            a.left_football as u8,
            staff.map_or(-1, |x| x.0),
            staff.map_or(-1, |x| x.1 as i64),
            ev(staff.and_then(|x| x.2)),
            ev(staff.and_then(|x| x.3))
        );
    }
    s
}
