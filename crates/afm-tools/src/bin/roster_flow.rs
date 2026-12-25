//! Who leaves a college roster in a year and who takes his place, by level,
//! against real rosters (`data/real-world/roster_flow.json`, from
//! `scripts/roster_flow.py`; final college pass, piece 13).
//!
//! A world plays on, its games on the stand-in, to September 1 and then a
//! year at a time. Every man on a roster on the first day is found again a
//! year later: back, at another school (and at what level), or gone, with
//! why. Every new man is read by where he came from.
//!
//! `roster_flow <world file> [years] [world file to write on the first September 1]`,
//! or `roster_flow from <September world> <later world of the same season>`

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use afm_engine::calendar::Date;
use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::{Person, Stage, World, counts, eligibility, ncaa};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

const TIERS: [&str; 5] = ["Power 4", "rest of FBS", "FCS", "below", "junior college"];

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

fn play_to(w: &mut World, day: Date) {
    while w.today < day {
        w.advance_day();
    }
}

/// A man on a roster on September 1.
#[derive(Clone, Copy)]
struct Man {
    at: usize,
    tier: usize,
    /// His year in school as a roster lists it: the seasons he has used and
    /// this one, to four.
    year: usize,
    /// His year since he came out of high school, this one counted, to six.
    since: usize,
    last: bool,
    walk_on: bool,
    designated: bool,
}

type Rosters = HashMap<u32, Man>;

/// Everyone on a roster who isn't on his way out through the portal.
fn rosters(w: &World) -> Rosters {
    let mut out = HashMap::new();
    for (j, prog) in w.programs.iter().enumerate() {
        if !prog.plays(w.year) || ncaa::service_academy(prog) {
            continue;
        }
        for &i in &prog.roster {
            let p = &w.people[i];
            if p.stage != Stage::College || p.cal.portal.is_some() {
                continue;
            }
            out.insert(
                p.player.id,
                Man {
                    at: j,
                    tier: tier(w, j),
                    year: (p.college_seasons as usize + 1).min(4),
                    since: (w.year - p.class_of + 1).clamp(1, 6) as usize,
                    last: eligibility::seasons_after(p, prog.division, w.year) == 0,
                    walk_on: p.walk_on,
                    designated: p.designated,
                },
            );
        }
    }
    out
}

/// Why a man who is on no roster any more has gone.
fn why_gone(w: &World, m: &Man, p: Option<&Person>, portal: Option<&'static str>) -> String {
    let Some(p) = p else { return if m.last { "used his seasons".into() } else { "gone from the file".into() } };
    if m.last {
        return "used his seasons".into();
    }
    match p.stage {
        Stage::Declared | Stage::Pro => return "early to the pros".into(),
        Stage::Away => return "away".into(),
        _ => {}
    }
    if let Some(x) = portal {
        return x.into();
    }
    if p.cal.portal.is_some() {
        return "still in the portal".into();
    }
    let _ = w;
    let note = p.notes.last().map_or("no note", String::as_str);
    let short: String = note.chars().filter(|c| !c.is_ascii_digit()).take(48).collect();
    format!("other: {short}")
}

fn places(w: &World, what: &str, fall: i32) {
    let mut s = [[0.0f64; 3]; 3];
    for (j, prog) in w.programs.iter().enumerate() {
        let t = tier(w, j);
        if t > 2 || !prog.plays(fall) || ncaa::service_academy(prog) {
            continue;
        }
        let used = counts::places_next(w, j, fall);
        s[t][0] += 1.0;
        s[t][1] += used.used as f64;
        s[t][2] += used.limit as f64;
    }
    let row: Vec<String> = (0..3)
        .map(|t| format!("{} {:.1} of {:.1}", TIERS[t], s[t][1] / s[t][0].max(1.0), s[t][2] / s[t][0].max(1.0)))
        .collect();
    println!("{what} ({:?}), places used for {fall}: {}", w.today.parts(), row.join("; "));
}

/// The class of `year`'s scholarship commitments not signed yet: the man,
/// his school and its tier.
fn commitments(w: &World, year: i32) -> Vec<(u32, usize, usize)> {
    w.people
        .iter()
        .filter(|p| p.stage == Stage::HighSchool && p.class_of == year && p.cal.signed.is_none())
        .filter_map(|p| p.cal.commit.filter(|c| !c.2).map(|c| (p.player.id, c.0, tier(w, c.0))))
        .filter(|c| c.2 < 3)
        .collect()
}

/// What became of them on signing day, a line a tier.
fn signed(w: &World, since: &str, commits: &[(u32, usize, usize)]) {
    let at: HashMap<u32, &Person> = w.people.iter().map(|p| (p.player.id, p)).collect();
    // Signed there, chose another school, signed elsewhere with no flip
    // (told there was no place), nowhere yet.
    let mut n = [[0usize; 4]; 3];
    for &(id, j, t) in commits {
        let Some(p) = at.get(&id) else { continue };
        n[t][match p.cal.signed {
            Some(s) if s.program == j => 0,
            Some(s) if s.flipped => 1,
            Some(_) => 2,
            None => 3,
        }] += 1;
    }
    for (t, n) in n.iter().enumerate() {
        println!(
            "{}: {} committed and unsigned {since}: {} signed there, {} chose another school, {} signed elsewhere without a flip, {} nowhere",
            TIERS[t],
            n.iter().sum::<usize>(),
            n[0],
            n[1],
            n[2],
            n[3]
        );
    }
}

/// From the winter window after season `y` to the next September 1.
fn rest_of_year(w: &mut World, y: i32) {
    let january = commitments(w, y + 1);
    let eve = w.dates.signing_day.add(-1);
    if w.today < eve {
        play_to(w, Date::ymd(y + 1, 1, 20));
        places(w, "after the window", y + 1);
        play_to(w, eve);
    }
    let february = commitments(w, y + 1);
    for (m, d, what) in [(2, 15, "after February's signing day"), (6, 15, "in June"), (8, 1, "before camp")] {
        play_to(w, Date::ymd(y + 1, m, d));
        places(w, what, y + 1);
        if m == 2 {
            signed(w, "on 1 January", &january);
            signed(w, "on the eve of signing day", &february);
        }
    }
    play_to(w, Date::ymd(y + 1, 9, 1));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // `from <September world> <later world of the same season>`: the rosters
    // of the first, the year played on from the second, so one build after
    // another measures the window without the fall.
    if args[1] == "from" {
        let read = |k: usize| afm_engine::save::read_world(Path::new(&args[k])).expect("read the world");
        let (before, y) = {
            let w = read(2);
            (rosters(&w), w.year)
        };
        let mut w = read(3);
        w.options.engine_from = Some(2100);
        rest_of_year(&mut w, y);
        report(&w, y, &before, &rosters(&w));
        return;
    }
    let mut w = afm_engine::save::read_world(Path::new(&args[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    let years: i32 = args.get(2).and_then(|x| x.parse().ok()).unwrap_or(1);
    let first = if w.today > Date::ymd(w.today.year(), 9, 1) { w.today.year() + 1 } else { w.today.year() };
    play_to(&mut w, Date::ymd(first, 9, 1));
    if let Some(out) = args.get(3) {
        afm_engine::save::write_world(&w, Path::new(out), "local", "", None).expect("write the world");
    }
    let mut before = rosters(&w);
    for y in first..first + years {
        for (m, d, what) in [(12, 1, "before signing day"), (12, 15, "after it"), (1, 1, "before the window")] {
            play_to(&mut w, Date::ymd(y + (m == 1) as i32, m, d));
            places(&w, what, y + 1);
        }
        rest_of_year(&mut w, y);
        let now = rosters(&w);
        report(&w, y, &before, &now);
        before = now;
    }
}

fn report(w: &World, y: i32, before: &Rosters, now: &Rosters) {
    let at: HashMap<u32, usize> = w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect();
    // A man's road through the portal, when it left him with no school.
    let mut portal: HashMap<u32, &'static str> = HashMap::new();
    let mut entered: HashMap<u32, bool> = HashMap::new();
    for r in w.recruiting_log.portal.iter().filter(|r| r.year == y) {
        entered.insert(r.id, r.to_program.is_some() && !r.returned);
        if r.to_program.is_none() {
            portal.insert(r.id, "portal, no school");
        }
    }
    let mut schools = [0usize; 5];
    let mut counted = std::collections::HashSet::new();
    for m in before.values().chain(now.values()) {
        if counted.insert(m.at) {
            schools[m.tier] += 1;
        }
    }
    println!("\n== the rosters of September {y} a year later, men a school ==");
    // Where the men who entered the portal landed, by the role they had.
    for (t, name) in TIERS.iter().enumerate().take(3) {
        for role in [Some(PlayingTime::Starter), Some(PlayingTime::Rotation), Some(PlayingTime::Backup), None] {
            let mut to = [0usize; 6];
            for r in w.recruiting_log.portal.iter().filter(|r| r.year == y && tier(w, r.from_program) == t) {
                let same = match role {
                    Some(_) => r.role == role,
                    None => !matches!(r.role, Some(PlayingTime::Starter | PlayingTime::Rotation | PlayingTime::Backup)),
                };
                if same {
                    to[r.to_program.filter(|_| !r.returned).map_or(5, |j| tier(w, j))] += 1;
                }
            }
            let n: usize = to.iter().sum();
            let s = |k: usize| 100.0 * to[k] as f64 / n.max(1) as f64;
            println!(
                "{} {}: {n} entered; to Power 4 {:.0}%, rest of FBS {:.0}%, FCS {:.0}%, below {:.0}%, junior college {:.0}%, none {:.0}%",
                name,
                role.map_or("on the scout team".into(), |r| format!("{r:?}")),
                s(0),
                s(1),
                s(2),
                s(3),
                s(4),
                s(5)
            );
        }
    }
    for t in 0..5 {
        let n = schools[t].max(1) as f64;
        let mut men: Vec<(&u32, &Man)> = before.iter().filter(|x| x.1.tier == t).collect();
        men.sort_by_key(|x| *x.0);
        let after = now.values().filter(|m| m.tier == t).count();
        let size = men.len() as f64;
        let mut by_year = [[0usize; 4]; 4];
        // By years since high school, as real rosters list them: men, back,
        // at another Division I school, on no Division I roster.
        let mut since = [[0usize; 4]; 6];
        let (mut back, mut moved) = (0usize, [0usize; 5]);
        let mut gone: BTreeMap<String, usize> = BTreeMap::new();
        let mut in_portal = 0;
        for (id, m) in &men {
            let row = &mut by_year[m.year - 1];
            row[0] += 1;
            let to = now.get(*id);
            let k = match to {
                Some(x) if x.at == m.at => 1,
                Some(x) if x.tier < 3 => 2,
                _ => 3,
            };
            since[m.since - 1][0] += 1;
            since[m.since - 1][k] += 1;
            in_portal += entered.contains_key(*id) as usize;
            match to {
                Some(x) if x.at == m.at => {
                    back += 1;
                    row[1] += 1;
                }
                Some(x) => {
                    moved[x.tier] += 1;
                    row[2] += 1;
                }
                None => {
                    row[3] += 1;
                    let p = at.get(*id).map(|&i| &w.people[i]);
                    *gone.entry(why_gone(w, m, p, portal.get(*id).copied())).or_default() += 1;
                }
            }
        }
        println!(
            "{}: {} schools, roster {:.1} then {:.1} ({:.1} walk-ons, {:.1} designated); back {:.1} ({:.0}%), at another school {:.1} {:?}, gone {:.1}; entered the portal {:.1}",
            TIERS[t],
            schools[t],
            size / n,
            after as f64 / n,
            men.iter().filter(|m| m.1.walk_on).count() as f64 / n,
            men.iter().filter(|m| m.1.designated).count() as f64 / n,
            back as f64 / n,
            100.0 * back as f64 / size.max(1.0),
            moved.iter().sum::<usize>() as f64 / n,
            moved.map(|x| (10.0 * x as f64 / n).round() / 10.0),
            gone.values().sum::<usize>() as f64 / n,
            in_portal as f64 / n
        );
        let mut why: Vec<(&String, &usize)> = gone.iter().collect();
        why.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in why.iter().take(8) {
            println!("    {:.2} {k}", **v as f64 / n);
        }
        for (k, r) in by_year.iter().enumerate() {
            let s = |x: usize| 100.0 * x as f64 / r[0].max(1) as f64;
            println!(
                "  year {}: {:.1} men, back {:.0}%, another school {:.0}%, gone {:.0}%",
                k + 1,
                r[0] as f64 / n,
                s(r[1]),
                s(r[2]),
                s(r[3])
            );
        }
        for (k, r) in since.iter().enumerate() {
            let s = |x: usize| x as f64 / r[0].max(1) as f64;
            println!(
                "  {} since high school: {:.1} men, back {:.2}, another Division I school {:.2}, on none {:.2}",
                k + 1,
                r[0] as f64 / n,
                s(r[1]),
                s(r[2]),
                s(r[3])
            );
        }
        // The new men: where they were a year ago.
        let mut came: BTreeMap<&str, usize> = BTreeMap::new();
        for (id, m) in now.iter().filter(|x| x.1.tier == t) {
            let k = match before.get(id) {
                Some(b) if b.at == m.at => continue,
                Some(b) => match b.tier {
                    0 => "from a Power 4 school",
                    1 => "from the rest of FBS",
                    2 => "from FCS",
                    3 => "from below",
                    _ => "from a junior college",
                },
                None if m.walk_on => "new walk-on",
                None if w.people[at[id]].class_of < y + 1 => "new, on aid, older",
                None => "high school signee on aid",
            };
            *came.entry(k).or_default() += 1;
        }
        let total: usize = came.values().sum();
        println!(
            "  new men {:.1}: {}",
            total as f64 / n,
            came.iter().map(|(k, v)| format!("{k} {:.1}", *v as f64 / n)).collect::<Vec<_>>().join(", ")
        );
    }
}
