//! Sending a coach with orders (delegation step 5,
//! `world/front_office/errands.rs`), measured on a built world:
//!
//! `send_check <world file> [programs] [men a kind]` (defaults 6 and 60)
//!
//! At each of the biggest FBS programs you take the head job and the same
//! coach goes to the same men (recruits signing next, transfers in the
//! portal, your own players with a year left) under each pair of
//! Negotiation ratings, on the limit the sheet fills in and the promises it
//! ticks, each talk from the same start. Printed for each kind: how the
//! talks came out, and what the same men cost under each pair; then how
//! often things go wrong by how good he is with people.

use afm_engine::same::Same;
use afm_engine::world::coach::Coach;
use afm_engine::world::data::Division;
use afm_engine::world::front_office::errands::{self as er, Goal, Kind, Order, State, Who};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::ten::archetype;
use afm_engine::world::{Stage, World};
use std::collections::BTreeMap;
use std::path::Path;

/// Your Negotiation and his: the spec's pairs, then two ordinary men.
const PAIRS: [(f64, f64); 6] = [(17.0, 18.0), (17.0, 13.0), (8.0, 13.0), (17.0, 6.0), (8.0, 6.0), (10.0, 10.0)];

fn you() -> You {
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 9.0,
        "ability": archetype::plain_start(), "contacts": 10.0, "path": {}, "pace": "full",
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
    }))
    .expect("you")
}

/// An ordinary recruiter, as good with people as given, who bargains like
/// this. A coach's own nose for a deal comes from who he is, so he is the
/// first man drawn who has it.
fn tune(w: &mut World, c: usize, bargain: f64, people: f64, known: &mut BTreeMap<(i64, i64), u64>) {
    let plain = rate(&w.coaches[c], &[("recruiting", 10.0), ("relationships", people)]);
    let mut v = serde_json::to_value(&plain).expect("a coach");
    let mut with = |id: u64| {
        v["id"] = serde_json::json!(id);
        serde_json::from_value::<Coach>(v.clone()).expect("a coach")
    };
    let first = *known.entry(((bargain * 10.0) as i64, (people * 10.0) as i64)).or_insert_with(|| {
        (900_000..1_000_000).find(|&id| (with(id).negotiation() - bargain).abs() < 0.2).expect("a bargainer")
    });
    w.coaches[c] = with(first);
}

/// The coach with some of his ratings written anew, as a world file holds
/// them.
fn rate(c: &Coach, parts: &[(&str, f64)]) -> Coach {
    let mut v = serde_json::to_value(c).expect("a coach");
    for (k, x) in parts {
        v["ability"][*k] = serde_json::json!(x);
    }
    let c: Coach = serde_json::from_value(v).expect("the same coach");
    for (k, x) in parts.iter().filter(|p| p.0 == "negotiation") {
        assert!((c.negotiation() - x).abs() < 1e-6, "{k} {x}");
    }
    c
}

#[derive(Default, Clone)]
struct Out {
    n: usize,
    /// Yes inside your limit, past it, home with nothing, staying as he is.
    deal: usize,
    over: usize,
    none: usize,
    fine: usize,
    told: usize,
    extra: usize,
    hard: usize,
    /// His money in the text by man, when there was new money in it.
    pay: BTreeMap<u32, f64>,
    whys: BTreeMap<String, usize>,
}

/// One talk from where the world stands, and everything put back after it.
fn talk(w: &mut World, i: usize, order: &Order, n: u32, out: &mut Out) {
    let id = w.people[i].player.id;
    let (him, folk, desk) = (w.people[i].clone(), w.folk.clone(), w.front_office.clone());
    // Each man his own draws, the same ones under every pair.
    w.front_office.errands.next = n;
    if er::send(w, id, order.clone()).is_ok() {
        let e = er::get(w, n + 1).cloned().expect("sent");
        er::step_at(w, e.back.0, e.back.1);
        let e = er::get(w, n + 1).cloned().expect("back");
        out.n += 1;
        out.hard += usize::from(e.hard);
        match (&e.text, e.state) {
            (Some(t), _) => {
                match t.kind {
                    Kind::Over => out.over += 1,
                    _ => out.deal += 1,
                }
                out.told += usize::from(t.told.is_some());
                out.extra += usize::from(!t.extra.is_empty());
                if let Some(m) = t.money {
                    out.pay.insert(id, m);
                }
            }
            (None, State::Done) if e.tone == er::Tone::Good => out.fine += 1,
            _ => {
                out.none += 1;
                let why: String = e.outcome.split_whitespace().skip(1).take(4).collect::<Vec<_>>().join(" ");
                *out.whys.entry(why).or_default() += 1;
            }
        }
    }
    (w.people[i], w.folk, w.front_office) = (him, folk, desk);
}

/// Up to `most` men of each kind somebody can be sent to today.
fn men(w: &World, j: usize, most: usize) -> Vec<(Who, usize, Order)> {
    let mut out: Vec<(Who, usize, Order)> = Vec::new();
    for kind in [Who::Own, Who::Recruit, Who::Transfer] {
        let mut n = 0;
        let mut all: Vec<usize> = (0..w.people.len())
            .filter(|&i| {
                let p = &w.people[i];
                match kind {
                    Who::Own => p.college == Some(j) && p.stage == Stage::College,
                    Who::Transfer => p.cal.portal.is_some() && p.college != Some(j),
                    Who::Recruit => p.stage == Stage::HighSchool && (3..=5).contains(&p.stars),
                }
            })
            .collect();
        // The ones you'd send for: your best and the best recruits first, and
        // the transfers who would play for you without being the best in the
        // portal (those go for more than any limit of yours, `has ... ahead`).
        let level = |i: usize| (w.people[i].player.overall() * 100.0) as i64;
        let mut own: Vec<i64> = w.programs[j].roster.iter().map(|&i| level(i)).collect();
        own.sort_unstable();
        let starter = own[own.len() * 3 / 4];
        all.sort_by_key(|&i| {
            let x = level(i);
            (if kind == Who::Transfer { (x - starter).abs() } else { -x }, w.people[i].player.id)
        });
        for i in all {
            if n >= most {
                break;
            }
            let id = w.people[i].player.id;
            let Ok(s) = er::sheet(w, id) else { continue };
            if s.who != kind {
                continue;
            }
            let goal = if kind == Who::Own { Goal::Keep } else { Goal::Commit };
            let how = s.hows.iter().find(|h| h.1.is_ok()).map(|h| h.0);
            let open = s.goals.iter().any(|g| g.0 == goal && g.1.is_none());
            let (Some(how), true, Some(m)) = (how, open, s.money) else { continue };
            n += 1;
            out.push((
                kind,
                i,
                Order {
                    coach: s.coaches[0].coach,
                    goal,
                    how,
                    limit: Some(m.usual),
                    may: s.words.iter().filter(|x| x.1).map(|x| x.0).collect(),
                    walk: false,
                },
            ));
        }
    }
    out
}

fn row(name: &str, o: &Out) {
    let p = |x: usize| 100.0 * x as f64 / o.n.max(1) as f64;
    println!(
        "  {name:<18} {:>5} {:>6.0}% {:>6.0}% {:>6.0}% {:>6.0}% {:>7.0}% {:>6.0}% {:>6.0}%",
        o.n,
        p(o.deal),
        p(o.over),
        p(o.fine),
        p(o.none),
        p(o.extra),
        p(o.told),
        p(o.hard)
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    let schools: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(6);
    let most: usize = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(60);
    let world = afm_engine::save::open_world(Path::new(&a[1])).expect("a world file");
    println!("{} ({:.0} s to open)", afm_engine::calendar::date_text(world.today), t0.elapsed().as_secs_f64());
    let mut js: Vec<usize> = (0..world.programs.len())
        .filter(|&j| world.programs[j].division == Division::FBS && !world.programs[j].roster.is_empty())
        .collect();
    js.sort_by(|&x, &y| world.programs[y].prestige.same_cmp(&world.programs[x].prestige).then(x.cmp(&y)));
    drop(world);
    let kinds = [Who::Own, Who::Recruit, Who::Transfer];
    let mut by: Vec<[Out; 3]> = vec![Default::default(); PAIRS.len()];
    let mut people: Vec<(f64, [Out; 3])> = [3.0, 10.0, 17.0].map(|x| (x, Default::default())).into();
    let mut known = BTreeMap::new();
    for &j in js.iter().step_by((js.len() / schools.max(1)).max(1)).take(schools) {
        let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("a world file");
        w.start_career(&you(), Job::College(j), 7);
        afm_engine::world::front_office::college::ready(&mut w);
        let me = w.career.as_ref().expect("a career").coach;
        let list = men(&w, j, most);
        println!("{}: {} men", w.program_name(j), list.len());
        for (k, (who, i, order)) in list.iter().enumerate() {
            let at = kinds.iter().position(|x| x == who).expect("a kind");
            let n = (j * 1000 + k) as u32;
            let him = w.coaches[order.coach].clone();
            for (o, &(head, sent)) in by.iter_mut().zip(&PAIRS) {
                w.coaches[me] = rate(&w.coaches[me], &[("negotiation", head)]);
                // How he is with people stays the same man's: only the
                // bargaining moves.
                tune(&mut w, order.coach, sent, 10.0, &mut known);
                talk(&mut w, *i, order, n, &mut o[at]);
            }
            w.coaches[me] = rate(&w.coaches[me], &[("negotiation", 10.0)]);
            for (rel, o) in &mut people {
                tune(&mut w, order.coach, 10.0, *rel, &mut known);
                talk(&mut w, *i, order, n, &mut o[at]);
            }
            w.coaches[order.coach] = him;
        }
    }
    let head = format!(
        "  {:<18} {:>5} {:>7} {:>7} {:>7} {:>7} {:>8} {:>7} {:>7}",
        "", "talks", "deal", "over", "stays", "no", "a word", "told", "pushed"
    );
    for (at, name) in ["Your own players", "Recruits", "Transfers"].into_iter().enumerate() {
        println!("\n{name}, by your Negotiation and his\n{head}");
        for (o, (x, y)) in by.iter().zip(PAIRS) {
            row(&format!("{x:.0} and {y:.0}"), &o[at]);
        }
        // The same men under every pair.
        let same: Vec<u32> =
            by[0][at].pay.keys().copied().filter(|id| by.iter().all(|o| o[at].pay.contains_key(id))).collect();
        let sum = |o: &Out| same.iter().map(|id| o.pay[id]).sum::<f64>();
        let base = sum(&by[5][at]).max(1.0);
        println!("  what the same {} men cost, 10 and 10 as 100:", same.len());
        for (o, (x, y)) in by.iter().zip(PAIRS) {
            println!("    {x:.0} and {y:.0}: {:.1}", 100.0 * sum(&o[at]) / base);
        }
        println!("  by how he is with people (10 and 10)");
        for (rel, o) in &people {
            row(&format!("Relationships {rel:.0}"), &o[at]);
        }
        let mut whys: Vec<(&String, &usize)> = by[5][at].whys.iter().collect();
        whys.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (why, n) in whys.into_iter().take(6) {
            println!("  {n:>4} x \"... {why} ...\"");
        }
    }
    println!("\n{:.0} s", t0.elapsed().as_secs_f64());
}
