//! What a contract does to the work a man does on his own, by who he is
//! (Cain 2026-10-16: "make it personality based yes"; 2026-12-26: "you'll
//! never truly change a player"). A big new deal takes nothing from a man
//! who works because he loves it, and a lot from one who worked to get
//! paid; the last year of a deal pushes the ones who want the next one.
//!
//! One read for everything a deal does to his work: his own hours in an
//! open career (`hours::read`), his own time in a standard one
//! (`offseason::own_effort`) and the odds of a lost season after a payday
//! (`development.rs`). His makeup never moves, only his work, and only for a
//! while (`Now`).
//!
//! Every size here is proposed, not confirmed.

#[cfg(test)]
mod tests;

use crate::calendar::Date;
use crate::calendar::anchors::league_year_day;
use crate::player::{Personality, Trait};
use crate::same::Same;
use crate::world::Person;
use crate::world::pro::money::{Contract, Kind};

/// 0 up to `from`, 1 past `to`, and a smooth step between them.
fn smooth(x: f64, from: f64, to: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn spreads(x: f64) -> f64 {
    (x - 10.0) / 3.5
}

/// How much the money was what he worked for: his greed against his work
/// ethic and his professionalism, in spreads. 0 for a middling man of any
/// level, about -0.6 for the usual pro.
fn for_the_money(p: &Personality) -> f64 {
    0.5 * spreads(p.traits.get(Trait::Greed))
        - 0.6 * spreads(p.work_ethic)
        - 0.3 * spreads(p.traits.get(Trait::Professionalism))
}

/// How much the next contract is on his mind: he wants the money, or more of
/// everything.
fn for_the_next(p: &Personality) -> f64 {
    0.6 * spreads(p.traits.get(Trait::Greed)) + 0.3 * spreads(p.traits.get(Trait::Ambition))
}

/// What a big new deal takes from a man's own work, as a logarithm (0 for
/// most men, 30% of it at the end).
pub fn after_a_big_deal(p: &Personality) -> f64 {
    -0.36 * smooth(for_the_money(p), -0.2, 1.8)
}

/// What a big new deal would do to him, in words: the one place that says
/// it. Only a coach's Judging Character may show it (Cain, 26 December
/// 2026), so no screen, file, agent or talk reads this until that attribute
/// is built.
pub fn would_do(p: &Personality) -> &'static str {
    let left = after_a_big_deal(p).same_exp();
    if left > 0.97 {
        "He'd be the same man the day after he signs."
    } else if left > 0.9 {
        "He'd ease off a little with the money in the bank."
    } else if left > 0.8 {
        "He'd do less of the extra work once he's paid."
    } else {
        "He's working for this contract. Once he's paid, much of the extra work stops."
    }
}

/// What the last year of his deal adds to it, as a logarithm.
pub fn in_a_contract_year(p: &Personality) -> f64 {
    0.18 * smooth(for_the_next(p), -0.5, 0.9)
}

/// How many times likelier a payday makes a lost season: 2.6 times for a
/// middling man, not at all for one who'd play for nothing.
pub(crate) fn lost_season(p: &Personality) -> f64 {
    1.0 + 3.5 * smooth(for_the_money(p), -1.7, 1.9)
}

/// Where a pro stands in his deal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Now {
    /// How fresh his big deal is: 1 from the day he signs through his first
    /// season on the new money, then less every day until it is an ordinary
    /// contract a year later (`payday`).
    pub fresh: f64,
    /// The last year of his contract (void years left out).
    pub last: bool,
}

/// Whether a deal is the big one he worked for: a veteran's, over 3% of the
/// cap a year, for more than a year. A year's deal, a tag included, secures
/// nothing yet: he plays for the next one.
pub(crate) fn payday(k: &Contract) -> bool {
    matches!(k.kind, Kind::Veteran | Kind::Extension) && k.big() && k.real_years() > 1
}

impl Now {
    pub(crate) fn of(k: Option<&Contract>, year: i32, d: Date) -> Now {
        let Some(k) = k else { return Now::default() };
        let old = f64::from(league_year_day(k.new_from + 1).days_to(d));
        let fresh = if payday(k) { (1.0 - old / 365.0).clamp(0.0, 1.0) } else { 0.0 };
        Now { fresh, last: k.last_year() <= year }
    }

    /// What it does to this man's own work, as a logarithm.
    pub fn moves(self, p: &Personality) -> f64 {
        self.fresh * after_a_big_deal(p) + if self.last { in_a_contract_year(p) } else { 0.0 }
    }
}

/// Where a man stands in his deal in league year `year` on day `d`. Nobody
/// below the NFL has one.
pub fn now(p: &Person, year: i32, d: Date) -> Now {
    p.pro.as_ref().map_or_else(Now::default, |c| Now::of(c.contract.as_ref(), year, d))
}

/// What his deal does to a man's own work today, as a logarithm.
pub fn moves(p: &Person, year: i32, d: Date) -> f64 {
    now(p, year, d).moves(&p.player.personality)
}

/// Who he is behind what his deal does, for his page. `more`: it brings
/// hours.
pub(super) fn words(p: &Personality, more: bool) -> &'static str {
    let greed = spreads(p.traits.get(Trait::Greed));
    match more {
        true if 2.0 * greed >= spreads(p.traits.get(Trait::Ambition)) => {
            "He's playing for his next contract, and he wants the money."
        }
        true => "He's playing for his next contract, and he wants more than he has.",
        // At least half of it is the money itself.
        false if greed >= for_the_money(p) => "He has his big contract, and the money was what he worked for.",
        false => "He has his big contract, and he was never one to do more than he had to.",
    }
}
