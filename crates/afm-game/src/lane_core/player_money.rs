//! A pro's money on his player page: the Contract, Financials and Career
//! earnings tabs (Codex's NFL contract pages, built on main 2026-12-24). Read
//! only. Every figure comes from the reads the game books with: what a deal
//! has paid this year and has still to pay (`Contract::paid_in`, `to_come`,
//! `pay::book`), what a release would cost (`pro::release::if_cut`, the same
//! reader `release_with` and your front office's release use) and what a
//! trade would leave with each club (`trades::trade_cost`). Nothing here
//! works a figure out for itself.
use afm_engine::calendar::date_text;
use afm_engine::world::front_office::nfl as fo_nfl;
use afm_engine::world::pro::{self, ProCareer, Status, journey, market, money, other, release, trades};
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use crate::lane_frontoffice::nfl::kind_words;
use crate::views::{self, TeamRef};

/// Each year of the deal, laid out as the books carry it, from the year its
/// new money starts (or this year, if that is later): an extended or traded
/// deal keeps its old years, and what they paid is on Career earnings.
fn years(w: &World, k: &money::Contract) -> Vec<Value> {
    let today = w.today;
    let from = k.new_from.min(w.year);
    // An option bonus still to come reads as the bonus it will be.
    let k = &k.laid_out();
    k.years
        .iter()
        .filter(|x| x.year >= from)
        .map(|x| {
            let vested = x.vests.is_some_and(|d| d <= today);
            let clauses: Vec<Value> = k
                .clauses
                .iter()
                .filter(|a| a.year == x.year)
                .map(|a| json!({ "term": a.term.words(), "amount": a.pays.round(), "likely": a.likely, "earned": a.earned }))
                .collect();
            let unlikely: f64 = k.clauses.iter().filter(|a| a.year == x.year && !a.likely).map(|a| a.pays).sum();
            // A year he holds only in part (signed in season, claimed or
            // traded for): the whole year's pay, as the deal's price reads it.
            let part = k.paid.part.filter(|p| p.0 == x.year && !x.void).map(|p| p.1.round());
            json!({
                "year": x.year, "void": x.void, "base": x.base.round(), "roster": x.roster_bonus.round(),
                "workout": x.workout.round(), "per_game": x.per_game.round(), "bonus": x.bonus_paid.round(),
                "other_pay": (x.roster_bonus + x.workout + x.per_game).round(),
                "proration": x.proration.round(), "ltbe": x.ltbe.round(), "nltbe": (x.nltbe + unlikely).round(),
                "cash": x.cash().round(), "hit": x.cap_hit().round(), "clauses": clauses,
                "guaranteed": x.guaranteed.round(), "injury": x.injury.round(), "vests": x.vests.map(date_text),
                "vested": vested, "protected": k.guaranteed_in(x.year, today).round(),
                "limit": money::capped(x.year).then(|| money::price_cap(x.year).round()),
                "part": part,
            })
        })
        .collect()
}

/// This league year's money so far and to come, from the deal's own record
/// of what it has paid (`Contract::paid`): the weekly checks this deal
/// covers start where it began here, not at week 1.
fn this_year(k: &money::Contract, year: i32) -> Option<Value> {
    let x = k.year(year).filter(|x| !x.void)?;
    let p = k.paid_in(year);
    let checks = (p.of > 0).then(|| {
        json!({
            "of": p.of, "begun": p.begun, "paid": p.checks,
            "weekly": k.check_left(year, p.of as usize).round(),
            "base_paid": p.base.round(), "base_left": (x.base - p.base).max(0.0).round(),
        })
    });
    Some(json!({
        "paid": (p.pay() + p.bonus).round(),
        "to_come": (k.to_come(year) + k.bonus_to_come(year)).round(),
        "docked": p.docked.round(), "docked_games": p.docked_games,
        "checks": checks,
    }))
}

/// Where he stands when the deal runs out, if he earns an accrued season
/// in each season left on it: four or more make him unrestricted, three
/// restricted, fewer an exclusive-rights free agent (CBA Article 9).
fn after_deal(w: &World, c: &ProCareer, k: &money::Contract) -> Value {
    let year = w.year;
    let pending = u32::from(w.today < w.dates.super_bowl && k.last_year() >= year);
    let left = (k.last_year() - year).max(0) as u32 + pending;
    let at_end = c.accrued + left;
    let kind = match at_end {
        0..=2 => "Exclusive-rights free agent",
        3 => "Restricted free agent",
        _ => "Unrestricted free agent",
    };
    json!({ "kind": kind, "accrued": at_end, "after": k.last_year() })
}

/// A first-round pick's fifth-year option: its state, and in the spring it
/// is decided its price and the day.
fn option(w: &World, c: &ProCareer, k: &money::Contract, i: usize) -> Option<Value> {
    if let Some(t) = k.option {
        return Some(json!({ "state": if t { "Picked up" } else { "Declined" } }));
    }
    let from = c.deal_from()?;
    (k.kind == money::Kind::Rookie && from >= 2011 && c.draft.is_some_and(|d| d.1 == 1)).then(|| {
        let deciding = from + 3 == w.year && w.today <= w.dates.fifth_year_option;
        json!({
            "state": "Pending",
            "decide": from + 3,
            "by": deciding.then(|| date_text(w.dates.fifth_year_option)),
            "price": deciding.then(|| fo_nfl::option_price(w, i).round()),
        })
    })
}

fn deal(w: &World, i: usize, c: &ProCareer, k: &money::Contract, live: bool) -> Value {
    let (year, today) = (w.year, w.today);
    let active = live && c.held() && c.team == Some(k.team) && k.last_year() >= year;
    let now = k.year(year).filter(|x| active && !x.void).is_some();
    let mine = views::mine(w) == Some(TeamRef::Nfl(k.team));
    let release = (now && money::cap_books(year)).then(|| {
        // The engine's one reading of a release (`release::if_cut`): after
        // 1 June every release splits by itself, so today's numbers are the
        // split ones.
        let split = pro::after_june1(w, today);
        let r = release::if_cut(w, i, today, split)?;
        // A designation is worth showing only while one can be made: before
        // 1 June, and at your club with one of the year's two left.
        let used = w.front_office.nfl.june1.iter().filter(|x| x.1 == year).count();
        let can = !split && (!mine || year < 2011 || used < 2);
        let june = can.then(|| release::if_cut(w, i, today, true)).flatten();
        let settle = fo_nfl::settlement_due(w, i);
        // Claimed off waivers, his new club takes the guaranteed salary and
        // no termination pay is due (`release_with`).
        let if_claimed = r.now - r.termination - r.guaranteed;
        Some(json!({
            "split": split, "now": r.now.round(), "next": r.later.round(), "saves": r.saves.round(),
            "termination": r.termination.round(), "guaranteed": r.guaranteed.round(), "offsets": r.offsets,
            "locks": r.locks.round(),
            "waivable": market::waivable(w, i, today), "if_claimed": if_claimed.round(),
            "settle": settle.map(|x| x.0.round()), "settle_weeks": settle.map(|x| x.1),
            "june": june.map(|j| json!({ "now": j.now.round(), "next": j.later.round(), "saves": j.saves.round() })),
            "june_left": mine.then(|| 2usize.saturating_sub(used)),
        }))
    }).flatten();
    let trade = (now && money::cap_books(year)).then(|| {
        let t = trades::trade_cost(w, k, today);
        json!({
            "buyer": t.buyer.round(), "buyer_next": t.buyer_next.round(),
            "seller_now": t.seller_now.round(), "seller_next": t.seller_next.round(),
        })
    });
    json!({
        "team": w.nfl_team_name(k.team), "kind": kind_words(k.kind), "active": active,
        "signed": k.signed, "new_from": k.new_from, "through": k.last_year(), "years": k.real_years(),
        "total": k.total().round(), "apy": k.apy().round(), "guaranteed": k.guaranteed().round(),
        "bonus": k.signing_bonus.round(), "protected": k.guaranteed_left(year, today).round(),
        "no_trade": k.no_trade, "offsets": k.offsets, "option": option(w, c, k, i),
        "after": after_deal(w, c, k), "schedule": years(w, k),
        "now": if active { this_year(k, year) } else { None },
        "release": release, "trade": trade,
    })
}

/// The clubs he played for in each season, in order: the club on his row,
/// with any trade that season (`PickBook::trades`) putting the seller first.
fn clubs_by_year(w: &World, id: u32) -> Vec<(i32, Vec<usize>)> {
    let mut out: Vec<(i32, Vec<usize>)> = Vec::new();
    for t in &w.market.picks.trades {
        // The lead man goes to the buyer; a man given back says where.
        let (from, to) = match t.men.iter().find(|m| m.0 == id) {
            _ if t.player == id => (t.seller, t.buyer),
            Some(m) if m.1 == t.buyer => (t.seller, t.buyer),
            Some(m) => (t.buyer, m.1),
            None => continue,
        };
        let y = journey::season_of(t.date);
        match out.iter_mut().find(|x| x.0 == y) {
            Some(x) => {
                if x.1.last() != Some(&from) {
                    x.1.push(from);
                }
                x.1.push(to);
            }
            None => out.push((y, vec![from, to])),
        }
    }
    out
}

pub(super) fn profile(w: &World, i: usize, c: &ProCareer, stage: Stage) -> Value {
    let team = |t| w.nfl_team_name(t);
    let id = w.people[i].player.id;
    let moved = clubs_by_year(w, id);
    let mut rows: Vec<(i32, Value, f64)> = c
        .seasons
        .iter()
        .map(|s| {
            let clubs: Vec<String> = moved
                .iter()
                .find(|x| x.0 == s.year)
                .map_or_else(|| s.team.map(team).into_iter().collect(), |x| x.1.iter().map(|&t| team(t)).collect());
            let row = json!({
                "year": s.year, "clubs": clubs, "league": "NFL", "games": s.games, "starts": s.starts,
                "weeks": s.full_pay_weeks, "ps": s.ps_weeks, "ir": s.ir_weeks, "pay": s.pay.round(),
                "postseason": f64::from(s.postseason).round(),
            });
            (s.year, row, s.pay)
        })
        .collect();
    // Pay booked before the season gave him a row (a bonus in the spring)
    // is his that year: it joins the row when the season makes one.
    if let Some((y, pay)) = c.early.filter(|e| e.1 != 0.0) {
        rows.push((
            y,
            json!({ "year": y, "clubs": c.team.map(team).into_iter().collect::<Vec<_>>(), "league": "NFL",
                "games": 0, "starts": 0, "weeks": 0, "ps": 0, "ir": 0, "pay": pay.round(), "postseason": 0, "early": true }),
            pay,
        ));
    }
    for s in &c.other {
        let pay = f64::from(s.pay);
        rows.push((
            s.year,
            json!({ "year": s.year, "clubs": [other::name(s.team as usize, s.year)], "league": other::league_name(s.league, s.year),
                "games": s.games, "starts": s.starts, "weeks": 0, "ps": 0, "ir": 0, "pay": pay.round(), "postseason": 0 }),
            pay,
        ));
    }
    rows.sort_by_key(|r| (r.0, r.1["league"] != "NFL"));
    let mut total = 0.0;
    let history: Vec<Value> = rows
        .into_iter()
        .map(|(_, mut v, pay)| {
            total += pay;
            v["total"] = json!(total.round());
            v
        })
        .collect();
    let debut = c.seasons.iter().filter(|s| s.games_all() > 0).map(|s| s.year).min();
    // The first veterans of the history can predate it: no draft row doesn't
    // make him undrafted, nor does a pro record prove an NFL game.
    let drafted = c.draft.map(|(y, r, pick, t)| json!({ "year": y, "round": r, "pick": pick, "team": team(t) }));
    let undrafted = c.contract.as_ref().is_some_and(|k| k.kind == money::Kind::Undrafted)
        || (c.draft.is_none() && c.alumnus.is_some());
    let place = if stage == Stage::Done {
        "Retired"
    } else {
        match c.status {
            Status::Roster => "Roster",
            Status::PracticeSquad => "Practice squad",
            Status::Reserve => "Reserve",
            Status::FreeAgent => "Free agent",
            Status::Other(_) => "Other league",
        }
    };
    let agent = c.agent.and_then(|a| w.market.agents.get(a)).map(|a| json!({ "name": a.name, "agency": a.agency }));
    json!({
        "year": w.year, "today": date_text(w.today), "status": place, "agent": agent,
        "first_year": c.first_year, "draft": drafted, "undrafted": undrafted, "debut": debut,
        "first_club": c.teams.first().copied().map(team), "accrued": c.accrued, "credited": c.credited,
        "tags": c.tags, "history": history, "recorded": total.round(), "earnings": c.earnings.round(),
        "deal": c.contract.as_ref().map(|k| deal(w, i, c, k, stage == Stage::Pro)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::world::WorldOptions;
    use afm_engine::world::pro::{ProSeason, pay};

    /// The page reads the game's own figures: a release from the engine's
    /// one reader, a trade from the trade's, this year's checks from what
    /// the deal has really paid, a part year at its whole price.
    #[test]
    fn contract_pages_show_the_games_own_money() {
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let i = (0..w.people.len()).find(|&i| w.people[i].pro.as_deref().is_some_and(|c| c.held())).unwrap();
        let year = w.year;
        let mut c = w.people[i].pro.as_deref().unwrap().clone();
        let t = c.team.unwrap();
        c.first_year = year - 4;
        c.draft = Some((year - 4, 2, 45, t));
        c.status = Status::Roster;
        c.seasons = vec![
            ProSeason { year: year - 4, team: Some(t), ps_weeks: 10, pay: 115_000.0, ..Default::default() },
            ProSeason {
                year: year - 3,
                team: Some(t),
                games: 4,
                pay: 870_000.0,
                postseason: 58_500.0,
                ..Default::default()
            },
        ];
        c.early = None;
        c.other.clear();
        c.earnings = 985_000.0;
        let mut k = money::build(
            t,
            money::Kind::Veteran,
            year,
            &money::Terms {
                bonus_share: 0.25,
                base_guarantee: 0.25,
                injury_guarantee: 0.1,
                void_years: 1,
                ..money::Terms::flat(2, 6_000_000.0)
            },
        );
        // Eight of the season's checks paid.
        w.today = w.dates.nfl_weeks[7].add(1);
        let of = w.dates.nfl_weeks.len() as u8;
        let base = k.years[0].base;
        k.paid = pay::Paid { year, checks: 8, of, base: base * 8.0 / of as f64, ..Default::default() };
        c.contract = Some(k.clone());
        w.people[i].pro = Some(Box::new(c.clone()));

        let f = profile(&w, i, &c, Stage::Pro);
        assert_eq!(f["draft"]["pick"], 45);
        assert_eq!(f["recorded"], 985_000.0);
        // The playoffs' money is a part of the season's pay.
        assert_eq!(f["history"][1]["postseason"], 58_500.0);
        assert_eq!(f["history"][0]["postseason"], 0.0);
        let d = &f["deal"];
        let now = &d["now"]["checks"];
        assert_eq!(now["paid"], 8);
        assert_eq!(now["base_paid"], (base * 8.0 / of as f64).round());
        assert_eq!(now["base_left"], (base - base * 8.0 / of as f64).round());
        let r = release::if_cut(&w, i, w.today, pro::after_june1(&w, w.today)).unwrap();
        assert_eq!(d["release"]["now"], r.now.round());
        assert_eq!(d["release"]["saves"], r.saves.round());
        let tc = trades::trade_cost(&w, &k, w.today);
        assert_eq!(d["trade"]["buyer"], tc.buyer.round());
        assert_eq!(d["trade"]["seller_now"], tc.seller_now.round());
        assert_eq!(d["schedule"][2]["void"], true);
        assert_eq!(d["schedule"][2]["cash"], 0.0);
        assert!(d["schedule"][0]["part"].is_null());

        // Signed with eight weeks gone: the year is held in part, at its
        // whole price.
        let mut late = money::build(t, money::Kind::Veteran, year, &money::Terms::flat(1, 1_800_000.0));
        let whole = late.years[0].pay();
        pay::in_season(&w, &mut late, w.today);
        c.contract = Some(late);
        let f = profile(&w, i, &c, Stage::Pro);
        assert_eq!(f["deal"]["schedule"][0]["part"], whole.round());
        assert_eq!(f["deal"]["now"]["checks"]["begun"], 8);

        // A free agent keeps his pay on Career earnings and has no deal.
        c.contract = None;
        c.team = None;
        c.status = Status::FreeAgent;
        let f = profile(&w, i, &c, Stage::Pro);
        assert!(f["deal"].is_null());
        assert_eq!(f["history"].as_array().unwrap().len(), 2);
        assert_eq!(f["status"], "Free agent");
    }
}
