//! V14, where the money goes. In the NFL: every cap number on your books
//! for a league year as a block by position group, sized by the hit and
//! shaded by the years left, dead money and open space beside them, and a
//! player's deal with what cutting or trading him does. In college: the
//! NIL budget the same way (each player's deal for the money year, what's
//! promised to recruits and portal targets, what's left) and the
//! scholarships against the limit. A high school has neither.

use afm_engine::calendar::{Date, Level as CalLevel};
use afm_engine::positions::Position;
use afm_engine::world::counts;
use afm_engine::world::front_office::college as desk;
use afm_engine::world::pro::{self, money};
use afm_engine::world::{Stage, World, ncaa};
use serde_json::{Value, json};

use crate::Reply;
use crate::reads;
use crate::views::{self, TeamRef};

/// The position groups the blocks sit in, as a cap sheet groups them.
const GROUPS: [&str; 9] = ["QB", "EDGE and DT", "Offensive line", "WR", "CB", "LB", "S", "RB and TE", "Kicking"];

fn group(p: Position) -> usize {
    match p {
        Position::QB => 0,
        Position::EDGE | Position::DT => 1,
        Position::OT | Position::IOL => 2,
        Position::WR => 3,
        Position::CB => 4,
        Position::LB => 5,
        Position::S => 6,
        Position::RB | Position::TE => 7,
        Position::K | Position::P | Position::LS => 8,
    }
}

pub fn board(w: &World, args: &Value) -> Reply {
    match views::mine(w) {
        Some(TeamRef::Nfl(t)) => nfl(w, t, args),
        Some(TeamRef::College(j)) => college(w, j),
        Some(TeamRef::Other(_)) => {
            Ok(json!({ "level": "none", "why": "Your league's books aren't kept in the game." }))
        }
        Some(_) => Ok(json!({ "level": "none", "why": "A high school has no cap and no NIL budget to set." })),
        None => Err("Start a career first.".into()),
    }
}

/// Your staff's overall read of one of your players.
fn read_of(w: &World, i: usize, _t: TeamRef) -> Value {
    reads::overall(w, i).json()
}

fn nfl(w: &World, t: usize, args: &Value) -> Reply {
    let first = w.season_now();
    let year = args.get("year").and_then(Value::as_i64).map_or(first, |y| y as i32).clamp(first, first + 4);
    let today = w.today;
    let club = &w.clubs[t];
    let mut blocks: Vec<Value> = Vec::new();
    let mut ending: Vec<(f64, usize)> = Vec::new();
    // The biggest cap number at each position across the league this year,
    // for the bar under a player's hit.
    let mut top = [0.0f64; 14];
    for c in &w.clubs {
        for &i in &c.roster {
            let p = &w.people[i];
            if let Some(k) = p.pro.as_ref().and_then(|x| x.contract.as_ref()) {
                let h = k.cap_hit(year);
                let s = &mut top[p.player.position as usize];
                *s = s.max(h);
            }
        }
    }
    let cap = money::price_cap(year);
    let capped = money::capped(year);
    // The offseason rule of 51 (`pro::payroll`): until the first game only
    // the 51 biggest cap hits count. The 51st biggest, and how many at it
    // still count.
    let top51 = money::cap_books(year) && (year > w.year || (year == w.year && today < w.dates.nfl_kickoff));
    let mut hits: Vec<f64> = club
        .roster
        .iter()
        .filter_map(|&i| w.people[i].pro.as_ref()?.contract.as_ref())
        .filter(|k| k.team == t && k.last_year() >= year)
        .map(|k| k.cap_hit(year))
        .collect();
    hits.sort_by(|a, b| b.total_cmp(a));
    let (bar, mut at_bar) = match hits.get(50) {
        Some(&h) if top51 => (h, hits.iter().take(51).filter(|&&x| x == h).count()),
        _ => (f64::NEG_INFINITY, usize::MAX),
    };
    let mut order: Vec<usize> = club.roster.clone();
    order.sort_by(|&a, &b| {
        let hit =
            |i: usize| w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).map_or(0.0, |k| k.cap_hit(year));
        hit(b).total_cmp(&hit(a))
    });
    // From June 1 to the Super Bowl every release and trade splits its dead
    // money over two league years by itself (`pro::after_june1`), and a
    // club has two post-June 1 designations a year from 2011.
    let split = year == first && pro::after_june1(w, today);
    let used = w.front_office.nfl.june1.iter().filter(|x| x.1 == year).count();
    let june1_open = !split && !(year >= 2011 && year == first && used >= 2);
    let mut outside = 0.0;
    for &i in &order {
        let p = &w.people[i];
        let Some(c) = p.pro.as_ref() else { continue };
        // A deal's void years past its last real year are no cap hit of
        // his: they fall on the books as dead money (below).
        let Some(k) = c.contract.as_ref().filter(|k| k.team == t && k.last_year() >= year) else { continue };
        let Some(y) = k.year(year) else { continue };
        let hit = y.cap_hit();
        if hit <= 0.0 {
            continue;
        }
        let left = (k.last_year() - year + 1).max(0);
        if k.last_year() == year {
            ending.push((hit, i));
        }
        let cut = pro::release::if_cut_in(w, i, year, today, split).unwrap_or_default();
        let later = pro::release::if_cut_in(w, i, year, today, true).unwrap_or_default();
        // A trade leaves the bonus still to count here (`trades::kept_bonus`):
        // all of it this year, or this year's share now and the rest next
        // year once June 1 has passed; the salary to come and its guarantees
        // go with him, the pay he has had this year stays.
        let share =
            |pick: &dyn Fn(i32) -> bool| k.years.iter().filter(|x| pick(x.year)).map(|x| x.proration).sum::<f64>();
        let (kept, trade_later) =
            if split { (share(&|y| y == year), share(&|y| y > year)) } else { (share(&|y| y >= year), 0.0) };
        let trade_now = kept + k.paid_in(year).pay();
        let mut moves = vec![
            json!({ "k": "Cut now", "saves": cut.saves.round(), "now": cut.now.round(), "later": cut.later.round(), "termination": cut.termination.round() }),
        ];
        if june1_open {
            moves.push(json!({ "k": "Cut after 1 June", "saves": later.saves.round(), "now": later.now.round(), "later": later.later.round() }));
        }
        moves.push(json!({ "k": "Trade now", "saves": (hit - trade_now).round(), "now": trade_now.round(), "later": trade_later.round(), "noTrade": k.no_trade }));
        let pos = p.player.position;
        let counts = hit > bar || (hit == bar && at_bar > 0);
        if hit == bar && at_bar > 0 {
            at_bar -= 1;
        }
        if !counts {
            outside += hit;
        }
        blocks.push(json!({
            "id": p.player.id,
            "counts": counts,
            "name": p.name,
            "pos": pos.name(),
            "group": group(pos),
            "age": p.age_on(w.today),
            "hit": hit.round(),
            "pct": (1000.0 * hit / cap).round() / 10.0,
            "left": left,
            "through": k.last_year(),
            "salary": y.base.round(),
            "bonus": y.proration.round(),
            "bonusShare": if hit > 0.0 { (100.0 * y.proration / hit).round() } else { 0.0 },
            "gtd": k.guaranteed_left(year, today).round(),
            "topAtPos": top[pos as usize].round(),
            "read": read_of(w, i, TeamRef::Nfl(t)),
            "kind": format!("{:?}", k.kind),
            "squad": c.status == pro::Status::PracticeSquad,
            "moves": moves,
        }));
    }
    let mut dead: Vec<Value> = club
        .dead
        .iter()
        .filter(|d| d.year == year && d.amount > 0.0)
        .map(|d| {
            let at = views::person_index(w, d.player);
            json!({
                "id": at.map(|_| d.player),
                "name": at.map_or_else(|| "A former player".to_string(), |i| w.people[i].name.clone()),
                "amount": d.amount.round(),
                // An unlikely incentive he earned last season, charged now.
                "incentive": d.why == pro::DeadWhy::Incentives,
            })
        })
        .collect();
    // Last season's per-game bonuses not earned come back as a credit
    // (`market::settle_incentives`), one line for them all; so does
    // guaranteed pay a man's next club paid instead (`pay::day`).
    let back = |offset: bool| -> f64 {
        club.dead
            .iter()
            .filter(|d| d.year == year && d.amount < 0.0 && (d.why == pro::DeadWhy::Offset) == offset)
            .map(|d| d.amount)
            .sum()
    };
    let (credit, offset) = (back(false), back(true));
    if credit < 0.0 {
        dead.push(json!({ "id": null, "name": "Unearned bonuses back", "amount": credit.round(), "credit": true }));
    }
    if offset < 0.0 {
        dead.push(json!({ "id": null, "name": "Guarantees paid by their next clubs", "amount": offset.round(), "credit": true }));
    }
    // A deal that ran out last year leaves its void years' bonus here.
    for &i in &club.roster {
        let p = &w.people[i];
        let Some(k) = p.pro.as_ref().and_then(|c| c.contract.as_ref()).filter(|k| k.team == t) else { continue };
        if k.last_year() + 1 != year {
            continue;
        }
        let v: f64 = k.years.iter().filter(|x| x.year >= year).map(|x| x.proration).sum();
        if v > 0.0 {
            dead.push(json!({ "id": p.player.id, "name": p.name, "amount": v.round(), "void": true }));
        }
    }
    let committed = pro::payroll(w, t, year);
    // A carryover is this league year's only (`pro::set_carryover`): a later
    // year's books don't have it yet.
    let carry_out = if year > first { club.carryover } else { 0.0 };
    let room = pro::cap_room(w, t, year) - carry_out;
    // Before the draft, the rookies you will sign: each pick's first-year
    // cap hit at its slot, from last season's final order (set once the
    // Super Bowl is played); compensatory picks at the end of their round.
    // Where the order isn't known, the middle of the round (proposed, not
    // confirmed).
    let draft = w.dates.draft[0].date;
    let order = afm_engine::world::charts::draft_order(w);
    let teams = w.nfl.len() as u32;
    let rookies: f64 = if year == first && today < draft {
        afm_engine::world::front_office::deals::picks_of(w, t)
            .iter()
            .filter(|p| p.year == year)
            .map(|p| {
                let round = p.round.max(1);
                let place = if p.comp {
                    Some(teams)
                } else {
                    order.as_ref().and_then(|o| o.iter().position(|&x| x == p.orig)).map(|k| k as u32 + 1)
                };
                let slot = (round - 1) * teams + place.unwrap_or(teams / 2);
                let terms = money::rookie_terms(year, slot, round);
                money::build(t, money::Kind::Rookie, year, &terms).cap_hit(year)
            })
            .sum()
    } else {
        0.0
    };
    ending.sort_by(|a, b| b.0.total_cmp(&a.0));
    let years: Vec<Value> = (first..first + 5)
        .map(|y| {
            let c = pro::payroll(w, t, y);
            let cap = money::price_cap(y);
            json!({ "year": y, "pct": if cap > 0.0 { (100.0 * c / cap).round() } else { 0.0 } })
        })
        .collect();
    Ok(json!({
        "level": "nfl",
        "team": views::team_brief(w, TeamRef::Nfl(t)),
        "year": year,
        "years": years,
        "capped": capped,
        // The team's own cap: the league's plus what it carried over (or,
        // with no cap, the owner's budget), so the space is this less
        // what's committed.
        "cap": (room + committed).round(),
        "leagueCap": cap.round(),
        "carry": if capped && year == first { club.carryover.round() } else { 0.0 },
        "committed": committed.round(),
        "space": room.round(),
        "rookies": rookies.round(),
        "afterRookies": (room - rookies).round(),
        "groups": GROUPS,
        "blocks": blocks,
        "top51": top51 && outside > 0.0,
        "outside": outside.round(),
        "dead": dead,
        "ending": {
            "year": year,
            "count": ending.len(),
            "sum": ending.iter().map(|x| x.0).sum::<f64>().round(),
            "top": ending.iter().take(4).map(|&(h, i)| {
                let p = &w.people[i];
                json!({ "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "age": p.age_on(w.today), "hit": h.round(), "read": read_of(w, i, TeamRef::Nfl(t)) })
            }).collect::<Vec<_>>(),
        },
    }))
}

fn college(w: &World, j: usize) -> Reply {
    // One read of the NIL medians for the whole board (SP7), from the
    // kept college lists.
    let _kept = afm_engine::world::NilKept::screen(w);
    let prog = &w.programs[j];
    let season = w.college_year().unwrap_or(w.year);
    let money_year = desk::deals_year(w);
    let era = ncaa::nil_era(w.today.year()) || w.today >= Date::ymd(ncaa::NIL_START, 6, 1);
    let b = desk::budget(w, j);
    // Your program's deals as July 1 pays them, while you are its head
    // coach: each stands until you change it (every NIL dollar is yours,
    // Cain 2026-11-07), and a blank or $0 box pays nothing. Any other
    // roster (another program, or yours from an assistant's seat) shows its
    // head coach's usual split.
    let now = desk::deals_now(w, j);
    let yours = now.is_some();
    let set: std::collections::HashMap<u32, f64> = now.map(|x| x.0).unwrap_or_default();
    let usual: std::collections::HashMap<u32, f64> = desk::usual_deals(w, j).into_iter().collect();
    let use_set = yours;
    let suggested = false;
    let mut to_roster = 0.0;
    let mut blocks: Vec<Value> = Vec::new();
    // The roster today, and the one count every page leads with
    // (`under_limit::headline`).
    let head = crate::counts::head_json(w, j);
    let places = counts::places_used(w, j, season);
    let whole = places.whole;
    for &i in &prog.roster {
        let p = &w.people[i];
        if p.stage != Stage::College || p.college != Some(j) {
            continue;
        }
        let id = p.player.id;
        // His deal: yours as set, else (another program) the usual split.
        let deal = if use_set { set.get(&id).copied().unwrap_or(0.0) } else { usual.get(&id).copied().unwrap_or(0.0) };
        if !era || deal <= 0.0 {
            continue;
        }
        to_roster += deal;
        // The paydays he has left (a man out of eligibility is off the
        // payroll), the NIL desk's read.
        let left = desk::payroll_seasons(w, p, j);
        blocks.push(json!({
            "id": id,
            "name": p.name,
            "pos": p.player.position.name(),
            "group": group(p.player.position),
            "cls": views::class_text(w, p),
            "hit": deal.round(),
            "pct": if b.yours > 0.0 { (1000.0 * deal / b.yours).round() / 10.0 } else { 0.0 },
            "left": left,
            "usual": suggested,
            "income": p.nil_income.round(),
            "read": read_of(w, i, TeamRef::College(j)),
            "walkOn": p.walk_on,
        }));
    }
    let (cap_now, signees) = (places.limit, ncaa::roster_limits(prog, season).1);
    // The aid rules by division: a count of players on aid (FBS and FCS),
    // equivalencies shared out (Division II 36, the NAIA 24; the world
    // counts heads there, so no limit is shown), or no athletic aid at all
    // (Division III). A yearly signing cap only where the rules set one.
    use afm_engine::world::data::Division;
    // FCS outside the House limit: 63 scholarships (70 before 1994) shared
    // among at most 85 players on aid (B6).
    // Division III, the service academies and the leagues without athletic
    // aid give none (`ncaa::no_aid_words`).
    let no_aid = ncaa::no_aid_words(prog, season);
    let fcs_shared = prog.division == Division::FCS && !whole && no_aid.is_none();
    let aid = match prog.division {
        _ if no_aid.is_some() => "none",
        Division::D2 | Division::NAIA => "equivalency",
        Division::FCS if fcs_shared => "equivalency",
        _ => "heads",
    };
    let equiv = match prog.division {
        Division::D2 => Some(36),
        Division::NAIA => Some(24),
        Division::FCS if fcs_shared => Some(if season < 1994 { 70 } else { 63 }),
        _ => None,
    };
    let yearly = if whole { None } else { ncaa::scholarship_rules(prog.division, season, true).1 };
    let signees = yearly.map(|_| signees);
    let limit = (aid == "heads" || fcs_shared).then_some(cap_now);
    Ok(json!({
        "level": "college",
        "team": views::team_brief(w, TeamRef::College(j)),
        "era": era,
        // Two pots from July 2025 (B18): the school's revenue share is
        // what you hand out; the collective pays its own deals.
        "house": ncaa::two_pots(w.today),
        "moneyYear": money_year,
        "groups": GROUPS,
        "blocks": blocks,
        "budget": {
            "total": b.yours.round(), "revenue": b.revenue_share.round(), "collective": b.collective.round(),
            "collectiveRoster": b.collective_roster.round(), "nilGoHeld": b.nil_go_held.round(),
            // The deals set (what the desk counts), and the usual split
            // when the blocks show it instead.
            "roster": b.roster.round(), "recruits": b.recruits.round(), "portal": b.portal.round(),
            "usualRoster": (!use_set).then(|| to_roster.round()),
            // What the deals gate reads: the deals set for this money
            // year. With the usual split only suggested, what it would
            // leave.
            "left": b.left.round(),
            "leftUsual": (!use_set).then(|| (b.yours - to_roster - b.recruits - b.portal).round()),
            "setAny": !set.is_empty(), "yours": yours, "usual": suggested,
        },
        "scholarships": {
            "season": season,
            "limit": limit,
            "signees": signees,
            "aid": aid,
            "aidWhy": no_aid,
            "equiv": equiv,
            "onAid": if aid == "none" { 0 } else { places.aid },
            "counted": head["n"],
            "cap": head["of"],
            "walkOns": places.men - places.aid,
            "roster": places.men,
            // Everyone on the books, as the Squad and Home count it: the
            // line under the hero says "on the roster" with this number.
            "count": crate::counts::roster_of(w, TeamRef::College(j)),
            "whole": whole,
            // The count, and in season next fall's beside it: who returns
            // to a place and the signees (the room the portal reads).
            "next": ((limit.is_some() || whole) && head["next"] == json!(false))
                .then(|| crate::counts::places_json(&counts::places_next(w, j, counts::next_fall(w)))),
            "places": head,
        },
        "level_name": match prog.division {
            afm_engine::world::data::Division::FBS => "FBS",
            afm_engine::world::data::Division::FCS => "FCS",
            _ => "college",
        },
        "seat": CalLevel::College.name(),
    }))
}
