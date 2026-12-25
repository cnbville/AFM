//! When a small college's class comes together: Division II, Division III
//! and the NAIA (final college pass, piece 14).
//!
//! They recruit behind Division I. Their staffs coach their own season into
//! the middle of November, and the high schoolers they are after hope for a
//! bigger school until Division I has signed its class in December. Then
//! the places go over months: official visits and commitments through the
//! winter, a large share on February's signing day (Defiance, NAIA,
//! announced a "first wave" of 44 on 7 February 2024; most Division II
//! classes are named that day), and the rest in spring, when a Division III
//! or NAIA family has the college's price in hand (regular decisions come in
//! late March, the deposit is due by May 1)
//! (<https://commitgraphics.com/signing-day-dates>,
//! <https://www.nextcommit.ai/blog/national-signing-day-2027>,
//! <https://giufootball.com/football-recruiting-timeline>).
//!
//! Before, a recruit gave a small college his word on the day he would have
//! given it to a national power. On seed 451 the class of 2027 had promised
//! Division II 26 places a school by the end of November 2026, the NAIA 22
//! and Division III 26, of about 32, most of them between March and
//! September. A junior college man can't sign before December, so he came to
//! classes that were gone.
//!
//! So a small college's offer has a calendar of its own ([`word`]): each
//! recruit still decides on a day of his own, in the order his personality
//! and family already gave him (`recruiting::commit_timing`), and who
//! decides early decides early here too. A school far enough ahead in his
//! race still has his word before that day (`recruiting::WAIT_WEEKS`,
//! counted to this one). Until he gives it a bigger school can come for
//! him. Whether your own offer wins him before is his to say, as at every
//! school (`front_office::college::race_ready`).

use super::data::Division;
use super::recruiting;
use super::season::key_uniform;
use super::{CommitTiming, Person, Stage, World};
use crate::calendar::Date;
use crate::calendar::anchors::{early_signing, signing_day, small_college_end};

/// Whether a level fills its class after its own season, behind Division I.
/// A junior college comes after them all: it takes nobody before February
/// (`recruiting::run_signing_stage`).
pub fn late(d: Division) -> bool {
    matches!(d, Division::D2 | Division::D3 | Division::NAIA)
}

/// Whether a level's own class signs from February on, after Division I's
/// signing in December: the small colleges and the junior colleges. The
/// pages and letters about December's signing days read it.
pub fn signs_from_february(d: Division) -> bool {
    late(d) || d == Division::JUCO
}

/// When a recruit gives a small college his word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Word {
    /// A verbal commitment on a day of his own before February's signing
    /// day, where he signs.
    Own(Date),
    /// On February's signing day.
    SigningDay(Date),
    /// On one of the late signing days, his own Wednesday of the spring.
    Spring(Date),
}

impl Word {
    pub(crate) fn day(self) -> Date {
        match self {
            Word::Own(d) | Word::SigningDay(d) | Word::Spring(d) => d,
        }
    }
}

/// When a high schooler gives a small college at `to` his word, by when he
/// decides at all:
///
/// - his first window (junior days): his senior fall, from September to its
///   last regular Saturday, about 1 in 25 of the recruits these schools
///   sign;
/// - his second (April's evaluations): the two weeks after it, when its
///   staff takes to the road, 1 in 10;
/// - his third (June's camps): the winter, from the end of Division I's
///   December period to the end of January, about 1 in 3;
/// - the late summer and the fall: February's signing day, 1 in 5;
/// - Division I's December period: February's signing day at a Division II
///   school, the spring at the other two, 1 in 6;
/// - February: the spring, 1 in 8.
///
/// So by February's signing day about half have given a school their word,
/// and after it a Division II class has 1 in 8 still to come and a Division
/// III or NAIA class 3 in 10. No count of these schools' commitments by
/// month was found: the windows are proposed, not confirmed.
pub(crate) fn word(world_seed: u32, p: &Person, to: Division) -> Word {
    let season = p.class_of - 1;
    let end = small_college_end(season);
    let within = |from: Date, last: Date| {
        let seed = world_seed as u64 ^ (p.class_of as u64) << 20;
        let days = (from.days_to(last) + 1) as f64;
        Word::Own(from.add((key_uniform(seed ^ 0x5CA1, p.player.id as u64) * days) as i32))
    };
    match p.cal.commit_timing.unwrap_or(CommitTiming::Late) {
        CommitTiming::Summer(0) => within(Date::ymd(season, 9, 1), end),
        CommitTiming::Summer(1) => within(end.add(1), Date::ymd(season, 11, 30)),
        CommitTiming::Summer(2) => within(division_one_done(season), Date::ymd(season + 1, 1, 31)),
        CommitTiming::Summer(_) => Word::SigningDay(signing_day(season)),
        CommitTiming::Early if to == Division::D2 => Word::SigningDay(signing_day(season)),
        CommitTiming::Early | CommitTiming::Late => Word::Spring(recruiting::late_day(world_seed, p, p.class_of)),
    }
}

/// The first day after Division I has signed: its three days in December
/// are over, or before 2017 its January enrollees are in.
fn division_one_done(season: i32) -> Date {
    early_signing(season).map_or(Date::ymd(season + 1, 1, 11), |d| d.add(3))
}

/// The day he means to give a small college at `to` his word by itself,
/// before February's signing day; None when he waits for that day or the
/// spring.
pub(crate) fn own_day(world_seed: u32, p: &Person, to: Division) -> Option<Date> {
    match word(world_seed, p, to) {
        Word::Own(d) => Some(d),
        _ => None,
    }
}

/// Whether he keeps the place a school at `to` has for him on February's
/// signing day open until his own day of the spring.
pub(crate) fn waits_for_spring(world_seed: u32, p: &Person, to: Division) -> bool {
    p.stage == Stage::HighSchool && late(to) && matches!(word(world_seed, p, to), Word::Spring(_))
}

/// Whether a recruit still looking after signing day has a small college's
/// offer in hand and means to answer it in the spring. The school keeps the
/// place for him against anyone it likes less, so he is weighed on every
/// late signing day, not only from his own on.
pub(crate) fn answers_in_spring(w: &World, p: &Person) -> bool {
    p.cal.offers.iter().any(|&j| waits_for_spring(w.options.seed, p, w.programs[j].division))
}

/// With only small colleges after a high schooler, the level whose calendar
/// he decides on: Division II's when one of its schools has offered him. A
/// Division I offer, or none at all, and he keeps the day he had in mind.
pub(crate) fn only_ones_after(w: &World, p: &Person) -> Option<Division> {
    if p.stage != Stage::HighSchool {
        return None;
    }
    let mut to = None;
    for j in p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|o| o.0)) {
        match w.programs[j].division {
            Division::FBS | Division::FCS => return None,
            Division::D2 => to = Some(Division::D2),
            d if late(d) => to = to.or(Some(d)),
            _ => {}
        }
    }
    to
}
