//! What a man's character is worth to a team, and what teams pay for it:
//!   character_check class <class size> <classes> <standard|open> <out.csv>
//!     national classes grown from 14 to the end of their careers, a row a
//!     college man and pro a season with what people could tell of him.
//!   character_check world <world file> <days> <out folder> [open]
//!     a world played on (stand-in games), then a row a pro, a transfer and a
//!     recruit who found a school: how good he was that first morning, how he
//!     works, and what the market made of him. `AFM_CHARACTER=off` plays the
//!     arm where no team hears how a man works.
//! `python3 -I tools/character/read.py <off folder> <on folder>` sets the two
//! arms beside each other.
use afm_engine::career::{CohortOptions, watch_cohort};
use afm_engine::player::{Level, Trait};
use afm_engine::world::data::Division;
use afm_engine::world::{Stage, World};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Power Four, the rest of the FBS, the FCS, below it, junior college.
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

/// A man on the first morning.
struct Was {
    overall: f64,
    stage: Stage,
    club: Option<usize>,
    program: Option<usize>,
    /// His deal then: the year it was signed and its pay a year.
    deal: Option<(i32, f64)>,
}

fn deal(w: &World, i: usize) -> Option<(i32, f64)> {
    w.people[i].pro.as_ref()?.contract.as_ref().map(|k| (k.signed, k.apy()))
}

fn world(a: &[String]) {
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    w.options.hs_engine_years = Some(-50_i32 as u32);
    afm_engine::debug::hs_stand_in(&mut w);
    if a.get(4).is_some_and(|x| x == "open") {
        afm_engine::debug::open_career(&mut w);
    }
    let days: u32 = a[2].parse().expect("days");
    let out = Path::new(&a[3]);
    std::fs::create_dir_all(out).expect("the folder");
    let from = w.today;
    let men =
        |w: &World| -> HashMap<u32, usize> { w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect() };
    let was: HashMap<u32, Was> = (0..w.people.len())
        .filter(|&i| matches!(w.people[i].stage, Stage::Pro | Stage::College | Stage::HighSchool))
        .map(|i| {
            let p = &w.people[i];
            let x = Was {
                overall: p.player.overall(),
                stage: p.stage,
                club: p.pro.as_ref().and_then(|c| c.team),
                program: p.college,
                deal: deal(&w, i),
            };
            (p.player.id, x)
        })
        .collect();
    let (seen, trades) = (w.recruiting_log.portal.len(), w.market.picks.trades.len());
    for d in 0..days {
        w.advance_day();
        if d % 10 == 0 {
            println!("{:?} {:.0} s", w.today, t0.elapsed().as_secs_f64());
        }
    }
    let at = men(&w);
    let file = |name: &str, head: &str| {
        let mut f = BufWriter::new(File::create(out.join(name)).expect("the csv"));
        writeln!(f, "{head}").unwrap();
        f
    };
    let mut f = file("pros.csv", "id,pos,age,overall,work,prof,was,club,kind,signed,years,apy,had,status");
    let mut ids: Vec<(&u32, &Was)> = was.iter().collect();
    ids.sort_by_key(|x| x.0);
    for &(id, x) in ids.iter().filter(|x| x.1.stage == Stage::Pro) {
        let Some(&i) = at.get(id) else { continue };
        let p = &w.people[i];
        let Some(c) = p.pro.as_ref() else { continue };
        let k = c.contract.as_ref();
        let club = |t: Option<usize>| t.map_or(-1, |t| t as i64);
        writeln!(
            f,
            "{id},{},{},{:.2},{:.2},{:.2},{},{},{},{},{},{:.0},{:.0},{:?}",
            p.player.position,
            p.player.age,
            x.overall,
            p.player.personality.work_ethic,
            p.player.personality.traits.get(Trait::Professionalism),
            club(x.club),
            club(c.team),
            k.map_or("none".into(), |k| format!("{:?}", k.kind)),
            k.filter(|_| deal(&w, i) != x.deal).map_or(0, |k| k.signed),
            k.map_or(0, |k| k.real_years()),
            k.map_or(0.0, |k| k.apy()),
            x.deal.map_or(0.0, |d| d.1),
            c.status,
        )
        .unwrap();
    }
    let mut f = file("trades.csv", "date,player,buyer,seller,picks,pos,age,overall,work");
    for t in &w.market.picks.trades[trades.min(w.market.picks.trades.len())..] {
        let (Some(&i), Some(x)) = (at.get(&t.player), was.get(&t.player)) else { continue };
        let p = &w.people[i].player;
        let picks: Vec<String> = t.picks.iter().map(|k| format!("{}r{}", k.0, k.1)).collect();
        writeln!(
            f,
            "{:?},{},{},{},{},{},{},{:.2},{:.2}",
            t.date,
            t.player,
            t.buyer,
            t.seller,
            picks.join("+"),
            p.position,
            p.age,
            x.overall,
            p.personality.work_ethic
        )
        .unwrap();
    }
    let mut f = file("portal.csv", "id,pos,overall,work,why,from,from_program,to,to_program,returned,nil");
    for r in &w.recruiting_log.portal[seen.min(w.recruiting_log.portal.len())..] {
        let (Some(&i), Some(x)) = (at.get(&r.id), was.get(&r.id)) else { continue };
        let p = &w.people[i];
        writeln!(
            f,
            "{},{},{:.2},{:.2},{},{},{},{},{},{},{:.0}",
            r.id,
            p.player.position,
            x.overall,
            p.player.personality.work_ethic,
            r.why.replace(',', " "),
            tier(&w, r.from_program),
            r.from_program,
            r.to_program.map_or(-1, |j| tier(&w, j) as i64),
            r.to_program.map_or(-1, |j| j as i64),
            r.returned as u8,
            p.cal.nil_deal.map_or(0.0, |d| d.amount)
        )
        .unwrap();
    }
    let mut f = file("college.csv", "id,pos,overall,work,stars,was,program,tier,nil,kind");
    for &(id, x) in &ids {
        let Some(&i) = at.get(id) else { continue };
        let p = &w.people[i];
        let Some(j) = p.college.or(p.cal.signed.as_ref().map(|s| s.program)).or(p.cal.commit.map(|c| c.0)) else {
            continue;
        };
        if x.stage == Stage::Pro {
            continue;
        }
        writeln!(
            f,
            "{id},{},{:.2},{:.2},{},{},{j},{},{:.0},{}",
            p.player.position,
            x.overall,
            p.player.personality.work_ethic,
            p.stars,
            x.program.map_or(-1, |j| j as i64),
            tier(&w, j),
            p.cal.nil_deal.map_or(0.0, |d| d.amount),
            p.cal.nil_deal.map_or("none".into(), |d| format!("{:?}", d.kind)),
        )
        .unwrap();
    }
    println!("{:?} to {:?} in {:.0} s", from, w.today, t0.elapsed().as_secs_f64());
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "world" {
        return world(&a);
    }
    let size: usize = a[1].parse().expect("class size");
    let classes: usize = a[2].parse().expect("classes");
    let mut f = BufWriter::new(File::create(&a[4]).expect("the csv"));
    writeln!(f, "id,level,seasons,age,pos,overall,work,coach,love,comp,prof,temper,role").unwrap();
    for s in 0..classes {
        let mut o = CohortOptions::new(size, format!("character-{s}"));
        if a[3] == "open" {
            o = o.open();
        }
        watch_cohort(o, &mut |l| {
            if l.level != Level::HS {
                let (p, h) = (l.player, &l.player.personality);
                writeln!(
                    f,
                    "{},{:?},{},{},{},{:.2},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:?}",
                    s * 1_000_000 + p.id as usize,
                    l.level,
                    l.seasons,
                    p.age,
                    p.position,
                    p.overall(),
                    h.work_ethic,
                    h.coachability,
                    h.love_of_game,
                    h.competitiveness,
                    h.traits.get(Trait::Professionalism),
                    h.traits.get(Trait::Temper),
                    l.role
                )
                .unwrap();
            }
        });
    }
}
