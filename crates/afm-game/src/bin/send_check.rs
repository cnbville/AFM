//! Sending a coach with orders (delegation step 5,
//! `world/front_office/errands.rs`), measured on a built world:
//!
//! `send_check <world file> [programs] [men a kind]` (defaults 6 and 60)
//! `send_check new <scale> <history years> <seed> <days> <world file to
//! write>` builds a small world on the stand-in first and plays it on from 1
//! January (8 days: the portal is open).
//!
//! At each of the biggest FBS programs you take the head job and the same
//! coach goes to the same men (recruits signing next, transfers in the
//! portal, your own players with a year left) under each pair of
//! Negotiation ratings, on the limit the sheet fills in and the promises it
//! ticks, each talk from the same start. Printed for each kind: how the
//! talks came out, and what the same men cost under each pair; then how
//! often things go wrong by how good he is with people. The best men in the
//! portal are a kind of their own: what the limit the sheet fills in gets you
//! there, and what they wanted over it.
//!
//! Then finding out what others offered (step 6, `front_office/asking.rs`):
//! the same men asked about by the same coach at three Negotiations, how many
//! schools he heard about, how often the real number is inside his range, how
//! wide that is, and the made-up offers and the leaks.
//!
//! `AFM_SEND_WHY=1` sends nobody: it prints what each transfer would need to
//! say yes today, beside the limit.

use afm_engine::numbers::money;
use afm_engine::same::Same;
use afm_engine::world::coach::Coach;
use afm_engine::world::data::Division;
use afm_engine::world::front_office::errands::{self as er, Errand, Goal, Kind, Order, State, Who};
use afm_engine::world::front_office::{asking, college, offer_read};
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
    /// What he wanted over your limit, each as a share of it.
    wants: Vec<f64>,
    /// His money in the text by school and man (two schools send to the same
    /// recruit), when there was new money in it.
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
                    Kind::Over => {
                        out.over += 1;
                        if let (Some(m), Some(l)) = (t.money, order.limit.filter(|l| *l > 0.0)) {
                            out.wants.push(m / l);
                        }
                    }
                    _ => out.deal += 1,
                }
                out.told += usize::from(t.told.is_some());
                out.extra += usize::from(!t.extra.is_empty());
                if let Some(m) = t.money {
                    out.pay.insert(n, m);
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

/// The kinds of men, the last one the best in the portal.
const KINDS: [(Who, &str); 4] = [
    (Who::Own, "Your own players"),
    (Who::Recruit, "Recruits"),
    (Who::Transfer, "Transfers"),
    (Who::Transfer, "The best in the portal"),
];

/// Up to `most` men of each kind somebody can be sent to today.
fn men(w: &World, j: usize, most: usize) -> Vec<(usize, usize, Order)> {
    let mut out: Vec<(usize, usize, Order)> = Vec::new();
    for (at, (kind, _)) in KINDS.into_iter().enumerate() {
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
            (if at == 2 { (x - starter).abs() } else { -x }, w.people[i].player.id)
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
                at,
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

/// What a transfer would need: how far your school leads the next one (or
/// trails it) with no money, at the limit the sheet fills in and at the most
/// he is heard up to, beside the lead he wants before he says yes.
fn what_it_takes(w: &mut World, i: usize, j: usize, limit: f64, at: usize) {
    let p = &w.people[i].player;
    let (id, pos, ovr) = (p.id, p.position, p.overall());
    let top = asking::most_named(w, i, j);
    if college::portal_offer(w, id, None, None).is_err() {
        return;
    }
    let read = |n: f64| offer_read::read(w, i, j, Some(n), 0.0);
    let (Some(none), Some(mid), Some(most)) = (read(0.0), read(limit), read(top)) else { return };
    let (mut lo, mut hi) = (0.0, top);
    for _ in 0..20 {
        let m = 0.5 * (lo + hi);
        if read(m).is_some_and(|r| r.commits()) { hi = m } else { lo = m }
    }
    let yes = if most.commits() { money(hi) } else { "no number".into() };
    println!(
        "  {} {pos:?} {ovr:.0}: yes at {yes}; {:+.2} with no money, {:+.2} at {}, {:+.2} at {}, wants {:.2}; next {} at {}",
        KINDS[at].1,
        none.lead,
        mid.lead,
        money(limit),
        most.lead,
        money(top),
        none.bar,
        none.next.map_or("nobody", |k| w.program_name(k)),
        money(none.next_money),
    );
}

/// What a coach finds out about the same men.
#[derive(Default)]
struct Ask {
    men: usize,
    schools: usize,
    heard: usize,
    /// Schools with money he put a range on, the real number inside it, and
    /// how wide the ranges are over it.
    paid: usize,
    inside: usize,
    width: f64,
    /// The men whose best real offer he has inside his highest range.
    best: usize,
    fake: usize,
    fooled: usize,
    /// The men some school knows about afterwards.
    leaks: usize,
}

fn ask(w: &World, i: usize, j: usize, coach: usize, a: &mut Ask) {
    let real = asking::truth(w, i, j);
    if real.is_empty() {
        return;
    }
    let order = Order { coach, goal: Goal::Offers, how: er::How::Around, ..Order::default() };
    let e = Errand { player: w.people[i].player.id, program: j, order, ..Errand::default() };
    let f = asking::find_out(w, &e, i, j);
    let of = |k: usize| real.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1);
    a.men += 1;
    a.schools += f.heard.len() + f.silent.len();
    a.heard += f.heard.len();
    for h in f.heard.iter().filter(|h| of(h.school) >= 1_000.0) {
        a.paid += 1;
        a.inside += usize::from(h.lo <= of(h.school) && of(h.school) <= h.hi);
        a.width += (h.hi - h.lo) / of(h.school);
    }
    let most = real.iter().take(asking::SCHOOLS).map(|x| x.1).fold(0.0, f64::max);
    a.best += usize::from(f.heard.first().is_some_and(|h| h.lo <= most && most <= h.hi));
    // A number well past the best real one is the made-up offer.
    let believed = f.heard.first().is_some_and(|h| h.lo > most * 1.05 && 0.5 * (h.lo + h.hi) > most * 1.2);
    a.fake += usize::from(f.doubted.is_some() || believed);
    a.fooled += usize::from(believed);
    a.leaks += usize::from(!f.knows.is_empty());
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

/// A small world with the portal open, written to a file.
fn build(a: &[String]) {
    let n = |k: usize| a[k].parse::<f64>().expect("a number");
    let mut w = World::new(afm_engine::world::WorldOptions {
        scale: n(2),
        history_years: n(3) as u32,
        seed: n(4) as u32,
        engine_from: Some(2100),
        stop_jan1: true,
        ..Default::default()
    });
    for _ in 0..n(5) as u32 {
        w.advance_day();
    }
    afm_engine::save::write_world(&w, Path::new(&a[6]), "send", "send", None).expect("write the world");
    println!("{} written to {}", afm_engine::calendar::date_text(w.today), a[6]);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    if a[1] == "new" {
        return build(&a);
    }
    let schools: usize = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(6);
    let most: usize = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(60);
    let world = afm_engine::save::open_world(Path::new(&a[1])).expect("a world file");
    println!("{} ({:.0} s to open)", afm_engine::calendar::date_text(world.today), t0.elapsed().as_secs_f64());
    let mut js: Vec<usize> = (0..world.programs.len())
        .filter(|&j| world.programs[j].division == Division::FBS && !world.programs[j].roster.is_empty())
        .collect();
    js.sort_by(|&x, &y| world.programs[y].prestige.same_cmp(&world.programs[x].prestige).then(x.cmp(&y)));
    drop(world);
    let mut asks: Vec<(f64, Ask)> = [4.0, 10.0, 18.0].map(|x| (x, Ask::default())).into();
    let mut by: Vec<[Out; 4]> = vec![Default::default(); PAIRS.len()];
    let mut people: Vec<(f64, [Out; 4])> = [3.0, 10.0, 17.0].map(|x| (x, Default::default())).into();
    let mut known = BTreeMap::new();
    let why = std::env::var_os("AFM_SEND_WHY").is_some();
    for &j in js.iter().step_by((js.len() / schools.max(1)).max(1)).take(schools) {
        let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("a world file");
        w.start_career(&you(), Job::College(j), 7);
        college::ready(&mut w);
        let me = w.career.as_ref().expect("a career").coach;
        let list = men(&w, j, most);
        println!("{}: {} men", w.program_name(j), list.len());
        for (k, (at, i, order)) in list.iter().enumerate() {
            let at = *at;
            let n = (j * 1000 + k) as u32;
            if why {
                if at > 1 {
                    what_it_takes(&mut w, *i, j, order.limit.unwrap_or(0.0), at);
                }
                continue;
            }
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
            if at > 0 {
                for (neg, a) in &mut asks {
                    tune(&mut w, order.coach, *neg, 10.0, &mut known);
                    ask(&w, *i, j, order.coach, a);
                }
            }
            w.coaches[order.coach] = him;
        }
    }
    if why {
        return;
    }
    let head = format!(
        "  {:<18} {:>5} {:>7} {:>7} {:>7} {:>7} {:>8} {:>7} {:>7}",
        "", "talks", "deal", "over", "stays", "no", "a word", "told", "pushed"
    );
    for (at, name) in KINDS.into_iter().map(|k| k.1).enumerate() {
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
        let mut over = by[5][at].wants.clone();
        over.sort_by(|a, b| a.same_cmp(b));
        if let (Some(mid), Some(top)) = (over.get(over.len() / 2), over.get(over.len() * 9 / 10)) {
            println!("  over your limit: he wants {mid:.2} times it, one in ten {top:.2} or more");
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
    println!("\nFinding out what others offered, by his Negotiation");
    println!(
        "  {:>4} {:>6} {:>7} {:>7} {:>7} {:>7} {:>8} {:>8} {:>7}",
        "", "men", "heard", "inside", "width", "best", "made up", "believed", "leaks"
    );
    for (neg, a) in &asks {
        let p = |x: usize, n: usize| 100.0 * x as f64 / n.max(1) as f64;
        println!(
            "  {neg:>4.0} {:>6} {:>6.0}% {:>6.0}% {:>6.0}% {:>6.0}% {:>7.1}% {:>7.0}% {:>6.1}%",
            a.men,
            p(a.heard, a.schools),
            p(a.inside, a.paid),
            100.0 * a.width / a.paid.max(1) as f64,
            p(a.best, a.men),
            p(a.fake, a.men),
            p(a.fooled, a.fake),
            p(a.leaks, a.men),
        );
    }
    println!("\n{:.0} s", t0.elapsed().as_secs_f64());
}
