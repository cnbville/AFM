//! College starters who change schools (Cain 2026-12-22: a good starter
//! goes for money or a bigger stage when his makeup inclines him so,
//! `world::elsewhere`), measured on a world against real.
//!
//! A world plays on, with its games on the stand-in, to August after its
//! next winter window (or the next two, `AFM_CYCLES=2`). Every FBS starter of that season is then found
//! again: still there, at another school (a step up, the same level or
//! down), or gone from college. The real rates it is read against are in the
//! project's private notes, not here.
//!
//! `starter_moves <world file | new [scale] [years] [seed]> [run|off|probe] [out.csv]`:
//! `run` as the game is, `off` without the pull (a before on the same
//! build), `probe` stops the day before the winter window and writes each
//! starter's best place elsewhere as he weighs it.
//! `AFM_QUICK=1` stops after the winter window, and `AFM_MOVES=file.csv`
//! writes a row for every starter who changed schools.

use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::path::Path;

use afm_engine::calendar::Date;
use afm_engine::player::{PlayingTime, Trait};
use afm_engine::world::data::Division;
use afm_engine::world::{Person, Stage, World, WorldOptions};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// A program's rank as a step: the power conferences, the rest of FBS,
/// FCS, below.
fn tier(w: &World, j: usize) -> usize {
    let p = &w.programs[j];
    match p.division {
        Division::FBS if p.power_four() => 0,
        Division::FBS => 1,
        Division::FCS => 2,
        _ => 3,
    }
}

const TIERS: [&str; 4] = ["Power 4", "the rest of FBS", "FCS", "below"];

/// A regular on the season's last days.
struct Man {
    id: u32,
    from: usize,
    tier: usize,
    starter: bool,
    last: bool,
    greed: f64,
    ambition: f64,
    loyalty: f64,
    perf: f64,
}

fn z(p: &Person, t: Trait) -> f64 {
    p.player.personality.traits.z(t)
}

fn regulars(w: &World) -> Vec<Man> {
    let moved: HashMap<u32, usize> = w
        .recruiting_log
        .portal
        .iter()
        .filter(|r| r.year == w.year && !r.returned && r.to_program.is_some())
        .map(|r| (r.id, r.from_program))
        .collect();
    w.people
        .iter()
        .filter(|p| p.stage == Stage::College)
        .filter(|p| matches!(p.last_role, Some(PlayingTime::Starter | PlayingTime::Rotation)))
        .filter_map(|p| {
            // A man who moved in a coaching-change window before the read
            // left the school he started for, not the one he is at.
            let from = moved.get(&p.player.id).copied().or(p.college)?;
            let t = tier(w, from);
            (t < 2).then(|| Man {
                id: p.player.id,
                from,
                tier: t,
                starter: p.last_role == Some(PlayingTime::Starter),
                last: afm_engine::world::eligibility::seasons_after(p, Division::FBS, w.year) == 0,
                greed: z(p, Trait::Greed),
                ambition: z(p, Trait::Ambition),
                loyalty: z(p, Trait::Loyalty),
                perf: p.last_performance.get().unwrap_or(0.0),
            })
        })
        .collect()
}

fn pct(n: usize, d: usize) -> f64 {
    100.0 * n as f64 / d.max(1) as f64
}

fn report(w: &World, men: &[Man], label: i32) {
    let at: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    // The entry's own reason, by player, from the cycle's records.
    let entered: HashMap<u32, Option<usize>> =
        w.recruiting_log.portal.iter().filter(|r| r.year == label).map(|r| (r.id, r.to_program)).collect();
    let now = |m: &Man| at.get(&m.id).map(|&i| &w.people[i]).filter(|p| p.stage == Stage::College);
    let moved = |m: &Man| now(m).and_then(|p| p.college).filter(|&j| j != m.from);
    println!("\n== FBS regulars of {label} a year later ==");
    for starter in [true, false] {
        for (t, level) in TIERS.iter().enumerate().take(2) {
            let v: Vec<&Man> = men.iter().filter(|m| m.tier == t && m.starter == starter).collect();
            let back = v.iter().filter(|m| !m.last).count();
            let go: Vec<(&&Man, usize)> = v.iter().filter_map(|m| moved(m).map(|j| (m, j))).collect();
            let tried = v.iter().filter(|m| entered.contains_key(&m.id)).count();
            let mut to = [0usize; 4];
            for x in &go {
                to[tier(w, x.1)] += 1;
            }
            println!(
                "{} at {}: {} men, {} with a season left; entered {} ({:.1}% of all, {:.1}% of those), at another school {} ({:.1}% of all): Power 4 {}, rest of FBS {}, FCS {}, below {}",
                if starter { "starters" } else { "rotation" },
                level,
                v.len(),
                back,
                tried,
                pct(tried, v.len()),
                pct(tried, back),
                go.len(),
                pct(go.len(), v.len()),
                to[0],
                to[1],
                to[2],
                to[3]
            );
        }
    }
    println!("\n== the starters by their head coach: still there, or gone by the summer ==");
    let changed = |j: usize| {
        let p = &w.programs[j];
        let old = p.seasons.iter().rev().find(|s| s.year == label).and_then(|s| s.coach);
        old.is_some() && old != p.head_coach
    };
    for (t, level) in TIERS.iter().enumerate().take(2) {
        for gone in [false, true] {
            let v: Vec<&Man> = men.iter().filter(|m| m.tier == t && m.starter && changed(m.from) == gone).collect();
            let back = v.iter().filter(|m| !m.last).count();
            let go: Vec<usize> = v.iter().filter_map(|m| moved(m)).collect();
            let schools: std::collections::BTreeSet<usize> = v.iter().map(|m| m.from).collect();
            println!(
                "{level}, coach {}: {} schools, {} starters, {back} with a season left, at another school {} ({:.1}% of all, {:.1}% of those), {:.0}% of them at the Power 4",
                if gone { "gone" } else { "still there" },
                schools.len(),
                v.len(),
                go.len(),
                pct(go.len(), v.len()),
                pct(go.len(), back),
                pct(go.iter().filter(|&&j| tier(w, j) == 0).count(), go.len())
            );
        }
    }
    println!("\n== why the starters entered, and how they fared ==");
    for (t, level) in TIERS.iter().enumerate().take(2) {
        let men: HashMap<u32, &Man> = men.iter().filter(|m| m.tier == t && m.starter).map(|m| (m.id, m)).collect();
        let mut by: BTreeMap<&str, [usize; 3]> = BTreeMap::new();
        for r in w.recruiting_log.portal.iter().filter(|r| r.year == label && men.contains_key(&r.id)) {
            let row = by.entry(r.why).or_default();
            row[if r.returned {
                1
            } else if r.to_program.is_some() {
                0
            } else {
                2
            }] += 1;
        }
        println!("{}: [landed, went back, no school] {by:?}", level);
    }
    if let Ok(path) = std::env::var("AFM_MOVES") {
        let mut f = std::fs::File::create(path).expect("the file");
        writeln!(f, "tier,pos,perf,overall,from,to_tier,to,why,role,paid,walk_on").unwrap();
        let by: HashMap<u32, &Man> = men.iter().filter(|m| m.starter).map(|m| (m.id, m)).collect();
        for r in w.recruiting_log.portal.iter().filter(|r| r.year == label) {
            let (Some(m), Some(j)) = (by.get(&r.id), r.to_program) else { continue };
            let p = &w.people[at[&r.id]];
            writeln!(
                f,
                "{},{},{:.1},{:.1},{},{},{},{},{:?},{:.0},{}",
                m.tier,
                p.player.position,
                m.perf,
                p.player.overall(),
                w.program_name(m.from),
                tier(w, j),
                w.program_name(j),
                r.why,
                p.cal.nil_role.map(|x| x.0),
                p.cal.nil_deal.map_or(0.0, |d| d.amount),
                p.walk_on
            )
            .unwrap();
        }
    }
    println!("\n== who goes, of the starters with a season left (entered) ==");
    for (name, f) in [
        ("greed", (|m: &Man| m.greed) as fn(&Man) -> f64),
        ("ambition", |m| m.ambition),
        ("loyalty", |m| m.loyalty),
        ("play", |m| m.perf),
    ] {
        for (t, level) in TIERS.iter().enumerate().take(2) {
            let mut v: Vec<&Man> = men.iter().filter(|m| m.tier == t && m.starter && !m.last).collect();
            v.sort_by(|a, b| f(a).total_cmp(&f(b)).then(a.id.cmp(&b.id)));
            let n = v.len();
            let part = |k: usize| {
                let s = &v[k * n / 4..(k + 1) * n / 4];
                pct(s.iter().filter(|m| entered.contains_key(&m.id)).count(), s.len())
            };
            println!(
                "{name} at {}: lowest quarter {:.1}%, {:.1}%, {:.1}%, highest {:.1}%",
                level,
                part(0),
                part(1),
                part(2),
                part(3)
            );
        }
    }
    println!("\n== entrants of the cycle by level and role, and the roster places in August ==");
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for r in w.recruiting_log.portal.iter().filter(|r| r.year == label) {
        *by.entry(format!("{:?}", r.from)).or_default() += 1;
    }
    println!("{by:?}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut at = 2;
    let mut w = if args[1] == "new" {
        let num = |k: usize, d: f64| args.get(k).and_then(|x| x.parse().ok()).unwrap_or(d);
        let o = WorldOptions {
            scale: num(2, 0.25),
            history_years: num(3, 3.0) as u32,
            seed: num(4, 709.0) as u32,
            engine_from: Some(2100),
            ..WorldOptions::default()
        };
        at = 5;
        World::new(o)
    } else {
        afm_engine::save::read_world(Path::new(&args[1])).expect("read the world")
    };
    w.options.engine_from = Some(2100);
    let mode = args.get(at).map_or("run", String::as_str).to_string();
    let out = args.get(at + 1).cloned();
    afm_engine::debug::no_elsewhere(mode == "off");
    eprintln!("{:?}, season {}", w.today, w.year);
    // The season under way in December.
    let year = if w.today.month() >= 2 { w.today.year() } else { w.today.year() - 1 };
    let cycles: i32 = std::env::var("AFM_CYCLES").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    // The first cycle's winter window only, for a quick look.
    let quick = std::env::var("AFM_QUICK").is_ok();
    if mode == "probe" {
        probe(&mut w, year, out.as_deref());
        return;
    }
    for y in year..year + cycles {
        play_to(&mut w, Date::ymd(y, 12, 5));
        let label = w.year;
        let men = regulars(&w);
        play_to(&mut w, Date::ymd(y + 1, 1, 12));
        books(&w, "ten days into the winter window");
        if quick {
            play_to(&mut w, Date::ymd(y + 1, 2, 5));
            report(&w, &men, label);
            break;
        }
        play_to(&mut w, Date::ymd(y + 1, 7, 1));
        books(&w, "the day July's money is split");
        play_to(&mut w, Date::ymd(y + 1, 7, 28));
        println!("\n{mode}: {:?}", w.today);
        report(&w, &men, label);
    }
}

/// What each FBS program has promised for the coming money year against the
/// money it has: keep-him offers, transfers' deals, the class's and
/// multi-year ones. A school whose promises pass its money is paying men it
/// can't afford.
fn books(w: &World, when: &str) {
    use afm_engine::world::nil_bid::DealKind;
    println!("\n== the money promised for next season, {when} ({:?}) ==", w.today);
    let year = afm_engine::world::nil_bid::deal_year(w.today);
    let mut at = vec![[0.0f64; 5]; w.programs.len()];
    for p in &w.people {
        let Some(d) = p.cal.nil_deal.filter(|d| d.pays(year)) else { continue };
        let Some(j) = p.college.or(p.cal.signed.as_ref().map(|s| s.program)) else { continue };
        let k = match (d.kind, p.stage == Stage::College) {
            (_, false) => 3,
            (DealKind::Signed, _) => 3,
            (DealKind::Transfer, _) => 2,
            (DealKind::Keep, _) if p.last_role == Some(PlayingTime::Starter) => 0,
            (DealKind::Keep, _) => 1,
        };
        at[j][k] += d.amount;
        at[j][4] += d.amount;
    }
    for (t, level) in TIERS.iter().enumerate().take(2) {
        let of: Vec<usize> =
            (0..w.programs.len()).filter(|&j| tier(w, j) == t && w.programs[j].collective.budget > 0.0).collect();
        let mid = |k: usize| {
            let mut v: Vec<f64> = of.iter().map(|&j| at[j][k] / w.programs[j].collective.budget).collect();
            v.sort_by(f64::total_cmp);
            if v.is_empty() { [0.0; 3] } else { [v[v.len() / 10], v[v.len() / 2], v[v.len() * 9 / 10]] }
        };
        println!("{level}, {} schools, shares of the school's own money (10th, middle, 90th):", of.len());
        for (k, what) in ["starters' keep-him offers", "other keep-him offers", "transfers", "the class", "all of it"]
            .iter()
            .enumerate()
        {
            let m = mid(k);
            println!("  {what}: {:.2} {:.2} {:.2}", m[0], m[1], m[2]);
        }
        let over = of.iter().filter(|&&j| at[j][4] > w.programs[j].collective.budget).count();
        println!("  promised more than they have: {over}");
    }
}

fn play_to(w: &mut World, day: Date) {
    while w.today < day {
        w.advance_day();
    }
}

/// Each starter's best place elsewhere on the eve of the winter window.
fn probe(w: &mut World, year: i32, out: Option<&str>) {
    play_to(w, Date::ymd(year + 1, 1, 1));
    let rows = afm_engine::debug::elsewhere(w);
    books(w, "the window's morning");
    let mut f = std::fs::File::create(out.unwrap_or("elsewhere.csv")).expect("the file");
    writeln!(f, "tier,school,to_tier,to,pos,perf,stars,money,place,tie,hold,gone,chance,felt,greed,ambition,ego,loyalty,settles,want_money,here,keep,rival,job,call,over,coach_gone,seasons").unwrap();
    let calls: HashMap<usize, (bool, String, f64)> =
        afm_engine::debug::staff_calls(w).into_iter().map(|c| (c.0, (c.1, format!("{:?}", c.2), c.3))).collect();
    for r in rows {
        let call = calls.get(&r.person).cloned().unwrap_or((false, "none".into(), 0.0));
        let p = &w.people[r.person];
        let c = p.college.unwrap();
        let keep = p.cal.nil_keep.unwrap_or((0.0, 0.0));
        writeln!(
            f,
            "{},{},{},{},{},{:.1},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.3},{:.0},{:.0},{:.0},{},{},{:.1},{},{}",
            tier(w, c),
            w.program_name(c),
            tier(w, r.school),
            w.program_name(r.school),
            p.player.position,
            p.last_performance.get().unwrap_or(0.0),
            p.stars,
            r.money,
            r.place,
            r.call,
            r.hold,
            r.gone,
            r.chance,
            r.felt,
            z(p, Trait::Greed),
            z(p, Trait::Ambition),
            z(p, Trait::Ego),
            z(p, Trait::Loyalty),
            z(p, Trait::Adaptability),
            p.family().own_wants.money,
            p.nil_paid(),
            keep.0,
            keep.1,
            if call.0 { "starter" } else { "depth" },
            call.1,
            call.2,
            p.cal.lean_events.iter().any(|e| e.1 == "his head coach is gone"),
            p.college_seasons
        )
        .unwrap();
    }
}
