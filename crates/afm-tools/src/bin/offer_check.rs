//! What AI clubs offer for a man when you shop him (2027-01-02: contenders
//! offered a fourth, a sixth and a seventh for a good quarterback with two
//! years left). Each club in turn puts each of its men on the open market
//! and every other club answers, as in the trade finder.
//!
//! Usage: offer_check <world file> [QB,WR,...|all] [out.csv]
//! `offer_check play <world file> <folder> <YYYY-MM-DD,...>` plays the world
//! on (stand-in games) and writes it on each of those mornings. `offer_check
//! starters <world file> [QB,...]` prints who starts where, with his deal
//! and his club's room, `offer_check clubs <world file>` what each club has to
//! pay with, `offer_check ask ...` what one offer comes to for both clubs and
//! `offer_check push ...` what clubs answer when you ask for more.

use afm_engine::calendar::Date;
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::front_office::deals;
use afm_engine::world::front_office::finder::{self, State};
use afm_engine::world::pro::handshake::first_year;
use afm_engine::world::pro::{bargain, market, money, office::Mode, trades};
use rayon::prelude::*;
use std::io::Write;
use std::path::Path;

fn mode(w: &World, t: usize) -> &'static str {
    match w.clubs[t].office.mode {
        Mode::Contend => "contend",
        Mode::Middle => "middle",
        Mode::Rebuild => "rebuild",
    }
}

/// Plays the world on to each of the days and writes it there.
fn play(a: &[String]) {
    let mut w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    w.options.engine_from = Some(2100);
    afm_engine::debug::hs_stand_in(&mut w);
    let mut days: Vec<Date> = a[4]
        .split(',')
        .map(|d| {
            let v: Vec<u32> = d.split('-').map(|x| x.parse().expect("YYYY-MM-DD")).collect();
            Date::ymd(v[0] as i32, v[1], v[2])
        })
        .collect();
    days.sort();
    let t = std::time::Instant::now();
    for d in days {
        while w.today < d {
            w.advance_day();
        }
        let (y, m, day) = w.today.parts();
        let to = Path::new(&a[3]).join(format!("{y}-{m:02}-{day:02}.afmworld"));
        afm_engine::save::write_world(&w, &to, "offer_check", "", None).expect("the world file");
        println!("{to:?} after {:.0} s, a trade counts for {}", t.elapsed().as_secs_f64(), first_year(&w));
    }
}

/// What each club can pay with: its plan, its room for a man this year and
/// the rounds of the picks it holds in each of the next three drafts.
fn clubs(a: &[String]) {
    let w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    let cap = money::price_cap(first_year(&w));
    let first = (0..w.nfl.len()).flat_map(|t| deals::picks_of(&w, t)).map(|p| p.year).min().unwrap_or(w.year);
    for t in 0..w.nfl.len() {
        let picks = deals::picks_of(&w, t);
        let held: Vec<String> = (first..first + 3)
            .map(|y| {
                let mut r: Vec<u32> = picks.iter().filter(|p| p.year == y).map(|p| p.round).collect();
                r.sort_unstable();
                format!("{y}: {}", r.iter().map(u32::to_string).collect::<Vec<_>>().join(" "))
            })
            .collect();
        println!(
            "{:<22} {:<8} room {:>5.1}%  {}",
            w.nfl[t].name,
            mode(&w, t),
            100.0 * deals::room_for(&w, t) / cap,
            held.join("  ")
        );
    }
}

/// What a man goes for when his club puts him up today: every club with a
/// place for him bids, and the price lands where two AI clubs' talks put it
/// (`trades::close_deal`), here in picks alone. The club that gets him and
/// what it gives; `None` when nobody pays what his club asks.
fn sold(w: &World, t: usize, i: usize) -> Option<(usize, bargain::Package)> {
    let bids = trades::shopped(w, w.today, usize::MAX, t, i);
    let first = bids.first()?;
    let (b, top) = (first.club, first.top);
    let ask = 1.05 * bargain::reservation(w, t, i).max(8.0);
    let split = ask + (top - ask) * (0.5 + 0.3 * (bargain::style(w, t).haggle - bargain::style(w, b).haggle));
    let next = bids.get(1).map_or(0.0, |x| 1.03 * bargain::priced(w, b, i, &x.best));
    let least = (0.95 * ask).max(bids.get(1).map_or(0.0, |x| x.best.worth));
    let lim = bargain::Limits { change: true, least, top, ..Default::default() };
    let price = split.max(next).min(top);
    let built = bargain::build(w, b, t, i, price, lim).filter(|p| p.worth >= least);
    Some((b, built.unwrap_or_else(|| first.best.clone())))
}

/// Who starts where at a position, by rating, with his deal and his club's
/// room for a man it trades for today.
fn starters(a: &[String]) {
    let w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    let year = first_year(&w);
    for name in a.get(3).map_or("QB", String::as_str).split(',') {
        let pos = *Position::ALL.iter().find(|p| p.name() == name).expect("a position");
        let ladder = &w.market.ladder[pos.index()];
        println!("{name}: veterans' ladder {:?}", ladder.iter().take(40).map(|x| x.round() as i32).collect::<Vec<_>>());
        let mut rows: Vec<(f64, String)> = Vec::new();
        for t in 0..w.clubs.len() {
            let mut men: Vec<usize> =
                w.clubs[t].roster.iter().copied().filter(|&i| w.people[i].player.position == pos).collect();
            men.sort_by(|&x, &y| w.people[y].player.overall().same_cmp(&w.people[x].player.overall()));
            let room = 100.0 * deals::room_for(&w, t) / money::price_cap(year);
            for (k, &i) in men.iter().take(2).enumerate() {
                let p = &w.people[i];
                let c = p.pro.as_ref().unwrap();
                let cons = market::consensus(&w, i);
                let deal = c.contract.as_ref().map_or("none".to_string(), |k| {
                    format!("{:?} to {} at {:.1}%", k.kind, k.last_year(), 100.0 * k.apy() / money::price_cap(w.year))
                });
                rows.push((
                    p.player.overall(),
                    format!(
                        "{:.1} seen {:.1} {} {} {} ({}, room {room:.1}%) no. {}: {deal}",
                        p.player.overall(),
                        cons,
                        p.player.age,
                        p.name,
                        w.nfl[t].name,
                        mode(&w, t),
                        k + 1
                    ),
                ));
            }
        }
        rows.sort_by(|x, y| y.0.same_cmp(&x.0));
        for (k, r) in rows.iter().enumerate() {
            println!("{:>3} {}", k + 1, r.1);
        }
    }
}

/// What one offer comes to for both clubs, and what every other club makes
/// of the man: `offer_check ask <world> <your club> <their club> <your man>
/// <their picks: 2026-1,2026-2,...>`.
fn ask(a: &[String]) {
    let mut w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    let club = |n: &str| w.nfl.iter().position(|t| t.name.contains(n)).expect("a club");
    let (me, them) = (club(&a[3]), club(&a[4]));
    let i = *w.clubs[me].roster.iter().find(|&&i| w.people[i].name.contains(&a[5])).expect("a man of yours");
    let picks: Vec<deals::Pick> = a[6]
        .split(',')
        .map(|x| {
            let (y, r) = x.split_once('-').expect("year-round");
            let (y, r): (i32, u32) = (y.parse().unwrap(), r.parse().unwrap());
            deals::picks_of(&w, them)
                .into_iter()
                .find(|p| p.year == y && p.round == r && p.orig == them)
                .expect("their pick")
        })
        .collect();
    for t in [me, them] {
        let man = trades::player_price(&w, t, i);
        let each: Vec<f64> = picks.iter().map(|p| deals::pick_points(&w, t, p)).collect();
        println!(
            "{} ({}, GM {} on the {} chart, trust {:.2}): {} {man:.0}; the picks {:.0} {each:.0?}",
            w.nfl[t].name,
            mode(&w, t),
            w.clubs[t].office.gm.name,
            if w.clubs[t].office.gm.classic_chart { "classic" } else { "flat" },
            w.clubs[t].office.owner.trust,
            w.people[i].name,
            each.iter().sum::<f64>()
        );
    }
    let pos = w.people[i].player.position;
    let mut rows: Vec<(f64, String)> = (0..w.clubs.len())
        .map(|t| {
            let v = trades::player_price(&w, t, i);
            let mut men: Vec<(f64, String)> = w.clubs[t]
                .roster
                .iter()
                .filter(|&&j| j != i && w.people[j].player.position == pos)
                .map(|&j| {
                    let k = w.people[j].pro.as_ref().and_then(|c| c.contract.as_ref());
                    (market::consensus(&w, j), format!("{:.1} to {}", market::consensus(&w, j), k.map_or(0, |k| k.last_year())))
                })
                .collect();
            men.sort_by(|x, y| y.0.same_cmp(&x.0));
            let men: Vec<String> = men.into_iter().take(3).map(|x| x.1).collect();
            let room = 100.0 * deals::room_for(&w, t) / money::price_cap(first_year(&w));
            let y = afm_engine::world::pro::price::why(&w, t, i);
            let adds: Vec<String> = y.adds.iter().map(|x| format!("{x:.0}")).collect();
            (
                v,
                format!(
                    "{v:>6.0} {} ({}), reads him {:.1}, going {:.1}%, place {:.2} of the top, adds {} a season, paid {:.1}% over, doctors off {:.0}%, room {room:.1}%, has {men:?}",
                    w.nfl[t].name, mode(&w, t), y.read, 100.0 * y.pay, y.place / y.top, adds.join("/"), 100.0 * y.over, 100.0 * y.cut
                ),
            )
        })
        .collect();
    rows.sort_by(|x, y| y.0.same_cmp(&x.0));
    println!(
        "the league reads him {:.1}, his consensus is {:.1}",
        afm_engine::world::pro::price::why(&w, me, i).league,
        market::consensus(&w, i)
    );
    for r in rows {
        println!("{}", r.1);
    }
    // Their GM's answer to you, and to you with one pick less.
    let id = w.people[i].player.id;
    sit(&mut w, me);
    for n in (1..=picks.len()).rev() {
        let p = deals::Proposal {
            other: them,
            give: deals::Side { players: vec![id], picks: vec![] },
            get: deals::Side { players: vec![], picks: picks[..n].to_vec() },
            conditional: None,
        };
        let list: Vec<String> = picks[..n].iter().map(|x| format!("{} round {}", x.year, x.round)).collect();
        println!(
            "{} for {}: {}",
            w.people[i].name,
            list.join(", "),
            deals::evaluate(&w, &p).map_or_else(|e| e, |x| x.text)
        );
    }
}

/// Puts you in charge of club `me`, as a new career does.
fn sit(w: &mut World, me: usize) {
    let you: afm_engine::world::seat::You = serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "ability": afm_engine::world::ten::Ability::all(12.0), "contacts": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
    }))
    .expect("a coach");
    w.start_career(&you, afm_engine::world::seat::Job::Nfl(me), 7);
}

/// Pushes every club that offers for your men, the way a seat does: a rival
/// offers more (when one does), your own counter with its best pick on top of
/// what it offers, then "more", twice: `offer_check push <world> <your club>
/// <men to shop, or a name> [out.txt]`. Prints each answer with its points on
/// your chart and, at the end, how often a club that moved kept what it had on
/// the table, how many picks it came with and how often the biggest pick of
/// its last offer was gone.
fn push(a: &[String]) {
    let mut w = afm_engine::save::open_world(Path::new(&a[2])).expect("read the world");
    let me = w.nfl.iter().position(|t| t.name.contains(a[3].as_str())).expect("a club");
    sit(&mut w, me);
    let mut men: Vec<(f64, usize)> = w.clubs[me]
        .roster
        .iter()
        .copied()
        .filter(|&i| finder::eligible(&w, i).is_ok())
        .map(|i| (market::consensus(&w, i), i))
        .collect();
    men.sort_by(|x, y| y.0.same_cmp(&x.0).then(x.1.cmp(&y.1)));
    let men: Vec<usize> = match a[4].parse::<usize>() {
        Ok(n) => men.into_iter().take(n).map(|x| x.1).collect(),
        Err(_) => {
            men.into_iter().map(|x| x.1).filter(|&i| a[4].split(',').any(|n| w.people[i].name.contains(n))).collect()
        }
    };
    #[derive(Default)]
    struct Count {
        asked: usize,
        up: usize,
        held: usize,
        ended: usize,
        dropped: usize,
        less: usize,
        lost: usize,
        before: usize,
        after: usize,
        small: usize,
    }
    let mut by: [Count; 3] = Default::default();
    for i in men {
        let (id, name) = (w.people[i].player.id, w.people[i].name.clone());
        if let Err(e) = finder::start(&mut w, id, true, finder::Ask::Best, vec![], 0.0, false) {
            println!("{name}: {e}");
            continue;
        }
        if let Some((d, m)) = finder::shop(&w, id).and_then(|s| s.replies_at) {
            w.run_to(d, m);
        }
        let now = |w: &World| -> Vec<(usize, bargain::Package)> {
            let s = finder::shop(w, id).unwrap();
            let mut v: Vec<(usize, bargain::Package)> = s
                .bids
                .iter()
                .filter(|b| b.state == State::Offer)
                .filter_map(|b| Some((b.club, b.package.clone()?)))
                .collect();
            v.sort_by(|x, y| y.1.worth.same_cmp(&x.1.worth).then(x.0.cmp(&y.0)));
            v
        };
        let offers = now(&w);
        println!(
            "\n{name}, {} {}, seen {:.1}, {} offers, worth {:.0} to you",
            w.people[i].player.age,
            w.people[i].player.position.name(),
            market::consensus(&w, i),
            offers.len(),
            trades::player_price(&w, me, i)
        );
        let clubs: Vec<usize> = offers.iter().take(6).map(|x| x.0).collect();
        for &c in clubs.iter().rev() {
            let find = |w: &World| now(w).into_iter().find(|x| x.0 == c).map(|x| x.1);
            let Some(mut was) = find(&w) else { continue };
            println!("   {} first: {:.0} for {}", w.nfl[c].name, was.worth, finder::package_words(&w, &was, c));
            for k in 0..4 {
                let best = now(&w).into_iter().find(|x| x.0 != c).map(|x| x.0);
                let told = if k == 0 {
                    match best {
                        Some(r) if finder::rival(&mut w, id, c, r, false).is_ok() => {
                            format!("the {} offer more", w.nfl[r].name)
                        }
                        _ => continue,
                    }
                } else if k == 1 {
                    let pts = |p: &deals::Pick| deals::pick_points(&w, me, p);
                    let rest = deals::picks_of(&w, c).into_iter().filter(|p| !was.picks.contains(p));
                    let Some(best) = rest.max_by(|x, y| pts(x).same_cmp(&pts(y))) else { continue };
                    let mut want = finder::Wanted::of(&was);
                    want.picks.push(best);
                    if finder::counter(&mut w, id, c, Some(&want)).is_err() {
                        break;
                    }
                    format!("with {} too", deals::pick_words(&w, &best))
                } else {
                    if finder::counter(&mut w, id, c, None).is_err() {
                        break;
                    }
                    "more".to_string()
                };
                let n = &mut by[k.min(2)];
                n.asked += 1;
                let pts = |p: &deals::Pick| deals::pick_points(&w, me, p);
                match find(&w) {
                    None => {
                        let gone = finder::shop(&w, id).unwrap().bids.iter().find(|b| b.club == c).unwrap();
                        if gone.state == State::Dropped {
                            n.dropped += 1
                        } else {
                            n.ended += 1
                        }
                        println!("      {told}: {:?}", gone.state);
                        break;
                    }
                    Some(pk) if pk == was => {
                        n.held += 1;
                        println!("      {told}: holds");
                    }
                    Some(pk) => {
                        n.up += 1;
                        n.less += usize::from(pk.worth < was.worth);
                        let top = was.picks.iter().max_by(|x, y| pts(x).same_cmp(&pts(y)));
                        n.lost += usize::from(top.is_some_and(|t| pk.picks.iter().all(|p| pts(p) < pts(t) - 1e-6)));
                        n.before += was.picks.len();
                        n.after += pk.picks.len();
                        n.small += pk.picks.iter().filter(|p| pts(p) < 0.05 * pk.worth).count();
                        println!("      {told}: {:.0} for {}", pk.worth, finder::package_words(&w, &pk, c));
                        was = pk;
                    }
                }
            }
        }
        let _ = finder::close(&mut w, id);
    }
    for (what, n) in ["a rival offers more", "your own counter", "more"].iter().zip(&by) {
        let up = n.up.max(1) as f64;
        println!(
            "\n{what}: {} asked, {} moved up ({} to less on your chart, {} without the best pick of the last offer), {} held, {} ended, {} dropped out; picks {:.1} before, {:.1} after, {:.1} of them under a twentieth of the offer",
            n.asked,
            n.up,
            n.less,
            n.lost,
            n.held,
            n.ended,
            n.dropped,
            n.before as f64 / up,
            n.after as f64 / up,
            n.small as f64 / up
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "play" => return play(&a),
        "starters" => return starters(&a),
        "ask" => return ask(&a),
        "push" => return push(&a),
        "clubs" => return clubs(&a),
        _ => {}
    }
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("read the world");
    let want = a.get(2).map_or("QB", String::as_str).to_string();
    println!("{:?}, season {}, {} people", w.today, w.year, w.people.len());
    if a.iter().any(|x| x == "open") {
        w.start_open_development();
    }
    println!("open development: {}", w.open_development());
    let year = first_year(&w);
    let cap = money::price_cap(w.year);
    println!("a trade today counts for {year}; cap {:.1}M", cap / 1e6);
    let men: Vec<(usize, usize)> = (0..w.clubs.len())
        .flat_map(|t| w.clubs[t].roster.iter().map(move |&i| (t, i)).collect::<Vec<_>>())
        .filter(|&(_, i)| want == "all" || want.split(',').any(|p| p == w.people[i].player.position.name()))
        .filter(|&(t, i)| {
            let c = w.people[i].pro.as_ref().unwrap();
            c.contract.as_ref().is_some_and(|k| k.team == t && k.last_year() >= year)
        })
        .collect();
    println!("{} men", men.len());
    let rows: Vec<(f64, String, String)> = men
        .par_iter()
        .map(|&(t, i)| {
            let p = &w.people[i];
            let pos: Position = p.player.position;
            let c = p.pro.as_ref().unwrap();
            let k = c.contract.as_ref().unwrap();
            let cons = market::consensus(&w, i);
            let g = market::market_grade(&w, pos, cons);
            let going = market::going_share(&w, w.year, pos, g) * market::decline(pos, p.player.age);
            let left = k.last_year() - year + 1;
            let pay: Vec<String> = (year..=k.last_year())
                .map(|y| {
                    let v = k.year(y).map_or(0.0, |x| x.base + x.roster_bonus + x.workout + x.per_game);
                    format!("{:.1}", 100.0 * v / money::price_cap(y))
                })
                .collect();
            let own = trades::player_price(&w, t, i);
            let res = bargain::reservation(&w, t, i);
            let ladder = &w.market.ladder[pos.index()];
            let rank = ladder.partition_point(|&x| x > cons) + 1;
            let q = finder::quotes(&w, t, i, false);
            let mut live: Vec<&finder::Bid> = q.iter().filter(|b| b.state == State::Waiting).collect();
            live.sort_by(|x, y| y.bid.same_cmp(&x.bid));
            let mut tops: Vec<(f64, usize)> = q.iter().map(|b| (b.top, b.club)).collect();
            tops.sort_by(|x, y| y.0.same_cmp(&x.0));
            let no_trade = if k.no_trade { " no-trade" } else { "" };
            let mut text = format!(
                "{} {} {} {} ({}), rating {:.0} seen {:.1} grade {:.0} rank {}, going {:.1}% of the cap, {} left at {} ({:?}{}), draft {:?}\n   own price {:.0}, walk-away {:.0} {:?}",
                p.name, p.player.age, pos.name(), w.nfl[t].name, mode(&w, t), p.player.overall(), cons, g, rank, 100.0 * going,
                left, pay.join("/"), k.kind, no_trade, c.draft.map(|d| (d.0, d.2)), own, res, bargain::leverage(&w, t, i).1
            );
            for b in live.iter().take(6) {
                text += &format!(
                    "\n      {:<12} {:<8} upgrade {:>5.1} top {:>5.0} aim {:>5.0} bid {:>5.0}: {}",
                    w.nfl[b.club].name, mode(&w, b.club), bargain::upgrade(&w, b.club, i), b.top, b.aim, b.bid,
                    b.package.as_ref().map_or("nothing".into(), |pk| finder::package_words(&w, pk, b.club))
                );
            }
            let mut why: std::collections::BTreeMap<String, usize> = Default::default();
            for b in &q {
                if let State::Passed(x) = &b.state {
                    *why.entry(x.clone()).or_default() += 1;
                }
            }
            text += &format!("\n      {} bid, passes {why:?}", live.len());
            let need = live.iter().filter(|b| bargain::upgrade(&w, b.club, i) >= 2.0).count();
            // How the best first offer is built: its picks on the classic
            // chart where each is expected to fall, biggest first.
            let first = live.first().and_then(|b| b.package.as_ref());
            let chart = |x: &deals::Pick| trades::league_pick(&w, x);
            let all = |pk: &bargain::Package| {
                pk.picks.iter().map(chart).sum::<f64>() - pk.change.as_ref().map_or(0.0, chart)
            };
            let mut picks: Vec<f64> = first.map_or(vec![], |pk| pk.picks.iter().map(chart).collect());
            picks.sort_by(|x, y| y.same_cmp(x));
            // What he goes for when his club puts him up (`sold`), in picks on
            // the same chart, and how that deal is built.
            let deal = sold(&w, t, i);
            let mut given: Vec<f64> = deal.iter().flat_map(|x| &x.1.picks).map(chart).collect();
            given.sort_by(|x, y| y.same_cmp(x));
            let shape = format!(
                "{},{},{},{:.1},{:.1},{},{},{}",
                picks.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join("/"),
                first.map_or(0, |pk| pk.back.len()),
                first.map_or(0, |pk| usize::from(pk.change.is_some())),
                first.map_or(0.0, all),
                deal.as_ref().map_or(0.0, |x| all(&x.1)),
                given.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join("/"),
                deal.as_ref().map_or(0, |x| usize::from(x.1.change.is_some())),
                deal.as_ref().map_or("", |x| w.nfl[x.0].name),
            );
            let csv = format!(
                "{},{},{},{},{},{:.1},{:.1},{:.1},{},{:.4},{},{},{:?},{:.1},{:.1},{},{},{:.1},{:.1},{:.1},{:.1},{:.1},{shape}",
                p.player.id, p.player.age, pos.name(), w.nfl[t].name, mode(&w, t), p.player.overall(), cons, g, rank, going, left,
                pay.join("/"), k.kind, own, res, live.len(), need,
                live.first().map_or(0.0, |b| b.bid), live.get(1).map_or(0.0, |b| b.bid),
                tops.first().map_or(0.0, |x| x.0), tops.get(1).map_or(0.0, |x| x.0), tops.get(tops.len() / 2).map_or(0.0, |x| x.0),
            );
            (going, text, csv)
        })
        .collect();
    let mut rows = rows;
    rows.sort_by(|x, y| y.0.same_cmp(&x.0).then(x.2.cmp(&y.2)));
    if let Some(out) = a.get(3).filter(|x| x.ends_with(".csv")) {
        let mut f = std::fs::File::create(out).expect("the file");
        writeln!(f, "id,age,pos,club,mode,rating,seen,grade,rank,going,left,pay,kind,own,walk,bids,needy,bid1,bid2,top1,top2,topmid,picks,back,change,worth,sale,given,late,buyer").unwrap();
        for r in &rows {
            writeln!(f, "{}", r.2).unwrap();
        }
    }
    for r in rows.iter().take(if want == "all" { 60 } else { 200 }) {
        println!("{}", r.1);
    }
}
