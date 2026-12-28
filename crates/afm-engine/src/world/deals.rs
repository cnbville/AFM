//! Non-conference games under contract (update 2, lane 6, SC13 and SC14).
//! Real FBS schools book their non-conference dates years ahead: a Power 4
//! home-and-home eight to twelve years out, a neutral-site opener three to
//! six, the home games they buy from a Group of 5 or an FCS school two to
//! six, and the last open date a year or two before. Each February the
//! world's athletic directors fill their open dates up to how full a season
//! that far off usually is, and the schedule builder plays the contracts in
//! their season (`schedule::build`). A one-off home game carries the
//! guarantee its contract names; a neutral-site game pays each side.
//!
//! From 2026 the contracts the real schools have published stand first
//! (`publish`, `future_games.csv`); the athletic directors fill around them.
//!
//! Proposed, not confirmed: how full each season is by how far off it is
//! (`share`), how often each kind of game is booked, and the neutral sites'
//! payouts by year.

use crate::same::Same;
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};

use super::World;
use super::data::{Division, HISTORY_LAST, PUBLISHED_READ, Published, published_from};
use super::schedule::{Game, GameKind};
use super::season::key_uniform;
use crate::calendar::data::RIVALRIES;

/// How far ahead the books run.
pub const HORIZON: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DealKind {
    /// One leg of a home-and-home series.
    HomeAndHome,
    /// A home game the host buys: no return trip, a guarantee to the visitor.
    OneOff,
    /// A neutral-site game, each side paid by the game's organisers.
    Neutral,
}

/// A non-conference game under contract.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Deal {
    pub year: i32,
    /// The host (the designated home side at a neutral site).
    pub home: usize,
    pub away: usize,
    pub kind: DealKind,
    /// A home-and-home's leg (1 or 2); 0 for the other kinds.
    pub leg: u8,
    /// The year it was signed.
    pub signed: i32,
    /// Dollars: the guarantee the host pays (a one-off), each side's payout
    /// (a neutral site); 0 for a home-and-home.
    pub fee: f32,
    /// A neutral site, by index into `SITES`.
    pub site: Option<u8>,
    /// On the real schools' own published lists (`publish`), not signed in
    /// the world: the last to go when a season has too many.
    #[serde(default)]
    pub published: bool,
}

/// A neutral site for an opening-weekend game.
pub struct Site {
    pub stadium: &'static str,
    pub town: &'static str,
    pub state: &'static str,
    pub indoor: bool,
    /// The first season it hosts kickoff games the world signs
    /// (`PUBLISHED_ONLY`: only games the real schools have published there).
    pub first: i32,
}

const PUBLISHED_ONLY: i32 = i32::MAX;

/// The kickoff games' stadiums (2025): Atlanta from 2008 (the Georgia Dome
/// through 2016), Arlington from 2009, Houston from 2013, Charlotte from
/// 2015, Orlando from 2016, Las Vegas from 2021. Then the other neutral
/// sites on the published schedules.
pub const SITES: &[Site] = &[
    Site { stadium: "Mercedes-Benz Stadium", town: "Atlanta", state: "GA", indoor: true, first: 2008 },
    Site { stadium: "AT&T Stadium", town: "Arlington", state: "TX", indoor: true, first: 2009 },
    Site { stadium: "NRG Stadium", town: "Houston", state: "TX", indoor: true, first: 2013 },
    Site { stadium: "Bank of America Stadium", town: "Charlotte", state: "NC", indoor: false, first: 2015 },
    Site { stadium: "Camping World Stadium", town: "Orlando", state: "FL", indoor: false, first: 2016 },
    Site { stadium: "Allegiant Stadium", town: "Las Vegas", state: "NV", indoor: true, first: 2021 },
    Site { stadium: "Nissan Stadium", town: "Nashville", state: "TN", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "New Nissan Stadium", town: "Nashville", state: "TN", indoor: true, first: PUBLISHED_ONLY },
    Site { stadium: "Lambeau Field", town: "Green Bay", state: "WI", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "Gillette Stadium", town: "Foxborough", state: "MA", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "Ford Field", town: "Detroit", state: "MI", indoor: true, first: PUBLISHED_ONLY },
    Site { stadium: "Raymond James Stadium", town: "Tampa", state: "FL", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "EverBank Stadium", town: "Jacksonville", state: "FL", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "Arrowhead Stadium", town: "Kansas City", state: "MO", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "SoFi Stadium", town: "Inglewood", state: "CA", indoor: true, first: PUBLISHED_ONLY },
    Site { stadium: "Independence Stadium", town: "Shreveport", state: "LA", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "MetLife Stadium", town: "East Rutherford", state: "NJ", indoor: false, first: PUBLISHED_ONLY },
    Site { stadium: "Cotton Bowl", town: "Dallas", state: "TX", indoor: false, first: PUBLISHED_ONLY },
];

impl Site {
    /// The stadium's name in a season (Atlanta's dome before 2017).
    pub fn stadium_in(&self, year: i32) -> &'static str {
        if self.town == "Atlanta" && year < 2017 { "Georgia Dome" } else { self.stadium }
    }
}

/// How full a season's non-conference dates are, by how many years off it
/// is (Power 4 schedules on the FBSchedules lists: next season nearly full,
/// half full six years out, a quarter ten years out).
fn share(h: i32) -> f64 {
    match h {
        ..=1 => 0.95,
        2 => 0.9,
        3 => 0.82,
        4 => 0.74,
        5 => 0.66,
        6 => 0.56,
        7 => 0.46,
        8 => 0.38,
        9 => 0.3,
        _ => 0.24,
    }
}

/// Each side's payout at a neutral-site kickoff game: about $1.6M in 2008,
/// $2.4M in 2014, $5M by 2024, then 3% a year.
pub fn neutral_payout(year: i32) -> f64 {
    let pts = [(1990, 0.5e6), (2008, 1.6e6), (2014, 2.4e6), (2024, 5.0e6)];
    if year >= 2024 {
        return 5.0e6 * 1.03f64.same_powi(year - 2024);
    }
    if year <= pts[0].0 {
        return pts[0].1;
    }
    let k = pts.iter().position(|p| p.0 >= year).unwrap_or(pts.len() - 1);
    let (a, b) = (pts[k - 1], pts[k]);
    a.1 + (b.1 - a.1) * (year - a.0) as f64 / (b.0 - a.0) as f64
}

fn independent(conf: &str) -> bool {
    conf.contains("Independent")
}

/// A program's division and conference in a season on the books. The moves
/// the real schools make into 2026 were announced before that season's books
/// were settled, so 2025 already reads them.
pub(crate) fn standing(w: &World, p: usize, season: i32) -> (Division, &str) {
    let prog = &w.programs[p];
    match &prog.base {
        Some((d, c)) if w.year == HISTORY_LAST && season > w.year => (*d, c),
        _ => (prog.division, &prog.conference),
    }
}

/// Where a program stands among the levels in a season on the books
/// (`finance::college::tier`, on `standing`).
fn tier(w: &World, p: usize, season: i32) -> u8 {
    let (d, c) = standing(w, p, season);
    super::finance::college::tier_in(d, c, &w.programs[p].real_name, season)
}

/// The neutral site a published game is played at. A game abroad reads as
/// its host's home game: the world has no college stadiums outside the
/// country yet.
pub(crate) fn site_of(g: &Published) -> Option<u8> {
    if g.stadium.is_empty() {
        return None;
    }
    SITES.iter().position(|s| s.stadium == g.stadium).map(|k| k as u8)
}

/// The league games a program's league has already announced for a season:
/// the opponent and the game, while both are still in that league.
pub(crate) fn announced(w: &World, p: usize, season: i32) -> Vec<(usize, &'static Published)> {
    let (me, league) = (&w.programs[p], standing(w, p, season));
    super::data::published(season)
        .iter()
        .filter(|g| g.league && (g.home == me.real_name || g.away == me.real_name))
        .filter_map(|g| {
            let other = if g.home == me.real_name { g.away } else { g.home };
            let q = w.programs.iter().find(|q| q.real_name == other)?;
            (standing(w, q.id, season) == league && q.fields_games(season)).then_some((q.id, g))
        })
        .collect()
}

/// A program's conference games in a season, as the schedule builder plays
/// them: its league's own count that year (`league_rules::games`).
pub fn conference_games(w: &World, p: usize, season: i32) -> u32 {
    let me = standing(w, p, season);
    if independent(me.1) {
        return 0;
    }
    let member = |q: &&super::program::Program| standing(w, q.id, season) == me && q.fields_games(season);
    let members: Vec<usize> = w.programs.iter().filter(member).map(|q| q.id).collect();
    let games = super::league_rules::games(w, me.1, &members, season);
    members.iter().zip(games).find(|m| *m.0 == p).map_or(0, |m| m.1)
}

/// Whether two programs' game is a listed rivalry played in its own slot.
fn rivals(w: &World, a: usize, b: usize) -> bool {
    let (x, y) = (w.programs[a].real_name.as_str(), w.programs[b].real_name.as_str());
    RIVALRIES.iter().any(|r| (r.a == x && r.b == y) || (r.a == y && r.b == x))
}

/// A program's rivalry games outside its conference in a season (Clemson
/// and South Carolina, Florida and Florida State): they take a date.
fn outside_rivalries(w: &World, p: usize, season: i32) -> u32 {
    outside_rivals(w, p, season).len() as u32
}

/// The rivals a program plays outside its conference in a season (Army and
/// Navy too: their game is never a league game).
fn outside_rivals(w: &World, p: usize, season: i32) -> Vec<usize> {
    let me = &w.programs[p];
    let mine = standing(w, p, season);
    RIVALRIES
        .iter()
        .filter(|r| r.a == me.real_name || r.b == me.real_name)
        .filter_map(|r| {
            let other = if r.a == me.real_name { r.b } else { r.a };
            let q = w.programs.iter().find(|q| q.real_name == other)?;
            let his = standing(w, q.id, season);
            (his.0 == mine.0
                && q.fields_games(season)
                && (his.1 != mine.1 || independent(mine.1) || r.slot == crate::calendar::data::RivalrySlot::ArmyNavy)
                && super::data::rivalry_past(r.a, r.b).is_none_or(|h| h.played(season)))
            .then_some(q.id)
        })
        .collect()
}

/// What an FBS program's non-conference season looks like (realism audit
/// item 19), as shares of its non-conference dates with its rivals outside
/// the conference counted in: real FBS 2021-2025 (CFBD, regular season,
/// `data/real-world/scripts/college_schedule_mix.py`). A Power 4 school
/// plays 0.83 FCS visitors, 1.23 Power 4 opponents (its rivals, a
/// home-and-home leg, now and then a neutral-site opener), 1.17 Group of 5
/// visitors it buys and 0.33 games at a Group of 5 school or a neutral site
/// of 3.56 dates; a Group of 5 school 0.98 FCS visitors, 1.22 games at a
/// Power 4 host (most of them bought), 0.31 Power 4 visitors and 2.03 Group
/// of 5 opponents of 4.54. Before, every Power 4 school booked a Power 4
/// home-and-home whenever one was free, so on world seed 321 it played
/// 1.92 Power 4 opponents a season and bought 0.71 home games; the home
/// side won 54.9% of FBS games (real 58.5%) because too few were a big
/// program at home to a smaller one. The sizes are the real ones; the
/// reading is proposed, not confirmed.
///
/// The FCS visitor is one date of its own, not a share of them
/// (`fcs_visits`): a Power 4 school with nine league games plays one nearly
/// as often as one with eight, and drops a Power 4 or a Group of 5 game
/// (real 2021-2026: 0.95 with eight, 0.79 with nine, 0.87 in 2026; until
/// 2026-12-24 the game cut all four alike, to 0.63). So these are the shares
/// of the dates left, 2014-2026: at a Power 4 school the same with eight
/// league games as with nine.
const MIX: [[f64; 4]; 2] = [
    // A Power 4 school: FCS, Power 4 anywhere, Group of 5 at home, Group of 5 away.
    [0.0, 0.435, 0.45, 0.115],
    // A Group of 5 school: FCS, Power 4 away, Power 4 at home, Group of 5 anywhere.
    [0.0, 0.365, 0.08, 0.555],
];

/// The non-conference dates of a Power 4 school that `MIX` shares out.
const MIX_DATES: f64 = 3.56;

/// The FCS visitors an FBS school wants in a season: real 2014-2026 by its
/// league games (`data/real-world/scripts/college_schedule_mix.py`). The Big
/// Ten barred them from 2016 and since July 2017 allows one in a year with
/// four league games at home; the other nine-game leagues' schools went from
/// 0.7 to 0.94. Notre Dame has hosted one ever (Tennessee State in 2023).
pub(crate) fn fcs_visits(w: &World, p: usize, y: i32) -> f64 {
    let conference = standing(w, p, y).1;
    if tier(w, p, y) != 0 {
        return if y < 2020 { 0.9 } else { 0.97 };
    }
    if independent(conference) {
        return if y < 2023 { 0.0 } else { 0.1 };
    }
    match (conference_games(w, p, y), conference) {
        (..=8, _) => 0.95,
        (_, "Big Ten") => match y {
            ..2016 => 0.8,
            2016..2021 => 0.3,
            2021..2024 => 0.55,
            _ => 0.73,
        },
        _ => match y {
            ..2021 => 0.7,
            2021..2025 => 0.83,
            _ => 0.94,
        },
    }
}

/// Whether an FBS school hosts an FCS visitor in a season (`fcs_visits`).
pub(crate) fn hosts_fcs(w: &World, p: usize, y: i32) -> bool {
    key_uniform(w.options.seed as u64 ^ 0xFC5 ^ (y as u64) << 24, p as u64) < fcs_visits(w, p, y)
}

/// The date an FBS school keeps open for its FCS visitor until it signs
/// one, two to six years out: real books fill around it. Without it the
/// home-and-homes signed a decade ahead took every date a nine-game league
/// leaves.
fn fcs_kept(w: &World, p: usize, y: i32) -> u32 {
    let fcs = |q: usize| standing(w, q, y).0 == Division::FCS;
    let has = w.deals.iter().any(|d| d.year == y && d.home == p && fcs(d.away))
        || w.legacy
            .college
            .booked
            .iter()
            .any(|b| b.year == y && ((b.program == p && fcs(b.opp)) || (b.opp == p && fcs(b.program))));
    (standing(w, p, y).0 == Division::FBS && !has && hosts_fcs(w, p, y)) as u32
}

/// The kind of date a game is for a program of tier `me` (0 Power 4, 1
/// Group of 5) against a tier `opp`, at home or not: its place in `MIX`.
fn mix_cat(me: u8, opp: u8, home: bool) -> usize {
    match (me, opp) {
        (_, 2..) => 0,
        (0, 0) => 1,
        (0, _) => {
            if home {
                2
            } else {
                3
            }
        }
        (_, 0) => {
            if home {
                2
            } else {
                1
            }
        }
        _ => 3,
    }
}

/// A program's non-conference dates in a season by kind (`MIX`): its
/// contracts, your bookings with it and its rivals outside the conference.
pub(crate) fn mix_count(w: &World, p: usize, y: i32) -> [f64; 4] {
    let me = tier(w, p, y).min(1);
    let mut c = [0.0; 4];
    for d in w.deals.iter().filter(|d| d.year == y && (d.home == p || d.away == p)) {
        let (q, home) = if d.home == p { (d.away, d.site.is_none()) } else { (d.home, false) };
        c[mix_cat(me, tier(w, q, y), home)] += 1.0;
    }
    for b in w.legacy.college.booked.iter().filter(|b| b.year == y && (b.program == p || b.opp == p)) {
        if met(w, b.program, b.opp, y) {
            continue;
        }
        let (q, home) =
            if b.program == p { (b.opp, b.home && b.kind != 1) } else { (b.program, !b.home && b.kind != 1) };
        c[mix_cat(me, tier(w, q, y), home)] += 1.0;
    }
    for q in outside_rivals(w, p, y) {
        c[mix_cat(me, tier(w, q, y), true)] += 1.0;
    }
    c
}

/// How far a program is under its share of a kind of date in a season, in
/// games (`MIX`). From 2027 a Power 4 school's Power 4 dates are at least
/// what the 10-game qualifying standard needs (`qualifying_need`), taken
/// from its bought Group of 6 home games first, then its road games at
/// them, so Power 4 schools buy fewer Group of 6 games.
fn mix_short(w: &World, p: usize, y: i32, cat: usize) -> f64 {
    let me = tier(w, p, y);
    if me > 1 {
        return 0.0;
    }
    let dates = (slots(w, p, y) + outside_rivalries(w, p, y)) as f64;
    // An independent of that standing (Notre Dame) plays Power 4 schools on
    // the dates a league would fill for it, not three times the visitors.
    let own = if me == 0 && independent(standing(w, p, y).1) { dates.min(MIX_DATES) } else { dates };
    let fcs = (hosts_fcs(w, p, y) as u32 as f64).min(own);
    let mut want: [f64; 4] = std::array::from_fn(|c| MIX[me as usize][c] * (own - fcs));
    want[0] = fcs;
    want[1] += dates - own;
    let need = qualifying_need(w, p, y) as f64;
    if want[1] < need {
        let mut more = need - want[1];
        want[1] = need;
        for c in [2, 3] {
            let take = more.min(want[c]);
            want[c] -= take;
            more -= take;
        }
    }
    want[cat] - mix_count(w, p, y)[cat]
}

/// The non-conference games against Power 4 schools and Notre Dame a Power
/// 4 school needs in a season to meet the 10-game qualifying standard (the
/// CFP's scheduling standards for the 24-team playoff, from 2027): ten less
/// its league games. Nothing before 2027, at a Group of 6 school or at an
/// independent.
pub(crate) fn qualifying_need(w: &World, p: usize, y: i32) -> u32 {
    use crate::calendar::rules::{QUALIFYING_GAMES, power_four};
    let (division, conference) = standing(w, p, y);
    if y < 2027 || division != Division::FBS || !power_four(conference) {
        return 0;
    }
    QUALIFYING_GAMES.saturating_sub(conference_games(w, p, y))
}

/// The non-conference dates a program has in a season.
pub fn slots(w: &World, p: usize, season: i32) -> u32 {
    super::schedule::games_target(standing(w, p, season).0, season)
        .saturating_sub(conference_games(w, p, season) + outside_rivalries(w, p, season))
}

/// Deals that play in a season.
pub fn for_season(w: &World, season: i32) -> impl Iterator<Item = &Deal> {
    w.deals.iter().filter(move |d| d.year == season)
}

/// A program's deals from a season on, soonest first.
pub fn of_program(w: &World, p: usize, from: i32) -> Vec<&Deal> {
    let mut v: Vec<&Deal> = w.deals.iter().filter(|d| d.year >= from && (d.home == p || d.away == p)).collect();
    v.sort_by_key(|d| (d.year, d.home != p));
    v
}

/// The deal behind a game, if one was booked.
pub fn find(w: &World, season: i32, home: usize, away: usize) -> Option<&Deal> {
    w.deals.iter().find(|d| d.year == season && d.home == home && d.away == away)
}

/// What a game paid (SC13), as the books and the schedule page both read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Money {
    /// The host paid the visitor this guarantee.
    Guarantee(f64),
    /// The game's organisers paid each side this.
    Neutral(f64),
}

/// The money in a college game (`k`, its place in the season's list): its
/// contract's, else the guarantee a bigger program pays a smaller one it
/// hosts outside its conference (a game the schedule builder filled late).
pub fn money(w: &World, season: i32, g: &Game, k: usize) -> Option<Money> {
    if g.kind != GameKind::Regular || g.conference {
        return None;
    }
    // A played game keeps what it paid, whatever the conferences are now.
    if let Some((kind, x)) = g.paid {
        return match kind {
            1 => Some(Money::Guarantee(x as f64)),
            2 => Some(Money::Neutral(x as f64)),
            _ => None,
        };
    }
    if let Some(d) = find(w, season, g.home, g.away) {
        return match d.kind {
            DealKind::OneOff => Some(Money::Guarantee(d.fee as f64)),
            DealKind::Neutral => Some(Money::Neutral(d.fee as f64)),
            DealKind::HomeAndHome => None,
        };
    }
    if g.site.is_some() || g.home >= w.programs.len() || g.away >= w.programs.len() {
        return None;
    }
    let (th, ta) = (tier(w, g.home, season), tier(w, g.away, season));
    (ta > th).then(|| {
        let draw = super::finance::draw(w, 0x6A4A, k as u64, season);
        Money::Guarantee(super::finance::data::guarantee(th, ta, season) * (0.8 + 0.4 * draw))
    })
}

/// The non-conference games a program has under contract in a season: the
/// world's and the ones you booked (a neutral-site booking of yours is a
/// contract too, counted once).
pub(crate) fn booked(w: &World, p: usize, season: i32) -> u32 {
    let own = w.deals.iter().filter(|d| d.year == season && (d.home == p || d.away == p)).count();
    let yours = w
        .legacy
        .college
        .booked
        .iter()
        .filter(|b| b.year == season && (b.program == p || b.opp == p) && !met(w, b.program, b.opp, season))
        .count();
    (own + yours) as u32
}

/// A date held for your own program: the season four years out stays open
/// for the athletic director's March call to you (`legacy::college`,
/// `booking_letter`) until you book it.
fn held(w: &World, p: usize, season: i32) -> u32 {
    let yours = matches!(w.seat_team(), Some((crate::calendar::Level::College, q)) if q == p);
    let asked = w.legacy.college.booked.iter().any(|b| b.program == p && b.year == season);
    (yours && season == w.year + 4 && !asked) as u32
}

/// Whether a program still has an open non-conference date in a season,
/// apart from the one it keeps for its FCS visitor.
pub(crate) fn open(w: &World, p: usize, season: i32) -> bool {
    booked(w, p, season) + held(w, p, season) + fcs_kept(w, p, season) < slots(w, p, season)
}

/// Whether two programs have a contract in a season.
pub(crate) fn met(w: &World, a: usize, b: usize, season: i32) -> bool {
    w.deals.iter().any(|d| d.year == season && ((d.home == a && d.away == b) || (d.home == b && d.away == a)))
}

/// FBS games an FCS school has under contract in a season.
fn fbs_trips(w: &World, q: usize, season: i32) -> u32 {
    w.deals.iter().filter(|d| d.year == season && d.away == q).count() as u32
}

/// Fills every FBS program's open dates for the seasons ahead (each
/// February, once the new season's schedule is built), and lets the
/// contracts go once their season is a year gone (last season's page still
/// reads its fees).
pub(crate) fn top_up(w: &mut World) {
    let now = w.year;
    w.deals.retain(|d| d.year >= now - 1);
    if to_publish(w) {
        publish(w);
    }
    trim(w);
    for y in now + 1..=now + HORIZON {
        let h = y - now;
        let fbs = |p: &&super::program::Program| standing(w, p.id, y).0 == Division::FBS && p.fields_games(y);
        let mut order: Vec<usize> = w.programs.iter().filter(fbs).map(|p| p.id).collect();
        // Power programs set their schedules first; the rest fill around
        // them. Before them all Notre Dame, with no league to fill its fall.
        let key = |p: usize| key_uniform(w.options.seed as u64 ^ 0xDEA1 ^ (y as u64) << 24, p as u64);
        order.sort_by(|&a, &b| {
            let alone = |p: usize| !independent(standing(w, p, y).1);
            tier(w, a, y).cmp(&tier(w, b, y)).then(alone(a).cmp(&alone(b))).then(key(a).same_cmp(&key(b)))
        });
        for p in order {
            let room = slots(w, p, y).saturating_sub(held(w, p, y));
            let want = ((slots(w, p, y) as f64 * share(h)).round() as u32).min(room);
            let mut tries = 0;
            while booked(w, p, y) < want && tries < 6 {
                tries += 1;
                book_one(w, p, y, h, tries);
            }
        }
    }
}

/// A program that plays its last season, or leaves Division I, plays none of
/// the games it had under contract after `season`: they are off for both
/// sides, so the other school fills its date again. The opponents of your
/// own games that fell through, with their seasons.
pub(crate) fn call_off(w: &mut World, p: usize, season: i32) -> Vec<(i32, usize)> {
    let you = match super::folk::Team::run(w) {
        Some(super::folk::Team::College(j)) if j != p => Some(j),
        _ => None,
    };
    let mut lost: Vec<(i32, usize)> = Vec::new();
    for d in w.deals.iter().filter(|d| d.year > season && (d.home == p || d.away == p)) {
        if you.is_some_and(|j| d.home == j || d.away == j) {
            lost.push((d.year, p));
        }
    }
    w.deals.retain(|d| !(d.year > season && (d.home == p || d.away == p)));
    for b in w.legacy.college.booked.iter().filter(|b| b.year > season && b.opp == p) {
        if you == Some(b.program) && !lost.contains(&(b.year, p)) {
            lost.push((b.year, p));
        }
    }
    w.legacy.college.booked.retain(|b| !(b.year > season && (b.program == p || b.opp == p)));
    lost.sort_unstable();
    lost
}

/// Whether the real schools' published lists are still to go on the books:
/// from the season before the first they cover, once, up to the season they
/// were read in. A career further on has made its own books.
fn to_publish(w: &World) -> bool {
    (HISTORY_LAST..=PUBLISHED_READ).contains(&w.year) && !w.deals.iter().any(|d| d.published)
}

/// Puts every contract the real schools have published (`future_games.csv`)
/// on the books, in place of the ones the world signed for those seasons
/// itself. Yours stand, and a school you booked in a season meets nobody
/// twice. A pair that shares a league by then leaves its game to the league,
/// and a yearly rivalry has a date of its own.
fn publish(w: &mut World) {
    let signed = w.year;
    let mine: Vec<(i32, usize, usize)> =
        w.legacy.college.booked.iter().map(|b| (b.year, b.program.min(b.opp), b.program.max(b.opp))).collect();
    w.deals.retain(|d| d.year <= signed || mine.contains(&(d.year, d.home.min(d.away), d.home.max(d.away))));
    let id: HashMap<&str, usize> = w.programs.iter().map(|p| (p.real_name.as_str(), p.id)).collect();
    let listed: Vec<(&Published, usize, usize)> = published_from(signed + 1)
        .filter(|g| !g.league)
        .filter_map(|g| Some((g, *id.get(g.home)?, *id.get(g.away)?)))
        .collect();
    // Pairs who also play at the other's: a series, not a bought game.
    let sides: BTreeSet<(usize, usize)> = listed.iter().map(|x| (x.1, x.2)).collect();
    let mut begun: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut deals = Vec::new();
    for (g, home, away) in listed {
        let (y, pair) = (g.season, (home.min(away), home.max(away)));
        let (his, theirs) = (standing(w, home, y), standing(w, away, y));
        let mates = his == theirs && !independent(his.1);
        let plays = w.programs[home].fields_games(y) && w.programs[away].fields_games(y);
        if mates || !plays || mine.contains(&(y, pair.0, pair.1)) || outside_rivals(w, home, y).contains(&away) {
            continue;
        }
        let noise = key_uniform(w.options.seed as u64 ^ 0xF07E ^ (y as u64) << 24, (home as u64) << 20 ^ away as u64);
        let (th, ta) = (tier(w, home, y), tier(w, away, y));
        let deal = |kind, leg, fee: f64, site| Deal {
            year: y,
            home,
            away,
            kind,
            leg,
            signed,
            fee: round_fee(fee),
            site,
            published: true,
        };
        deals.push(match site_of(g) {
            Some(s) => deal(DealKind::Neutral, 0, neutral_payout(signed) * (0.85 + 0.3 * noise), Some(s)),
            None if th < ta && !sides.contains(&(away, home)) => {
                let fee = super::finance::data::guarantee(th, ta, signed) * (0.8 + 0.5 * noise);
                deal(DealKind::OneOff, 0, fee, None)
            }
            None => deal(DealKind::HomeAndHome, if begun.insert(pair) { 1 } else { 2 }, 0.0, None),
        });
    }
    w.deals.extend(deals);
}

/// Whether a program is in its league for this season only, on the real
/// record (Notre Dame in the ACC in 2020): the books it signed as the
/// school it is again next year stand.
fn guest(w: &World, p: usize) -> bool {
    let at = |y: i32| w.programs[p].real_status(y).map(|s| s.1);
    let (was, now, next) = (at(w.year - 1), at(w.year), at(w.year + 1));
    w.year <= super::data::HISTORY_LAST && was.is_some() && was == next && was != now
}

/// How firmly a contract stands when a season has too many: the world's own
/// goes first (0), then one the real schools published (1), yours last (2).
fn stands(w: &World, d: &Deal) -> u8 {
    let yours = |b: &super::legacy::college::Booking| {
        b.year == d.year && ((b.program, b.opp) == (d.home, d.away) || (b.program, b.opp) == (d.away, d.home))
    };
    if w.legacy.college.booked.iter().any(yours) { 2 } else { d.published as u8 }
}

/// A program whose conference changed since it signed (a move to a league
/// with more games, or an independent joining one) has fewer open dates:
/// the contracts past them are bought out, both legs of a home-and-home, as
/// real schools do when they realign: of the kind he now has most too many
/// of (`MIX`), the newest first. The SEC's ninth league game in 2026 cost
/// its schools a Power 4 or a Group of 5 game, not the FCS visitor (0.88 a
/// school that year). `stands` says whose goes first.
fn trim(w: &mut World) {
    let now = w.year;
    for y in now + 1..=now + HORIZON + 1 {
        for p in 0..w.programs.len() {
            if standing(w, p, y).0 != Division::FBS || guest(w, p) {
                continue;
            }
            // From 2027 a Power 4 school that can't meet the qualifying
            // standard with its open dates buys out its newest contract with
            // a school that doesn't count; of the published ones a bought
            // game before a series, and the FCS visitor after the others.
            while qualifying_short(w, p, y) {
                let Some(k) = (0..w.deals.len())
                    .filter(|&k| {
                        let d = &w.deals[k];
                        d.year == y
                            && (d.home == p || d.away == p)
                            && tier(w, if d.home == p { d.away } else { d.home }, y) != 0
                    })
                    .max_by_key(|&k| {
                        let d = &w.deals[k];
                        let bought = d.published && d.kind == DealKind::OneOff;
                        let fcs = tier(w, d.away, y) > 1;
                        (Reverse(stands(w, d)), bought, bought && !fcs, d.signed, k)
                    })
                else {
                    break;
                };
                drop_deal(w, k);
            }
            while booked(w, p, y) > slots(w, p, y) {
                let me = tier(w, p, y).min(1);
                let kind = |d: &Deal| {
                    let (q, home) = if d.home == p { (d.away, d.site.is_none()) } else { (d.home, false) };
                    mix_cat(me, tier(w, q, y), home)
                };
                let short: [f64; 4] = std::array::from_fn(|c| mix_short(w, p, y, c));
                let Some(k) = (0..w.deals.len())
                    .filter(|&k| w.deals[k].year == y && (w.deals[k].home == p || w.deals[k].away == p))
                    .max_by(|&i, &j| {
                        let (a, b) = (&w.deals[i], &w.deals[j]);
                        let own = stands(w, b).cmp(&stands(w, a));
                        let bought = |d: &Deal| d.published && d.kind == DealKind::OneOff;
                        own.then(bought(a).cmp(&bought(b)))
                            .then(short[kind(b)].same_cmp(&short[kind(a)]))
                            .then((a.signed, i).cmp(&(b.signed, j)))
                    })
                else {
                    break;
                };
                drop_deal(w, k);
            }
            // Its league went to nine games, or its fifth league home game
            // to this season, after it signed: past its full season of home
            // games it buys out the newest Group of 5 visitor and plays
            // that date away.
            while home_games(w, p, y).over {
                let Some(k) = (0..w.deals.len())
                    .filter(|&k| {
                        let d = &w.deals[k];
                        d.year == y
                            && d.home == p
                            && d.kind == DealKind::OneOff
                            && !d.published
                            && tier(w, d.away, y) == 1
                    })
                    .max_by_key(|&k| (w.deals[k].signed, k))
                else {
                    break;
                };
                drop_deal(w, k);
            }
        }
    }
}

/// Whether a Power 4 school can no longer meet the qualifying standard in
/// a season: its Power 4 dates and its open ones fall short.
fn qualifying_short(w: &World, p: usize, y: i32) -> bool {
    let need = qualifying_need(w, p, y);
    if need == 0 {
        return false;
    }
    let have = mix_count(w, p, y)[1] as u32;
    let open = slots(w, p, y).saturating_sub(booked(w, p, y));
    have + open < need
}

/// Whether the dates a Power 4 school has left are all owed to the
/// qualifying standard. It keeps them for that: with no Power 4 school to
/// sign, the schedule builder finds one that is short too.
fn owes(w: &World, p: usize, y: i32) -> bool {
    let need = qualifying_need(w, p, y);
    if need == 0 {
        return false;
    }
    let owed = need as f64 - mix_count(w, p, y)[1];
    owed > 0.0 && owed >= slots(w, p, y).saturating_sub(booked(w, p, y)) as f64
}

/// Buys a contract out: both legs of a home-and-home the world signed. Of
/// a published series only this game goes, as real schools put one off.
fn drop_deal(w: &mut World, k: usize) {
    let d = w.deals.remove(k);
    if d.kind == DealKind::HomeAndHome && !d.published {
        let other = if d.leg == 1 { d.year + 1 } else { d.year - 1 };
        w.deals.retain(|x| {
            !(x.kind == DealKind::HomeAndHome
                && x.year == other
                && ((x.home == d.home && x.away == d.away) || (x.home == d.away && x.away == d.home)))
        });
    }
}

/// Books one more non-conference game for a program in a season, if a
/// partner with an open date fits. Its athletic director fills the kind of
/// date it is furthest short of (`MIX`), among the kinds booked that far
/// out: a Power 4 home-and-home eight to twelve years ahead, a neutral-site
/// opener three to six, a bought home game two to seven, an FCS visitor up
/// to six (five at a Group of 5 school). A kind he is short of by less than
/// a whole game is booked that often (a roll for the season), so the
/// seasons average the real shares.
fn book_one(w: &mut World, p: usize, y: i32, h: i32, salt: u32) -> bool {
    let seed = w.options.seed as u64 ^ 0xB00C ^ (y as u64) << 24 ^ (salt as u64) << 52;
    // A season's own rolls, the same on every try.
    let season = w.options.seed as u64 ^ 0xB00D ^ (y as u64) << 24;
    let roll = |what: u64| key_uniform(season ^ what, p as u64);
    let me = tier(w, p, y);
    // The kinds this far out: (kind, want, the date it fills for him).
    let mut kinds: Vec<(DealKind, u8, usize)> = Vec::new();
    if me == 0 {
        if h <= 6 {
            kinds.push((DealKind::OneOff, 2, 0));
        }
        if (2..=6).contains(&h) && y >= 2008 && roll(2) < 0.09 {
            kinds.push((DealKind::Neutral, 0, 1));
        }
        if h <= 7 {
            kinds.push((DealKind::OneOff, 1, 2));
        }
        if h >= 2 {
            kinds.push((DealKind::HomeAndHome, 0, 1));
            kinds.push((DealKind::HomeAndHome, 1, 3));
        }
    } else {
        // A Group of 5 school: its FCS home game, a road game a Power 4
        // school buys, home-and-homes with its own kind and now and then
        // with a Power 4 school.
        if h <= 5 {
            kinds.push((DealKind::OneOff, 2, 0));
        }
        if h <= 6 {
            kinds.push((DealKind::OneOff, ROAD, 1));
        }
        kinds.push((DealKind::HomeAndHome, 1, 3));
        if h >= 2 {
            kinds.push((DealKind::HomeAndHome, 0, 2));
        }
    }
    // With a full season of home games he buys no more: the date left is
    // a road game or a neutral site's.
    if !home_games(w, p, y).room {
        kinds.retain(|k| k.0 != DealKind::OneOff || k.1 != 1);
    }
    // The last date is his FCS visitor's.
    if !open(w, p, y) {
        kinds.retain(|k| k.1 == 2);
    }
    if owes(w, p, y) {
        kinds.retain(|k| k.2 == 1);
    }
    // The kinds whose roll he made first, then any he is still short of,
    // so a date the books want filled is filled.
    let mut short: Vec<(bool, f64, DealKind, u8)> = kinds
        .into_iter()
        .filter_map(|(kind, want, cat)| {
            // A home-and-home takes a date this season and the next.
            let mut gap = mix_short(w, p, y, cat);
            if kind == DealKind::HomeAndHome {
                gap = gap.min(mix_short(w, p, y + 1, cat));
            }
            let rolled = gap > roll(0x10 + cat as u64 + 8 * (kind == DealKind::Neutral) as u64);
            // A Power 4 school goes to a Group of 5 one in a season in four:
            // only when he rolled it, never to fill a date.
            let rare = (me == 0 && cat == 3) || (me == 1 && cat == 2);
            (gap > 0.0 && (rolled || !rare)).then_some((rolled, gap, kind, want))
        })
        .collect();
    short.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.same_cmp(&a.1)));
    for (_, _, kind, want) in short {
        if let Some(d) = partner(w, p, y, kind, want, seed) {
            let n = d.len();
            w.deals.extend(d);
            return n > 0;
        }
    }
    false
}

/// A one-off a program plays on the road at a Power 4 host that buys it.
const ROAD: u8 = 3;

/// The share of its games an FBS school plays at home by tier: a Power 4
/// school 6.7 of 12, a Group of 5 school 5.9 (real 2014-2025,
/// `data/real-world/schedule_runs.json`). Under the second share an
/// athletic director signs no more road trips: six home games of 12 at a
/// Power 4 school (real ones play five about once in a hundred seasons),
/// five in the Group of 5, less the half game his open dates are unsure by.
const AT_HOME: [f64; 2] = [0.56, 0.495];
const HOME_FLOOR: [f64; 2] = [0.455, 0.375];

/// The home games an FBS school's season is full at by tier: seven at a
/// Power 4 school, six in the Group of 5; and how often it takes one more
/// (real 2014-2025, `data/real-world/schedule_runs.json`: eight at 3.4% of
/// Power 4 schools, seven at 10% of the Group of 5, hardly ever another).
const HOME_FULL: [u32; 2] = [7, 6];
const ONE_MORE: [f64; 2] = [0.05, 0.10];

/// The most home games a program takes in a season: `HOME_FULL`, and now and
/// then one more (`ONE_MORE`).
pub(crate) fn home_most(w: &World, p: usize, y: i32) -> u32 {
    let t = tier(w, p, y).min(1) as usize;
    let roll = key_uniform(w.options.seed as u64 ^ 0x8E1 ^ (y as u64) << 24, p as u64);
    HOME_FULL[t] + (roll < ONE_MORE[t]) as u32
}

/// What one more contract does to a program's home games in a season.
#[derive(Clone, Copy)]
struct HomeGames {
    /// Whether he has room for one more home game (`home_most`), his FCS
    /// visitor's counted in.
    room: bool,
    /// Whether he has more home games than that already.
    over: bool,
    /// Home games over (or under) a normal season's once he travels.
    travels: f64,
    /// The same once he hosts.
    hosts: f64,
    /// The least he signs a road trip at.
    floor: f64,
}

/// The home games a program is headed for in a season, by its league's and
/// its contracts so far. A date still open counts as his tier fills them:
/// a Power 4 school buys a home game, a Group of 5 school sells every
/// other one.
fn home_games(w: &World, p: usize, y: i32) -> HomeGames {
    const BOUGHT: [f64; 2] = [0.9, 0.5];
    let t = tier(w, p, y).min(1) as usize;
    let league = conference_games(w, p, y);
    // An odd league count turns: five at home the season after four.
    let mut home = league as f64 / 2.0;
    let known = [w.college.as_ref(), w.college_prev.as_ref()].into_iter().flatten().find(|c| !c.games.is_empty());
    if let Some(c) = known.filter(|_| league % 2 == 1) {
        let of = |here: bool| {
            let mine = |g: &&Game| g.conference && g.site.is_none() && p == if here { g.home } else { g.away };
            c.games.iter().filter(mine).count() as f64
        };
        let odd = (of(true) - of(false)).clamp(-1.0, 1.0);
        home += 0.5 * if (y - c.year) % 2 == 0 { odd } else { -odd };
    }
    home += w.deals.iter().filter(|d| d.year == y && d.home == p && d.site.is_none()).count() as f64;
    let yours = w.legacy.college.booked.iter().filter(|b| b.year == y && b.kind != 1);
    home += yours.filter(|b| p == if b.home { b.program } else { b.opp }).count() as f64;
    let name = |q: usize| w.programs[q].real_name.as_str();
    for q in outside_rivals(w, p, y) {
        let on = |r: &&crate::calendar::data::Rivalry| {
            r.neutral.is_none() && ((r.a == name(p) && r.b == name(q)) || (r.a == name(q) && r.b == name(p)))
        };
        if let Some(r) = RIVALRIES.iter().find(on) {
            home += (super::league_rota::rivalry_host(r.a, r.b, y) == name(p)) as u32 as f64;
        }
    }
    let (sure, most) = (home + fcs_kept(w, p, y) as f64, home_most(w, p, y) as f64);
    home += BOUGHT[t] * slots(w, p, y).saturating_sub(booked(w, p, y)) as f64;
    let games = super::schedule::games_target(standing(w, p, y).0, y) as f64;
    let over = home - AT_HOME[t] * games;
    HomeGames {
        room: sure + 0.5 <= most,
        over: sure > most + 0.5,
        travels: over - BOUGHT[t],
        hosts: over + 1.0 - BOUGHT[t],
        floor: (HOME_FLOOR[t] - AT_HOME[t]) * games,
    }
}

/// Whether the first of two schools hosts a home-and-home's first leg,
/// each with its home games this season and the next: whichever way leaves
/// both nearer a normal season, a coin flip between two as good. None when
/// both ways send one of them on the road under its floor or past the home
/// games its season is full at. A season two home games out counts far more
/// than two that are one out.
fn first_host(a: [HomeGames; 2], b: [HomeGames; 2], coin: f64) -> Option<bool> {
    let worth = |host: [HomeGames; 2], guest: [HomeGames; 2]| {
        let fits = guest[0].travels >= guest[0].floor && host[1].travels >= host[1].floor;
        let fits = fits && host[0].room && guest[1].room;
        let off = [host[0].hosts, host[1].travels, guest[0].travels, guest[1].hosts];
        fits.then(|| off.iter().map(|x| x.same_powi(4)).sum::<f64>())
    };
    match (worth(a, b), worth(b, a)) {
        (Some(x), Some(y)) if (x - y).abs() >= 0.5 => Some(x < y),
        (Some(_), Some(_)) => Some(coin < 0.5),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

/// The partner and the deal (two legs for a home-and-home). A one-off's
/// `want`: 2 an FCS visitor, 1 a Group of 5 visitor, `ROAD` a Power 4 host.
fn partner(w: &World, p: usize, y: i32, kind: DealKind, want: u8, seed: u64) -> Option<Vec<Deal>> {
    let me = &w.programs[p];
    let (division, league) = (|q: usize| standing(w, q, y).0, standing(w, p, y).1);
    let free = |q: usize, s: i32| open(w, q, s);
    let mut cands: Vec<(f64, usize)> = w
        .programs
        .iter()
        .filter(|q| q.id != p && q.fields_games(y))
        .filter(|q| standing(w, q.id, y).1 != league || independent(league))
        .filter(|q| match kind {
            // An FCS school goes to an FBS one once a season, now and then
            // twice; the Ivy League's never.
            DealKind::OneOff if want == 2 => {
                division(q.id) == Division::FCS && standing(w, q.id, y).1 != "Ivy" && fbs_trips(w, q.id, y) < 2
            }
            DealKind::OneOff if want == ROAD => {
                division(q.id) == Division::FBS && tier(w, q.id, y) == 0 && free(q.id, y)
            }
            DealKind::OneOff => division(q.id) == Division::FBS && tier(w, q.id, y) == 1 && free(q.id, y),
            DealKind::Neutral => division(q.id) == Division::FBS && tier(w, q.id, y) == 0 && free(q.id, y),
            // Both legs need both programs' dates (the second a season on).
            DealKind::HomeAndHome => {
                division(q.id) == Division::FBS
                    && tier(w, q.id, y) == want
                    && free(q.id, y)
                    && free(q.id, y + 1)
                    && free(p, y + 1)
                    && !met(w, p, q.id, y + 1)
            }
        })
        .filter(|q| !met(w, p, q.id, y) && !met(w, p, q.id, y - 1) && !rivals(w, p, q.id))
        .map(|q| {
            let miles = super::geo::miles(me.state, q.state);
            let noise = key_uniform(seed ^ 0x9A57, (q.id as u64) << 20 ^ p as u64);
            let score = match kind {
                // A neighbour for the buy games; the big names travel for a home-and-home.
                DealKind::OneOff => miles + 900.0 * noise + 2000.0 * fbs_trips(w, q.id, y) as f64,
                DealKind::Neutral => 1500.0 * noise + 800.0 * (me.prestige - q.prestige).abs(),
                DealKind::HomeAndHome => miles * 0.5 + 1600.0 * noise + 1200.0 * (me.prestige - q.prestige).abs(),
            };
            (score, q.id)
        })
        .collect();
    cands.sort_by(|a, b| a.0.same_cmp(&b.0));
    // The nearest whose own season has room for the kind of date it is to
    // him (an FCS school takes any buy game).
    let room = |q: usize| {
        let (them, mine) = (tier(w, q, y), tier(w, p, y));
        if them > 1 {
            return true;
        }
        let home = match kind {
            DealKind::OneOff => want == ROAD,
            DealKind::Neutral => false,
            // A home-and-home between a Power 4 and a Group of 5 school:
            // the leg that is rarer for him.
            DealKind::HomeAndHome => them == 1 && mine == 0,
        };
        // Short of it by more than his own roll for the season, as he
        // books (`book_one`): every game between two FBS schools counts
        // for both, so a partner taken while short by any part of a game
        // overbooks the kind.
        let cat = mix_cat(them, mine, home);
        if them == 0 && cat != 1 && (owes(w, q, y) || (kind == DealKind::HomeAndHome && owes(w, q, y + 1))) {
            return false;
        }
        let mut gap = mix_short(w, q, y, cat);
        if kind == DealKind::HomeAndHome {
            gap = gap.min(mix_short(w, q, y + 1, cat));
        }
        gap > key_uniform(w.options.seed as u64 ^ 0xB00E ^ (y as u64) << 24 ^ (cat as u64) << 8, q as u64)
    };
    let coin = |q: usize| key_uniform(seed ^ 0xFEE, (q as u64) << 20 ^ p as u64);
    // Who hosts first (a home-and-home), and whether both can give up a
    // home game for the date.
    let ahead = |x: usize| [home_games(w, x, y), home_games(w, x, y + 1)];
    let mine = matches!(kind, DealKind::HomeAndHome | DealKind::Neutral).then(|| ahead(p));
    let host = |q: usize| match (kind, mine) {
        (DealKind::HomeAndHome, Some(me)) => first_host(me, ahead(q), coin(q)),
        (DealKind::Neutral, Some([me, _])) => {
            let him = home_games(w, q, y);
            (me.travels >= me.floor && him.travels >= him.floor).then_some(true)
        }
        // The Power 4 school that buys his road game has its own full season.
        _ => (want != ROAD || home_games(w, q, y).room).then_some(true),
    };
    let (q, first) = cands.iter().filter(|c| room(c.1)).find_map(|c| host(c.1).map(|h| (c.1, h)))?;
    // A contract fixes its sum when it is signed: the going rate that year.
    let signed = w.year;
    let noise = coin(q);
    Some(match kind {
        DealKind::OneOff => {
            let (home, away) = if want == ROAD { (q, p) } else { (p, q) };
            let fee = super::finance::data::guarantee(tier(w, home, signed), tier(w, away, signed), signed)
                * (0.8 + 0.5 * noise);
            vec![Deal { year: y, home, away, kind, leg: 0, signed, fee: round_fee(fee), site: None, published: false }]
        }
        DealKind::Neutral => {
            vec![neutral(p, q, y, signed, noise)]
        }
        DealKind::HomeAndHome => {
            let (a, b) = if first { (p, q) } else { (q, p) };
            vec![
                Deal { year: y, home: a, away: b, kind, leg: 1, signed, fee: 0.0, site: None, published: false },
                Deal { year: y + 1, home: b, away: a, kind, leg: 2, signed, fee: 0.0, site: None, published: false },
            ]
        }
    })
}

/// A neutral-site kickoff game signed in `signed` for season `y`: one of
/// the sites hosting by then, each side paid the going rate the year it
/// was signed.
pub(crate) fn neutral(home: usize, away: usize, y: i32, signed: i32, noise: f64) -> Deal {
    let sites: Vec<usize> = (0..SITES.len()).filter(|&k| SITES[k].first <= y).collect();
    let site = sites[(noise * sites.len() as f64) as usize % sites.len()];
    let fee = neutral_payout(signed) * (0.85 + 0.3 * noise);
    Deal {
        year: y,
        home,
        away,
        kind: DealKind::Neutral,
        leg: 0,
        signed,
        fee: round_fee(fee),
        site: Some(site as u8),
        published: false,
    }
}

/// Contracts name round sums: to $5,000.
fn round_fee(x: f64) -> f32 {
    ((x / 5_000.0).round() * 5_000.0) as f32
}

/// Fills the books once for a world from before them, or from before the
/// real schools' published lists (`to_publish`), so a career sees the
/// seasons ahead. A world saved on the night the year turned waits for its
/// own first morning (`clock::year_start`), which fills them once the new
/// season's leagues stand.
pub fn ensure(w: &mut World) {
    if w.college.as_ref().is_some_and(|c| c.year < w.year) {
        return;
    }
    if (w.deals.is_empty() || to_publish(w)) && w.programs.iter().any(|p| p.division == Division::FBS) {
        top_up(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::WorldOptions;

    #[test]
    fn the_books_fill_with_distance_and_respect_open_dates() {
        let mut w = World::empty(WorldOptions { scale: 0.02, ..Default::default() });
        top_up(&mut w);
        assert!(!w.deals.is_empty());
        let fbs: Vec<usize> = w.programs.iter().filter(|p| p.division == Division::FBS).map(|p| p.id).collect();
        let full = |y: i32| {
            let (b, s): (u32, u32) =
                fbs.iter().map(|&p| (booked(&w, p, y), slots(&w, p, y))).fold((0, 0), |a, x| (a.0 + x.0, a.1 + x.1));
            b as f64 / s.max(1) as f64
        };
        // Next season nearly full, ten years out about a quarter.
        let (near, far) = (full(w.year + 1), full(w.year + HORIZON));
        assert!(near > 0.75 && far < 0.5 && near > far, "{near} {far}");
        // No program is booked past its open dates, a home-and-home's
        // second leg included, and no pairing twice in a season.
        for &p in &fbs {
            for y in w.year + 1..=w.year + HORIZON + 1 {
                assert!(booked(&w, p, y) <= slots(&w, p, y), "{} {y}", w.programs[p].real_name);
                let mut opps: Vec<usize> = for_season(&w, y)
                    .filter(|d| d.home == p || d.away == p)
                    .map(|d| if d.home == p { d.away } else { d.home })
                    .collect();
                let n = opps.len();
                opps.sort();
                opps.dedup();
                assert_eq!(opps.len(), n, "{} meets a team twice in {y}", w.programs[p].real_name);
            }
        }
        // Buy games carry the going rate the year they are signed: an FCS visitor about
        // $400K-700K at a Power 4 host in the 2020s, a Group of 5 visitor
        // about $1-2M, less at a Group of 5 host.
        use crate::world::finance::college::tier;
        use crate::world::finance::data::guarantee;
        assert!((400_000.0..700_000.0).contains(&guarantee(0, 2, 2024)));
        assert!((1_000_000.0..2_000_000.0).contains(&guarantee(0, 1, 2024)));
        assert!((250_000.0..450_000.0).contains(&guarantee(1, 2, 2024)));
        let mut road = 0;
        for d in w.deals.iter().filter(|d| d.kind == DealKind::OneOff) {
            let rate = guarantee(tier(&w, d.home, d.signed), tier(&w, d.away, d.signed), d.signed);
            let fee = d.fee as f64;
            assert!(fee >= 0.8 * rate - 5_000.0 && fee <= 1.3 * rate + 5_000.0, "{fee} against {rate}");
            assert!(tier(&w, d.home, d.year) < tier(&w, d.away, d.year), "the bigger program hosts");
            road += (tier(&w, d.home, d.year) == 0 && tier(&w, d.away, d.year) == 1) as u32;
        }
        assert!(road > 0, "Power 4 schools buy Group of 5 games");
        // A home-and-home's legs swap the host.
        let leg1 = w.deals.iter().find(|d| d.leg == 1).unwrap();
        assert!(w.deals.iter().any(|d| d.leg == 2 && d.year == leg1.year + 1 && d.home == leg1.away));
    }

    #[test]
    fn neutral_payouts_grow_by_era() {
        assert!(neutral_payout(2008) < neutral_payout(2014));
        assert!((neutral_payout(2024) - 5.0e6).abs() < 1.0);
        assert!(neutral_payout(2030) > 5.0e6);
    }
}
