//! A pay cut a man agrees to on the deal he has (2026-12-30): what he makes
//! this league year comes down, and the club's cap with it. A restructure
//! (`money::restructure`) only moves the same money to other years.
//!
//! The way real ones go (Matt Milano, Uchenna Nwosu and Andrew Wylie in
//! March 2025: $3M, $7M and $3.75M off the year, about half his pay for the
//! last two): the club can let him go and owe little, the market won't pay
//! him what the deal does, and he takes less for the year. What he gets for
//! it is what's left made sure (Milano's year and Wylie's salary were fully
//! guaranteed) or a way to earn it back (Nwosu's $5M on sacks, snaps and the
//! playoffs).
//!
//! His lowest number weighs the two roads his side sees. If he says no the
//! club may let him go: he keeps what is guaranteed and signs for what
//! another club would give him today. How real that is reads what a release
//! would save. A man whose pay is guaranteed, or whom others would pay as
//! much, says no. Only pay still to come can be cut, never a check or a
//! bonus he already has, and never under the league's minimum.
//!
//! The sizes are proposed, not confirmed.

use super::money::{self, Incentive, Kind};
use super::{after_june1, cap_room, market, pay, payroll, payroll_after, release, reopen};
use crate::numbers::money as dollars;
use crate::world::World;
use crate::world::folk::terms as season;
use crate::world::folk::usage::Usage;

/// The most his side believes you'd let him go, however much it saves.
pub const THREAT: f64 = 0.8;
/// What a dollar not guaranteed is worth to him before the season: he can
/// still be let go. Once it starts he is as good as paid.
pub const UNSURE: f64 = 0.9;
/// What a dollar of incentives is worth to him.
pub const BACK: f64 = 0.5;
/// How far above his lowest number his side opens, as a part of the way back
/// to his full pay, for a man of middling greed.
pub const OPENS: f64 = 0.25;
/// A cut smaller than this part of his pay to come isn't worth the talk: his
/// side says no.
pub const NOTHING_IN_IT: f64 = 0.03;
/// Under this part of his lowest number an offer insults him.
pub const LOWBALL: f64 = 0.55;

/// The cut as it is put to him.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cut {
    /// What he'd make for the whole league year, in place of what he does.
    pub pay: Option<f64>,
    /// Salary made sure, of what's still to come.
    pub guaranteed: f64,
    /// Money he can earn back this year, and what it's paid on (none: the
    /// desk's usual rule).
    pub incentives: f64,
    pub on: Vec<Usage>,
}

/// Why he won't take less, whatever the number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum No {
    /// Most of what's to come is guaranteed: he gets it here or elsewhere.
    Guaranteed(f64),
    /// Another club would pay him about as much.
    Market(f64),
    /// Letting him go would save you little.
    NoThreat,
}

/// How a pay cut stands with him today, for the league year's whole pay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Read {
    pub year: i32,
    /// His pay this year as the deal has it, bonus money apart.
    pub now: f64,
    /// What of it he already has.
    pub had: f64,
    /// The least the rules let the year pay him from here.
    pub floor: f64,
    /// His lowest number for a year made sure, and the one his side names.
    pub lowest: f64,
    pub named: f64,
    /// The salary he'd have made sure at the number he names.
    pub sure: f64,
    /// He won't talk about less at all.
    pub no: Option<No>,
}

/// How far the least honest agent talks his man up when he says what another
/// club would pay: the market's own bluff is 8% at the usual honesty
/// (`market::bluff`), which this gives at 0.7.
pub const TALK_UP: f64 = 0.25;

/// The number his side names for what another club would pay, `bids` being
/// what the market really would: talked up as far as his agent's honesty
/// lets him (a man without one, as the usual agent).
pub fn quoted(w: &World, i: usize, bids: f64) -> f64 {
    let agent = w.people[i].pro.as_ref().and_then(|c| c.agent);
    let honesty = agent.map_or(0.7, |a| w.market.agents[a].honesty);
    round(bids * (1.0 + TALK_UP * (1.0 - honesty)))
}

/// What another club would pay him for the rest of this season if he were
/// free today, by the clubs' own bids (`market::agent_read`).
fn elsewhere(w: &World, i: usize, t: usize) -> f64 {
    let id = market::ideal(w, i, w.today);
    market::agent_read(w, i, t, &id, w.year) * pay::share_left(w, w.today)
}

/// The pay a cut would come out of: his club, what of this year is still
/// to come, what he already has and the least it can still pay him. An
/// error is why there is none.
struct Open {
    team: usize,
    come: f64,
    had: f64,
    least: f64,
}

fn open(w: &World, i: usize) -> Result<Open, String> {
    let p = &w.people[i];
    let c = p.pro.as_ref().ok_or("He isn't a pro.")?;
    let t = c.team.ok_or("He isn't on a club.")?;
    let k = c.contract.as_ref().filter(|k| k.team == t).ok_or("He has no contract.")?;
    let year = w.year;
    if matches!(k.kind, Kind::Minimum | Kind::PracticeSquad | Kind::Future) {
        return Err("He already plays for the minimum.".into());
    }
    if let Some(y) = reopen::barred(w, k) {
        return Err(format!("The rules hold his rookie deal shut until the {y} season is over."));
    }
    let y = k.year(year).filter(|y| !y.void).ok_or("His deal is up: there is no pay left on it to cut.")?;
    let come = k.to_come(year);
    let had = y.pay() - come;
    let least = money::minimum(year, c.credited) * pay::share_left(w, w.today);
    if come <= least.max(1.0) * (1.0 + NOTHING_IN_IT) {
        return Err(if come < 1.0 {
            "He has been paid for the year: there is nothing left to cut.".into()
        } else {
            "What he has left to make this year is the minimum already.".into()
        });
    }
    Ok(Open { team: t, come, had, least })
}

/// Whether a cut can be put to him at all, and why not.
pub fn can(w: &World, i: usize) -> Result<(), String> {
    open(w, i).map(|_| ())
}

/// Reads a pay cut for player `i` at his club, `argued` the pull of the true
/// points you made (0 to 1). An error is why there is none to talk about.
pub fn read(w: &World, i: usize, argued: f64) -> Result<Read, String> {
    let Open { team: t, come, had, least } = open(w, i)?;
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).ok_or("He has no contract.")?;
    let year = w.year;
    let y = k.year(year).ok_or("No such year.")?;
    let paid = k.paid_in(year);
    let june = after_june1(w, w.today);
    let cut = release::if_cut(w, i, w.today, june).unwrap_or_default();
    // A club may also let him go with the June 1 split.
    let saves = cut.saves.max(release::if_cut(w, i, w.today, true).map_or(0.0, |x| x.saves));
    let threat = (saves / come).clamp(0.0, THREAT);
    let bids = elsewhere(w, i, t);
    // Staying is worth something to him: he takes less than the market here.
    let away = bids * (1.0 - market::discount(w, i, t, true).total);
    let owed = cut.guaranteed + cut.termination;
    let gone = if cut.offsets { owed.max(away) } else { owed + away };
    let worth = threat * gone.min(come) + (1.0 - threat) * come;
    let lowest = worth.max(least).min(come);
    let greed = market::goals(w, i).money;
    let open = (OPENS * (0.5 + greed) * (1.0 - argued.clamp(0.0, 1.0))).clamp(0.0, 1.0);
    let named = lowest + (come - lowest) * open;
    let why = if owed >= 0.5 * come {
        No::Guaranteed(owed)
    } else if bids >= 0.75 * come {
        No::Market(bids)
    } else {
        No::NoThreat
    };
    let no = (come - lowest < NOTHING_IN_IT * come).then_some(why);
    let salary = (y.base - paid.base).max(0.0);
    let named = round(named).clamp(lowest, come);
    Ok(Read {
        year,
        now: y.pay(),
        had,
        floor: had + least,
        lowest: had + lowest,
        named: had + named,
        sure: salary.min(named),
        no,
    })
}

/// To the nearest $50,000, as such a number is said.
fn round(x: f64) -> f64 {
    (x / 50_000.0).round() * 50_000.0
}

/// How he takes a cut.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Yes,
    /// His number for the year, that much of it guaranteed.
    Names(f64, f64),
    Lowball,
    No(No),
    /// There is none to make: why.
    Cant(String),
}

/// His answer to a cut, `argued` as in [`read`].
pub fn answer(w: &World, i: usize, cut: &Cut, argued: f64) -> Answer {
    let r = match read(w, i, argued) {
        Ok(r) => r,
        Err(e) => return Answer::Cant(e),
    };
    let Some(x) = cut.pay else {
        return r.no.map_or(Answer::Names(r.named, r.sure), Answer::No);
    };
    if x >= r.now - 0.5 {
        return Answer::Cant(format!("That isn't a pay cut: he makes {} this year.", dollars(r.now)));
    }
    let come = (x - r.had).max(0.0);
    let k = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref());
    let sure = k.map_or(0.0, |k| k.guaranteed_in(r.year, w.today)).max(cut.guaranteed).min(come);
    let started = w.dates.nfl_weeks.first().is_some_and(|&d| d <= w.today);
    let rest = if started { 1.0 } else { UNSURE };
    let worth = sure + (come - sure) * rest + BACK * cut.incentives;
    if x >= r.floor - 0.5 && worth >= r.lowest - r.had - 0.5 {
        return Answer::Yes;
    }
    if let Some(n) = r.no {
        return Answer::No(n);
    }
    if worth < LOWBALL * (r.lowest - r.had) {
        return Answer::Lowball;
    }
    Answer::Names(r.named, r.sure)
}

/// A number that can't go on his deal, and why.
fn fits(r: &Read, x: f64) -> Result<(), String> {
    if x >= r.now - 0.5 {
        return Err(format!("That isn't a pay cut: he makes {} this year.", dollars(r.now)));
    }
    if x < r.floor - 0.5 {
        return Err(format!("The league's minimum won't let his year pay less than {}.", dollars(r.floor)));
    }
    Ok(())
}

/// What a cut writes beside the number: each incentive's term and whether
/// it's likely, and the least the rules let the rest of the year pay him.
fn terms(w: &World, i: usize, cut: &Cut, year: i32) -> Result<(Vec<(Usage, bool)>, f64), String> {
    let id = w.people[i].player.id;
    let likely = cut.on.iter().map(|u| (*u, season::ltbe(w, season::Who::Player(id), u, year))).collect();
    let c = w.people[i].pro.as_ref().ok_or("He isn't a pro.")?;
    Ok((likely, money::minimum(year, c.credited) * pay::share_left(w, w.today)))
}

/// Writes the number `x` for the year on the deal `k`.
fn write(
    k: &mut money::Contract,
    r: &Read,
    x: f64,
    cut: &Cut,
    least: f64,
    likely: Vec<(Usage, bool)>,
) -> Result<(), String> {
    let p = k.paid_in(r.year);
    let games = k.to_come(r.year)
        - k.year(r.year).map_or(0.0, |y| {
            (y.base - p.base).max(0.0) + (y.roster_bonus - p.roster).max(0.0) + (y.workout - p.workout).max(0.0)
        });
    let y = k.years.iter_mut().find(|y| y.year == r.year && !y.void).ok_or("No such year.")?;
    let whole = y.pay();
    let mut off = r.now - x;
    let mut take = |from: &mut f64, keep: f64| {
        let n = off.min((*from - keep).max(0.0));
        *from -= n;
        off -= n;
    };
    take(&mut y.base, p.base + least);
    take(&mut y.roster_bonus, p.roster);
    take(&mut y.workout, p.workout);
    let earned = y.per_game - games.max(0.0);
    take(&mut y.per_game, earned);
    // The guarantee covers the checks he has had first (`guaranteed_in`).
    y.guaranteed = y.guaranteed.max(p.base + cut.guaranteed).min(y.base);
    y.injury = y.injury.min(y.base - y.guaranteed);
    // A year held in part keeps its whole price, less the cut.
    if let Some(part) = k.paid.part.as_mut().filter(|x| x.0 == r.year) {
        part.1 = (part.1 - (whole - x)).max(0.0);
    }
    if cut.incentives > 0.0 {
        if likely.is_empty() {
            if let Some(y) = k.years.iter_mut().find(|y| y.year == r.year) {
                y.nltbe += cut.incentives;
            }
        } else {
            let each = cut.incentives / likely.len() as f64;
            for (term, likely) in likely {
                k.add_incentive(Incentive { year: r.year, term, pays: each, likely, earned: None });
            }
        }
    }
    Ok(())
}

/// What a cut would do to your books this league year, before he's asked:
/// his cap number and your room, as they are and as they'd be (the rule of
/// 51 counts before the season, so a man outside it frees nothing yet).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Books {
    pub hit: f64,
    pub hit_after: f64,
    pub room: f64,
    pub room_after: f64,
}

/// The books for a cut, written on a copy of his deal.
pub fn books(w: &World, i: usize, cut: &Cut) -> Result<Books, String> {
    let x = cut.pay.ok_or("No number.")?;
    let r = read(w, i, 0.0)?;
    fits(&r, x)?;
    let (likely, least) = terms(w, i, cut, r.year)?;
    let c = w.people[i].pro.as_ref().ok_or("He isn't a pro.")?;
    let t = c.team.ok_or("He isn't on a club.")?;
    let mut k = c.contract.clone().ok_or("He has no contract.")?;
    let hit = k.cap_hit(r.year);
    write(&mut k, &r, x, cut, least, likely)?;
    let hit_after = k.cap_hit(r.year);
    let room = cap_room(w, t, r.year);
    let room_after = room + payroll(w, t, r.year) - payroll_after(w, t, r.year, &[i], &[hit_after]);
    Ok(Books { hit, hit_after, room, room_after })
}

/// Writes a cut he agreed to on his deal: the pay still to come falls to the
/// new number (salary down to the minimum, then the bonuses for being on
/// the roster, for the spring and by the game), what's made sure is
/// guaranteed, and what he can earn back is written as this year's
/// incentives. Returns what the year's cap gets back.
pub fn apply(w: &mut World, i: usize, cut: &Cut) -> Result<f64, String> {
    let x = cut.pay.ok_or("No number.")?;
    // What he is owed to today is his.
    let today = w.today;
    pay::settle(w, i, today);
    let r = read(w, i, 0.0)?;
    fits(&r, x)?;
    let (likely, least) = terms(w, i, cut, r.year)?;
    let c = w.people[i].pro.as_mut().ok_or("He isn't a pro.")?;
    let k = c.contract.as_mut().ok_or("He has no contract.")?;
    let was = k.cap_hit(r.year);
    write(k, &r, x, cut, least, likely)?;
    let saved = was - k.cap_hit(r.year);
    let p = &mut w.people[i];
    let age = p.row_age();
    p.note(format!("Took a pay cut at {age}: {} for the year in place of {}.", dollars(x), dollars(r.now)));
    Ok(saved)
}
