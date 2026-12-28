//! Who a conference invites (big leagues invite the right schools,
//! 2026-12-23). After 2026 a league shops for members when it has a reason
//! (it lost one, it is under eight, or its media deal comes up within two
//! seasons) and once in a while without one, and it is the league that
//! picks: its members weigh each school by what real leagues weigh, the TV
//! homes it brings (`media_value`), how it has played its last three
//! seasons against who it played (`season_share`), its academics against
//! theirs, how far it is from them and the ties it has with them. The
//! school then says yes or no by its own pay, its exit fee and the step up.
//!
//! Before, every school was sorted by how much richer it would get against
//! its old pay, so the poorest went first, and a league took anyone worth
//! 97% of its average member whatever its results or map: Rice went to the
//! Big Ten after a 2-10 season, San Diego State to the SEC. Real leagues
//! took the best of the rest: from 2005 to 2025 the schools that joined a
//! power league from below had won 72% of their last three seasons' games,
//! the 83rd percentile of FBS, and none had played worse than the league's
//! weakest member (`data/real-world/realign_real.json`). Sizes are
//! proposed, not confirmed.

use super::college::{announce, football_members, media_value, tier, tier_name_power};
use super::{data, draw};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::data::{AcademicTier, Division};
use crate::world::geo;
use crate::world::program::{Program, season_share};

/// The weights of a school's TV draw and its results in the members'
/// read, each against the league's average member (1 an average member).
pub const DRAW_WEIGHT: f64 = 0.6;
pub const FORM_WEIGHT: f64 = 0.4;
/// Off the read for a school that has played worse than the league's
/// weakest member its last three seasons. A power league never takes one
/// from below (none of the 14 real ones from 2005 to 2025 had); a move
/// between two power leagues or below them can (19% and 26% of the real
/// ones), as leagues fell apart or schools followed the money.
pub const UNDER_THE_LOWEST: f64 = 0.15;
/// Off the read for each step of academics under the league's average,
/// times how much the league's own members hold it (a league of research
/// universities minds most).
pub const ACADEMICS: f64 = 0.5;
/// Off the read at the most for a school far from the league (its mean
/// miles to every member: every sport plays them all), from `MAP_FREE`
/// miles to `MAP_FREE + MAP_SPAN`. A power league's money carries a far
/// school with a big draw (USC and UCLA to the Big Ten); a smaller league's
/// budget minds the miles more (`MAP_SMALL`).
pub const MAP: f64 = 0.5;
pub const MAP_SMALL: f64 = 0.8;
pub const MAP_FREE: f64 = 600.0;
pub const MAP_SPAN: f64 = 1200.0;
/// The years a school spreads its exit fee over when it weighs a move:
/// a move is for good.
pub const EXIT_YEARS: f64 = 10.0;
/// On the read for each member it has a rivalry with or shared a league
/// with (up to three).
pub const TIE: f64 = 0.04;
/// Off the read for each member in its state with more pull: a member
/// guards its home turf (Florida and Florida State against South Florida).
pub const TURF: f64 = 0.04;
/// The members invite a school whose read reaches this (1 an average
/// member: a league takes one a little under its average), plus
/// `CROWDED` for each member past `ROOMY`.
pub const BAR: f64 = 0.95;
pub const CROWDED: f64 = 0.05;
pub const ROOMY: usize = 16;
/// A league under eight members, which FBS requires, takes what it can.
pub const BAR_REBUILD: f64 = 0.55;
/// Most members a power league and the others hold (the Big Ten's 18;
/// the American's and the Sun Belt's 14).
pub const POWER_MOST: usize = 18;
pub const OTHER_MOST: usize = 14;
/// The chance a league shops in a summer: under eight, it lost a member
/// last season or this summer, its deal comes up within two seasons, and
/// otherwise.
pub const SHOP_REBUILD: f64 = 1.0;
pub const SHOP_LOST: f64 = 0.8;
pub const SHOP_DEAL: f64 = 0.45;
pub const SHOP_IDLE: f64 = 0.15;
/// An FCS school's results read at this share of an FBS school's (an FCS
/// champion reads like a middling Group of 5 team).
pub const FCS_FORM: f64 = 0.6;

/// What a school brings a league, as the league's members read it.
#[derive(Clone, Debug)]
pub struct Case {
    /// Its TV draw against the league's average member.
    pub draw: f64,
    /// Its last three seasons' share against the league's average member.
    pub form: f64,
    /// Whether it has played at least as well as the league's weakest member.
    pub above_lowest: bool,
    /// Its academics' gap under the league's average, times how much the league holds them.
    pub schooling: f64,
    /// The mean miles to its members.
    pub miles: f64,
    /// Members it has a rivalry with or shared a league with.
    pub ties: u32,
    /// Members in its state with more pull.
    pub turf: u32,
    /// The members' read, 1 an average member.
    pub read: f64,
    /// The read the members need to invite it now.
    pub bar: f64,
}

impl Case {
    pub fn invited(&self) -> bool {
        self.read >= self.bar
    }
}

fn academics(t: AcademicTier) -> f64 {
    match t {
        AcademicTier::Aau => 1.0,
        AcademicTier::R1 => 0.75,
        AcademicTier::R2 => 0.5,
        AcademicTier::Other => 0.25,
    }
}

/// Its last three seasons' share against who it played, an FCS season at
/// `FCS_FORM`; a school with no seasons reads as an average one.
pub fn form(p: &Program) -> f64 {
    let s: Vec<f64> = p
        .seasons
        .iter()
        .rev()
        .filter(|s| s.wins + s.losses > 0)
        .take(3)
        .map(|s| {
            let at = match s.division.unwrap_or(p.division) {
                Division::FBS => 1.0,
                Division::FCS => FCS_FORM,
                _ => FCS_FORM * 0.5,
            };
            season_share(s) * at
        })
        .collect();
    if s.is_empty() {
        return 0.5 * if p.division == Division::FBS { 1.0 } else { FCS_FORM };
    }
    s.iter().sum::<f64>() / s.len() as f64
}

/// Whether two programs have shared a league: in the world's seasons or
/// in their real past.
fn shared_league(a: &Program, b: &Program) -> bool {
    let indep = |c: &str| c.contains("Independent");
    let seasons = a.seasons.iter().any(|s| {
        s.conference.as_deref().is_some_and(|c| {
            !indep(c) && b.seasons.iter().any(|t| t.year == s.year && t.conference.as_deref() == Some(c))
        })
    });
    seasons
        || a.history.iter().any(|x| {
            x.2.is_some()
                && !indep(&x.3)
                && b.history.iter().any(|y| y.2.is_some() && y.3 == x.3 && y.0 <= x.1 && x.0 <= y.1)
        })
}

fn rivals(a: &Program, b: &Program) -> bool {
    let (x, y) = (a.real_name.as_str(), b.real_name.as_str());
    crate::calendar::data::RIVALRIES.iter().any(|r| (r.a == x && r.b == y) || (r.a == y && r.b == x))
}

/// A conference's members as it will stand next season: those that stay
/// and those announced to join.
pub fn roster(w: &World, c: &str, year: i32) -> Vec<usize> {
    let mut m: Vec<usize> =
        football_members(w, c, year).into_iter().filter(|&p| !w.realign.iter().any(|r| r.0 == p)).collect();
    m.extend(w.realign.iter().filter(|r| r.1 == c).map(|r| r.0));
    m.sort_unstable();
    m.dedup();
    m
}

/// The case a school makes to a league; None for a league with no members.
pub fn case(w: &World, p: usize, c: &str, year: i32) -> Option<Case> {
    let m: Vec<usize> = roster(w, c, year).into_iter().filter(|&q| q != p).collect();
    if m.is_empty() {
        return None;
    }
    let me = &w.programs[p];
    let n = m.len() as f64;
    let values: Vec<f64> = m.iter().map(|&q| media_value(w, q)).collect();
    let mine = media_value(w, p);
    let draw = mine / (values.iter().sum::<f64>() / n).max(1e-6);
    let forms: Vec<f64> = m.iter().map(|&q| form(&w.programs[q])).collect();
    let my_form = form(me);
    let form_rel = my_form / (forms.iter().sum::<f64>() / n).max(0.05);
    let above_lowest = my_form >= forms.iter().copied().fold(f64::INFINITY, f64::min);
    let acad = m.iter().map(|&q| academics(w.programs[q].academic_tier)).sum::<f64>() / n;
    let schooling = (acad - academics(me.academic_tier)).max(0.0) * acad;
    let here = geo::campus(me.state, &me.city);
    let near =
        m.iter().map(|&q| geo::miles_between(here, geo::campus(w.programs[q].state, &w.programs[q].city))).sum::<f64>()
            / n;
    let ties = m.iter().filter(|&&q| rivals(me, &w.programs[q]) || shared_league(me, &w.programs[q])).count() as u32;
    let turf = m.iter().zip(&values).filter(|(q, v)| w.programs[**q].state == me.state && **v > mine).count() as u32;
    let mut read = DRAW_WEIGHT * draw + FORM_WEIGHT * form_rel;
    if !above_lowest {
        read -= UNDER_THE_LOWEST;
    }
    read -= ACADEMICS * schooling;
    read -= if power(c, year) { MAP } else { MAP_SMALL } * clamp((near - MAP_FREE) / MAP_SPAN, 0.0, 1.0);
    read += TIE * ties.min(3) as f64;
    read -= TURF * turf as f64;
    let bar = if m.len() < 8 {
        BAR_REBUILD
    } else if !above_lowest && power(c, year) && tier(w, p, year) != 0 {
        f64::INFINITY
    } else {
        BAR + CROWDED * m.len().saturating_sub(ROOMY) as f64
    };
    Some(Case { draw, form: form_rel, above_lowest, schooling, miles: near, ties, turf, read, bar })
}

/// Whether a league is a power league this season.
pub(crate) fn power(c: &str, year: i32) -> bool {
    tier_name_power(c) || (matches!(c, "Pac-12" | "Pac-10") && year <= 2023)
}

/// The chance a school says yes to a league's invitation: a step up from
/// below to a power league nearly always (SMU took no media share for nine
/// years to join the ACC); otherwise only for more pay after its exit fee,
/// or a move nearer home inside its level.
fn yes_chance(w: &World, p: usize, c: &str, year: i32) -> f64 {
    let prog = &w.programs[p];
    let from_power = tier(w, p, year) == 0;
    let to_power = power(c, year);
    if from_power && !to_power {
        return 0.0;
    }
    if to_power && !from_power {
        return 0.95;
    }
    let deals = &w.finance.deals;
    let own = deals.iter().find(|d| d.conference == prog.conference);
    let own_pay = own.map_or(data::conference_payout(&prog.conference, prog.division, year), |d| d.per_school as f64);
    let Some(d) = deals.iter().find(|d| d.conference == c) else { return 0.0 };
    let m = roster(w, c, year);
    let mean = m.iter().map(|&q| media_value(w, q)).sum::<f64>() / m.len().max(1) as f64;
    let v = media_value(w, p);
    let new_pay =
        d.k as f64 * (mean * m.len() as f64 + v) / (m.len() + 1) as f64 * 1.035f64.same_powi((year - 2026).max(0));
    let exit = own_pay * if from_power { 2.0 } else { 0.8 };
    let gain = 0.85 * new_pay - own_pay - exit / EXIT_YEARS;
    if gain > 0.0 {
        return clamp(0.4 + gain / own_pay.max(1.0e6), 0.4, 0.8);
    }
    // Inside the Group of 5 a school also moves for a league nearer home
    // with the same money (the American's Texas schools, C-USA's moves).
    if !from_power && prog.division == Division::FBS && !prog.conference.contains("Independent") {
        let here = geo::campus(prog.state, &prog.city);
        let mean_miles = |list: &[usize]| {
            let v: Vec<f64> = list
                .iter()
                .filter(|&&q| q != p)
                .map(|&q| geo::miles_between(here, geo::campus(w.programs[q].state, &w.programs[q].city)))
                .collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        };
        let old = mean_miles(&football_members(w, &prog.conference, year));
        if gain > -0.1 * own_pay && mean_miles(&m) < 0.7 * old {
            return 0.4;
        }
    }
    0.0
}

/// Whether a league has lost a member: one that left with this football
/// year, or one that has said it will leave with the next.
pub(crate) fn lost_one(w: &World, c: &str, year: i32) -> bool {
    let leaving = w.realign.iter().any(|r| r.1 != c && w.programs[r.0].conference == c);
    let left = w.programs.iter().any(|p| {
        p.conference != c && p.seasons.last().is_some_and(|s| s.year == year - 1 && s.conference.as_deref() == Some(c))
    });
    leaving || left
}

/// Why a league shops this summer, as its chance: under eight, a member
/// lost, its deal up soon, or none.
fn shop_chance(w: &World, c: &str, year: i32, until: i32) -> f64 {
    let n = roster(w, c, year).len();
    if n < 8 {
        return SHOP_REBUILD;
    }
    if lost_one(w, c, year) {
        SHOP_LOST
    } else if until - year <= 2 {
        SHOP_DEAL
    } else {
        SHOP_IDLE
    }
}

/// Realignment after 2026: each league with a reason shops, the richest
/// first, and invites the schools its members read best that clear its
/// bar, up to its room (four when it must refill, else two); the school
/// says yes by `yes_chance`. A league under eight members also reads the
/// FCS (it fills from below). Moves are announced in the summer and take
/// effect the next season; the history before 2026 is the real one.
pub(crate) fn realign(w: &mut World, year: i32) {
    let mut leagues: Vec<(f64, String, i32)> = w
        .finance
        .deals
        .iter()
        .filter_map(|d| {
            let m = football_members(w, &d.conference, year);
            if m.is_empty() {
                return None;
            }
            let mean = m.iter().map(|&q| media_value(w, q)).sum::<f64>() / m.len() as f64;
            Some((mean, d.conference.clone(), d.until))
        })
        .collect();
    leagues.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut asked: Vec<usize> = Vec::new();
    for (_, c, until) in &leagues {
        let n = roster(w, c, year).len();
        let most = if power(c, year) { POWER_MOST } else { OTHER_MOST };
        if n >= most {
            continue;
        }
        let shop = shop_chance(w, c, year, *until);
        if draw(w, 0x2EA3, name_key(c), year) >= shop {
            continue;
        }
        let refill = n < 8 || shop >= SHOP_LOST;
        let room = (most - n).min(if refill { 4 } else { 2 });
        let mut cands: Vec<(f64, usize)> = Vec::new();
        for p in 0..w.programs.len() {
            let prog = &w.programs[p];
            let fbs = prog.division == Division::FBS;
            let fcs_ok = n < 8 && prog.division == Division::FCS && !power(c, year);
            if !(fbs || fcs_ok)
                || prog.conference == *c
                || prog.real_name == "Notre Dame"
                || !prog.fields_games(year)
                || asked.contains(&p)
                || w.realign.iter().any(|r| r.0 == p)
            {
                continue;
            }
            if fbs && tier(w, p, year) == 0 && !power(c, year) {
                continue;
            }
            if let Some(x) = case(w, p, c, year).filter(Case::invited) {
                cands.push((x.read, p));
            }
        }
        cands.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut took = 0;
        for (_, p) in cands {
            if took >= room {
                break;
            }
            asked.push(p);
            // The members' read can change with each school that says yes.
            if !case(w, p, c, year).is_some_and(|x| x.invited()) {
                continue;
            }
            if draw(w, 0x2EA4, p as u64, year) >= yes_chance(w, p, c, year) {
                continue;
            }
            let up = w.programs[p].division == Division::FCS;
            announce(w, p, c, up);
            took += 1;
        }
    }
}

/// A stable key for a league's own draws (FNV-1a of its name).
fn name_key(c: &str) -> u64 {
    c.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// Whether a league's members would vote a school in if it shopped now
/// (the brand page's read). A league outside the power four that has its
/// eight members reads an FCS school as `lower::levels::to_fbs` does.
pub fn would_invite(w: &World, p: usize, c: &str) -> bool {
    use crate::world::lower::levels;
    let full = !power(c, w.year) && roster(w, c, w.year).len() >= 8;
    if full && w.programs[p].division == Division::FCS {
        return levels::could_step(&w.programs[p], w.year)
            && case(w, p, c, w.year).is_some_and(|x| x.read >= levels::STEP_BAR);
    }
    case(w, p, c, w.year).is_some_and(|x| x.invited())
}
