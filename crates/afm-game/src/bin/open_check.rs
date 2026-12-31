//! Open development measured over whole seasons (Gen 2 player development,
//! `docs/design/gen-2-decisions.md`): one world file, a high school head
//! coach's career started on it and played on, once with the career switch
//! off and once with it on. Every other team is the world's own either way,
//! and a high school desk is the quickest to play a day on. Every January 1
//! it prints how good players are by level and age, how far the men who were
//! there a year before have come, the same for each position, and how good the
//! last draft's picks are, so the two rules can be read side by side. Beside
//! it stands how good everybody takes them to be in their prime (ceilings, or
//! an open career's forecast) and how that moved on the year: people keep a
//! fair picture of a man as long as it holds on average. It counts each
//! level's stars too: the men at or above the mark its best 1% reach on the
//! first day, which is the same day in both arms. On January 1 and July 31 it
//! prints how strong each position is at each level. The open arm also prints the
//! hours men put in on their own, what they are worth to what they learn and
//! what moves them (`training::hours`).
//!
//! What a man does is what he becomes (`training::jobs`), so with the games
//! on the engine it reads that too, position by position and skill by skill:
//! how often the regulars used it beside the usual man, what the year added
//! for the fifth who used it most and the fifth who used it least, and how far
//! apart the men of a spot stand in it. `AFM_PLAYSTYLE=off` plays an open arm
//! where everybody at a spot learns the same, to read beside it: how good the
//! men of each spot are at each skill should not depend on the arm.
//!
//! `open_check <world file> <standard|open> <seasons> [csv] [men.csv] [keep]
//! [engine|college|nfl] [skills.csv] [pros folder]`: one arm; run both, side by side, on the same file.
//! `men.csv` gets every college man and pro of every January 1, July 15 (before
//! the staffs' fresh look at fall camp) and September 1 (`men`):
//! `tools/gen2/risers.py` reads late risers, position changes and small
//! colleges' stars from it. `skills.csv` gets every skill of every spot at
//! every level. Games are on the stand-in, or on the match engine
//! with the word `engine`, or with `college` on the engine at the colleges
//! and in the NFL and on the stand-in at the high schools, which takes about
//! two thirds of the time: an Open career drafts by what a man's college
//! games show, so on the stand-in its drafts say nothing. With `nfl` only the
//! NFL's games are on the engine, enough for a standard career's pros. The
//! world file is only read. The pros folder gets `pros.csv`, every
//! man in pro football, signed or not, on the first of January, May and
//! September and on July 15 (`pros`), and at the end `careers.csv`, every
//! season of every pro career the world has seen, its history's too
//! (`careers`): `tools/gen2/undrafted.py` reads the undrafted from them, and
//! `draft.csv`, everybody in each draft a few days before it, with what his
//! draft grade is made of and what he hides (`draft_class`), for
//! `tools/gen2/draft_order.py`, and `entry.csv`, the best 700 men of every
//! December's board on January 10 with where each would go, what he chose
//! about the draft, what weighed most and who he is
//! (`early_entry::COLUMNS`), for `tools/gen2/young.py`. With
//! 0 seasons it writes both from the file as it stands. `keep` is a folder: the
//! world as it stands on every fifth January 1 and on the last goes there
//! (`<date>.afmworld`), for `match_check` to play its clubs on the engine
//! (`AFM_AB_WORLD`): what a rule does to the games shows only once the whole
//! league grew up under it. An empty name skips a file. A scale 0.05 world
//! holds about 100 draft picks' worth of talent in the real 224, so read the
//! draft against the other arm, never against real. `AFM_LUCK=<number>` plays
//! the same world on with other luck (99 is the usual one): two of them say how
//! far a number moves by luck alone.

use afm_engine::same::Same;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use afm_engine::Attr;
use afm_engine::athlete::{Eye, fits};
use afm_engine::lasting;
use afm_engine::open_learning::teachable;
use afm_engine::positions::Position;
use afm_engine::training::hours::{self, Cause, Own};
use afm_engine::training::jobs;
use afm_engine::world::data::Division;
use afm_engine::world::pro::{ProCareer, Status};
use afm_engine::world::records::{Stat, from_line};
use afm_engine::world::sandbox::Switch;
use afm_engine::world::{Person, Stage, World, early_entry};
use afm_game::Game;
use serde_json::json;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// One player on January 1: his position, overall, his taught skills' mean
/// and his body's, and how good everybody takes him to be in his prime
/// before they misread it.
#[derive(Clone, Copy)]
struct Now {
    pos: Position,
    overall: f64,
    skills: f64,
    body: f64,
    prime: f64,
}

/// A level and age's men: each as he is, and as he was a year before if he
/// was there.
type Group = Vec<(Now, Option<Now>)>;

fn level(w: &World, p: &Person) -> Option<&'static str> {
    Some(match p.stage {
        Stage::HighSchool => "HS",
        Stage::College => match w.programs[p.college?].division {
            Division::FBS => "FBS",
            Division::FCS => "FCS",
            _ => "Small",
        },
        Stage::Pro if p.pro.as_ref().is_some_and(|c| c.team.is_some()) => "NFL",
        _ => return None,
    })
}

/// How the men of each level work on their own today.
fn own_hours(w: &World) {
    let start = std::time::Instant::now();
    let all = hours::everyone(w);
    println!("own hours a week, read in {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    if let Some(c) = &w.career {
        println!("the usual man's drive {:?} and fight {:?}, HS FBS FCS small NFL", c.usual_drive, c.usual_fire);
    }
    println!("level       n  p10  p50  p90  mean | worth, mean and spread | spread by cause (log hours)");
    let mut levels: BTreeMap<&str, Vec<Own>> = BTreeMap::new();
    for (p, own) in w.people.iter().zip(all) {
        if let (Some(l), Some(own)) = (level(w, p), own) {
            levels.entry(l).or_default().push(own);
        }
    }
    let spread = |v: &[f64]| {
        let n = v.len() as f64;
        let mean = v.iter().sum::<f64>() / n;
        (mean, (v.iter().map(|x| (x - mean).same_powi(2)).sum::<f64>() / n).sqrt())
    };
    for (l, men) in &levels {
        let mut h: Vec<f64> = men.iter().map(Own::hours).collect();
        h.sort_by(f64::same_cmp);
        let at = |q: f64| h[((h.len() - 1) as f64 * q) as usize];
        let (worth, worth_sd) = spread(&men.iter().map(Own::worth).collect::<Vec<_>>());
        let by: Vec<String> = Cause::ALL
            .iter()
            .map(|&c| (c, spread(&men.iter().map(|m| m.parts[c as usize]).collect::<Vec<_>>())))
            .filter(|(_, (mean, sd))| mean.abs() + sd > 0.0)
            .map(|(c, (mean, sd))| format!("{c:?} {mean:+.2} ({sd:.2})"))
            .collect();
        println!(
            "{l:<7} {:>5} {:>4.1} {:>4.1} {:>4.1} {:>5.1} | {worth:>5.2} {worth_sd:>5.2} | {}",
            men.len(),
            at(0.1),
            at(0.5),
            at(0.9),
            spread(&h).0,
            by.join(", ")
        );
    }
}

type Men = BTreeMap<u32, (&'static str, u32, Now)>;

/// The overall a level's best 1% reach.
fn star_marks(men: &Men) -> BTreeMap<&'static str, f64> {
    let mut levels: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for &(level, _, v) in men.values() {
        levels.entry(level).or_default().push(v.overall);
    }
    let mark = |mut v: Vec<f64>| {
        v.sort_by(f64::same_cmp);
        v[(v.len() - 1) * 99 / 100]
    };
    levels.into_iter().map(|(l, v)| (l, mark(v))).collect()
}

/// Every college man and every pro on a club as he stands today, a row each:
/// where he plays, how he got there, how good he is and is taken to become,
/// what his own hours are worth, where he was drafted (0 and 0 if he wasn't),
/// and the spot his staff would like him best at but for the one he has, with
/// how far that is over his own (rating points, as a head coach of middling
/// skill would read him with that staff's misreads).
fn men(w: &World, f: &mut impl Write) {
    let own = hours::everyone(w);
    let mean = |p: &afm_engine::player::Player, taught: bool| {
        let v: Vec<f64> = Attr::ALL.iter().filter(|&&a| teachable(a) == taught).map(|&a| p.attributes.get(a)).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    for (p, own) in w.people.iter().zip(own) {
        let Some(level) = level(w, p).filter(|&l| l != "HS") else { continue };
        let q = &p.player;
        let at = p.college.filter(|_| p.stage == Stage::College);
        let division = at.map_or(level, |c| w.programs[c].division.name());
        let road: Vec<&str> = p.path.iter().map(|&c| w.programs[c].division.name()).collect();
        let (drafted, _, pick, _) = p.pro.as_ref().and_then(|c| c.draft).unwrap_or_default();
        let (mut to, mut over) = (q.position, 0.0);
        if let Some(c) = at.filter(|_| !q.position.is_specialist()) {
            let fit = fits(q, Eye::coach(12.0).staff(0x434F_0000 ^ c as u32));
            let best = Position::ALL
                .into_iter()
                .filter(|s| !s.is_specialist() && *s != q.position)
                .max_by(|a, b| fit[a.index()].same_cmp(&fit[b.index()]))
                .expect("another spot");
            (to, over) = (best, fit[best.index()] - fit[q.position.index()]);
        }
        writeln!(
            f,
            "{},{},{division},{},{},{},{},{:.2},{:.2},{:.2},{:.2},{},{},{},{},{},{:.3},{drafted},{pick},{to},{over:.2}",
            w.today,
            q.id,
            at.unwrap_or_default(),
            q.age,
            p.class_of,
            q.position,
            q.overall(),
            mean(q, true),
            mean(q, false),
            w.truth(q).expect("the truth switch is on").potential(),
            p.stars,
            u8::from(p.walk_on),
            p.transfers,
            p.college_seasons,
            road.join(">"),
            own.map_or(0.0, |o| o.worth()),
        )
        .unwrap();
    }
    f.flush().unwrap();
}

/// Every man in pro football today, signed or not: how he came in, where he
/// stands on his club, how good he is, and his season so far.
fn pros(w: &World, f: &mut impl Write) {
    let own = hours::everyone(w);
    let mean = |p: &afm_engine::player::Player, taught: bool| {
        let v: Vec<f64> = Attr::ALL.iter().filter(|&&a| teachable(a) == taught).map(|&a| p.attributes.get(a)).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    for ((i, p), own) in w.people.iter().enumerate().zip(own) {
        let Some(c) = p.pro.as_deref().filter(|_| p.stage == Stage::Pro) else { continue };
        let q = &p.player;
        let (drafted, round, pick, _) = c.draft.unwrap_or_default();
        let depth = c.team.and_then(|t| w.clubs[t].depth.get(q.position.index())?.iter().position(|&j| j == i));
        let s = c.seasons.last().filter(|s| s.year == w.year).cloned().unwrap_or_default();
        let status = match c.status {
            Status::Roster => "roster",
            Status::PracticeSquad => "squad",
            Status::Reserve => "reserve",
            Status::FreeAgent => "free",
            Status::Other(_) => "other",
        };
        writeln!(
            f,
            "{},{},{},{},{},{drafted},{round},{pick},{},{status},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{},{},\
             {},{},{},{},{},{},{},{:.3},{:.0},{},{:.2},{:.2},{:.2},{:.2}",
            w.today,
            q.id,
            q.position,
            q.age,
            entry(w, c),
            c.team.map_or(-1, |t| t as i64),
            depth.map_or(-1, |d| d as i64),
            c.accrued,
            q.overall(),
            mean(q, true),
            mean(q, false),
            w.truth(q).expect("the truth switch is on").potential(),
            c.last_grade.unwrap_or_default(),
            c.preseason.0 / c.preseason.1.max(1.0),
            c.preseason.1,
            c.weeks_unsigned,
            c.out_weeks,
            s.games,
            s.starts,
            s.snaps[0],
            s.snaps[1],
            s.snaps[2],
            s.ps_weeks,
            p.stars,
            own.map_or(0.0, |o| o.worth()),
            q.body.weight,
            lasting::lost_seasons(q),
            lasting::habits(q),
            q.longevity,
            lasting::care(q),
            lasting::years(q),
        )
        .unwrap();
    }
    f.flush().unwrap();
}

/// The numbers of a season `lines.csv` keeps, in `Stat` order.
const KEPT: [Stat; 45] = [
    Stat::SnapsOff,
    Stat::SnapsDef,
    Stat::SnapsSt,
    Stat::Att,
    Stat::Cmp,
    Stat::PassYds,
    Stat::PassTd,
    Stat::Int,
    Stat::Sacked,
    Stat::Dropbacks,
    Stat::PassEpa,
    Stat::XCmp,
    Stat::Rush,
    Stat::RushYds,
    Stat::RushTd,
    Stat::Yaco,
    Stat::ForcedMissed,
    Stat::FumblesLost,
    Stat::Targets,
    Stat::Rec,
    Stat::RecYds,
    Stat::RecTd,
    Stat::Drops,
    Stat::Yac,
    Stat::Routes,
    Stat::PbSnaps,
    Stat::PressuresAllowed,
    Stat::SacksAllowed,
    Stat::RushSnaps,
    Stat::Sacks,
    Stat::Pressures,
    Stat::Tackles,
    Stat::Tfl,
    Stat::Missed,
    Stat::CovSnaps,
    Stat::TgtAllowed,
    Stat::YdsAllowed,
    Stat::Ints,
    Stat::Pbus,
    Stat::FgAtt,
    Stat::FgMade,
    Stat::FgAtt50,
    Stat::Fg50Made,
    Stat::Punts,
    Stat::PuntNet,
];

/// Every FBS and FCS man's and every pro's numbers of the season just
/// played, on February 1: his year out of high school or in the league, and
/// `KEPT`. For `tools/gen2/specs.py`.
fn season_lines(w: &World, f: &mut impl Write) {
    let year = w.today.year() - 1;
    let mut row =
        |level: &str, p: &Person, club: usize, yr: i32, pos: Position, games: u32, of: &dyn Fn(Stat) -> f64| {
            write!(f, "{year},{},{level},{club},{yr},{},{pos},{},{games}", p.player.id, p.player.age, p.stars).unwrap();
            for k in KEPT {
                let v = of(k);
                if v == 0.0 { write!(f, ",").unwrap() } else { write!(f, ",{:.4}", v).unwrap() }
            }
            writeln!(f).unwrap();
        };
    for r in w.stats.year(year) {
        if !matches!(r.division, Division::FBS | Division::FCS) {
            continue;
        }
        let Ok(i) = w.people.binary_search_by_key(&r.id, |p| p.player.id) else { continue };
        let p = &w.people[i];
        row(r.division.name(), p, r.program as usize, year - p.class_of + 1, r.pos, u32::from(r.games), &|k| r.get(k));
    }
    for p in &w.people {
        let Some(c) = p.pro.as_deref() else { continue };
        for s in c.seasons.iter().filter(|s| s.year == year && s.games > 0) {
            let v = from_line(&s.stats);
            let of = |k: Stat| match k {
                Stat::SnapsOff => f64::from(s.snaps[0]),
                Stat::SnapsDef => f64::from(s.snaps[1]),
                Stat::SnapsSt => f64::from(s.snaps[2]),
                k => f64::from(v[k as usize]),
            };
            row("NFL", p, s.team.map_or(999, |t| t as usize), year - entry(w, c) + 1, p.player.position, s.games, &of);
        }
    }
    f.flush().unwrap();
}

/// Every rating of every pro on a club, every FBS and FCS man, and of the
/// high school boys with four stars or more and one in a hundred of the
/// rest, on September 1. For `tools/gen2/specs.py`.
fn ratings(w: &World, f: &mut impl Write) {
    for p in &w.people {
        let Some(level) = level(w, p).filter(|&l| l != "Small") else { continue };
        let q = &p.player;
        if level == "HS" && p.stars < 4 && q.id % 100 != 0 {
            continue;
        }
        let yr = match (level, p.pro.as_deref()) {
            ("NFL", Some(c)) => w.today.year() - entry(w, c) + 1,
            _ => w.today.year() - p.class_of + 1,
        };
        write!(f, "{},{},{level},{yr},{},{},{},{:.2}", w.today.year(), q.id, q.age, q.position, p.stars, q.overall())
            .unwrap();
        for a in Attr::ALL {
            write!(f, ",{:.1}", q.attributes.get(a)).unwrap();
        }
        writeln!(f).unwrap();
    }
    f.flush().unwrap();
}

/// The spring he came into pro football.
fn entry(w: &World, c: &ProCareer) -> i32 {
    let left = c.alumnus.and_then(|k| w.alumni.get(k)).map(|a| a.year);
    c.draft.map(|d| d.0).or(left).unwrap_or(c.first_year)
}

/// Everybody in the coming draft on the morning of April 20, a row each: what
/// the combined grade makes of him and out of what (`world::grade`), his snaps
/// in his last three seasons, and what he hides, his overall today and at his
/// best. It scores the grade; no draft reads it.
fn draft_class(w: &World, f: &mut impl Write, header: bool) {
    use afm_engine::world::grade::{Past, formula};
    let day = afm_engine::calendar::Date::ymd(w.today.year(), 4, 24);
    let past = Past::of(w);
    if header {
        writeln!(
            f,
            "year,id,pos,division,filmed,stars,overall,prime,grade,film,stats,schools,playing,awards,age,tests,seen,\
             snaps0,snaps1,snaps2,{}",
            formula::fact_names().join(",")
        )
        .unwrap();
    }
    for p in w.people.iter().filter(|p| p.stage == Stage::Declared) {
        let q = &p.player;
        let (card, table) = past.card(p, day);
        let Some(g) = formula::grade(&card, table) else { continue };
        write!(
            f,
            "{},{},{},{},{},{},{:.2},{:.2}",
            w.today.year(),
            q.id,
            q.position,
            p.college.map_or("none", |c| w.programs[c].division.name()),
            u8::from(std::ptr::eq(table, formula::Table::film())),
            p.stars,
            q.overall(),
            w.truth(q).expect("the truth switch is on").potential()
        )
        .unwrap();
        let x = g.parts;
        for v in [g.grade, x.film, x.stats, x.level, x.playing, x.awards, x.age, x.tests, g.seen] {
            write!(f, ",{v:.3}").unwrap();
        }
        for s in &card.seasons {
            write!(f, ",{:.0}", s.snaps).unwrap();
        }
        for v in formula::facts(&card, table).expect("weights at every position") {
            match v {
                Some(v) => write!(f, ",{v:.4}").unwrap(),
                None => write!(f, ",").unwrap(),
            }
        }
        writeln!(f).unwrap();
    }
    f.flush().unwrap();
}

/// Every season of every pro career, a row each; a man who came in and never
/// had one gets a row with year 0.
fn careers(w: &World, f: &mut impl Write) {
    writeln!(
        f,
        "id,name,pos,entry,round,pick,born,stars,active,year,team,games,starts,off,def,st,ps_weeks,ir_weeks,\
         full_pay_weeks,pro_bowl,all_pro,field_starts"
    )
    .unwrap();
    let mut row = |id: u32, name: &str, pos: Position, born: i32, stars: u8, c: &ProCareer| {
        let (_, round, pick, _) = c.draft.unwrap_or_default();
        let who = format!(
            "{id},{},{pos},{},{round},{pick},{born},{stars},{}",
            name.replace(',', " "),
            entry(w, c),
            u8::from(c.team.is_some())
        );
        if c.seasons.is_empty() {
            writeln!(f, "{who},0,-1,0,0,0,0,0,0,0,0,0,0,0").unwrap();
        }
        for s in &c.seasons {
            writeln!(
                f,
                "{who},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                s.year,
                s.team.map_or(-1, |t| t as i64),
                s.games,
                s.starts,
                s.snaps[0],
                s.snaps[1],
                s.snaps[2],
                s.ps_weeks,
                s.ir_weeks,
                s.full_pay_weeks,
                u8::from(s.pro_bowl),
                s.all_pro,
                s.field_starts.map_or(-1, |n| n as i64)
            )
            .unwrap();
        }
    };
    let mut seen = BTreeSet::new();
    for p in &w.people {
        if let Some(c) = p.pro.as_deref() {
            seen.insert(p.player.id);
            row(p.player.id, &p.name, p.player.position, p.born.year(), p.stars, c);
        }
    }
    for a in &w.alumni {
        if let (Some(c), Some(k)) = (a.pro.as_deref(), a.player.as_ref())
            && seen.insert(k.id)
        {
            row(k.id, &a.name, k.position, a.born.year(), a.stars, c);
        }
    }
}

fn read(w: &World) -> Men {
    let mean = |p: &afm_engine::player::Player, taught: bool| {
        let v: Vec<f64> = Attr::ALL.iter().filter(|&&a| teachable(a) == taught).map(|&a| p.attributes.get(a)).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    w.people
        .iter()
        .filter_map(|p| {
            let level = level(w, p)?;
            let q = &p.player;
            let now = Now {
                pos: q.position,
                overall: q.overall(),
                skills: mean(q, true),
                body: mean(q, false),
                prime: w.truth(q).expect("the truth switch is on").potential(),
            };
            Some((q.id, (level, q.age, now)))
        })
        .collect()
}

/// Each position at each level: its share of the men there, how good they
/// are, and what the year added to those who played it a year before.
fn spots(now: &Men, before: &Men) {
    let levels: BTreeSet<&str> = now.values().map(|x| x.0).collect();
    println!("by position: its men in a hundred, their overall, a year's gain");
    println!("      {}", levels.iter().map(|l| format!("{l:<18}")).collect::<Vec<_>>().join(" "));
    for pos in Position::ALL {
        let cells: Vec<String> = levels
            .iter()
            .map(|l| {
                let there = now.values().filter(|x| x.0 == *l).count() as f64;
                let (mut n, mut good, mut stayed, mut up) = (0.0, 0.0, 0.0, 0.0);
                for (id, (_, _, v)) in now.iter().filter(|(_, x)| x.0 == *l && x.2.pos == pos) {
                    (n, good) = (n + 1.0, good + v.overall);
                    if let Some(was) = before.get(id).map(|x| x.2).filter(|was| was.pos == pos) {
                        (stayed, up) = (stayed + 1.0, up + v.overall - was.overall);
                    }
                }
                let (good, up) = (good / f64::max(n, 1.0), up / f64::max(stayed, 1.0));
                format!("{:>4.1} {good:>5.1} {up:>+5.2}  ", 100.0 * n / there)
            })
            .collect();
        println!("{:<5} {}", format!("{pos}"), cells.join(" "));
    }
}

/// How strong the men of each position are at each level, upper body and legs,
/// each with how far apart they stand: on January 1, and on the last day of
/// July, when the football year's lifting is done.
fn lifts(w: &World) {
    let mut men: BTreeMap<(Position, &str), Vec<[f64; 2]>> = BTreeMap::new();
    for p in &w.people {
        if let Some(level) = level(w, p) {
            let at = |a| p.player.attributes.get(a);
            let strong = [at(Attr::Strength), at(Attr::LowerBody)];
            men.entry((p.player.position, level)).or_default().push(strong);
            men.entry((p.player.position, "all")).or_default().push(strong);
        }
    }
    let levels: BTreeSet<&str> = men.keys().map(|k| k.1).collect();
    println!("strength on {}: upper body (spread), legs (spread)", w.today);
    println!("      {}", levels.iter().map(|l| format!("{l:<24}")).collect::<Vec<_>>().join(" "));
    for pos in Position::ALL {
        let cells: Vec<String> = levels
            .iter()
            .map(|l| {
                let there = men.get(&(pos, *l)).map_or(&[][..], |v| v.as_slice());
                let n = there.len().max(1) as f64;
                let read = [0, 1].map(|k| {
                    let mean = there.iter().map(|x| x[k]).sum::<f64>() / n;
                    let apart = (there.iter().map(|x| (x[k] - mean).same_powi(2)).sum::<f64>() / n).sqrt();
                    format!("{mean:>5.2} ({apart:>4.1})")
                });
                format!("{} {}", read[0], read[1])
            })
            .collect();
        println!("{:<5} {}", format!("{pos}"), cells.join("  "));
    }
}

/// A man as his work of the year left him: his level and spot, and every
/// skill his spot's work trains, how good he is at it and how many times as
/// often as the usual man of his level he used it a snap. No uses for a man
/// who hardly played (`REGULAR`).
struct Worker {
    level: &'static str,
    pos: Position,
    skills: Vec<(Attr, f64)>,
    used: Option<Vec<f64>>,
    snaps: f64,
}

/// The snaps of a regular, as his log holds them on January 1.
const REGULAR: f64 = 300.0;

fn workers(w: &World) -> BTreeMap<u32, Worker> {
    let per_snap = |p, done: &[f64; jobs::JOBS], snaps| jobs::trains(p, done, snaps).collect::<Vec<_>>();
    w.people
        .iter()
        .filter_map(|p| {
            let (level, q) = (level(w, p)?, &p.player);
            let usual = per_snap(q.position, jobs::usual(jobs::level_now(q)?, q.position), 1.0);
            let his_spot = |l: &jobs::Log| l.shares().map(|x| x.0).eq(jobs::jobs_at(q.position).iter().copied());
            let used = q.jobs.as_deref().filter(|l| his_spot(l) && l.snaps() >= REGULAR).map(|l| {
                let mut done = [0.0; jobs::JOBS];
                done.iter_mut().zip(l.shares()).for_each(|(d, (_, share))| *d = share);
                let his = per_snap(q.position, &done, 1.0);
                his.iter().zip(&usual).map(|(his, usual)| if usual.1 > 0.0 { his.1 / usual.1 } else { 1.0 }).collect()
            });
            let skills = usual.iter().map(|&(a, _)| (a, q.attributes.get(a))).collect();
            let snaps = q.jobs.as_deref().map_or(0.0, jobs::Log::snaps);
            Some((q.id, Worker { level, pos: q.position, skills, used, snaps }))
        })
        .collect()
}

/// A man today, and a year before if he was at the same spot.
type Year<'a> = (&'a Worker, Option<&'a Worker>);

/// What the year did to each skill of each spot: the men there and how far
/// apart they stand in it, how the regulars who were there a year before used
/// it, and what they gained, beside the fifth who used it most and the fifth
/// who used it least. Then whether the file's usual man fits this world.
fn playstyles(
    date: &str,
    now: &BTreeMap<u32, Worker>,
    before: &BTreeMap<u32, Worker>,
    mut csv: Option<&mut std::fs::File>,
) {
    let mut there: BTreeMap<(&str, usize), Vec<Year>> = BTreeMap::new();
    for (id, w) in now {
        let was = before.get(id).filter(|b| b.pos == w.pos);
        there.entry((w.level, w.pos.index())).or_default().push((w, was));
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    println!(
        "a year's gain, the fifth who used a skill most over the fifth who used it least (how often they used it)"
    );
    let (mut beside, mut rated) = (Vec::new(), Vec::new());
    for ((level, _), men) in &there {
        let pos = men[0].0.pos;
        let mut said: Vec<(f64, String)> = Vec::new();
        // How often this world's regulars use each skill, a snap, beside the
        // usual man of `data/job_mix.csv`: 1 when the file fits the world.
        let regulars: Vec<(&Vec<f64>, f64)> =
            men.iter().filter_map(|(m, _)| Some((m.used.as_ref()?, m.snaps))).collect();
        let snaps: f64 = regulars.iter().map(|x| x.1).sum();
        let use_of = |k: usize| regulars.iter().map(|x| x.0[k] * x.1).sum::<f64>() / snaps;
        if regulars.len() >= 25 {
            let of: Vec<(Attr, f64)> = men[0].0.skills.iter().enumerate().map(|(k, x)| (x.0, use_of(k))).collect();
            let off = of.iter().filter(|x| (x.1 - 1.0).abs() >= 0.1).map(|x| format!("{} {:.2}", x.0.key(), x.1));
            let all = mean(&of.iter().map(|x| x.1).collect::<Vec<_>>());
            beside.push(format!("{level:<5} {pos:<5} {all:.2}; {}", off.collect::<Vec<_>>().join(", ")));
        }
        let mut skills = Vec::new();
        for (k, &(a, _)) in men[0].0.skills.iter().enumerate() {
            let all: Vec<f64> = men.iter().map(|m| m.0.skills[k].1).collect();
            let (good, n) = (mean(&all), all.len());
            skills.push(format!("{} {good:.2}", a.key()));
            let apart = mean(&all.iter().map(|x| (x - good).same_powi(2)).collect::<Vec<_>>()).sqrt();
            let mut grew: Vec<(f64, f64)> = men
                .iter()
                .filter_map(|(m, was)| Some((m.used.as_ref()?[k], m.skills[k].1 - was.as_ref()?.skills[k].1)))
                .collect();
            grew.sort_by(|x, y| x.0.same_cmp(&y.0).then(x.1.same_cmp(&y.1)));
            let side = |v: &[(f64, f64)]| {
                (mean(&v.iter().map(|x| x.0).collect::<Vec<_>>()), mean(&v.iter().map(|x| x.1).collect::<Vec<_>>()))
            };
            let fifth = grew.len() / 5;
            let (least, most) = (side(&grew[..fifth]), side(&grew[grew.len() - fifth..]));
            let usual = side(&grew);
            if let Some(f) = csv.as_mut() {
                writeln!(
                    f,
                    "{date},{level},{pos},{},{n},{good:.2},{apart:.2},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
                    a.key(),
                    grew.len(),
                    usual.0,
                    usual.1,
                    least.0,
                    least.1,
                    most.0,
                    most.1
                )
                .unwrap();
            }
            if fifth >= 5 {
                let up = most.1 - least.1;
                said.push((up, format!("{} {up:+.2} ({:.2} over {:.2})", a.key(), most.0, least.0)));
            }
        }
        rated.push(format!("{level:<5} {pos:<5} {:>6}; {}", men.len(), skills.join(", ")));
        if said.is_empty() {
            continue;
        }
        let all = mean(&said.iter().map(|x| x.0).collect::<Vec<_>>());
        said.sort_by(|x, y| y.0.same_cmp(&x.0).then_with(|| x.1.cmp(&y.1)));
        let first: Vec<&str> = said.iter().take(4).map(|x| x.1.as_str()).collect();
        println!("{level:<5} {pos:<5} {all:>+5.2} a skill; {}", first.join(", "));
    }
    println!(
        "how often the regulars used a skill beside the usual man of the file: all of them, and each one off by a tenth"
    );
    beside.iter().for_each(|x| println!("{x}"));
    println!("how good the men of each spot are at each skill");
    rated.iter().for_each(|x| println!("{x}"));
}

/// Each draft since the first day, on this January 1: how good its men still
/// in the league are by where they went, how well the order of the picks
/// told the better ones, and how many were recruits with two stars or fewer
/// (real 14.5 of 100, drafts 2017-2026).
fn drafts(w: &World, since: i32) {
    let mut by: BTreeMap<i32, Vec<(f64, f64)>> = BTreeMap::new();
    let mut late: BTreeMap<i32, (usize, usize)> = BTreeMap::new();
    for p in &w.people {
        let Some(c) = &p.pro else { continue };
        if let Some(d) = c.draft.filter(|d| d.0 >= since) {
            let n = late.entry(d.0).or_default();
            *n = (n.0 + usize::from(p.stars <= 2), n.1 + 1);
        }
        let Some(d) = c.draft.filter(|d| d.0 >= since && c.team.is_some()) else { continue };
        by.entry(d.0).or_default().push((f64::from(d.2), p.player.overall()));
    }
    for (year, v) in by {
        let part = |lo: f64, hi: f64| {
            let of: Vec<f64> = v.iter().filter(|x| x.0 >= lo && x.0 <= hi).map(|x| x.1).collect();
            let n = of.len().max(1) as f64;
            let starters = of.iter().filter(|&&o| o >= STARTER).count() as f64;
            format!(
                "{} at {:.1} ({:.0}% {STARTER} or better)",
                of.len(),
                of.iter().sum::<f64>() / n,
                100.0 * starters / n
            )
        };
        let n = v.len() as f64;
        let mean = |f: &dyn Fn(&(f64, f64)) -> f64| v.iter().map(f).sum::<f64>() / n;
        let (x, y) = (mean(&|a| -a.0.same_ln()), mean(&|a| a.1));
        let with = mean(&|a| (-a.0.same_ln() - x) * (a.1 - y));
        let sd = |f: &dyn Fn(&(f64, f64)) -> f64| mean(f).sqrt();
        let told = with / (sd(&|a| (-a.0.same_ln() - x).same_powi(2)) * sd(&|a| (a.1 - y).same_powi(2)));
        println!(
            "draft {year}: first round {}, rounds 2 and 3 {}, later {}; the order told {told:.2}; {} of {} two stars or fewer",
            part(1.0, 32.0),
            part(33.0, 100.0),
            part(101.0, 999.0),
            late[&year].0,
            late[&year].1
        );
    }
}

/// Men by their college record: how many of each draft's pros were picked, and
/// how many of the seasons as a starter (half the games or more on the field
/// first) and Pro Bowls belong to men nobody drafted.
fn records(w: &World, since: i32) {
    use afm_engine::player::DevelopmentEvent::{Dismissed, Suspended};
    let mut by: BTreeMap<&str, [usize; 6]> = BTreeMap::new();
    for p in &w.people {
        let Some(c) = p.pro.as_deref().filter(|c| entry(w, c) >= since) else { continue };
        let has = |e| p.player.history.iter().any(|h| h.level.is_college() && h.events.has(e));
        let record = if has(Dismissed) {
            "sent off"
        } else if has(Suspended) {
            "suspended"
        } else {
            "clean"
        };
        let picked = c.draft.is_some_and(|d| d.2 > 0);
        let started = c.seasons.iter().filter(|s| s.field_starts.is_some_and(|n| n >= 9)).count();
        let bowls = c.seasons.iter().filter(|s| s.pro_bowl).count();
        for k in [record, "everybody"] {
            let n = by.entry(k).or_default();
            n[0] += 1;
            n[1] += usize::from(picked);
            n[2] += started;
            n[3] += if picked { 0 } else { started };
            n[4] += bowls;
            n[5] += if picked { 0 } else { bowls };
        }
    }
    println!(
        "college record of the pros from {since} on: men, drafted | seasons as a starter, undrafted men's | Pro Bowls, undrafted men's"
    );
    for (k, n) in by {
        println!("{k:<10} {:>6} {:>5} | {:>6} {:>5} | {:>4} {:>4}", n[0], n[1], n[2], n[3], n[4], n[5]);
    }
}

/// The overall a pro who starts has (`career::NFL_LEVELS`), a little under
/// it so a young man counts.
const STARTER: f64 = 72.0;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let usage = "open_check <world file> <standard|open> <seasons> [csv] [men.csv] [keep] [engine|college|nfl] [skills.csv] [pros folder]";
    let world = std::path::Path::new(a.get(1).expect(usage));
    let open = match a.get(2).map(String::as_str) {
        Some("open") => true,
        Some("standard") => false,
        _ => panic!("{usage}"),
    };
    let seasons: usize = a.get(3).and_then(|s| s.parse().ok()).expect(usage);
    let out = |n: usize| a.get(n).filter(|to| !to.is_empty());
    let mut csv = out(4).map(|to| std::fs::File::create(to).expect("the csv"));
    if let Some(f) = &mut csv {
        writeln!(
            f,
            "arm,date,level,age,n,overall,p90,p99,skills,body,stayed,up_overall,up_skills,up_body,ahead,up_prime"
        )
        .unwrap();
    }
    let mut each = out(5).map(|to| std::io::BufWriter::new(std::fs::File::create(to).expect("the men's csv")));
    if let Some(f) = &mut each {
        writeln!(
            f,
            "date,id,level,program,age,class,pos,overall,skills,body,prime,stars,walk_on,transfers,seasons,road,hours,\
             drafted,pick,best_other,over"
        )
        .unwrap();
    }
    let mut skills = out(8).map(|to| std::fs::File::create(to).expect("the skills' csv"));
    if let Some(f) = &mut skills {
        writeln!(f, "date,level,pos,skill,n,rating,apart,regulars,used,gain,least_used,least_gain,most_used,most_gain")
            .unwrap();
    }
    let pros_to = out(9).map(std::path::PathBuf::from);
    let mut signed = pros_to.as_ref().map(|dir| {
        std::fs::create_dir_all(dir).expect("the pros folder");
        std::io::BufWriter::new(std::fs::File::create(dir.join("pros.csv")).expect("the pros' csv"))
    });
    if let Some(f) = &mut signed {
        writeln!(
            f,
            "date,id,pos,age,entry,drafted,round,pick,team,status,depth,accrued,overall,skills,body,prime,grade,\
             camp,camp_snaps,unsigned,out,games,starts,off,def,st,ps_weeks,stars,hours,\
             lbs,lost,habits,longevity,cared,lasts"
        )
        .unwrap();
    }
    let mut class = pros_to
        .as_ref()
        .map(|dir| std::io::BufWriter::new(std::fs::File::create(dir.join("draft.csv")).expect("the classes' csv")));
    let mut choices = pros_to
        .as_ref()
        .map(|dir| std::io::BufWriter::new(std::fs::File::create(dir.join("entry.csv")).expect("the choices' csv")));
    if let Some(f) = &mut choices {
        writeln!(f, "{}", early_entry::COLUMNS).unwrap();
    }
    let mut numbers = pros_to
        .as_ref()
        .map(|dir| std::io::BufWriter::new(std::fs::File::create(dir.join("lines.csv")).expect("the season lines")));
    if let Some(f) = &mut numbers {
        let keys: Vec<&str> = KEPT.iter().map(|k| k.key()).collect();
        writeln!(f, "year,id,level,club,yr,age,pos,stars,games,{}", keys.join(",")).unwrap();
    }
    let mut rated = pros_to
        .as_ref()
        .map(|dir| std::io::BufWriter::new(std::fs::File::create(dir.join("ratings.csv")).expect("the ratings")));
    if let Some(f) = &mut rated {
        let keys: Vec<&str> = Attr::ALL.iter().map(|k| k.key()).collect();
        writeln!(f, "year,id,level,yr,age,pos,stars,overall,{}", keys.join(",")).unwrap();
    }
    let mut classes = 0;
    let keep = out(6).map(std::path::PathBuf::from);
    if let Some(dir) = &keep {
        std::fs::create_dir_all(dir).expect("the folder to keep worlds in");
    }
    let arm = if open { "open" } else { "standard" };
    let dir = std::env::temp_dir().join(format!("afm-open-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let mut g = Game::new(dir.clone());
    g.world = Some(afm_engine::save::open_world(world).unwrap_or_else(|e| panic!("{e}")));
    let job = g.call("jobs", &json!({"level": "hs"})).expect("jobs")["jobs"][0]["ref"].clone();
    // Another number plays the same world on with other luck.
    let luck: u64 =
        std::env::var("AFM_LUCK").ok().filter(|x| !x.is_empty()).map_or(99, |x| x.parse().expect("AFM_LUCK"));
    g.call(
        "start_career_seat",
        &json!({"name": "Test Coach", "age": 41, "background": "hs_coach", "job": job,
                "start": "head", "seed": luck, "open_development": open}),
    )
    .expect("start");
    let w = g.world.as_mut().unwrap();
    assert_eq!(w.open_development(), open);
    w.set_sandbox_switch(Switch::Truth, true);
    // His own plays teach him (`training::jobs`), so a playstyle shows only
    // with the games on the engine: slower, and off unless asked.
    let games = a.get(7).map_or("", |x| x.as_str());
    let engine = matches!(games, "engine" | "college");
    w.options.engine_from = (!engine).then_some(2100);
    w.options.nfl_engine = games == "nfl";
    if games == "college" {
        w.options.hs_engine_years = Some(-1000_i32 as u32);
    }
    let year0 = w.today.year();
    let mut before = read(w);
    let mut worked = if engine { workers(w) } else { BTreeMap::new() };
    let marks = star_marks(&before);
    let mut left = seasons;
    let start = std::time::Instant::now();
    let mut first = true;
    if seasons == 0
        && let Some(f) = &mut signed
    {
        pros(w, f);
    }
    while left > 0 {
        let year = w.today.year();
        if !first {
            w.advance_day();
            if w.today.day() == 1 {
                eprintln!("{} after {:.0} s", w.today, start.elapsed().as_secs_f64());
            }
        }
        if !first && w.today.year() == year {
            if (w.today.month(), w.today.day()) == (7, 31) {
                lifts(w);
            }
            if (w.today.month(), w.today.day()) == (4, 20)
                && let Some(f) = &mut class
            {
                draft_class(w, f, classes == 0);
                classes += 1;
            }
            if (w.today.month(), w.today.day()) == (1, 10)
                && let Some(f) = &mut choices
            {
                for row in early_entry::rows(w) {
                    writeln!(f, "{row}").unwrap();
                }
                f.flush().unwrap();
            }
            if (w.today.month(), w.today.day()) == (2, 1)
                && let Some(f) = &mut numbers
            {
                season_lines(w, f);
            }
            if (w.today.month(), w.today.day()) == (9, 1)
                && let Some(f) = &mut rated
            {
                ratings(w, f);
            }
            if matches!((w.today.month(), w.today.day()), (5, 1) | (7, 15) | (9, 1))
                && let Some(f) = &mut signed
            {
                pros(w, f);
            }
            if matches!((w.today.month(), w.today.day()), (7, 15) | (9, 1))
                && let Some(f) = &mut each
            {
                men(w, f);
            }
            continue;
        }
        let now = read(w);
        println!("== {arm}, {}", w.today);
        println!("(Small: D2, NAIA, D3 and the junior colleges)");
        println!(
            "level age     n  overall   p90   p99 skills  body | stayed  overall skills  body, up on the year | \
             his prime: points ahead, moved on the year"
        );
        let mut groups: BTreeMap<(&str, u32), Group> = BTreeMap::new();
        for (id, &(level, age, v)) in &now {
            let was = before.get(id).map(|x| x.2);
            groups.entry((level, age)).or_default().push((v, was));
            groups.entry((level, 0)).or_default().push((v, was));
        }
        for ((level, age), v) in &groups {
            let n = v.len() as f64;
            if n < 20.0 {
                continue;
            }
            let of = |f: fn(&Now) -> f64| v.iter().map(|x| f(&x.0)).sum::<f64>() / n;
            let stayed: Vec<(Now, Now)> = v.iter().filter_map(|x| x.1.map(|was| (x.0, was))).collect();
            let up =
                |f: fn(&Now) -> f64| stayed.iter().map(|(b, a)| f(b) - f(a)).sum::<f64>() / stayed.len().max(1) as f64;
            let mut top: Vec<f64> = v.iter().map(|x| x.0.overall).collect();
            top.sort_by(f64::same_cmp);
            let best = |per_cent: usize| top[(top.len() - 1) * per_cent / 100];
            let r = [of(|x| x.overall), best(90), best(99), of(|x| x.skills), of(|x| x.body)];
            let u = [up(|x| x.overall), up(|x| x.skills), up(|x| x.body)];
            let prime = [of(|x| x.prime) - r[0], up(|x| x.prime)];
            let who = if *age == 0 { "all".to_string() } else { age.to_string() };
            println!(
                "{level:<7} {who:>3} {:>5} {:>7.2} {:>5.1} {:>5.1} {:>6.2} {:>5.2} | {:>5} {:>+7.2} {:>+6.2} {:>+5.2} \
                 | {:>5.2} {:>+5.2}",
                v.len(),
                r[0],
                r[1],
                r[2],
                r[3],
                r[4],
                stayed.len(),
                u[0],
                u[1],
                u[2],
                prime[0],
                prime[1]
            );
            if let Some(f) = &mut csv {
                writeln!(
                    f,
                    "{arm},{},{level},{who},{},{:.3},{:.2},{:.2},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3},{:.3}",
                    w.today,
                    v.len(),
                    r[0],
                    r[1],
                    r[2],
                    r[3],
                    r[4],
                    stayed.len(),
                    u[0],
                    u[1],
                    u[2],
                    prime[0],
                    prime[1]
                )
                .unwrap();
            }
        }
        let stars: Vec<String> = marks
            .iter()
            .map(|(l, mark)| {
                let n = now.values().filter(|(level, _, v)| level == l && v.overall >= *mark).count();
                format!("{l} {n} at {mark:.1} or better")
            })
            .collect();
        println!("stars: {}", stars.join(", "));
        spots(&now, &before);
        lifts(w);
        if engine {
            let work = workers(w);
            playstyles(&w.today.to_string(), &work, &worked, skills.as_mut());
            worked = work;
        }
        if let Some(f) = &mut each {
            men(w, f);
        }
        if let Some(f) = &mut signed {
            pros(w, f);
        }
        drafts(w, year0);
        if open {
            own_hours(w);
        }
        if !first {
            left -= 1;
        }
        if let Some(dir) = &keep
            && !first
            && (left == 0 || (seasons - left).is_multiple_of(5))
        {
            let to = dir.join(format!("{}.afmworld", w.today));
            afm_engine::save::write_world(w, &to, "open_check", "open_check", None).expect("write the world");
        }
        first = false;
        before = now;
    }
    records(w, year0);
    if let Some(dir) = &pros_to {
        let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join("careers.csv")).expect("the careers' csv"));
        careers(w, &mut f);
        f.flush().unwrap();
    }
    drop(g);
    std::fs::remove_dir_all(dir).ok();
}
