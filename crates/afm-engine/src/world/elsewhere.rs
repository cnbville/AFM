//! What waits for an FBS starter elsewhere (Cain 2026-12-22, "yes if their
//! personality inclines them so"): a man who starts already still leaves
//! for more money or a bigger stage when that is who he is. Until then the
//! portal lean read playing time only, so a Power 4 starter had almost no
//! reason to go, and far fewer changed schools a year than do in real life.
//!
//! On the day he decides, he weighs his best place elsewhere against the
//! one he has ([`pull`]):
//! - only schools where he'd start next fall, by his play as everyone can
//!   read it, against the men each has coming back;
//! - the money there is what that school would really pay him against the
//!   others who want him, less his buyout (`nil_bid::price`, NIL Go); the
//!   money here is his school's own for next year, its offer to keep him in
//!   it. So a school that matches the market gives him no money reason;
//! - the place is everything else he weighs in a school, on his own wants
//!   (`recruiting::utility`): its level and name, the road to the pros,
//!   home, academics.
//!
//! Who he is decides what that is worth. Greed sizes the money, ambition
//! and ego the stage, loyalty what it takes to leave at all. A man whose
//! makeup and wants don't lift the best place past what holds him has no
//! pull whatever his play: being good alone still gives none (Cain's item
//! 9, 2026-11-13, `college::lean_checkpoint`).
//!
//! The pull is added to his lean, not multiplied into it: it is a reason of
//! its own, not a louder version of being short of snaps. Below FBS the way
//! up is the standouts' own road (`recruiting::portal_open`). Sizes
//! proposed, not confirmed.

use crate::player::{PlayingTime, Trait};
use crate::positions::POSITION_COUNT;

use super::data::{DIVISION_COUNT, Division};
use super::recruiting::{self, Purse};
use super::{Stage, World, nil_bid};

/// The lean events the pull writes: the money's part, then the place's.
pub(crate) const MORE_MONEY: &str = "real money waiting elsewhere";
pub(crate) const BIGGER_STAGE: &str = "a bigger stage waiting elsewhere";

/// What a school has to beat by to move a starter of average loyalty, in
/// `recruiting::utility`'s points: his teammates, his coaches, a system he
/// knows and the move itself.
const STAY: f64 = 0.45;
/// How fast the chance to leave grows past what holds him, per point.
const RATE: f64 = 0.9;
/// How far his makeup moves each side of it, per trait point over ten
/// (`Traits::z`): greed on the money, ambition and ego on the place,
/// loyalty and how easily he settles somewhere new on what holds him.
const GREED: f64 = 1.6;
const AMBITION: f64 = 1.4;
const EGO: f64 = 0.5;
const LOYALTY: f64 = 1.5;
const SETTLES: f64 = 0.4;
/// Sitting out a year first (`recruiting::transfer_sits`) keeps most
/// starters where they are.
const SITS: f64 = 0.15;

/// Trial tooling (`debug`): the game without the pull, so one build measures
/// both (`starter_moves off`). The game has no switch.
#[cfg(feature = "debug")]
pub(crate) static OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn off() -> bool {
    #[cfg(feature = "debug")]
    {
        OFF.load(std::sync::atomic::Ordering::Relaxed)
    }
    #[cfg(not(feature = "debug"))]
    {
        false
    }
}

/// The schools an FBS starter could start for, read once a day.
pub(crate) struct Board {
    /// FBS programs that take a transfer and play next season.
    schools: Vec<usize>,
    /// Each program's men coming back at each spot by their play, best
    /// first.
    depth: Vec<Vec<Vec<f64>>>,
    medians: [[f64; POSITION_COUNT]; DIVISION_COUNT],
    lifts: nil_bid::Lifts,
    unproven: nil_bid::Unproven,
    free: Option<usize>,
    one_time: bool,
    /// The window's own flow (`recruiting::era_factor`), which the portal's
    /// draw multiplies every lean by. The pull is a yearly chance already.
    era: f64,
}

impl Board {
    pub(crate) fn new(w: &World, label: i32) -> Board {
        let schools: Vec<usize> = (0..w.programs.len())
            .filter(|&j| {
                let prog = &w.programs[j];
                prog.division == Division::FBS && super::ncaa::takes_transfers(prog) && prog.plays(label + 1)
            })
            .collect();
        let unproven = nil_bid::Unproven::read(w);
        let mut depth = vec![Vec::new(); w.programs.len()];
        for &j in &schools {
            let mut spots = vec![Vec::new(); POSITION_COUNT];
            for &i in &w.programs[j].roster {
                let p = &w.people[i];
                if p.stage == Stage::College && coming_back(p, label) {
                    spots[p.player.position.index()].push(nil_bid::market_read(w, p, &unproven));
                }
            }
            for v in &mut spots {
                v.sort_by(|a: &f64, b| b.total_cmp(a));
            }
            depth[j] = spots;
        }
        let rules = w.changes.rules(label);
        Board {
            schools,
            depth,
            medians: recruiting::nil_medians(w),
            lifts: recruiting::bid_lifts(w),
            unproven,
            free: recruiting::nil_go_free(w),
            one_time: w.changes.rules(label + 1).one_time_transfer,
            era: recruiting::era_factor(label, rules.transfer),
        }
    }

    /// The window's flow.
    pub(crate) fn era(&self) -> f64 {
        self.era
    }
}

/// Whether an FBS man has a season left here after `label`.
fn coming_back(p: &super::Person, label: i32) -> bool {
    p.cal.portal.is_none()
        && p.cal.declare_plan != Some(true)
        && !super::college::no_season_left(p, Division::FBS, label)
}

/// His best place elsewhere against the one he has, in `utility`'s points:
/// the money's part and the place's, as he weighs them, and what it takes
/// to move him.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Best {
    pub school: usize,
    pub money: f64,
    pub place: f64,
    pub hold: f64,
    /// He'd sit a season out first.
    pub sits: bool,
}

impl Best {
    /// His yearly chance to go for it.
    pub(crate) fn chance(&self) -> f64 {
        let over = (self.money + self.place - self.hold).max(0.0);
        (1.0 - (-RATE * over).exp()) * if self.sits { SITS } else { 1.0 }
    }

    /// The money's share of what draws him.
    fn money_share(&self) -> f64 {
        let (m, p) = (self.money.max(0.0), self.place.max(0.0));
        if m + p > 0.0 { m / (m + p) } else { 0.0 }
    }
}

/// The best place elsewhere for player `i`, an FBS starter with a season
/// left; `here` is his own school's money for next year. None for anyone
/// else, or with nowhere he'd start.
pub(crate) fn best(w: &World, b: &Board, label: i32, i: usize, here: f64) -> Option<Best> {
    let p = &w.people[i];
    let c = p.college?;
    if off()
        || p.stage != Stage::College
        || w.programs[c].division != Division::FBS
        || p.last_role != Some(PlayingTime::Starter)
        || !coming_back(p, label)
        || super::ncaa::service_owed(&w.programs[c], p, label)
    {
        return None;
    }
    let pos = p.player.position;
    let k = pos.index();
    let perf = nil_bid::market_read(w, p, &b.unproven);
    let med = b.medians[Division::FBS as usize][k];
    let edge = if med.is_finite() { perf - med } else { 0.0 };
    let slots = crate::league::depth_slots(pos).starters;
    // Where he'd start, with each school's top bid in the money years.
    let paid = super::ncaa::nil_era(w.today.year());
    let open: Vec<(usize, f64)> = b
        .schools
        .iter()
        .filter(|&&j| j != c && b.depth[j][k].iter().take_while(|&&v| v >= perf).count() < slots)
        .map(|&j| {
            let top = if paid {
                recruiting::portal_nil(w, j, p, (PlayingTime::Starter, edge), &b.lifts, false).2
            } else {
                0.0
            };
            (j, top)
        })
        .collect();
    let first = open.iter().map(|x| x.1).fold(0.0, f64::max);
    let second = {
        let at = open.iter().position(|x| x.1 >= first);
        open.iter().enumerate().filter(|x| Some(x.0) != at).map(|x| x.1.1).fold(0.0, f64::max)
    };
    let t = &p.player.personality.traits;
    let (greed, ambition, ego) = (t.z(Trait::Greed), t.z(Trait::Ambition), t.z(Trait::Ego));
    let want_money = (1.0 + GREED * greed).max(0.0);
    let want_place = (1.0 + AMBITION * ambition + EGO * ego).max(0.0);
    let left = super::eligibility::seasons_after(p, Division::FBS, label);
    let purse = Purse::new(w, i, left, med.is_finite().then_some(edge));
    let fits = super::systems::fits(&p.player, pos, &w.system_norms);
    let place = |j: usize| recruiting::place_appeal(w, &fits, p, j);
    let home = place(c);
    let buyout = p.cal.nil_deal.filter(|d| d.contract()).map_or(0.0, |d| d.buyout());
    let (school, money, stage) = open
        .iter()
        .map(|&(j, top)| {
            // The others who want him and what he has here set the price.
            let rival = if top >= first { second } else { first }.max(here);
            let gross = (nil_bid::price(top, rival) - buyout).max(0.0);
            let there = if gross > 0.0 {
                recruiting::cleared(
                    &w.programs[j],
                    w.today,
                    gross,
                    recruiting::go_top(w, j, p, PlayingTime::Starter, edge),
                    b.free == Some(j),
                )
            } else {
                0.0
            };
            (j, purse.over(there, here), place(j) - home)
        })
        .map(|(j, m, s)| (j, m * if m > 0.0 { want_money } else { 1.0 }, s * if s > 0.0 { want_place } else { 1.0 }))
        .max_by(|x, y| (x.1 + x.2).total_cmp(&(y.1 + y.2)).then(y.0.cmp(&x.0)))?;
    let hold = STAY * (1.0 + LOYALTY * t.z(Trait::Loyalty) - SETTLES * t.z(Trait::Adaptability)).max(0.2);
    let sits = recruiting::transfer_sits(
        w.today,
        b.one_time,
        Division::FBS,
        Division::FBS,
        p.cal.graduated,
        recruiting::four_year_transfers(w, p),
    );
    Some(Best { school, money, place: stage, hold, sits })
}

/// The pull as his lean's own events: what each part multiplies a lean of
/// `lean` by so it grows by his chance to go for what waits elsewhere.
/// `feel` is what his days here do to it (his trust, his mood, a talk).
pub(crate) fn parts(b: &Best, era: f64, lean: f64, feel: f64) -> Vec<(&'static str, f64)> {
    let add = (b.chance() * feel).min(0.95) / era.max(1e-6);
    if lean <= 0.0 || add < 1e-4 {
        return Vec::new();
    }
    let money = add * b.money_share();
    let mut v = Vec::new();
    let mut at = lean;
    for (why, x) in [(MORE_MONEY, money), (BIGGER_STAGE, add - money)] {
        if x > 1e-6 {
            v.push((why, (at + x) / at));
            at += x;
        }
    }
    v
}

/// What each part of the pull multiplied his lean by at his last read.
fn last(p: &super::Person) -> (f64, f64) {
    let part = |why: &str| super::stay_read::last_read(p).filter(|e| e.0 == why).map(|e| e.1).product::<f64>();
    (part(MORE_MONEY), part(BIGGER_STAGE))
}

/// His lean with nothing waiting elsewhere: the part of the portal's flow a
/// staff's word that he isn't in its plans replaces
/// (`folk::roster_call::flow_factors`). What waits elsewhere isn't.
pub(crate) fn without(p: &super::Person) -> f64 {
    let (m, s) = last(p);
    p.cal.lean / (m * s)
}

/// What drew him when the pull is most of his lean, as the last day's read
/// left it: [`MORE_MONEY`] or [`BIGGER_STAGE`], None when he has other
/// reasons first.
pub(crate) fn draws(p: &super::Person) -> Option<&'static str> {
    let (m, s) = last(p);
    if m * s < 2.0 {
        return None;
    }
    // Of a lean of 1 before them, each added this much.
    Some(if m - 1.0 >= m * (s - 1.0) { MORE_MONEY } else { BIGGER_STAGE })
}

/// The lean events that are his place and his nature, already in what holds
/// him ([`best`]) or nothing to do with a better offer. The rest (a talk
/// that went well, a coach who left, a friend in the portal) moves the pull
/// as it moves his lean.
pub(crate) const NOT_FELT: [&str; 14] = [
    "good enough to start elsewhere",
    "no starting job waiting elsewhere",
    "his competitiveness",
    "content where he is",
    "homesick, far from home",
    super::college::FEW_LAND,
    super::college::MANY_LAND,
    recruiting::STEERED_LEAN,
    recruiting::STEERED_STAYS,
    "earning snaps by midseason",
    "no snaps by midseason",
    "loyal to the program",
    "no deep ties to the program",
    "sat out the season to transfer",
];
