//! What the clubs have really paid (the NFL pay fix, 2026-12-24). A deal's
//! `Contract::paid` keeps what it has handed out this league year, and every
//! dollar a man gets goes through `book`: his career, his season's row and
//! his club's cash move together.
//!
//! By the real rules (CBA Article 26 and the player contract): base salary is
//! earned week by week over the regular season, one check a week with the bye
//! (18 from 2021); a signing or restructure bonus is paid when it is signed; a
//! roster bonus on the fifth day of the league year; a workout bonus once the
//! June minicamp is over; per-game roster bonuses by the games he dressed
//! for. Before, the books read whichever contract he held at the Super Bowl,
//! once a year: a man cut in October had played for nothing and gave his
//! club its cap back, and one signed in December cost a whole year.

use super::money::{Contract, vest_day};
use super::{DeadWhy, ProCareer, release};
use crate::calendar::Date;
use crate::world::World;

/// What a deal has handed out in one league year.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Paid {
    /// The league year this state is for: another year reads as nothing paid.
    pub year: i32,
    /// The season's weekly checks this deal is settled for, how many of them
    /// went by before it began here (signed, claimed or traded for), and how
    /// many the season has.
    pub checks: u8,
    pub begun: u8,
    pub of: u8,
    pub base: f64,
    pub roster: f64,
    pub workout: f64,
    pub per_game: f64,
    /// Bonus money of this year's `bonus_paid` already handed over.
    pub bonus: f64,
    /// Games he had dressed for this season when the deal began here.
    pub before: u8,
    /// Base salary lost to suspensions this year, and the games it was for.
    pub docked: f64,
    pub docked_games: u8,
    /// A year this deal holds only in part (signed in season, or the rest of
    /// a traded man's): the year and its whole pay, which the deal's price a
    /// year is still read from.
    pub part: Option<(i32, f64)>,
    /// A deal signed once the season had begun: the first part of its
    /// salary that termination pay covers (`release::late_cover`), less
    /// what earlier clubs paid of it. None for a deal from before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub late: Option<f64>,
}

impl Paid {
    /// Pay handed out this year, without bonus money.
    pub fn pay(&self) -> f64 {
        self.base + self.roster + self.workout + self.per_game
    }
}

pub(crate) fn untouched(p: &Paid) -> bool {
    *p == Paid::default()
}

impl Contract {
    /// What this deal has handed out in league year `y`.
    pub fn paid_in(&self, y: i32) -> Paid {
        if self.paid.year == y { self.paid } else { Paid { part: self.paid.part, year: y, ..Paid::default() } }
    }

    /// The per-game bonuses still to earn in league year `y`: a deal's games
    /// run with the weeks it covers.
    fn games_to_come(&self, y: i32) -> f64 {
        let p = self.paid_in(y);
        let all = p.of.saturating_sub(p.begun) as f64;
        let share = if all > 0.0 { p.of.saturating_sub(p.checks) as f64 / all } else { f64::from(p.of == 0) };
        self.year(y).filter(|x| !x.void).map_or(0.0, |x| x.per_game * share)
    }

    /// This year's pay still to come, bonus money and incentives apart.
    pub fn to_come(&self, y: i32) -> f64 {
        let p = self.paid_in(y);
        self.year(y).filter(|x| !x.void).map_or(0.0, |x| {
            (x.base - p.base).max(0.0)
                + (x.roster_bonus - p.roster).max(0.0)
                + (x.workout - p.workout).max(0.0)
                + self.games_to_come(y)
        })
    }

    /// Bonus money due this year and not handed over yet.
    pub fn bonus_to_come(&self, y: i32) -> f64 {
        self.year(y).map_or(0.0, |x| (x.bonus_paid - self.paid_in(y).bonus).max(0.0))
    }

    /// One weekly check of base salary from here on, in league year `y`.
    pub fn check_left(&self, y: i32, weeks: usize) -> f64 {
        let p = self.paid_in(y);
        let left = weeks.saturating_sub(p.checks as usize);
        if left == 0 {
            return 0.0;
        }
        self.year(y).filter(|x| !x.void).map_or(0.0, |x| (x.base - p.base).max(0.0) / left as f64)
    }

    /// Takes what is paid off this year's pay, so the deal carries only the
    /// rest (to a buyer, a claiming club or the waiver wire). A guarantee
    /// covers the first checks, so those come off it. Returns the pay taken.
    fn strip(&mut self, year: i32, d: Date, dressed: u32) -> f64 {
        let games = self.games_to_come(year);
        let mut p = self.paid_in(year);
        let Some(y) = self.years.iter_mut().find(|y| y.year == year && !y.void) else { return 0.0 };
        let whole = y.pay();
        let took = p.pay();
        if took > 0.0 && p.part.is_none_or(|x| x.0 != year) {
            p.part = Some((year, whole));
        }
        y.base = (y.base - p.base).max(0.0);
        let mut over = p.base;
        let used = y.guaranteed.min(over);
        y.guaranteed -= used;
        over -= used;
        if y.vests.is_some_and(|v| v <= d) {
            y.injury = (y.injury - over).max(0.0);
        }
        y.guaranteed = y.guaranteed.min(y.base);
        y.injury = y.injury.min(y.base - y.guaranteed);
        y.roster_bonus = (y.roster_bonus - p.roster).max(0.0);
        y.workout = (y.workout - p.workout).max(0.0);
        y.per_game = games;
        y.bonus_paid = 0.0;
        self.paid = Paid {
            year,
            checks: p.checks,
            begun: p.checks,
            of: p.of,
            before: dressed.min(u8::MAX as u32) as u8,
            part: p.part,
            late: p.late.map(|x| (x - p.base).max(0.0)),
            ..Paid::default()
        };
        took
    }

    /// Another deal in this one's place, by hand (the editor): the year's
    /// checks gone by stay paid, and only the rest runs on the new terms.
    pub(crate) fn takes_over(&mut self, old: &Contract, year: i32) {
        let was = old.paid_in(year);
        if was.checks == 0 && was.pay() == 0.0 {
            return;
        }
        let mut p = self.paid_in(year);
        let other = p.roster + p.workout + p.per_game;
        p.base = (was.pay() - other).clamp(0.0, self.year(year).map_or(0.0, |y| y.base));
        (p.checks, p.begun, p.of, p.before) = (was.checks, was.begun, was.of, was.before);
        self.paid = p;
    }
}

/// The weekly checks gone by day `d`, and the season's.
pub(crate) fn weeks(w: &World, d: Date) -> (usize, usize) {
    let all = &w.dates.nfl_weeks;
    (all.iter().filter(|&&s| s < d).count(), all.len())
}

/// The share of the season's checks still to come on day `d`: what a man
/// signed today earns of a year's pay (all of it before the first game).
pub fn share_left(w: &World, d: Date) -> f64 {
    let (gone, all) = weeks(w, d);
    if all == 0 { 1.0 } else { 1.0 - gone as f64 / all as f64 }
}

/// A practice squad deal's pay over a whole season at club `t`, at the
/// week's pay there ([`crate::world::folk::staffing::squad_week`]).
pub(crate) fn squad_season(w: &World, t: usize) -> f64 {
    let n = w.dates.nfl_weeks.len();
    crate::world::folk::staffing::squad_week(w, t) * if n > 0 { n as f64 } else { w.rules.nfl_games as f64 + 1.0 }
}

/// A deal signed once the season is on pays only the checks to come (real:
/// a year's salary is earned week by week), and its other pay for the year
/// comes with them. Its price a year still reads the whole year.
pub fn in_season(w: &World, deal: &mut Contract, d: Date) {
    let (gone, all) = weeks(w, d);
    if gone == 0 {
        return;
    }
    let year = w.year;
    let share = share_left(w, d);
    let Some(y) = deal.years.iter_mut().find(|y| y.year == year && !y.void) else { return };
    let whole = y.pay();
    y.base = whole * share;
    y.guaranteed *= share;
    y.injury *= share;
    (y.roster_bonus, y.workout, y.per_game) = (0.0, 0.0, 0.0);
    let late = Some(y.base * release::late_cover(year).0);
    deal.paid = Paid {
        year,
        checks: gone as u8,
        begun: gone as u8,
        of: all as u8,
        part: Some((year, whole)),
        late,
        ..Paid::default()
    };
}

/// Whether this season's NFL games are played on the engine, so a man's row
/// counts the games he dressed for as they go.
fn on_engine(w: &World) -> bool {
    w.options.engine_from.is_none_or(|from| w.year >= from)
}

/// Games he has dressed for this season: his row's, or on the stand-in, with
/// no box scores, his weeks on the 53 less those on the reserve list.
fn dressed(c: &ProCareer, year: i32, engine: bool) -> u32 {
    c.seasons
        .iter()
        .rev()
        .find(|s| s.year == year)
        .map_or(0, |s| if engine { s.games } else { s.full_pay_weeks.saturating_sub(s.ir_weeks) })
}

/// Money to a man, on every book at once: his career, his season's row
/// (`ProCareer::early` before the season gives him one) and the cash of the
/// club that pays it. Everything he is paid by a club comes through here.
pub(crate) fn book(w: &mut World, i: usize, t: usize, amount: f64) {
    if amount == 0.0 {
        return;
    }
    let year = w.year;
    if let Some(c) = w.people[i].pro.as_mut() {
        c.earn(year, amount);
    }
    club_cash(w, t, amount);
}

pub(crate) fn club_cash(w: &mut World, t: usize, amount: f64) {
    let year = w.year;
    let Some(club) = w.clubs.get_mut(t) else { return };
    match club.cash.iter_mut().rev().find(|x| x.0 == year) {
        Some(x) => x.1 += amount,
        None => club.cash.push((year, amount)),
    }
}

impl ProCareer {
    /// Money to him (or a fine off it) in a league year: his career total
    /// and that season's row always move together.
    pub(crate) fn earn(&mut self, year: i32, amount: f64) {
        self.earnings += amount;
        if let Some(s) = self.seasons.iter_mut().rev().find(|s| s.year == year) {
            s.pay += amount;
        } else if let Some(e) = self.early.as_mut().filter(|e| e.0 == year) {
            e.1 += amount;
        } else {
            // A past year's early pay with no row to go to stays on that
            // year (he never made a roster).
            self.settle_early();
            self.early = Some((year, amount));
        }
    }

    /// Early pay of a year that never gave him a row goes on a row of its
    /// own: he was paid that year.
    fn settle_early(&mut self) {
        if let Some((year, pay)) = self.early.take().filter(|e| e.1 != 0.0) {
            let at = self.seasons.partition_point(|s| s.year < year);
            let team = self.former.or(self.team);
            self.seasons.insert(at, super::ProSeason { year, team, pay, field_starts: Some(0), ..Default::default() });
        }
    }

    /// A fine, off what he has made (never below nothing).
    pub(crate) fn fined(&mut self, year: i32, dollars: f64) {
        let took = dollars.min(self.earnings.max(0.0));
        if took > 0.0 {
            self.earn(year, -took);
        }
    }

    /// Games lost to a suspension without pay: a weekly check of base salary
    /// each (real: one of the season's checks, an eighteenth of the year from
    /// 2021), off this season's checks to come and then next season's.
    fn dock(&mut self, year: i32, weeks: usize, games: u32) {
        let Some(k) = self.contract.as_mut() else { return };
        let mut p = k.paid_in(year);
        let left = weeks.saturating_sub(p.checks as usize) as u32;
        let now = games.min(left);
        let check = k.check_left(year, weeks);
        if let Some(y) = k.years.iter_mut().find(|y| y.year == year && !y.void)
            && now > 0
        {
            let lost = (check * now as f64).min(y.base - p.base).max(0.0);
            y.base -= lost;
            p.docked += lost;
            p.docked_games = p.docked_games.saturating_add(now as u8);
            k.paid = p;
        }
        let next = games - now;
        if next > 0
            && let Some(y) = k.years.iter_mut().find(|y| y.year == year + 1 && !y.void)
        {
            y.base *= 1.0 - (next as f64 / weeks.max(1) as f64).min(1.0);
        }
        for y in k.years.iter_mut().filter(|y| y.year >= year) {
            y.guaranteed = y.guaranteed.min(y.base);
            y.injury = y.injury.min(y.base - y.guaranteed);
        }
    }

    /// Games of a suspension taken back on appeal: their checks return.
    pub(crate) fn undock(&mut self, year: i32, games: u32) {
        let Some(k) = self.contract.as_mut() else { return };
        if k.paid.year != year || k.paid.docked_games == 0 {
            return;
        }
        let n = games.min(k.paid.docked_games as u32);
        let back = k.paid.docked * n as f64 / k.paid.docked_games as f64;
        k.paid.docked -= back;
        k.paid.docked_games -= n as u8;
        if let Some(y) = k.years.iter_mut().find(|y| y.year == year && !y.void) {
            y.base += back;
        }
    }
}

/// Pays a man what his deal owes him by day `d`: called each morning for
/// every man under contract, and before anything ends or moves his deal, so
/// what is paid is always known. Safe to call twice.
pub(crate) fn settle(w: &mut World, i: usize, d: Date) {
    let year = w.year;
    let (gone, all) = weeks(w, d);
    let (roster_day, workout_day) = (vest_day(year), w.dates.minicamp.1);
    let engine = on_engine(w);
    let games = w.rules.nfl_games.max(1) as f64;
    let Some(c) = w.people[i].pro.as_mut() else { return };
    let Some(t) = c.team else { return };
    let suits = dressed(c, year, engine);
    let Some(k) = c.contract.as_mut() else { return };
    let Some(y) = k.year(year).copied() else { return };
    let mut p = k.paid_in(year);
    p.of = all as u8;
    let mut due = (y.bonus_paid - p.bonus).max(0.0);
    p.bonus += due;
    if !y.void {
        if d >= roster_day && y.roster_bonus > p.roster {
            due += y.roster_bonus - p.roster;
            p.roster = y.roster_bonus;
        }
        if d > workout_day && y.workout > p.workout {
            due += y.workout - p.workout;
            p.workout = y.workout;
        }
        // The checks to come are even, so a restructure, a pay-down or a
        // suspension in season changes only those.
        let new = gone.saturating_sub(p.checks as usize);
        if new > 0 {
            let left = all - p.checks as usize;
            let check = (y.base - p.base).max(0.0) * new as f64 / left as f64;
            due += check;
            p.base += check;
            p.checks = gone as u8;
        }
        if y.per_game > 0.0 && gone > 0 {
            let covers = games * all.saturating_sub(p.begun as usize) as f64 / all.max(1) as f64;
            let on = suits.saturating_sub(p.before as u32) as f64;
            let earned = y.per_game * if covers > 0.0 { (on / covers).min(1.0) } else { 0.0 };
            if earned > p.per_game {
                due += earned - p.per_game;
                p.per_game = earned;
            }
        }
    }
    if p != k.paid {
        k.paid = p;
    }
    book(w, i, t, due);
    offset(w, i, due);
}

/// A club has paid him `due`: where an older deal's guarantee has offset
/// language, that much comes off what the club that let him go still owes
/// him this year (real: the two clubs together pay the guarantee once).
fn offset(w: &mut World, i: usize, due: f64) {
    if due <= 0.0 {
        return;
    }
    let (year, id) = (w.year, w.people[i].player.id);
    for club in w.clubs.iter_mut() {
        for o in club.owes.iter_mut().filter(|o| o.player == id && o.year == year && o.offsets) {
            o.credit += due;
        }
    }
}

/// Games on a suspension without pay, the league's or his club's: he is paid
/// to today, and the games cost him checks still to come.
pub(crate) fn sit_unpaid(w: &mut World, i: usize, games: u32, d: Date) {
    settle(w, i, d);
    let (year, weeks) = (w.year, w.dates.nfl_weeks.len());
    if let Some(c) = w.people[i].pro.as_mut() {
        c.dock(year, weeks, games);
    }
}

/// A club still owes this to a man it let go: his guaranteed salary, paid
/// on the days it would have been, or his termination pay (`release`).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Owed {
    pub player: u32,
    pub year: i32,
    pub amount: f64,
    /// The season's checks it is settled for (termination pay: the checks
    /// gone by when he was let go).
    pub checks: u8,
    /// His deal had offset language: pay from his next club comes off it.
    #[serde(default)]
    pub offsets: bool,
    /// Pay from his next club not yet taken off.
    #[serde(default)]
    pub credit: f64,
    /// Termination pay, not guaranteed salary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<release::Term>,
}

/// The morning's payroll: every man under contract, then the men let go
/// whose guarantees still run.
pub(crate) fn day(w: &mut World, d: Date) {
    let year = w.year;
    let (gone, all) = weeks(w, d);
    for t in 0..w.clubs.len() {
        for i in w.clubs[t].roster.clone() {
            settle(w, i, d);
        }
    }
    if gone == 0 {
        return;
    }
    release::signed_back(w);
    for t in 0..w.clubs.len() {
        if w.clubs[t].owes.is_empty() {
            continue;
        }
        let mut due: Vec<(u32, f64)> = Vec::new();
        let mut off: Vec<(u32, f64)> = Vec::new();
        w.clubs[t].owes.retain_mut(|o| {
            // Termination pay waits for his claim (`release::claim_day`).
            if o.term.is_some() {
                return o.year >= year;
            }
            if o.year == year && (o.checks as usize) < gone {
                let part = o.amount * (gone - o.checks as usize) as f64 / (all - o.checks as usize) as f64;
                o.amount -= part;
                o.checks = gone as u8;
                // What his next club paid him comes off it.
                let cut = part.min(o.credit);
                o.credit -= cut;
                if cut > 0.0 {
                    off.push((o.player, cut));
                }
                due.push((o.player, part - cut));
            }
            // A past season's is paid up; a later one's waits.
            o.year > year || o.year == year && gone < all
        });
        for (id, part) in due {
            pay_owed(w, t, id, part);
        }
        for (id, cut) in off {
            w.clubs[t].credit_offset(year, cut, id);
        }
    }
}

fn pay_owed(w: &mut World, t: usize, id: u32, part: f64) {
    match w.people.binary_search_by_key(&id, |p| p.player.id) {
        Ok(i) => book(w, i, t, part),
        // Gone from the world: the club still paid it.
        Err(_) => club_cash(w, t, part),
    }
}

/// A man leaves the game: what his old clubs still owe him is paid at once,
/// while he has books to put it on.
pub(crate) fn owed_now(w: &mut World, i: usize) {
    let id = w.people[i].player.id;
    for t in 0..w.clubs.len() {
        if !w.clubs[t].owes.iter().any(|o| o.player == id) {
            continue;
        }
        let mut sum = 0.0;
        let mut term = None;
        w.clubs[t].owes.retain(|o| {
            if o.player == id {
                match o.term {
                    Some(x) => term = Some((o.amount, x.week)),
                    None => sum += o.amount,
                }
            }
            o.player != id
        });
        book(w, i, t, sum);
        if let Some((amount, week)) = term {
            release::claimed(w, i, t, amount, week);
        }
    }
}

/// Notes what club `t` still owes a man it let go: the guarantees left on
/// deal `k`, season by season.
pub(crate) fn owe(w: &mut World, i: usize, t: usize, k: &Contract, d: Date) {
    let year = w.year;
    let id = w.people[i].player.id;
    let checks = weeks(w, d).0 as u8;
    let mut now = 0.0;
    for y in k.years.iter().filter(|y| y.year >= year && !y.void).map(|y| y.year) {
        let amount = k.guaranteed_in(y, d);
        if amount <= 0.0 {
            continue;
        }
        if y == year && checks as usize >= w.dates.nfl_weeks.len() {
            now += amount;
        } else {
            let checks = if y == year { checks } else { 0 };
            w.clubs[t].owes.push(Owed {
                player: id,
                year: y,
                amount,
                checks,
                offsets: k.offsets,
                credit: 0.0,
                term: None,
            });
        }
    }
    book(w, i, t, now);
}

/// Takes what a man has been paid off his deal, so it goes on with the rest
/// (a trade, the waiver wire). Returns the pay his old club keeps on its cap.
pub(crate) fn split(w: &mut World, i: usize, d: Date) -> f64 {
    settle(w, i, d);
    let year = w.year;
    let engine = on_engine(w);
    let Some(c) = w.people[i].pro.as_mut() else { return 0.0 };
    let suits = dressed(c, year, engine);
    c.contract.as_mut().map_or(0.0, |k| k.strip(year, d, suits))
}

/// A deal another one takes the place of in the same year (a squad man
/// signed to a 53, a futures deal, a tag replaced): what it has paid this
/// year stays on the cap of the club that paid it. Call before the new
/// contract goes in.
pub(crate) fn replaced(w: &mut World, i: usize, d: Date) {
    let year = w.year;
    let Some(t) = w.people[i].pro.as_ref().filter(|c| c.contract.is_some()).and_then(|c| c.team) else { return };
    let paid = split(w, i, d);
    let id = w.people[i].player.id;
    w.clubs[t].add_dead(year, paid, id, DeadWhy::PaidEarlier);
}

/// The season is over: a club short of the cash floor pays the rest to its
/// men, by what each of them made this year (real: the union shares it out).
pub(crate) fn share_out(w: &mut World, t: usize, short: f64) {
    let year = w.year;
    let men: Vec<(usize, f64)> = w.clubs[t]
        .roster
        .iter()
        .filter_map(|&i| {
            let s = w.people[i].pro.as_ref()?.seasons.iter().rev().find(|s| s.year == year)?;
            // The playoffs' money is the league's, not the club's.
            let pay = s.pay - f64::from(s.postseason);
            (pay > 0.0).then_some((i, pay))
        })
        .collect();
    let all: f64 = men.iter().map(|m| m.1).sum();
    if all <= 0.0 {
        return;
    }
    for (i, pay) in men {
        book(w, i, t, short * pay / all);
    }
}

// --- Files from before ---------------------------------------------------------------------

/// A file from before the weekly books. Career totals that had parted from
/// their seasons are brought back together, and a season under way is read
/// from the weeks each man has been on a roster, so the checks he is owed
/// come on the first morning.
pub(crate) fn after_load(w: &mut World) {
    let mut trades: std::collections::HashMap<u32, Vec<(Date, i32)>> = std::collections::HashMap::new();
    for t in &w.market.picks.trades {
        let year = if t.date.month() < 3 { t.date.year() - 1 } else { t.date.year() };
        trades.entry(t.player).or_default().push((t.date, year));
    }
    let none = Vec::new();
    for p in w.people.iter_mut() {
        let id = p.player.id;
        if let Some(c) = p.pro.as_mut() {
            mend(c, trades.get(&id).unwrap_or(&none));
        }
    }
    for a in w.alumni.iter_mut() {
        if let (Some(id), Some(c)) = (a.player.as_ref().map(|p| p.id), a.pro.as_mut()) {
            mend(c, trades.get(&id).unwrap_or(&none));
        }
    }
    under_way(w, &trades);
}

/// Career earnings and the seasons' pay are one number again. Seasons with
/// more held incentives the career never got; a career with more was paid
/// before a trade in a year with no row yet.
fn mend(c: &mut ProCareer, trades: &[(Date, i32)]) {
    let rows: f64 = c.seasons.iter().map(|s| s.pay).sum::<f64>()
        + c.other.iter().map(|s| s.pay as f64).sum::<f64>()
        + c.early.map_or(0.0, |e| e.1);
    let more = c.earnings - rows;
    // An `f32` season abroad rounds by cents.
    if more.abs() < 1.0 {
        return;
    }
    let row = trades.iter().find_map(|t| c.seasons.iter().position(|s| s.year == t.1));
    // Traded this spring: this season's row isn't there yet.
    if row.is_none()
        && more > 0.0
        && let Some(t) = trades.iter().find(|t| c.seasons.last().is_none_or(|s| s.year < t.1))
    {
        c.early = Some((t.1, more + c.early.map_or(0.0, |e| e.1)));
        return;
    }
    match row.or(c.seasons.len().checked_sub(1)) {
        Some(k) if more > 0.0 => c.seasons[k].pay += more,
        _ => c.earnings = rows.max(c.earnings),
    }
}

/// The season a file was saved in: how far each deal is already settled.
fn under_way(w: &mut World, trades: &std::collections::HashMap<u32, Vec<(Date, i32)>>) {
    let (year, d) = (w.year, w.today);
    let (gone, all) = weeks(w, d);
    if gone == 0 {
        return;
    }
    // On the night of the Super Bowl the old books paid the whole year.
    let cash: f64 = w.clubs.iter().flat_map(|c| &c.cash).filter(|x| x.0 == year).map(|x| x.1).sum();
    let closed = d > w.dates.super_bowl
        || d == w.dates.super_bowl && cash > 0.3 * super::money::price_cap(year) * w.clubs.len() as f64;
    for t in 0..w.clubs.len() {
        for i in w.clubs[t].roster.clone() {
            let id = w.people[i].player.id;
            let Some(c) = w.people[i].pro.as_mut() else { continue };
            let on = c.seasons.iter().rev().find(|s| s.year == year).map_or(0, |s| s.full_pay_weeks + s.ps_weeks);
            let Some(k) = c.contract.as_mut() else { continue };
            if k.paid.year == year {
                continue;
            }
            let Some(y) = k.years.iter_mut().find(|y| y.year == year) else { continue };
            let mut p = Paid { year, of: all as u8, ..Paid::default() };
            let moved = trades.get(&id).and_then(|l| {
                l.iter().filter(|t| t.1 == year).map(|t| w.dates.nfl_weeks.iter().filter(|&&s| s < t.0).count()).max()
            });
            if closed {
                p = Paid {
                    checks: all as u8,
                    base: y.base,
                    roster: y.roster_bonus,
                    workout: y.workout,
                    per_game: y.per_game,
                    bonus: y.bonus_paid,
                    ..p
                };
            } else if let Some(at) = moved.filter(|&at| at > 0) {
                // Traded in season: his deal already holds only the rest.
                (p.checks, p.begun) = (at as u8, at as u8);
            } else if k.signed == year && !y.void && (on as usize) + 1 < gone {
                // Signed in season, at a whole year's pay.
                let at = gone - on as usize;
                let whole = y.pay();
                let share = 1.0 - at as f64 / all as f64;
                y.base = whole * share;
                y.guaranteed *= share;
                y.injury *= share;
                (y.roster_bonus, y.workout, y.per_game) = (0.0, 0.0, 0.0);
                (p.checks, p.begun, p.part) = (at as u8, at as u8, Some((year, whole)));
                p.late = Some(y.base * release::late_cover(year).0);
            }
            k.paid = p;
        }
    }
}

/// Every man whose career total and seasons have parted, for tests and
/// checks: (person, career, seasons).
#[cfg(any(test, feature = "debug"))]
pub fn parted(w: &World) -> Vec<(usize, f64, f64)> {
    w.people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.stage == crate::world::Stage::Pro)
        .filter_map(|(i, p)| {
            let c = p.pro.as_ref()?;
            let rows = c.seasons.iter().map(|s| s.pay).sum::<f64>()
                + c.other.iter().map(|s| s.pay as f64).sum::<f64>()
                + c.early.map_or(0.0, |e| e.1);
            ((c.earnings - rows).abs() > 5.0).then_some((i, c.earnings, rows))
        })
        .collect()
}
