//! What a man's character is worth to a team, and what teams pay for it:
//!   character_check class <class size> <classes> <standard|open> <out.csv>
//!     national classes grown from 14 to the end of their careers, a row a
//!     college man and pro a season with what people could tell of him.
//!   character_check world <world file> <days> <out folder> [open]
//!     a world played on (stand-in games), then a row a pro, a transfer and a
//!     recruit who found a school: how good he was that first morning, how he
//!     works, and what the market made of him. `AFM_CHARACTER=off` plays the
//!     arm where no team hears how a man works, `markets` the one where only
//!     the markets do.
//!   character_check stays <world file> [days]
//!     who stays, read twice on the same morning, with how a man works and
//!     without it: every NFL club's cut to 53 and practice squad, and every
//!     college staff's calls on its men, after playing the world on (stand-in
//!     games; no days: read it as it is).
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

/// One group of men: how many, how they work and how good they are.
#[derive(Default)]
struct Men(f64, f64, f64);

impl Men {
    fn add(&mut self, w: &World, i: usize) {
        let p = &w.people[i].player;
        (self.0, self.1, self.2) = (self.0 + 1.0, self.1 + p.personality.work_ethic, self.2 + p.overall());
    }
    fn say(&self) -> String {
        let n = self.0.max(1.0);
        format!("{:5} men, work {:5.2}, rated {:5.1}", self.0, self.1 / n, self.2 / n)
    }
}

fn stays(a: &[String]) {
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    w.options.engine_from = Some(2100);
    w.options.hs_engine_years = Some(-50_i32 as u32);
    afm_engine::debug::hs_stand_in(&mut w);
    for _ in 0..a.get(2).map_or(0, |d| d.parse().expect("days")) {
        w.advance_day();
    }
    if a.get(3).is_some_and(|x| x == "open") {
        afm_engine::debug::open_career(&mut w);
    }
    println!("{:?}\n\nThe cut to 53, the same morning (now / without how he works)", w.today);
    let place = |c: &afm_engine::debug::Cut, i: usize| if c.0.contains(&i) { 2 } else { usize::from(c.1.contains(&i)) };
    let mut moved: [Men; 4] = Default::default();
    let mut held: [[Men; 3]; 2] = Default::default();
    let (mut regulars, mut kept, mut spread) = (0, [0; 2], Vec::new());
    let mut gaps = Vec::new();
    let mut rookies = [[0; 2]; 2];
    for (t, men, now, bare) in afm_engine::debug::cuts_by_work(&w) {
        for &(i, score, work, _) in &men {
            let (x, y) = (place(&now, i), place(&bare, i));
            held[0][x].add(&w, i);
            held[1][y].add(&w, i);
            spread.push(work);
            match (x, y) {
                (2, 0 | 1) => {
                    moved[0].add(&w, i);
                    // The man of his spot nearest him who lost his place.
                    let pos = w.people[i].player.position;
                    let gap = (men.iter())
                        .filter(|m| {
                            place(&bare, m.0) == 2 && place(&now, m.0) < 2 && w.people[m.0].player.position == pos
                        })
                        .map(|m| (score - work) - (m.1 - m.2))
                        .max_by(|p, q| p.partial_cmp(q).unwrap());
                    gaps.extend(gap);
                }
                (0 | 1, 2) => moved[1].add(&w, i),
                (1, 0) => moved[2].add(&w, i),
                (0, 1) => moved[3].add(&w, i),
                _ => {}
            }
            let c = w.people[i].pro.as_ref().unwrap();
            let last = |s: &&afm_engine::world::pro::ProSeason| s.year == w.year - 1 && s.team == Some(t);
            if c.seasons.iter().filter(last).any(|s| s.starts_all() >= 8) {
                regulars += 1;
                kept[0] += usize::from(x == 2);
                kept[1] += usize::from(y == 2);
            }
            if c.first_year == w.year {
                let k = usize::from(c.draft.is_none());
                rookies[k][0] += usize::from(x == 2);
                rookies[k][1] += usize::from(y == 2);
            }
        }
    }
    for (k, name) in ["let go", "squad", "the 53"].iter().enumerate() {
        println!("  {name:7} {}   /   {}", held[0][k].say(), held[1][k].say());
    }
    for (m, name) in moved.iter().zip(["onto the 53", "off the 53", "onto the squad", "off the squad"]) {
        println!("  {name:15} {}", m.say());
    }
    println!("  {regulars} of last year's starters: kept {} / {}", kept[0], kept[1]);
    println!(
        "  rookies on the 53: drafted {} / {}, undrafted {} / {}",
        rookies[0][0], rookies[0][1], rookies[1][0], rookies[1][1]
    );
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let big = |v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (v.first().copied().unwrap_or(0.0), v.last().copied().unwrap_or(0.0))
    };
    let sd = mean(&spread.iter().map(|x| x * x).collect::<Vec<_>>()).max(0.0);
    println!(
        "  what his work counts for: mean {:.2}, root mean square {:.2}, range {:?}",
        mean(&spread),
        sd.sqrt(),
        big(&mut spread)
    );
    println!("  how far behind the man he beat he was without it: mean {:.2}, range {:?}", mean(&gaps), big(&mut gaps));

    println!("\nCollege staffs' calls (now / without)");
    let mut by: std::collections::BTreeMap<(usize, usize, usize), Men> = Default::default();
    let mut all: std::collections::BTreeMap<usize, [[usize; 3]; 2]> = Default::default();
    let mut first: std::collections::BTreeMap<usize, [usize; 3]> = Default::default();
    let rank = |m: afm_engine::world::folk::roster_call::Move| match format!("{m:?}").as_str() {
        "MoveOn" => 0,
        "Over" => 1,
        _ => 2,
    };
    for (j, calls) in afm_engine::debug::window_calls(&w) {
        let k = tier(&w, j);
        for c in calls {
            let (x, y) = (rank(c.mv), rank(c.unasked));
            let n = all.entry(k).or_default();
            n[0][x] += 1;
            n[1][y] += 1;
            if c.job == afm_engine::world::folk::roster_call::Job::Starter {
                let n = first.entry(k).or_default();
                (n[0], n[1], n[2]) = (n[0] + 1, n[1] + usize::from(x == 0), n[2] + usize::from(y == 0));
            }
            if x != y {
                by.entry((k, y, x)).or_default().add(&w, c.i);
            }
        }
    }
    const LEVEL: [&str; 5] = ["Power Four", "rest of FBS", "FCS", "Division II", "junior college"];
    const MOVE: [&str; 3] = ["move on", "a man over him", "keep"];
    for (k, n) in all {
        println!(
            "  {:12} move on {} / {}, a man over him {} / {}, keep {} / {}",
            LEVEL[k], n[0][0], n[1][0], n[0][1], n[1][1], n[0][2], n[1][2]
        );
        let n = first.get(&k).copied().unwrap_or_default();
        println!("  {:12} men in a starting place {}: move on {} / {}", "", n[0], n[1], n[2]);
    }
    for ((k, y, x), m) in by {
        println!("  {:12} from {} to {}: {}", LEVEL[k], MOVE[y], MOVE[x], m.say());
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "world" {
        return world(&a);
    }
    if a[0] == "stays" {
        return stays(&a);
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
