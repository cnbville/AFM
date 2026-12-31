//! What a team hears about how a man works, and what it is worth to it
//! (2026-12-30).
//!
//! Before this only the draft asked. Free agency, trades, the portal and a
//! recruit's place on a board priced a man on his play, his body and the
//! trouble in the papers, so a man who is first in the building and one who
//! does what he must cost the same, though the first keeps growing and the
//! second fades.
//!
//! Real teams ask. Whiting and Maynes (Journal of Applied Psychology 2016)
//! read 440 receivers and linebackers drafted from 2006 to 2012: working
//! harder than asked and helping teammates went with better pro seasons, and
//! clubs, who can ask the people around a man, weighed it more than the
//! draft experts, who can't. Trouble added nothing to that, and the NFL's
//! arrested veterans were paid no less (Soebbing, Wicker and Watanabe 2023),
//! so trouble keeps its own small prices (`pro::market::case_cut`,
//! `recruit_risk`) and is not read here.
//!
//! * Who tells it ([`Told`]): his own team sees him every day; a coach who
//!   had him before knows him nearly as well; everyone else calls people,
//!   who are kind about him, and hears less the poorer its eye for people.
//!   A recruit is only asked about by a staff in touch with his coach.
//! * What it heard ([`Told::hears`]): his work in the week with the error
//!   such a word has, counted by how sure it is. The same team hears the
//!   same of a man all year. Film never tells it, nor does a hidden number.
//! * What it is worth: in points of play, what such men add over the seasons
//!   the team would have him, or what real teams pay for them where that is
//!   more ([`pro`], [`college`], [`recruit`]).
//! * Who stays ([`stays`], [`stays_at_college`], 2026-12-31): the same worth
//!   counts when a team picks between its own men, at the final cuts, on the
//!   practice squad and on a college staff's list. It sits beside the read
//!   of how he plays and never in it, so it decides between men who are
//!   close and saves nobody who is far off.
//!
//! What a big contract would do to a man stays with your own Judging
//! Character (`training::deals`): no club reads it. Every size here is
//! proposed, not confirmed.

use crate::same::Same;

use super::coach::{Employer, Group};
use super::front_office as fo;
use super::scouting::readers::Staff;
use super::season::key_normal;
use super::{Person, World};

/// Trials only: `AFM_CHARACTER=off` leaves every market deaf, as before; a
/// number counts what it hears that many times, and `markets` hears it in
/// the markets but not when a team picks who stays.
static ARM: std::sync::LazyLock<(f64, bool)> = std::sync::LazyLock::new(|| match std::env::var("AFM_CHARACTER") {
    Ok(x) if x == "off" => (0.0, false),
    Ok(x) if x == "markets" => (1.0, false),
    Ok(x) => (x.parse().unwrap_or(1.0), true),
    _ => (1.0, true),
});

fn dial() -> f64 {
    ARM.0
}

/// Who tells a team how a man works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Told {
    /// The people he works for see it every day.
    Own,
    /// A coach on the staff had him somewhere else.
    HadHim,
    /// The people around him, on the phone.
    Call,
}

/// The usual man's work ethic and how far men lie apart in it, among college
/// men and recruits, and among pros until the league's own is read each
/// spring (`Market::workers`): two national classes, both kinds of career.
const COLLEGE_USUAL: (f64, f64) = (11.0, 3.5);
const PRO_USUAL: (f64, f64) = (12.8, 3.4);

/// What teams pay for a man known to work, in points of play a spread, over
/// a deal or a career. One the calls speak well of (a spread and a half) then
/// costs about 8% more, a point of play being 12% of a veteran's price.
/// Whiting and Maynes: a few reports of helping and working harder than
/// asked went with $105,000 more in a receiver's first year and $143,000 in a
/// linebacker's, roughly a tenth of what a drafted man made then. It is more
/// than his own growth in a standard career: the room sees how he works too.
const PAID: f64 = 0.75;
/// The same as a share of his pay a spread.
const PAY_SHARE: f64 = 0.09;

/// What a spread of a recruit's work moves him on a staff's board, in spreads
/// of the class's film: a little less than how well he fits what the staff
/// runs (`recruiting::FIT_EVAL`, 0.3), and less than half a star. College
/// coaches name character first more often than ability (NCSA 2019: 35%
/// against 23%), but the boards they sign from follow talent.
const ON_BOARD: f64 = 0.2;

/// What a spread of work in the week adds to a pro himself, in points of play
/// beside a man of the same rating and age (`character_check class`, four
/// national classes of each kind): one season on 0.18 at 22 and nothing from
/// 29 where practice does the growing, and 0.9 at 22 falling to 0.35 at 33 in
/// an Open development career, where his own hours do. Over a deal's three
/// seasons 1.5 and 1.8 times that. A team pays for that, or what teams pay
/// (`PAID`) where it is more; half of `PAID` for a season alone.
fn pro_worth(open: bool, age: u32, one_year: bool) -> f64 {
    let on = age as f64 - 22.0;
    let (year, deal) = if open { (0.9 - 0.05 * on, 1.8) } else { (0.18 - 0.026 * on, 1.5) };
    match one_year {
        true => year.max(0.5 * PAID),
        false => (year * deal).max(PAID),
    }
}

/// How much of what teams pay for his work a man with few falls left still
/// brings: half with one, all of it with three.
fn few_falls(falls: u32) -> f64 {
    (0.25 + 0.25 * falls.clamp(1, 4) as f64).min(1.0)
}

/// The same for a college man over the falls he has left: 0.32 and 0.72 a
/// spread a season on, averaged over them, or what teams pay for it.
fn college_worth(open: bool, falls: u32) -> f64 {
    let a_fall = if open { 0.72 } else { 0.32 };
    (a_fall * (falls.clamp(1, 4) as f64 + 1.0) / 2.0).max(PAID * few_falls(falls))
}

impl Told {
    /// How far the word lies from what he does, in trait points. A call is a
    /// scout's (`scouting::file::week_sees`), sharper with a better eye for
    /// people; the kindness in it is the same for everybody, so nobody is
    /// fooled by it.
    fn sd(self, eye: f64) -> f64 {
        match self {
            Told::Own => 1.0,
            Told::HadHim => 1.8,
            Told::Call => 3.0 * super::scouting::file::sharp(eye.clamp(1.0, 20.0)),
        }
    }

    /// What it makes of his work in the week beside the usual man's, in
    /// spreads: what it heard, counted by how sure it is.
    pub(crate) fn hears(self, p: &Person, (usual, apart): (f64, f64), eye: f64, key: u64) -> f64 {
        let sd = self.sd(eye);
        let word = p.player.personality.work_ethic + sd * key_normal(key ^ 0xC4A2_0000, p.player.id as u64);
        let trust = apart * apart / (apart * apart + sd * sd);
        trust * (word - usual) / apart
    }
}

/// The seasons a club goes on knowing a man who has left it.
const STILL_KNOWS: i32 = 2;

/// Who tells NFL club `t` how pro `i` works.
pub(crate) fn told_club(w: &World, t: usize, i: usize) -> Told {
    let p = &w.people[i];
    let Some(c) = p.pro.as_ref() else { return Told::Call };
    let recent = |s: &super::pro::ProSeason| s.team == Some(t) && s.year > w.year - STILL_KNOWS;
    if c.team == Some(t) || c.seasons.iter().rev().any(recent) {
        return Told::Own;
    }
    let club = &w.nfl[t];
    let had = |k: usize| {
        p.college_staff.iter().any(|s| s.2 == Some(k) || s.3 == Some(k))
            || w.coaches[k].history.iter().any(|x| match x.employer {
                Employer::Nfl(a) => c.seasons.iter().any(|s| s.team == Some(a) && (x.from..=x.to).contains(&s.year)),
                _ => false,
            })
    };
    match [club.head_coach, club.oc, club.dc].into_iter().flatten().any(had) {
        true => Told::HadHim,
        false => Told::Call,
    }
}

/// Who tells program `j`'s staff how a college man works.
pub(crate) fn told_program(w: &World, j: usize, p: &Person) -> Told {
    if p.college == Some(j) {
        return Told::Own;
    }
    let prog = &w.programs[j];
    let staff = [prog.head_coach, prog.oc, prog.dc, prog.position_coaches[Group::of(p.player.position) as usize]];
    match p.college_staff.iter().any(|s| staff.iter().any(|&k| k.is_some() && (k == s.2 || k == s.3))) {
        true => Told::HadHim,
        false => Told::Call,
    }
}

/// What NFL club `t` makes of how pro `i` works, in points of play: on its
/// price for him, never on its read of how he plays. For a season alone or
/// for the years of a deal, and more to a club that needs its men to work
/// (`scouts::needs_workers`).
///
/// Your own club goes by your file, as his page shows it.
pub(crate) fn pro(w: &World, t: usize, i: usize, one_year: bool) -> f64 {
    let p = &w.people[i];
    let worth = dial() * pro_worth(p.player.learning.is_some(), p.player.age, one_year);
    if worth <= 0.0 {
        return 0.0;
    }
    let men = Some(w.market.workers).filter(|m| m.1 > 0.0).unwrap_or(PRO_USUAL);
    let need = w.market.needs.get(t).copied().unwrap_or(1.0);
    let word = if w.seat_club(t) {
        on_file(w, Staff::Club(t), p, men)
    } else {
        let club = &w.clubs[t];
        let eye =
            club.scouts.get(super::pro::scouts::director(&club.scouts) as usize).map_or(10.0, |s| s.character as f64);
        let key = w.options.seed as u64 ^ (w.year as u64) << 24 ^ (t as u64) << 48;
        told_club(w, t, i).hears(p, men, eye, key)
    };
    worth * need * word
}

/// The same as a share of what he costs, for a man still worth his draft slot
/// in a trade (`trades::draft_read`): a slot is no veteran's price, so his
/// work moves it by the share of a drafted man's pay the study found.
pub(crate) fn pro_share(w: &World, t: usize, i: usize) -> f64 {
    (PAY_SHARE / PAID * pro(w, t, i, false)).same_exp()
}

/// What his work counts for when NFL club `t` picks who stays, in points of
/// play beside its read of him: at the final cuts, for the practice squad,
/// for a reserve/future deal and when one man must make way in season. A
/// man it has past this season, or a young one it would bring along, counts
/// for the years of a deal; anyone else for the season alone.
pub(crate) fn stays(w: &World, t: usize, i: usize) -> f64 {
    if !ARM.1 {
        return 0.0;
    }
    let p = &w.people[i];
    let years = p.pro.as_ref().is_some_and(|c| {
        c.contract.as_ref().is_some_and(|k| k.team == t && k.last_year() > w.year)
            || super::pro::squad::squad_eligible(c, p.player.age)
    });
    pro(w, t, i, !years)
}

/// The same on a college staff's list, over the `falls` he has left: how
/// much less it asks of his play before it moves on from him. Your staff
/// goes by your file on him, as his page shows it.
pub(crate) fn stays_at_college(w: &World, j: usize, p: &Person, falls: u32) -> f64 {
    if !ARM.1 {
        return 0.0;
    }
    let word = match super::scouting::readers::seat_staff(w) {
        Some(yours) if yours == Staff::Program(j) => dial() * on_file(w, yours, p, COLLEGE_USUAL),
        _ => staff_heard(w, j, p),
    };
    word * college_worth(p.player.learning.is_some(), falls)
}

/// What your staff's file on him says of his work in the week, in spreads,
/// counted by how sure it is: nothing until somebody has told you.
fn on_file(w: &World, staff: Staff, p: &Person, (usual, apart): (f64, f64)) -> f64 {
    use super::scouting::{file, readers};
    let Some((_, _, f)) = readers::read(w, staff, p.player.id) else { return 0.0 };
    let r = f.traits[file::WORK];
    if !r.seen {
        return 0.0;
    }
    apart * (r.centre - usual) / (apart * apart + r.sd * r.sd)
}

/// What program `j`'s staff heard of how a college man works, in spreads:
/// what its head coach and his position coach were told. Your program's
/// figure is the market's: what his work is worth to you is your own call.
fn staff_heard(w: &World, j: usize, p: &Person) -> f64 {
    if dial() <= 0.0 || fo::yours_program(w, j, fo::Duty::Board) {
        return 0.0;
    }
    dial() * told_program(w, j, p).hears(p, COLLEGE_USUAL, eye(w, j, p), program_key(w, j))
}

/// What his work is worth to the staff in points of play over the `falls` it
/// would give him: whether it calls him.
pub(crate) fn college(w: &World, j: usize, p: &Person, falls: u32) -> f64 {
    staff_heard(w, j, p) * college_worth(p.player.learning.is_some(), falls)
}

/// The same on the scale its bids run on, where a point of play moves the
/// money by `nil_bid::BID_PLAY`, a quarter of what it moves an NFL price: the
/// same share of his pay as a pro's, or his growth where that is more.
pub(crate) fn college_money(w: &World, j: usize, p: &Person) -> f64 {
    let falls = super::eligibility::seasons_after(p, w.programs[j].division, super::eligibility::next_season(w) - 1);
    let share = PAY_SHARE * few_falls(falls) / super::nil_bid::BID_PLAY;
    staff_heard(w, j, p) * share.max(college_worth(p.player.learning.is_some(), falls))
}

/// What a transfer's work leaves of a bid.
pub(crate) fn bid_share(w: &World, j: usize, p: &Person) -> f64 {
    (super::nil_bid::BID_PLAY * college_money(w, j, p)).same_exp()
}

/// What a recruit's coach told a staff that is in touch with him, in spreads
/// of the class's film on its board (`ON_BOARD`). In an Open development
/// career the projection a staff grades him on already counts the hours he
/// will put in (`training::hours::foreseen`), so it is not counted twice.
pub(crate) fn recruit(p: &Person, eye: f64, key: u64) -> f64 {
    if p.player.learning.is_some() {
        return 0.0;
    }
    dial() * ON_BOARD * Told::Call.hears(p, COLLEGE_USUAL, eye, key)
}

/// How well a staff reads people: its head coach and his position coach.
fn eye(w: &World, j: usize, p: &Person) -> f64 {
    let prog = &w.programs[j];
    let of = |k: Option<usize>| k.map_or(10.0, |k| w.coaches[k].evaluation());
    0.5 * (of(prog.head_coach) + of(prog.position_coaches[Group::of(p.player.position) as usize]))
}

fn program_key(w: &World, j: usize) -> u64 {
    w.options.seed as u64 ^ (w.year as u64) << 24 ^ (j as u64) << 40 ^ 0x77
}
