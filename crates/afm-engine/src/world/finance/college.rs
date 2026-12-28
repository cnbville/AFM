//! A college athletic department's books (later extras topic 1):
//! conference and playoff money, tickets with the priority-point seat
//! donations, gifts, NCAA money, media rights and licensing, basketball and
//! the other sports, student fees and the university's support, against
//! football's coaches, staff, recruiting and travel, scholarships, revenue
//! sharing (from July 2025) and the House back damages, facility debt,
//! guarantee games, bowl trips and the other sports. The money year runs
//! July to June. Also: attendance by game, renewals, the AD's facility
//! projects, conference media deals after 2026 and realignment by media
//! money, and the conference moves' own days (1a) and reach (1b).

use super::{Book, Line, Owner, Project, ProjectKind, Spread, dollars, draw, draw_normal, story};
use super::{data, schools};
use crate::calendar::{Date, Event, Kind, Level, Loudness};
use crate::rng::clamp;
use crate::same::Same;
use crate::world::World;
use crate::world::coach::Employer;
use crate::world::data::Division;
use crate::world::deals::Money;
use crate::world::folk::Team;
use crate::world::schedule::GameKind;
use crate::world::staff::deals;

pub const CONFERENCE: usize = 0;
pub const POSTSEASON: usize = 1;
pub const TICKETS: usize = 2;
pub const SEAT_DONATIONS: usize = 3;
pub const GIFTS: usize = 4;
pub const NCAA: usize = 5;
pub const LICENSING: usize = 6;
pub const GUARANTEES_IN: usize = 7;
pub const OTHER_SPORTS: usize = 8;
pub const STUDENT_FEES: usize = 9;
pub const SUPPORT: usize = 10;
pub const COACHES: usize = 11;
pub const BUYOUTS: usize = 12;
pub const STAFF: usize = 13;
pub const RECRUITING: usize = 14;
pub const SCHOLARSHIPS: usize = 15;
pub const REV_SHARE: usize = 16;
pub const HOUSE: usize = 17;
pub const DEBT: usize = 18;
pub const TRAVEL: usize = 19;
pub const GUARANTEES_OUT: usize = 20;
pub const BOWL_TRIP: usize = 21;
pub const OTHER_COSTS: usize = 22;
pub const ADMIN: usize = 23;
pub const N: usize = 24;
pub const INCOME: usize = 11;

pub const LINES: [Line; N] = [
    Line { name: "Conference distribution", income: true, spread: Spread::Even },
    Line { name: "Bowl and playoff allowances", income: true, spread: Spread::Day },
    Line { name: "Football tickets", income: true, spread: Spread::Games },
    Line { name: "Seat donations (priority points)", income: true, spread: Spread::Day },
    Line { name: "Other gifts", income: true, spread: Spread::Even },
    Line { name: "NCAA distribution", income: true, spread: Spread::Day },
    Line { name: "Media rights, licensing and sponsors", income: true, spread: Spread::Even },
    Line { name: "Guarantee games received", income: true, spread: Spread::Games },
    Line { name: "Basketball and other sports", income: true, spread: Spread::Season },
    Line { name: "Student fees", income: true, spread: Spread::Even },
    Line { name: "University support", income: true, spread: Spread::Even },
    Line { name: "Football coaches' pay", income: false, spread: Spread::Even },
    Line { name: "Buyouts and exit fees", income: false, spread: Spread::Day },
    Line { name: "Football support staff", income: false, spread: Spread::Even },
    Line { name: "Recruiting", income: false, spread: Spread::Season },
    Line { name: "Scholarships (all sports)", income: false, spread: Spread::Even },
    Line { name: "Revenue sharing with players", income: false, spread: Spread::Even },
    Line { name: "House settlement back damages", income: false, spread: Spread::Even },
    Line { name: "Facility debt", income: false, spread: Spread::Even },
    Line { name: "Football travel", income: false, spread: Spread::Season },
    Line { name: "Guarantee games paid", income: false, spread: Spread::Games },
    Line { name: "Bowl and playoff trips", income: false, spread: Spread::Day },
    Line { name: "Other sports' operations", income: false, spread: Spread::Even },
    Line { name: "Administration and upkeep", income: false, spread: Spread::Even },
];

/// The rule tag every conference move carries (1b reads it).
pub const MOVE_RULE: &str = "conference realignment";

/// A closed season's numbers beside its books.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Season {
    pub year: i32,
    pub home_games: u8,
    pub attendance: u32,
    pub sellouts: u8,
    pub price: f32,
    pub renewal: f32,
    pub season_tickets: u32,
    pub reserves: f32,
}

/// One athletic department.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Dept {
    pub years: Vec<Book<N>>,
    pub seasons: Vec<Season>,
    pub budget: Book<N>,
    pub now: Book<N>,
    pub months: [f32; 12],
    pub price: f32,
    pub season_tickets: u32,
    pub renewal: f32,
    /// The average yearly donation a season ticket carries.
    pub priority: f32,
    /// Money kept from good years (negative: owed to the university).
    pub reserves: f32,
    /// Basketball's pull, 0-1, moving a little each year.
    pub hoops: f32,
    /// Student athletic fee per student a year (2024 dollars).
    pub fee: f32,
    /// Football's spending against its level's best, 0-1: what the books
    /// let the staff, recruiting and support buy.
    pub level: f32,
    /// The season it joined its conference, for a newcomer's partial share.
    pub joined: i32,
    /// This season's home games: gates, guarantees.
    pub home_games: u8,
    pub sellouts: u8,
    pub attendance: u32,
    /// The money year you last asked the athletic director for a facility.
    pub asked: i32,
}

impl Dept {
    pub fn cash_month(&mut self, month: u32, v: f32) {
        // The money year opens in July.
        self.months[(month as usize + 5) % 12] += v;
    }
    pub fn revenue(b: &Book<N>) -> f64 {
        b.sum(0..INCOME)
    }
    pub fn costs(b: &Book<N>) -> f64 {
        b.sum(INCOME..N)
    }
}

/// A conference's media deal after 2026: what it pays each member a year,
/// when it runs out, and what the networks pay for a member's pull.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Deal {
    pub conference: String,
    pub per_school: f32,
    pub until: i32,
    pub k: f32,
    /// Priced on the market each school brings by its share of its state
    /// (`media_value`, 2026-12-23). False in an older file, whose price
    /// per unit of pull is refit once on load (`reprice_deals`).
    #[serde(default)]
    pub by_share: bool,
}

/// Each FBS conference's deal as it stood in 2026, and when it runs out
/// (public reporting: ESPN-SEC to 2034, the Big Ten's to 2030, the Big 12
/// to 2031, the ACC's grant of rights to 2036; the others proposed, not
/// confirmed).
const DEAL_ENDS: [(&str, i32); 9] = [
    ("SEC", 2034),
    ("Big Ten", 2030),
    ("Big 12", 2031),
    ("ACC", 2036),
    ("Pac-12", 2031),
    ("American", 2031),
    ("Mountain West", 2032),
    ("Sun Belt", 2031),
    ("MAC", 2027),
];

/// A program's level: 0 the power conferences of the day, 1 the rest of
/// FBS, 2 FCS, 3 below.
pub fn tier(w: &World, p: usize, year: i32) -> u8 {
    let prog = &w.programs[p];
    tier_in(prog.division, &prog.conference, &prog.real_name, year)
}

/// `tier` for a school by its division, conference and name.
pub(crate) fn tier_in(division: Division, conference: &str, real_name: &str, year: i32) -> u8 {
    match division {
        Division::FBS => {
            let power = match conference {
                "SEC" | "Big Ten" | "Big 12" | "ACC" | "Big Eight" | "SWC" => true,
                "Pac-12" | "Pac-10" => year <= 2023,
                "Big East" => year <= 2012,
                _ => real_name == "Notre Dame",
            };
            if power { 0 } else { 1 }
        }
        Division::FCS => 2,
        _ => 3,
    }
}

/// A school's pull with the networks: its fans, name and wins, times the
/// homes it brings. Its home state's TV homes count only by its share of
/// the state's pull among the Division I schools there (big leagues invite
/// the right schools, 2026-12-23): Rice brings the part of Texas that
/// watches Rice, not Texas, and Nebraska all of Nebraska. Before, the whole
/// state counted for every school in it, so Rice and San Diego State were
/// worth more to the Big Ten than Oregon or Nebraska.
pub fn media_value(w: &World, p: usize) -> f64 {
    let prog = &w.programs[p];
    let own = pull(prog);
    let state: f64 = w
        .programs
        .iter()
        .filter(|q| {
            q.id != prog.id
                && q.state == prog.state
                && matches!(q.division, Division::FBS | Division::FCS)
                && q.plays(w.year)
        })
        .map(pull)
        .sum::<f64>()
        + own;
    let pop = state_people(&w.states[prog.state].code);
    let homes = pop * own / state.max(1e-6);
    own * (homes / HOMES_TYPICAL).same_powf(0.25)
}

/// A school's own pull, before its market: fans, name and wins.
fn pull(prog: &crate::world::program::Program) -> f64 {
    0.55 * prog.fans.same_powf(1.5) + 0.25 * prog.prestige + 0.2 * prog.tradition
}

/// The TV homes, in millions, a typical power school brings (about half of
/// a 5-million state): the market term is 1 there. Only a scale: deals are
/// priced on value, so it cancels out of every price.
const HOMES_TYPICAL: f64 = 2.5;

/// What the networks would pay a year for a school's pull alone, in
/// dollars: its conference deal's price on pull (the average deal's for an
/// independent), or below FBS and before the deals open, the conference
/// payout shared by pull.
pub fn media_worth(w: &World, p: usize, year: i32) -> f64 {
    let prog = &w.programs[p];
    let v = media_value(w, p);
    let deals = &w.finance.deals;
    if prog.division == Division::FBS && !deals.is_empty() {
        let k = deals
            .iter()
            .find(|d| d.conference == prog.conference)
            .map_or(deals.iter().map(|d| d.k as f64).sum::<f64>() / deals.len() as f64, |d| d.k as f64);
        return k * v * 1.035f64.same_powi((year - 2026).max(0));
    }
    let m: Vec<usize> = (0..w.programs.len())
        .filter(|&q| {
            w.programs[q].conference == prog.conference
                && w.programs[q].division == prog.division
                && w.programs[q].plays(w.year)
        })
        .collect();
    let mean = m.iter().map(|&q| media_value(w, q)).sum::<f64>() / m.len().max(1) as f64;
    data::conference_payout(&prog.conference, prog.division, year) * v / mean.max(0.05)
}

/// A state's people in millions (2020 Census, rounded).
fn state_people(code: &str) -> f64 {
    match code {
        "CA" => 39.5,
        "TX" => 29.1,
        "FL" => 21.5,
        "NY" => 20.2,
        "PA" => 13.0,
        "IL" => 12.8,
        "OH" => 11.8,
        "GA" => 10.7,
        "NC" => 10.4,
        "MI" => 10.1,
        "NJ" => 9.3,
        "VA" => 8.6,
        "WA" => 7.7,
        "AZ" => 7.2,
        "MA" => 7.0,
        "TN" => 6.9,
        "IN" => 6.8,
        "MD" => 6.2,
        "MO" => 6.2,
        "WI" => 5.9,
        "CO" => 5.8,
        "MN" => 5.7,
        "SC" => 5.1,
        "AL" => 5.0,
        "LA" => 4.7,
        "KY" => 4.5,
        "OR" => 4.2,
        "OK" => 4.0,
        "CT" => 3.6,
        "UT" => 3.3,
        "IA" => 3.2,
        "NV" => 3.1,
        "AR" => 3.0,
        "MS" => 3.0,
        "KS" => 2.9,
        "NM" => 2.1,
        "NE" => 2.0,
        "ID" => 1.8,
        "WV" => 1.8,
        "HI" => 1.5,
        "NH" | "ME" => 1.4,
        "MT" | "RI" => 1.1,
        "DE" => 1.0,
        "SD" | "ND" => 0.8,
        "AK" | "DC" | "VT" | "WY" => 0.7,
        _ => 2.0,
    }
}

/// The average ticket in 2024 dollars by level and pull (students sit
/// cheap): about $70 at the biggest programs, $25 in the Group of 5, $15
/// in FCS, $8 in Division II and less below.
fn ticket(w: &World, p: usize, year: i32) -> f64 {
    let prog = &w.programs[p];
    let base = match tier(w, p, year) {
        0 => 22.0 + 60.0 * prog.fans * prog.fans,
        // A bigger conference's name sells its schedule: a Group of 5 school's
        // price rises with its conference's stature (`stature`).
        1 => (5.0 + 24.0 * prog.fans) * (1.0 + STATURE_TICKETS * stature(prog, year)),
        2 => 10.0 + 10.0 * prog.fans,
        _ => match prog.division {
            Division::D2 => 8.0,
            Division::NAIA => 6.0,
            _ => 5.0,
        },
    };
    base * data::college_index(year)
}

/// How big a name a Group of 5 school's conference is, 0-1: what it pays
/// each member against the American's (the best of them, $7M in 2024). A
/// conference's name brings its schools sponsors, multimedia rights and
/// dearer tickets, which is what keeps a Group of 5 school's books from
/// reading the same in every conference (realism audit item 10: the
/// American earned $35M against the MAC's $28M, real about twice). Pay
/// per member stands in for the name (proposed, not confirmed).
pub fn stature(prog: &crate::world::program::Program, year: i32) -> f64 {
    let pay = data::conference_payout(&prog.conference, Division::FBS, year);
    clamp(pay / (STATURE_TOP * data::small_curve(year)), 0.0, 1.0)
}

/// The conference payout that reads as the top of a Group of 5 name: the
/// American's 2024 distribution.
const STATURE_TOP: f64 = 7.0e6;
/// A Group of 5 school's licensing and sponsor money from a top conference
/// name, 2024 dollars, and how much dearer its tickets run (the ratio at
/// the top). Sized with the other Group of 5 income lines on what those
/// schools really earn: $13.1M in the lower half by budget and $28.6M in
/// the upper in fiscal 2023 (the NCAA's 2024 Division I finances report),
/// a median $1.6M of tickets, $4.2M of gifts and $4.2M from conference,
/// NCAA, media and bowls in 2024 (Knight-Newhouse). Before 2026-12-24 the
/// lower half earned $22M in 2024 dollars, half again too much. Proposed,
/// not confirmed.
const STATURE_RIGHTS: f64 = 12.0e6;
const STATURE_TICKETS: f64 = 0.6;

/// A Group of 5 school's NCAA money against the same school's in a power
/// conference: its league earns few basketball tournament units to share.
/// Proposed, not confirmed.
const G5_UNITS: f64 = 0.6;

/// Opens every department's books.
pub(crate) fn open(w: &mut World) {
    let year = w.year;
    let n = w.programs.len();
    let mut depts = Vec::with_capacity(n);
    for p in 0..n {
        let prog = &w.programs[p];
        let mut d = Dept { joined: year - 10, renewal: 0.9, ..Default::default() };
        d.hoops = clamp(0.25 + 0.45 * prog.prestige + 0.3 * draw_normal(w, 0x4005, p as u64, 0), 0.0, 1.0) as f32;
        let t = tier(w, p, year);
        d.fee = match t {
            0 => 60.0 * draw(w, 0xFEE0, p as u64, 0),
            1 => 280.0 + 320.0 * draw(w, 0xFEE1, p as u64, 0),
            2 => 300.0 + 400.0 * draw(w, 0xFEE2, p as u64, 0),
            _ => 120.0 + 200.0 * draw(w, 0xFEE3, p as u64, 0),
        } as f32;
        d.price = ticket(w, p, year) as f32;
        d.season_tickets = (prog.stadium as f64 * clamp(0.15 + 0.6 * prog.fans, 0.05, 0.7)) as u32;
        d.priority = priority(w, p, year) as f32;
        d.reserves = 0.0;
        depts.push(d);
    }
    w.finance.college = depts;
    // The money year runs July to June: before 1 July the books open on
    // the year that ends then.
    let fy = if w.today < w.dates.money_year { year - 1 } else { year };
    for p in 0..n {
        open_year(w, p, fy);
    }
    if year >= 2026 {
        open_deals(w, year);
    }
}

/// What a season ticket's seat donation runs at a school: nothing much
/// where seats go begging, hundreds of dollars a seat where they don't.
fn priority(w: &World, p: usize, year: i32) -> f64 {
    let prog = &w.programs[p];
    let pull = clamp((prog.fans - 0.45) / 0.55, 0.0, 1.0);
    let top = match tier(w, p, year) {
        0 => 900.0,
        1 => 120.0,
        2 => 40.0,
        _ => 0.0,
    };
    top * pull * pull * data::college_index(year)
}

/// Football scholarships by level (equivalencies counted as full ones).
/// A school under its league's own rule gives none (`ncaa::aid`): the Ivy
/// League's need-based aid and the Pioneer League's none, and a service
/// academy, where the government pays every cadet's way.
fn football_aid(prog: &crate::world::program::Program, year: i32) -> f64 {
    if crate::world::ncaa::aid(prog, year) != crate::world::ncaa::Aid::Athletic {
        return 0.0;
    }
    match prog.division {
        Division::FBS => 85.0,
        Division::FCS => 63.0,
        Division::D2 => 36.0,
        Division::NAIA => 24.0,
        Division::JUCO => 85.0,
        Division::D3 => 0.0,
    }
}

/// A Group of 5 school's gifts against its collective's booster money
/// (bug 150): its collective raises about $2.2M, and the median Group of 5
/// school's donors gave its department $4.2M in 2024 (Knight-Newhouse).
/// Proposed, not confirmed.
const G5_GIFT_RATIO: f64 = 2.0;

/// The least a department spends on its other sports and offices a year,
/// 2024 dollars: what it takes to field the sports its level must sponsor
/// (the FBS's sixteen, Division I's fourteen, Title IX's women's teams).
/// The Group of 5's and the FCS's are sized on the poorest real budgets
/// (logic lane L2, the NCAA's 2024 Division I finances report: the poorest
/// FBS department spent $21.1M in all in fiscal 2023, the poorest FCS one
/// $4.8M); the others are the older sizes. The university covers what a
/// department can't reach (`open_year`; proposed, not confirmed).
fn spend_floor(t: u8, d: Division) -> f64 {
    match (t, d) {
        (0, _) => 34.0e6,
        (1, _) => 10.0e6,
        (2, _) => 3.0e6,
        (_, Division::D2) => 3.0e6,
        (_, Division::JUCO) => 0.7e6,
        _ => 1.6e6,
    }
}

/// What a university gives its athletic department of its own accord, a
/// year in 2024 dollars, by tier (Group of 5, FCS), where the real school's
/// spending isn't known (`schools::School::given`; ten schools new to the
/// level): the median school's sum and how far apart schools are (the
/// spread of a log-normal draw). It is each university's own call (its
/// board, its state's rules, how much it wants the exposure), so a school's
/// draw holds for the life of the world. Sized on the NCAA's 2024 Division I
/// finances report so that a world's departments, in budget order, get what the real ones do from
/// the university and student fees together (total revenue less generated
/// revenue, fiscal 2023): the FBS nonautonomy schools $22.6M in their lower
/// half and $31.0M in their upper half (the FBS expense quartiles 4 and
/// 3), the FCS $10.6M, $14.8M, $22.1M and $31.5M from its lowest quarter
/// up (logic lane L2; proposed, not confirmed).
const UNIVERSITY_GIVES: [(f64, f64); 2] = [(17.0e6, 0.5), (15.0e6, 0.6)];

/// What a university gives athletics a year of its own accord, 2024
/// dollars, where the real one's sum isn't known (`UNIVERSITY_GIVES`). A
/// Power 4 school's university gives only what covers a gap, and so do
/// those below the FCS (`open_year`).
fn drawn_support(w: &World, p: usize, t: u8) -> f64 {
    let (mid, spread) = match t {
        1 => UNIVERSITY_GIVES[0],
        2 => UNIVERSITY_GIVES[1],
        _ => return 0.0,
    };
    mid * (spread * draw_normal(w, 0x5C0B, p as u64, 0)).same_exp()
}

/// A year at a Division I school costs more in 2024 dollars than in the
/// 2018-19 prices of its row (`schools::School::cost`).
const COST_SINCE: f64 = 1.15;

/// The share of a department's scholarships that go to athletes from out of
/// state: power conference schools recruit the country (proposed, not
/// confirmed).
const FROM_AWAY: [f64; 2] = [0.65, 0.5];

/// A department's scholarships in every sport against football's: a power
/// conference school sponsors more sports. With each school's own cost, the
/// middle Group of 5 school gives about $8M, 17% of what it spends (the
/// NCAA's 2024 Division I finances report); proposed, not confirmed.
const ALL_SPORTS: [f64; 2] = [3.6, 3.2];

/// What one full scholarship costs a school a year, in 2024 dollars: its own
/// tuition, room and board, in-state and out; a flat figure below Division I
/// and for the schools with no price on record.
fn scholarship(prog: &crate::world::program::Program, t: u8) -> f64 {
    let away = FROM_AWAY[(t > 0) as usize];
    match schools::of(&prog.real_name).and_then(|s| s.cost) {
        Some((home, out)) => (home * (1.0 - away) + out * away) * COST_SINCE,
        None => 48_000.0,
    }
}

/// The middle school's mean trip to a conference opponent, miles, by tier
/// (the real schools' towns in their 2026 conferences).
const TYPICAL_TRIP: [f64; 4] = [680.0, 650.0, 310.0, 190.0];

/// How a program's travel compares with its tier's middle school, 1 at the
/// middle: the third or so of its trips that leave the conference cost every
/// school about the same, the rest go by how far its conference opponents
/// are (Hawaii flies to every one; a Mid-American school rides a bus).
fn trips(w: &World, p: usize, t: u8) -> f64 {
    let here = crate::world::geo::place(w.programs[p].state, &w.programs[p].city);
    let (sum, n) = (0..w.programs.len())
        .filter(|&q| q != p && w.programs[q].plays(w.year) && w.programs[q].division == w.programs[p].division)
        .filter(|&q| w.programs[q].conference == w.programs[p].conference)
        .map(|q| crate::world::geo::place(w.programs[q].state, &w.programs[q].city))
        .fold((0.0, 0), |(s, n), there| (s + crate::world::geo::miles_between(here, there), n + 1));
    if n < 3 {
        return 1.0;
    }
    0.35 + 0.65 * (sum / n as f64) / TYPICAL_TRIP[t.min(3) as usize]
}

/// The year's budget, set when the money year opens in July.
pub fn open_year(w: &mut World, p: usize, year: i32) {
    let prog = &w.programs[p];
    let t = tier(w, p, year);
    let idx = data::college_index(year);
    let fans = prog.fans;
    let mut b = Book::<N>::new(year);
    let dept = &w.finance.college[p];
    // Money in.
    let conf = match w.finance.deals.iter().find(|d| d.conference == prog.conference) {
        Some(d) if prog.division == Division::FBS => d.per_school as f64,
        _ => data::conference_payout(&prog.conference, prog.division, year),
    };
    // A newcomer gets part of a share for its first years (the Big 12's
    // half shares in 2023-24, the Pac-12's and the SEC's ramps).
    let share = match year - dept.joined {
        ..=0 => 0.6,
        1 => 0.75,
        2 => 0.9,
        _ => 1.0,
    };
    b.l[CONFERENCE] = (conf * share) as f32;
    let home = expected_home_games(w, p);
    let att = expected_crowd(w, p) * home;
    b.l[TICKETS] = (att * dept.price as f64 * 0.85) as f32;
    b.l[SEAT_DONATIONS] = (dept.season_tickets as f64 * dept.priority as f64) as f32;
    let nil_era = year >= 2021;
    // Below the power conferences the annual fund carries the giving, not
    // the seat donation, and it didn't halve when the collectives came.
    let ratio = match (t, nil_era) {
        (1, _) => G5_GIFT_RATIO,
        (_, true) => 0.45,
        _ => 0.9,
    };
    b.l[GIFTS] = (prog.collective.boosters() * ratio * idx.min(1.2)) as f32;
    let units = if t == 1 { G5_UNITS } else { 1.0 };
    b.l[NCAA] = (data::ncaa_distribution(prog.division, dept.hoops as f64, year) * units) as f32;
    b.l[LICENSING] = (match t {
        0 => 4.0e6 + 34.0e6 * fans.same_powf(1.6),
        1 => 0.3e6 + 7.0e6 * fans.same_powi(3) + STATURE_RIGHTS * stature(prog, year).same_powf(1.7),
        2 => 0.2e6 + 0.8e6 * fans,
        _ => 0.03e6 + 0.1e6 * fans,
    } * idx) as f32;
    b.l[OTHER_SPORTS] = (match t {
        0 => 4.0e6 + 32.0e6 * dept.hoops as f64,
        1 => 0.5e6 + 5.0e6 * dept.hoops as f64,
        2 => 0.4e6 + 2.0e6 * dept.hoops as f64,
        _ => 0.05e6 + 0.3e6 * dept.hoops as f64,
    } * idx) as f32;
    // A real school's row counts its fees in what the university gives, so
    // the fee never brings in more than that (Liberty's 95,000 students,
    // most of them online, pay no $300 a year for athletics).
    let fees = prog.enrollment as f64 * dept.fee as f64 * data::hs_index(year);
    let real = if matches!(t, 1 | 2) { schools::of(&prog.real_name).and_then(|s| s.given) } else { None };
    let fees = real.map_or(fees, |g| fees.min(g * idx));
    b.l[STUDENT_FEES] = fees as f32;
    // Money out: football first.
    let (pay, owed) = coach_money(w, p, year);
    b.l[COACHES] = pay as f32;
    b.l[BUYOUTS] = owed as f32;
    // Football's support staff and recruiting lines come out of what the
    // department earns (realism audit item 9; Knight-Newhouse: departments
    // spend about what they bring in, and spending varies widely inside the
    // Power 4): this year's income on the books, last year's bowl and
    // guarantee money, never the university's support. How hard a school
    // pushes football (its name) and its reserves move the share a little.
    let earned = earned(&b, dept);
    let push = football_push(prog.prestige, dept.reserves as f64, earned);
    let (staff_share, recruit_share) = SPEND_SHARE[t.min(3) as usize];
    let (staff_ref, recruit_ref, travel) = match t {
        0 => (24.0e6, 5.0e6, 5.0e6),
        1 => (5.0e6, 0.8e6, 2.2e6),
        2 => (1.4e6, 0.3e6, 0.8e6),
        _ => (0.25e6, 0.05e6, 0.2e6),
    };
    // Your athletic director's raises to the staff pool come on top of the
    // usual support staff line (people topic 12).
    let pooled = 1.0 + crate::world::folk::staffing::staff_bonus(w, Team::College(p));
    let staff = earned * staff_share * push * pooled;
    // Bonds pushed for past the AD's line come out of it for years
    // (Capital lane C3, CP11).
    let cut = crate::world::capital::drive::staff_cut(w, p, year, staff);
    b.l[STAFF] = (staff * (1.0 - cut)) as f32;
    // Your athletic director's raises for travel and visits (people topic
    // 12) come on top of the usual line.
    let raised = 1.0 + crate::world::folk::staffing::recruit_bonus(w, p);
    b.l[RECRUITING] = (earned * recruit_share * push * raised) as f32;
    b.l[TRAVEL] = (travel * trips(w, p, t) * idx) as f32;
    let every_sport = football_aid(prog, year) * ALL_SPORTS[(t > 0) as usize];
    b.l[SCHOLARSHIPS] = (every_sport * scholarship(prog, t) * data::hs_index(year)) as f32;
    // What it shares with its athletes, the figure its players are paid from
    // (`ncaa::department_share`; a school that stayed out of the House
    // settlement shares nothing).
    let share = crate::world::ncaa::department_share(prog, year, w.year, earned / idx.max(0.05), &w.changes);
    // The college sports law's retention fund comes on top, once signed.
    let fund = crate::world::sports_act::department_fund(w, prog, year, earned);
    b.l[REV_SHARE] = (share + fund) as f32;
    if (2025..=2034).contains(&year) && matches!(prog.division, Division::FBS | Division::FCS) {
        b.l[HOUSE] = match t {
            0 => 2.5e6,
            1 => 1.0e6,
            _ => 0.45e6,
        } as f32;
    }
    let debt: f64 = w
        .finance
        .projects
        .iter()
        .filter(|x| x.owner == Owner::College(p) && x.started + 22 > year)
        .map(|x| (x.cost - x.pledged - x.public).max(0.0) as f64 * 0.075)
        .sum();
    b.l[DEBT] = (debt
        + prog.facilities
            * match t {
                0 => 9.0e6,
                1 => 2.0e6,
                2 => 0.5e6,
                _ => 0.1e6,
            }
            * idx) as f32;
    b.l[GUARANTEES_OUT] = 0.0;
    // The other sports and the offices take what is left after football and
    // what the university gives. The university gives its own yearly sum
    // (`schools::School::given`, or a draw), and it covers any gap down to the floor every
    // department carries (Title IX's women's sports, the NCAA's sport
    // minimums) up to its level's usual share (USA Today's NCAA finances:
    // Power 4 schools take little, most others half or more).
    let floor = spend_floor(t, prog.division) * idx;
    let income = b.sum(0..INCOME);
    let football = b.sum(INCOME..N);
    let left = income - football;
    let cap = match t {
        0 => 0.12,
        1 => 0.6,
        2 => 0.75,
        _ => 0.92,
    };
    let need = (floor - left).max(0.0);
    let given = real.map_or_else(|| drawn_support(w, p, t), |g| g - fees / idx) * idx;
    let support = given.max(need.min(cap * (football + floor)));
    b.l[SUPPORT] = support as f32;
    let other = (left + support).max(floor * 0.8);
    // A rich department keeps a little back; the rest goes to the sports.
    let keep = if left > floor { 0.04 * (left - floor) } else { 0.0 };
    b.l[OTHER_COSTS] = ((other - keep) * 0.72) as f32;
    b.l[ADMIN] = ((other - keep) * 0.28) as f32;
    // The level reads the two lines against a well-off program of the tier
    // (1); the richest read above it (item 9: no tier top).
    let level = clamp((b.l[STAFF] + b.l[RECRUITING]) as f64 / ((staff_ref + recruit_ref) * idx), 0.0, LEVEL_MAX);
    let d = &mut w.finance.college[p];
    d.level = level as f32;
    d.budget = b;
    d.now = Book::new(year);
    d.months = [0.0; 12];
    d.home_games = 0;
    d.sellouts = 0;
    d.attendance = 0;
}

/// Third-party money NIL Go turned down that the school pays instead (the
/// new NIL scheme, item 11): the donors give it to the department, which
/// shares it with the players, so both lines grow by it as it is paid.
pub(crate) fn share_moved(w: &mut World, p: usize, amount: f64) {
    if let Some(d) = w.finance.college.get_mut(p).filter(|d| d.now.year != 0) {
        d.now.l[GIFTS] += amount as f32;
        d.now.l[REV_SHARE] += amount as f32;
    }
}

/// The most a program's spending level reads: 1 is a well-off program of
/// its tier, the richest read above it (realism audit item 9 took away the
/// tier top); a guard only, no program reaches it (proposed, not confirmed).
const LEVEL_MAX: f64 = 4.0;

/// The share of what a department earns that goes to football's support
/// staff and recruiting lines, by tier (Power, Group of 5, FCS, below):
/// fitted on a world's books so the median program of each tier spends
/// what it did under the old tier tops; the Group of 5's moved from 0.106
/// and 0.017 when its income came down to real (2026-12-24), so the lines
/// stay where they were (proposed, not confirmed).
const SPEND_SHARE: [(f64, f64); 4] = [(0.114, 0.024), (0.126, 0.020), (0.107, 0.023), (0.13, 0.026)];

/// What a department earns for a year's budget (item 9): the income lines
/// on the books, less the university's support (it covers a gap, it isn't
/// earned), plus last year's bowl and guarantee money (booked during the
/// season, so not yet on this year's books).
pub fn earned(b: &Book<N>, dept: &Dept) -> f64 {
    let last = dept.years.last().map_or(0.0, |y| (y.l[POSTSEASON] + y.l[GUARANTEES_IN]) as f64);
    (b.sum(0..INCOME) - b.l[SUPPORT] as f64 + last).max(0.0)
}

/// How hard a school pushes football with its money (item 9): its name
/// (prestige 0-1) and its reserves against a year's earnings, 0.75-1.3
/// (proposed, not confirmed).
pub fn football_push(prestige: f64, reserves: f64, earned: f64) -> f64 {
    let room = clamp(0.5 * reserves / earned.max(1.0e5), -0.15, 0.15);
    clamp(0.8 + 0.4 * prestige + room, 0.75, 1.3)
}

/// What a program's coaches cost in a money year, that year's dollars: the
/// pay of the head coach and every assistant on the staff today
/// (`staff::deals::payroll`; the usual sum where nobody is signed yet) and
/// the buyouts it already owes.
fn coach_money(w: &World, p: usize, year: i32) -> (f64, f64) {
    let e = Employer::College(p);
    let pay = deals::payroll(w, e);
    let usual = || default_pay(w.programs[p].division, tier(w, p, year)) * data::coach_index(year);
    (if pay > 0.0 { pay } else { usual() }, deals::scheduled(w, e, w.today))
}

/// This money year's budgets for coaches' pay, set again on today's staffs
/// (an older world's books left the assistants out).
pub(crate) fn budget_pay(w: &mut World) {
    for p in 0..w.finance.college.len().min(w.programs.len()) {
        let year = w.finance.college[p].budget.year;
        if year != 0 {
            let (pay, _) = coach_money(w, p, year);
            w.finance.college[p].budget.l[COACHES] = pay as f32;
        }
    }
}

/// A staff's usual pay a year, 2024 dollars.
fn default_pay(d: Division, t: u8) -> f64 {
    match (t, d) {
        (0, _) => 16.0e6,
        (1, _) => 4.5e6,
        (2, _) => 1.4e6,
        (_, Division::D2) => 0.5e6,
        _ => 0.3e6,
    }
}

fn expected_home_games(w: &World, p: usize) -> f64 {
    match w.college.as_ref() {
        Some(cs) if cs.year == w.year => {
            cs.games.iter().filter(|g| g.home == p && g.site.is_none() && g.kind == GameKind::Regular).count() as f64
        }
        _ => 6.0,
    }
}

/// The crowd a program draws on an average Saturday.
fn expected_crowd(w: &World, p: usize) -> f64 {
    let prog = &w.programs[p];
    let x = 0.2 + 0.62 * prog.fans + 0.12 * prog.recent + 0.06;
    let seats = prog.crowd_seats() as f64;
    (x * seats).min(prog.stadium as f64)
}

/// Your athletic director says yes to more recruiting money (people topic
/// 12): this money year's recruiting line grows by `share` of its usual
/// size from today, the months still to come spending it (the next year's
/// budget carries the raise from `open_year`).
pub(crate) fn raise_recruiting(w: &mut World, p: usize, share: f64) {
    let bonus = crate::world::folk::staffing::recruit_bonus(w, p);
    let Some(d) = w.finance.college.get_mut(p) else { return };
    // The line already holds the raises before this one.
    let before = 1.0 + (bonus - share).max(0.0);
    let old = d.budget.l[RECRUITING] as f64;
    let new = old / before * (1.0 + bonus);
    d.budget.l[RECRUITING] = new as f32;
    // The level is the two lines against their tier's top, so it moves with them.
    let staff = d.budget.l[STAFF] as f64;
    if old + staff > 0.0 {
        d.level = clamp(d.level as f64 * (new + staff) / (old + staff), 0.0, LEVEL_MAX) as f32;
    }
}

/// What a school spends on its support staff this money year, before any
/// raise its head coach got for it; none where the books aren't open yet.
pub(crate) fn staff_line(w: &World, p: usize) -> Option<f64> {
    let d = w.finance.college.get(p).filter(|d| d.budget.year != 0)?;
    let raised = 1.0 + crate::world::folk::staffing::staff_bonus(w, Team::College(p));
    Some(d.budget.l[STAFF] as f64 / raised).filter(|x| *x > 0.0)
}

/// Your athletic director says yes to more money for the staff pool (people
/// topic 12): this money year's support staff line grows by `share` of its
/// usual size from today, and the spending level the support heads are hired
/// at follows (the next year's budget carries the raise from `open_year`).
pub(crate) fn raise_staff(w: &mut World, p: usize, share: f64) {
    let bonus = crate::world::folk::staffing::staff_bonus(w, Team::College(p));
    let Some(d) = w.finance.college.get_mut(p) else { return };
    if d.budget.year == 0 {
        return;
    }
    // The line already holds the raises before this one.
    let before = 1.0 + (bonus - share).max(0.0);
    let old = d.budget.l[STAFF] as f64;
    let new = old / before * (1.0 + bonus);
    d.budget.l[STAFF] = new as f32;
    // The level is the two lines against their tier's top, so it moves with them.
    let rec = d.budget.l[RECRUITING] as f64;
    if old + rec > 0.0 {
        d.level = clamp(d.level as f64 * (new + rec) / (old + rec), 0.0, LEVEL_MAX) as f32;
    }
}

/// The month's money.
pub(crate) fn month(w: &mut World, m: u32) {
    // The coaches' line pays the men on the staff, not the budget's share: a
    // man hired since July is on it, one who left is not.
    let n = w.finance.college.len();
    let pay: Vec<f64> = (0..n.min(w.programs.len())).map(|p| deals::payroll(w, Employer::College(p))).collect();
    for (p, d) in w.finance.college.iter_mut().enumerate() {
        let mut net = 0.0f32;
        let staff = pay.get(p).copied().unwrap_or(0.0);
        for (k, line) in LINES.iter().enumerate() {
            let year = if k == COACHES && staff > 0.0 { staff } else { d.budget.l[k] as f64 };
            let v = (year * super::month_share(line.spread, m)) as f32;
            if v == 0.0 {
                continue;
            }
            d.now.l[k] += v;
            net += if line.income { v } else { -v };
        }
        d.cash_month(m, net);
    }
    // What you give your compliance office over a standard one, or save on
    // it (infractions lane IS1): the rest of the office is in the line.
    if let Some((p, extra)) = crate::world::infractions::office::extra_cost(w)
        && let Some(d) = w.finance.college.get_mut(p)
        && d.now.year != 0
    {
        let v = (extra * super::month_share(LINES[ADMIN].spread, m)) as f32;
        d.now.l[ADMIN] += v;
        d.cash_month(m, -v);
    }
}

/// The lines of a department's books the House settlement counts as
/// "Pool Revenue": media rights and conference money, the postseason,
/// tickets, NCAA money, licensing and sponsors, guarantees and the other
/// sports' gates and rights. Seat donations, gifts, student fees and the
/// university's support stay out.
const POOL: [usize; 7] = [CONFERENCE, POSTSEASON, TICKETS, NCAA, LICENSING, GUARANTEES_IN, OTHER_SPORTS];

/// The average Pool Revenue of today's Power 4 schools in money year
/// `year`'s closed books, None when none has them.
fn pool_average(w: &World, year: i32) -> Option<f64> {
    let (mut sum, mut n) = (0.0, 0usize);
    for (p, d) in w.finance.college.iter().enumerate() {
        let Some(prog) = w.programs.get(p) else { continue };
        if prog.division != Division::FBS || !prog.power_four() {
            continue;
        }
        if let Some(b) = d.years.iter().find(|b| b.year == year) {
            sum += POOL.iter().map(|&k| b.l[k] as f64).sum::<f64>();
            n += 1;
        }
    }
    (n > 0 && sum > 0.0).then_some(sum / n as f64)
}

/// Works out the House settlement's reset of the revenue-sharing cap for
/// every reset season from `from` to `through` not yet kept, from the books
/// `ncaa::CAP_LAG` money years before it: 22% of the Power 4 schools'
/// average Pool Revenue, read as the first cap's $20.5M times how far that
/// average has moved since the books the first cap read (2023-24), so the
/// world's own media deals and gates set it and the level stays the real
/// one. A world without those books keeps the settlement's 4%
/// (`ncaa::formula_cap`). Called on 1 July, when the book a reset reads
/// closes, and on a file saved before (`after_load`).
pub(crate) fn cap_resets(w: &mut World, from: i32, through: i32) {
    use crate::world::ncaa;
    let Some(base) = pool_average(w, ncaa::CAP_BASE_BOOKS) else { return };
    for s in from.max(ncaa::HOUSE_START + 1)..=through {
        if ncaa::cap_reset(s)
            && !w.changes.revenue_resets.iter().any(|r| r.0 == s)
            && let Some(now) = pool_average(w, s - ncaa::CAP_LAG)
        {
            w.changes.keep_reset(s, ncaa::CAP_FIRST * now / base);
        }
    }
}

/// 1 July: last money year closes, this one opens; the conferences' deals
/// run on and renew; the ADs decide on facility projects; realignment.
pub(crate) fn money_year(w: &mut World) {
    let year = w.year;
    // The rooms age a year (Capital lane C2, CP22).
    crate::world::capital::rooms::age(w);
    let n = w.finance.college.len().min(w.programs.len());
    for p in 0..n {
        close_year(w, p);
    }
    // The book just closed is the one a reset of the revenue-sharing cap
    // reads, two money years before its season.
    cap_resets(w, year + 1, year + 1);
    if year >= 2026 {
        if w.finance.deals.is_empty() {
            open_deals(w, year);
        } else {
            run_deals(w, year);
        }
    }
    deals::step_up(w);
    for p in 0..n {
        let prog = &w.programs[p];
        let price = ticket(w, p, year) as f32;
        let prio = priority(w, p, year) as f32;
        let hoops = clamp(
            w.finance.college[p].hoops as f64
                + 0.08 * draw_normal(w, 0x4006, p as u64, year)
                + 0.02 * (prog.prestige - 0.5),
            0.0,
            1.0,
        ) as f32;
        let d = &mut w.finance.college[p];
        d.price = price;
        d.priority = prio;
        d.hoops = hoops;
        open_projects(w, p, year);
        open_year(w, p, year);
    }
    // Once the rooms live, every program's drives decide its buildings
    // (Capital lane C3, CP27); before that the ADs' old July decisions.
    if crate::world::capital::live(w) {
        crate::world::capital::drive::year(w);
    } else if !(w.capital.off && year >= w.options.start_year) {
        facility_decisions(w, year);
    }
    // The renovations, the rooms kept with the number and read against
    // the conference (Capital lane C2).
    crate::world::capital::rooms::settle(w);
    if year >= 2027 {
        super::realign::realign(w, year);
    }
    // The levels below the FBS, once the FBS leagues have picked.
    if year > data::REAL_MOVES_TO {
        crate::world::lower::summer(w, year);
    }
}

fn close_year(w: &mut World, p: usize) {
    let d = &mut w.finance.college[p];
    if d.now.year == 0 {
        return;
    }
    // Lines paid only through the year are trued up to its budget. The
    // coaches' is what the staff was paid, so only a book the world opened
    // in the middle of its year needs it.
    let first = d.years.is_empty();
    for k in [
        CONFERENCE,
        GIFTS,
        LICENSING,
        OTHER_SPORTS,
        STUDENT_FEES,
        SUPPORT,
        COACHES,
        STAFF,
        RECRUITING,
        SCHOLARSHIPS,
        REV_SHARE,
        HOUSE,
        DEBT,
        TRAVEL,
        OTHER_COSTS,
        ADMIN,
    ] {
        if k == COACHES && !first {
            continue;
        }
        d.now.l[k] = d.now.l[k].max(d.budget.l[k] * 0.98);
    }
    let net = Dept::revenue(&d.now) - Dept::costs(&d.now);
    d.reserves = (d.reserves as f64 * 0.9 + net) as f32;
    let s = Season {
        year: d.now.year,
        home_games: d.home_games,
        attendance: d.attendance,
        sellouts: d.sellouts,
        price: d.price,
        renewal: d.renewal,
        season_tickets: d.season_tickets,
        reserves: d.reserves,
    };
    d.seasons.push(s);
    let book = std::mem::take(&mut d.now);
    d.years.push(book);
}

/// The money a program's books let it spend in a year, all sports (what
/// a buyout is weighed against).
pub fn athletic_budget(w: &World, p: usize) -> Option<f64> {
    let d = w.finance.college.get(p)?;
    (d.budget.year != 0).then(|| Dept::costs(&d.budget))
}

/// The same money in today's dollars (the books' year's index taken out).
pub fn athletic_budget_today(w: &World, p: usize) -> Option<f64> {
    let d = w.finance.college.get(p)?;
    (d.budget.year != 0).then(|| Dept::costs(&d.budget) / data::college_index(d.budget.year).max(0.05))
}

/// What a program's department earns a year in today's dollars (income on
/// the books less the university's support, `earned`): the money its own
/// choices are paid from.
pub fn earned_today(w: &World, p: usize) -> Option<f64> {
    let d = w.finance.college.get(p)?;
    (d.budget.year != 0).then(|| earned(&d.budget, d) / data::college_index(d.budget.year).max(0.05))
}

/// Football's spending level from the books, 0-1 (support staff buy).
pub fn football_level(w: &World, p: usize) -> Option<f64> {
    let d = w.finance.college.get(p)?;
    (d.budget.year != 0).then_some(d.level as f64)
}

/// Before a day's games: the closing lines (C8).
pub(crate) fn pregame(w: &mut World, idx: &[usize]) {
    let Some(cs) = w.college.as_ref() else { return };
    let lines: Vec<(usize, Option<[f32; 2]>)> = idx
        .iter()
        .map(|&k| {
            let g = &cs.games[k];
            (k, super::lines::college(w, g.home, g.away, g.site.is_some()))
        })
        .collect();
    let cs = w.college.as_mut().unwrap();
    for (k, l) in lines {
        cs.games[k].line = l;
    }
}

/// A college game's gate: demand from the fans, the program's recent
/// years, the opponent, the rivalry, homecoming, the record so far, the
/// weather and the kickoff; the stadium's seats cap it.
fn crowd(w: &World, k: usize) -> (u32, bool) {
    let cs = w.college.as_ref().unwrap();
    let g = &cs.games[k];
    let year = cs.year;
    let home = &w.programs[g.home];
    let away = &w.programs[g.away];
    if let Some(site) = g.site {
        // A bowl, a title game or a neutral-site game: the two fan bases in
        // a big stadium.
        let x = 0.45 + 0.35 * (home.fans + away.fans) / 2.0 + if g.kind == GameKind::Title { 0.2 } else { 0.0 };
        let cap = if site.indoor { 70_000.0 } else { 65_000.0 };
        return ((cap * x.min(1.0)) as u32, x >= 1.0);
    }
    let r = &cs.results[g.home];
    let wp = if r.games() > 0 { r.win_pct() - 0.5 } else { 0.0 };
    let played = g.played;
    let mut x = 0.2
        + 0.62 * home.fans
        + 0.12 * home.recent
        + 0.12 * away.fans
        + 0.25 * wp
        + if g.rivalry.is_some() { 0.12 } else { 0.0 }
        + if g.homecoming { 0.04 } else { 0.0 }
        + if g.conference { 0.03 } else { 0.0 }
        + if g.kind == GameKind::ConferenceTitle || matches!(g.kind, GameKind::Playoff(_)) { 0.2 } else { 0.0 };
    if let Some(pl) = played {
        if pl.rain {
            x -= 0.05;
        }
        if pl.snow {
            x -= 0.04;
        }
        if pl.temperature < 32.0 {
            x -= 0.03;
        }
        if pl.temperature > 92.0 {
            x -= 0.02;
        }
    }
    if g.kickoff.0 < 12 {
        x -= 0.03;
    }
    if !matches!(g.date.weekday(), crate::calendar::Weekday::Sat) {
        x -= 0.06;
    }
    x += 0.04 * draw_normal(w, 0xA77E, k as u64, year);
    let seats = home.crowd_seats() as f64;
    let people = x.max(0.15) * seats;
    let cap = home.stadium as f64;
    let sold = people >= cap;
    (people.min(cap * 1.01) as u32, sold)
}

/// After a day's games: crowds, gates, guarantee games, bowl money, the
/// lines settled and the upsets.
pub(crate) fn played(w: &mut World, idx: &[usize]) {
    let year = w.year;
    for &k in idx {
        let Some(cs) = w.college.as_ref() else { return };
        let g = &cs.games[k];
        let Some(pl) = g.played else { continue };
        if pl.cancelled {
            continue;
        }
        let (home, away, kind, neutral, line, date) = (g.home, g.away, g.kind, g.site.is_some(), g.line, g.date);
        // The game's contract (update 2, lane 6): a guarantee, a neutral
        // site's payout, or nothing for a home-and-home.
        let money = crate::world::deals::money(w, year, g, k);
        let (att, sold) = crowd(w, k);
        let gm = &mut w.college.as_mut().unwrap().games[k];
        gm.attendance = att;
        gm.paid = Some(match money {
            Some(Money::Guarantee(x)) => (1, x as f32),
            Some(Money::Neutral(x)) => (2, x as f32),
            None => (0, 0.0),
        });
        let month = date.month();
        if !neutral && home < w.finance.college.len() {
            let price = w.finance.college[home].price as f64;
            let gate = att as f64 * price * 0.85;
            let d = &mut w.finance.college[home];
            d.now.l[TICKETS] += gate as f32;
            d.home_games += 1;
            d.attendance += att;
            if sold {
                d.sellouts += 1;
            }
            d.cash_month(month, gate as f32);
        }
        match money {
            // A guarantee game: the bigger program buys the home game.
            Some(Money::Guarantee(fee)) if home < w.finance.college.len() => {
                let fee = fee as f32;
                w.finance.college[home].now.l[GUARANTEES_OUT] += fee;
                w.finance.college[home].cash_month(month, -fee);
                if away < w.finance.college.len() {
                    w.finance.college[away].now.l[GUARANTEES_IN] += fee;
                    w.finance.college[away].cash_month(month, fee);
                }
            }
            // A neutral-site kickoff game: the organisers pay each side.
            Some(Money::Neutral(fee)) => {
                for p in [home, away] {
                    if p < w.finance.college.len() {
                        w.finance.college[p].now.l[GUARANTEES_IN] += fee as f32;
                        w.finance.college[p].cash_month(month, fee as f32);
                    }
                }
            }
            _ => {}
        }
        // Bowls and playoff games: the conference pays the trip's allowance;
        // the school buys its ticket block and pays the travel (many bowl
        // trips lose money).
        if matches!(kind, GameKind::Bowl(_) | GameKind::Playoff(_) | GameKind::Title | GameKind::Celebration) {
            for p in [home, away] {
                // A playoff game on campus (the 12-team playoff's first
                // round; the 24-team playoff's first two): the host keeps
                // the gate above and has no trip; the visitor travels.
                let at_home = !neutral && p == home;
                if p >= w.finance.college.len() {
                    continue;
                }
                let t = tier(w, p, year);
                let idx = data::college_index(year);
                let (allow, trip) = match (t, kind) {
                    (_, GameKind::Playoff(_) | GameKind::Title) if w.programs[p].division == Division::FBS => {
                        (3.0e6, 2.6e6)
                    }
                    (0, _) => (2.2e6, 2.6e6),
                    (1, _) => (0.9e6, 1.1e6),
                    _ => (0.15e6, 0.25e6),
                };
                let trip = if at_home { 0.0 } else { trip };
                let d = &mut w.finance.college[p];
                d.now.l[POSTSEASON] += (allow * idx) as f32;
                d.now.l[BOWL_TRIP] += (trip * idx) as f32;
                d.cash_month(month, ((allow - trip) * idx) as f32);
            }
        }
        if let Some(line) = line {
            super::lines::learn(w, Level::College, [home, away], line, pl.score);
            let coach = |p: usize| w.programs[p].sideline.or(w.programs[p].head_coach);
            let names = [
                w.programs[home].name(w.options.names).to_string(),
                w.programs[away].name(w.options.names).to_string(),
            ];
            let fbs = w.programs[home].division == Division::FBS || w.programs[away].division == Division::FBS;
            if fbs || w.seat_program(home) || w.seat_program(away) {
                let about = if w.seat_program(away) { away } else { home };
                super::lines::settle(
                    w,
                    Level::College,
                    line,
                    pl.score,
                    [coach(home), coach(away)],
                    names,
                    (None, Some(about)),
                );
            } else {
                let c = [coach(home), coach(away)];
                let margin = pl.score[0] as f64 - pl.score[1] as f64 + line[0] as f64;
                let r = if margin > 0.0 {
                    [0, 1]
                } else if margin < 0.0 {
                    [1, 0]
                } else {
                    [2, 2]
                };
                for s in 0..2 {
                    if let Some(c) = c[s] {
                        w.finance.ats.entry(c).or_default()[r[s]] += 1;
                    }
                }
            }
        }
    }
}

/// Spring renewals: each program's season ticket holders renew for the
/// fall with their seat donation; a bad season dents both.
pub(crate) fn dated(w: &mut World, d: Date) {
    let year = d.year();
    // The renewal deadlines run from late March to early May.
    if (Date::ymd(year, 3, 25)..=Date::ymd(year, 5, 10)).contains(&d) {
        let n = w.finance.college.len().min(w.programs.len());
        for p in 0..n {
            let day = Date::ymd(year, 3, 25).add((draw(w, 0x2E4C, p as u64, 0) * 46.0) as i32);
            if day == d {
                renew(w, p);
            }
        }
    }
    // The NCAA's distributions go out in April.
    if d == Date::ymd(year, 4, 20) {
        for dept in w.finance.college.iter_mut() {
            let v = dept.budget.l[NCAA];
            dept.now.l[NCAA] += v;
            dept.cash_month(4, v);
        }
    }
    // Public schools' NCAA financial reports are published each winter.
    if d == Date::ymd(year, 1, 20)
        && let Some(p) = w.seat_college()
        && let Some(b) = w.finance.college[p].years.last()
    {
        let rev = Dept::revenue(b);
        let cost = Dept::costs(b);
        let name = w.programs[p].name(w.options.names).to_string();
        let text = format!(
            "{name}'s NCAA financial report for {}-{:02}: revenue {}, expenses {}, university support {}.",
            b.year,
            (b.year + 1) % 100,
            dollars(rev),
            dollars(cost),
            dollars(b.l[SUPPORT] as f64)
        );
        let e = story(w, Level::College, Loudness::Medium, text).program(p);
        super::post(w, e);
    }
}

fn renew(w: &mut World, p: usize) {
    let year = w.year;
    let prog = &w.programs[p];
    let last = prog.seasons.last();
    let wp = last.map_or(0.5, |s| s.wins as f64 / (s.wins + s.losses).max(1) as f64);
    let noise = 0.02 * draw_normal(w, 0x2E4D, p as u64, year);
    let rate = clamp(0.8 + 0.12 * prog.fans + 0.15 * (wp - 0.5) + noise, 0.55, 0.98);
    let seats = prog.crowd_seats() as f64;
    let cap = prog.stadium as f64 * 0.7;
    let demand = seats * clamp(0.15 + 0.6 * prog.fans + 0.2 * (wp - 0.5), 0.05, 0.75);
    let d = &mut w.finance.college[p];
    d.renewal = rate as f32;
    let kept = d.season_tickets as f64 * rate;
    d.season_tickets = (kept + (demand - kept).max(0.0) * 0.6).min(cap) as u32;
    // The seat donation follows the same season: a bad year dents it twice.
    let donations = d.season_tickets as f64 * d.priority as f64 * clamp(0.85 + 0.3 * (wp - 0.5), 0.6, 1.1);
    d.now.l[SEAT_DONATIONS] += donations as f32;
    d.cash_month(w.today.month(), donations as f32);
    if w.seat_program(p) {
        let name = w.programs[p].name(w.options.names).to_string();
        let st = w.finance.college[p].season_tickets;
        let text = format!(
            "{name} season ticket renewals: {:.0}% renewed, {} season tickets, {} in seat donations.",
            rate * 100.0,
            st,
            dollars(donations)
        );
        let e = story(w, Level::College, Loudness::Medium, text).program(p);
        super::post(w, e);
    }
}

/// The ADs decide on facility projects each July: a department with money
/// in reserve and donors behind it builds (an indoor field, a football
/// building, a weight room or locker room), two to three years out; the
/// facilities number moves when it opens.
fn facility_decisions(w: &mut World, year: i32) {
    if !w.recording {
        return;
    }
    let n = w.finance.college.len().min(w.programs.len());
    let past = year < w.options.start_year;
    for p in 0..n {
        // In the world's past a school with its real buildings builds what
        // it really built, the year ground really broke (facilities lane).
        if past && crate::world::buildings::has_buildings(&w.programs[p].real_name) {
            real_groundbreaks(w, p, year);
            continue;
        }
        if w.finance.projects.iter().any(|x| x.owner == Owner::College(p) && !x.done) || !w.programs[p].plays(year) {
            continue;
        }
        let prog = &w.programs[p];
        let t = tier(w, p, year);
        let fans = prog.fans;
        let nil_share = clamp((prog.collective.boosters() / 25.0e6).sqrt(), 0.0, 1.0);
        let scale = match prog.division {
            Division::FBS => 1.0,
            Division::FCS => 0.55,
            Division::D2 => 0.35,
            _ => 0.25,
        };
        let target = clamp(scale * (0.3 + 0.4 * fans) + 0.3 * nil_share, 0.0, 1.0);
        let gap = target - prog.facilities;
        let reserves = w.finance.college[p].reserves as f64;
        let big = prog.collective.big_booster.is_some();
        let chance = clamp(
            0.03 + 0.6 * gap.max(0.0) + if big { 0.05 } else { 0.0 } + clamp(reserves / 40.0e6, -0.05, 0.1),
            0.0,
            0.4,
        );
        if gap <= 0.02 || draw(w, 0xFAC1, p as u64, year) >= chance {
            continue;
        }
        let step = clamp(gap + 0.08 * draw(w, 0xFAC2, p as u64, year), 0.04, 0.2);
        let (kind, base) = match t {
            0 => ("football building", 140.0e6),
            1 => ("football operations center", 40.0e6),
            2 => ("indoor practice facility", 14.0e6),
            _ => ("weight room and locker room", 3.0e6),
        };
        let cost = base * (step / 0.12) * data::college_index(year);
        // Once the rooms live, the number rises by what the building's
        // rooms add (Capital lane C2).
        let step = if prog.campus.live { crate::world::capital::rooms::rise(prog, kind, cost, year) } else { step };
        let pledged = cost * clamp(0.4 + 0.3 * nil_share + if big { 0.15 } else { 0.0 }, 0.2, 0.85);
        let opens = year + 2 + (draw(w, 0xFAC3, p as u64, year) < 0.4) as i32;
        w.finance.projects.push(Project {
            owner: Owner::College(p),
            kind: ProjectKind::Facility,
            name: kind.to_string(),
            cost: cost as f32,
            public: 0.0,
            pledged: pledged as f32,
            started: year,
            opens,
            capacity: 0,
            step: step as f32,
            done: false,
            asked: false,
        });
        if w.seat_program(p) || prog.division == Division::FBS && t == 0 {
            let name = prog.name(w.options.names).to_string();
            let text = format!(
                "{name} breaks ground on a {} new {kind}, opening in {opens}; donors have pledged {}.",
                dollars(cost),
                dollars(pledged)
            );
            let loud = if w.seat_program(p) { Loudness::Big } else { Loudness::Small };
            let e = story(w, Level::College, loud, text).program(p);
            super::post(w, e);
        }
        // Recruits see the building from the day ground breaks (item 2).
        crate::world::staff::facilities_grade_now(w, p);
    }
}

/// A school's real projects go in the books the July ground broke (a
/// project already under way when the world's record begins joins it
/// then), with their real cost and opening (`buildings`). One that broke
/// ground and opened within the year goes in as done.
fn real_groundbreaks(w: &mut World, p: usize, year: i32) {
    use crate::world::buildings;
    let name = w.programs[p].real_name.clone();
    for (k, b) in buildings::of(&name).iter().enumerate() {
        // Under way, or opening this July without being in the books yet: a
        // building put up within the year, or one that broke ground before
        // the world's records begin (open_projects has already run, so it
        // goes in done).
        let under_way = b.groundbreak <= year && year < b.opened;
        let quick = b.groundbreak <= year && b.opened == year;
        if !(under_way || quick)
            || w.finance
                .projects
                .iter()
                .any(|x| x.owner == Owner::College(p) && x.name == b.project && x.opens == b.opened)
        {
            continue;
        }
        let prog = &w.programs[p];
        let nil_share = clamp((prog.collective.boosters() / 25.0e6).sqrt(), 0.0, 1.0);
        let big = prog.collective.big_booster.is_some();
        let cost = b.book_cost();
        let pledged = cost * clamp(0.4 + 0.3 * nil_share + if big { 0.15 } else { 0.0 }, 0.2, 0.85);
        let step = buildings::step(prog, k);
        w.finance.projects.push(Project {
            owner: Owner::College(p),
            kind: ProjectKind::Facility,
            name: b.project.clone(),
            cost: cost as f32,
            public: 0.0,
            pledged: pledged as f32,
            started: year,
            opens: b.opened,
            capacity: 0,
            step: step as f32,
            done: quick,
            asked: false,
        });
        if quick {
            if let Some(f) = buildings::number(&w.programs[p], year) {
                w.programs[p].facilities = f;
            }
            if step > 0.0 {
                crate::world::staff::facilities_grade_now(w, p);
            }
            continue;
        }
        if w.seat_program(p) || w.programs[p].division == Division::FBS && tier(w, p, year) == 0 {
            let prog_name = w.programs[p].name(w.options.names).to_string();
            let what = match b.cost {
                Some(c) => format!("a {} {}", dollars(c), b.kind.words()),
                None => format!("a new {}", b.kind.words()),
            };
            let text = format!("{prog_name} breaks ground on the {}, {what} opening in {}.", b.project, b.opened);
            let loud = if w.seat_program(p) { Loudness::Big } else { Loudness::Small };
            let e = story(w, Level::College, loud, text).program(p);
            super::post(w, e);
        }
        // Seats and suites alone don't move the facilities grade.
        if step > 0.0 {
            crate::world::staff::facilities_grade_now(w, p);
        }
    }
}

/// A project opens with the money year.
fn open_projects(w: &mut World, p: usize, year: i32) {
    let ready: Vec<usize> = (0..w.finance.projects.len())
        .filter(|&k| {
            let x = &w.finance.projects[k];
            x.owner == Owner::College(p) && !x.done && x.opens <= year
        })
        .collect();
    // In the world's past a school with its real buildings reads them as
    // they stand this season, the opening included (facilities lane item 1).
    let real = if year < w.options.start_year { crate::world::buildings::number(&w.programs[p], year) } else { None };
    for k in ready {
        let x = w.finance.projects[k].clone();
        w.finance.projects[k].done = true;
        if w.programs[p].campus.live {
            // The rooms it built (Capital lane C2, CP18): a drive's building
            // with the rooms it kept (lane C3, CP24).
            let mask = crate::world::capital::drive::rooms_of_project(w, p, &x);
            crate::world::capital::rooms::open_rooms(w, p, &x.name, x.cost as f64, year, mask);
        } else {
            let prog = &mut w.programs[p];
            prog.facilities = real.unwrap_or(clamp(prog.facilities + x.step as f64, 0.02, 1.0));
        }
        let prog = &mut w.programs[p];
        if x.kind == ProjectKind::Stadium && x.capacity > 0 {
            prog.stadium = x.capacity;
        }
        if w.recording {
            prog.story.push((year, format!("New football facilities: a {} {} opens.", dollars(x.cost as f64), x.name)));
        }
        if w.seat_program(p) {
            let name = w.programs[p].name(w.options.names).to_string();
            let e = story(w, Level::College, Loudness::Big, format!("{name}'s new {} opens.", x.name)).program(p);
            super::post(w, e);
        }
    }
}

/// The FBS conferences' deals as they stood when the world takes over.
fn open_deals(w: &mut World, year: i32) {
    // A league counts only the schools that still play: a dropped
    // program keeps its last conference (Wichita State's 1985 Missouri
    // Valley, Pacific's Big West), and before 2026-12-23 those dead
    // leagues got deals and were refilled from below.
    let mut confs: Vec<String> = w
        .programs
        .iter()
        .filter(|p| p.division == Division::FBS && !p.conference.contains("Independent") && p.plays(year))
        .map(|p| p.conference.clone())
        .collect();
    confs.sort();
    confs.dedup();
    let mut deals = Vec::new();
    for c in confs {
        let members = football_members(w, &c, year);
        if members.is_empty() {
            continue;
        }
        let per = data::conference_payout(&c, Division::FBS, year);
        let mean = members.iter().map(|&p| media_value(w, p)).sum::<f64>() / members.len() as f64;
        let until = DEAL_ENDS.iter().find(|d| d.0 == c).map_or(year + 5, |d| d.1);
        deals.push(Deal {
            conference: c,
            per_school: per as f32,
            until,
            k: (per / mean.max(0.05)) as f32,
            by_share: true,
        });
    }
    w.finance.deals = deals;
}

/// The deals run on with their yearly raises; one that runs out is sold
/// again for what its members are worth now.
fn run_deals(w: &mut World, year: i32) {
    // A league with no football team left (and none joining) has nothing
    // to sell: its deal ends.
    let dead: Vec<String> = w
        .finance
        .deals
        .iter()
        .filter(|d| {
            football_members(w, &d.conference, year).is_empty() && !w.realign.iter().any(|r| r.1 == d.conference)
        })
        .map(|d| d.conference.clone())
        .collect();
    w.finance.deals.retain(|d| !dead.contains(&d.conference));
    for k in 0..w.finance.deals.len() {
        let c = w.finance.deals[k].conference.clone();
        let members = football_members(w, &c, year);
        if members.is_empty() {
            continue;
        }
        let d = &mut w.finance.deals[k];
        if year <= d.until {
            d.per_school *= 1.035;
            continue;
        }
        let mean = members.iter().map(|&p| media_value(w, p)).sum::<f64>() / members.len() as f64;
        let d = &mut w.finance.deals[k];
        let old = d.per_school as f64;
        let new = d.k as f64 * mean * 1.035f64.same_powi(year - 2026);
        d.per_school = new as f32;
        d.until = year + 7;
        let until = d.until;
        let dir = if new > old * 1.05 {
            "a raise"
        } else if new < old * 0.95 {
            "a cut"
        } else {
            "about the same"
        };
        let text = format!("The {c} signs a new media deal through {until}: {} a school a year, {dir}.", dollars(new));
        let loud = if tier_name_power(&c) { Loudness::Big } else { Loudness::Medium };
        let e = story(w, Level::College, loud, text).rule(MOVE_RULE);
        super::post(w, e);
    }
}

/// A conference's FBS members that field a team this season.
pub(crate) fn football_members(w: &World, c: &str, year: i32) -> Vec<usize> {
    (0..w.programs.len())
        .filter(|&p| {
            let x = &w.programs[p];
            x.conference == c && x.division == Division::FBS && x.plays(year)
        })
        .collect()
}

/// Older files: every deal's price per unit of pull refit on today's
/// values, so moving to the market by share (`media_value`, 2026-12-23)
/// leaves what each league is paid today unchanged; a deal of a league
/// with no team playing ends.
pub(crate) fn reprice_deals(w: &mut World) {
    if w.finance.deals.iter().all(|d| d.by_share) {
        return;
    }
    let year = w.year;
    let dead: Vec<String> = w
        .finance
        .deals
        .iter()
        .filter(|d| football_members(w, &d.conference, year).is_empty())
        .map(|d| d.conference.clone())
        .collect();
    w.finance.deals.retain(|d| !dead.contains(&d.conference));
    for k in 0..w.finance.deals.len() {
        if w.finance.deals[k].by_share {
            continue;
        }
        let members = football_members(w, &w.finance.deals[k].conference, year);
        let mean = members.iter().map(|&p| media_value(w, p)).sum::<f64>() / members.len() as f64;
        let d = &mut w.finance.deals[k];
        d.k = (d.per_school as f64 / (mean.max(0.05) * 1.035f64.same_powi((year - 2026).max(0)))) as f32;
        d.by_share = true;
    }
}

pub(crate) fn tier_name_power(c: &str) -> bool {
    matches!(c, "SEC" | "Big Ten" | "Big 12" | "ACC")
}

pub(crate) fn announce(w: &mut World, p: usize, conf: &str, move_up: bool) {
    let season = w.year;
    let from = w.programs[p].conference.clone();
    let name = w.programs[p].real_name.clone();
    w.realign.push((p, conf.to_string()));
    let mut wait = None;
    if move_up {
        w.finance.move_up.push(p);
        // Its last FCS season is its transition: the FCS playoffs are for
        // schools that stay.
        wait = crate::world::lower::levels::wait(Division::FCS, Division::FBS, season + 1);
        w.programs[p].waiting = wait;
        crate::world::lower::levels::close_now(w, p);
    }
    let text = if move_up {
        format!(
            "{name} accepts an invitation to move up to FBS and join the {conf}, from next season. This season is its transition, without the FCS playoffs."
        )
    } else {
        format!("{name} accepts an invitation to leave the {from} for the {conf}, from next season.")
    };
    w.programs[p].story.push((season, text.clone()));
    w.log.rule_changes.push(text.clone());
    w.changes.applied.push(crate::calendar::rules::AppliedChange {
        change: crate::calendar::Change::ConferenceSwitch,
        season,
        detail: format!("{name}: {from} to {conf}"),
    });
    let loud = if tier_name_power(conf) || tier_name_power(&from) { Loudness::Big } else { Loudness::Medium };
    let e = Event::new(w.today, Level::College, Kind::RuleChange, loud, text.clone()).program(p).rule(MOVE_RULE);
    w.calendar.post(e);
    crate::world::lower::tell_you(w, p, &text, wait);
}

/// The new football year: the moves announced last summer switch the
/// schedules over, and each is posted on 1 July, the day it takes effect.
pub(crate) fn switch(w: &mut World) {
    let season = w.year;
    for (p, conf) in std::mem::take(&mut w.realign) {
        let old = w.programs[p].conference.clone();
        let old_d = w.programs[p].division;
        let up = w.finance.move_up.contains(&p);
        let to = if up { Division::FBS } else { w.lower.next_level(p).unwrap_or(old_d) };
        // Below the FBS a school pays no exit fee from a league that ended,
        // or as an independent.
        let free = old_d != Division::FBS
            && (old.contains("Independent") || w.lower.leagues.iter().any(|l| !l.founded && l.name == old));
        w.programs[p].conference = conf.clone();
        if to != old_d {
            crate::world::lower::levels::settle(w, p, old_d, to, season);
        }
        if let Some(d) = w.finance.college.get_mut(p) {
            d.joined = season;
            // The exit fee leaves with the school; the NCAA charges one of
            // its own for the FBS.
            let exit = data::conference_payout(&old, old_d, season)
                * if matches!(old.as_str(), "SEC" | "Big Ten" | "Big 12" | "ACC") { 2.0 } else { 0.8 };
            if up {
                d.now.l[BUYOUTS] += crate::world::lower::levels::STEP_FEE as f32;
            } else if !free {
                d.now.l[BUYOUTS] += exit as f32;
            }
        }
        let name = w.programs[p].real_name.clone();
        let text = if to != old_d {
            format!(
                "{name} officially {} from {} to {} today, {}.",
                crate::world::program::level_word(old_d, to),
                crate::world::program::division_era_name(old_d, season),
                crate::world::program::division_era_name(to, season),
                crate::world::program::conference_phrase(&conf)
            )
        } else if conf.contains("Independent") {
            format!("{name} officially leaves the {old} today and plays as an independent.")
        } else if old.contains("Independent") {
            format!("{name} officially joins the {conf} today.")
        } else {
            format!("{name} officially leaves the {old} for the {conf} today.")
        };
        post_move(w, p, season, text, old_d.min(to));
    }
    w.finance.move_up.clear();
    w.lower.level.clear();
}

/// A move's own day (1a): posted on 1 July of its season.
pub(crate) fn post_move(w: &mut World, p: usize, season: i32, text: String, d: Division) {
    let loud = match d {
        Division::FBS => Loudness::Big,
        Division::FCS => Loudness::Medium,
        _ => Loudness::Small,
    };
    let e =
        Event::new(Date::ymd(season, 7, 1), Level::College, Kind::RuleChange, loud, text).program(p).rule(MOVE_RULE);
    w.calendar.post(e);
}

/// A real move's words for its own day: "X officially leaves the A for the
/// B today." None when the line isn't a move.
pub fn officially(text: &str) -> Option<String> {
    let t = text.strip_suffix('.')?;
    if let Some((name, rest)) = t.split_once(" leaves the ") {
        if let Some((from, to)) = rest.split_once(" for the ") {
            return Some(format!("{name} officially leaves the {from} for the {to} today."));
        }
        if let Some(from) = rest.strip_suffix(" to play as an independent") {
            return Some(format!("{name} officially leaves the {from} today to play as an independent."));
        }
    }
    if let Some((name, to)) = t.split_once(" ends its years as an independent and joins the ") {
        return Some(format!("{name} officially joins the {to} today, ending its years as an independent."));
    }
    for dir in [" moves up from ", " moves down from ", " moves from "] {
        if let Some((name, rest)) = t.split_once(dir)
            && let Some((levels, conf)) = rest.split_once(" and plays ")
        {
            return Some(format!(
                "{name} officially{}{levels} today, {conf}.",
                dir.trim_end_matches(' ').to_string() + " "
            ));
        }
    }
    None
}

/// Old world files: the real moves posted on the football year's first
/// day move to 1 July, worded for the day.
pub(crate) fn redate_moves(w: &mut World) {
    let mut moved = Vec::new();
    for (date, list) in w.calendar.events.iter_mut() {
        let mut keep = Vec::new();
        for e in std::mem::take(list) {
            let is_move =
                e.kind == Kind::RuleChange && e.level == Level::College && e.program.is_some() && e.rule != MOVE_RULE;
            match officially(&e.text).filter(|_| is_move) {
                Some(text) => moved.push((date.year(), e, text)),
                None => keep.push(e),
            }
        }
        *list = keep;
    }
    w.calendar.events.retain(|_, l| !l.is_empty());
    for (year, mut e, text) in moved {
        e.text = text;
        e.rule = MOVE_RULE;
        e.when = crate::calendar::Moment { date: Date::ymd(year, 7, 1), minute: crate::calendar::Moment::ALL_DAY };
        w.calendar.post(e);
    }
    for e in w.calendar.history.iter_mut() {
        let is_move =
            e.kind == Kind::RuleChange && e.level == Level::College && e.program.is_some() && e.rule != MOVE_RULE;
        if is_move && let Some(text) = officially(&e.text) {
            let y = e.when.date.year();
            e.text = text;
            e.rule = MOVE_RULE;
            e.when = crate::calendar::Moment { date: Date::ymd(y, 7, 1), minute: crate::calendar::Moment::ALL_DAY };
        }
    }
}

/// Whether a conference move reaches your inbox (1b): FBS moves reach
/// every college coach; FCS and lower only a coach at that level; a high
/// school or NFL coach none. None when the line isn't a move.
pub fn move_reaches(w: &World, e: &Event) -> Option<bool> {
    if e.rule != MOVE_RULE {
        return None;
    }
    let Some(seat) = w.seat else { return Some(true) };
    let mine = seat.program.and_then(|q| w.programs.get(q)).map(|q| q.division);
    let Some(p) = e.program.filter(|&p| p < w.programs.len()) else {
        // A media deal: power conference news reaches college coaches. A
        // league below the FBS that ends or begins reaches its own level.
        let own = mine.is_some_and(|d| {
            d != Division::FBS && e.text.contains(crate::world::program::division_era_name(d, w.year))
        });
        return Some(seat.level == Level::College && (e.loud >= Loudness::Big || own));
    };
    let d = w.programs[p].division;
    let fbs = d == Division::FBS || e.text.contains("FBS") || e.text.contains("Division I-A");
    Some(match seat.level {
        Level::College => fbs || mine == Some(d),
        _ => false,
    })
}

/// Asking your AD for a facility project (people topic 12): he reads the
/// department's money, the donors and your standing.
pub fn ask_facility(w: &mut World, p: usize) -> Result<String, String> {
    let year = w.year;
    if w.finance.projects.iter().any(|x| x.owner == Owner::College(p) && !x.done) {
        return Err("A project is already under way.".into());
    }
    if crate::world::capital::live(w) && crate::world::capital::drive::open_drive(&w.capital, p).is_some() {
        return Err("A drive is already under way.".into());
    }
    if w.finance.college.get(p).is_some_and(|d| d.asked == year) {
        return Err("You asked this year already.".into());
    }
    let prog = &w.programs[p];
    let t = tier(w, p, year);
    let reserves = w.finance.college[p].reserves as f64;
    let nil_share = clamp((prog.collective.boosters() / 25.0e6).sqrt(), 0.0, 1.0);
    let wp =
        prog.seasons.iter().rev().take(2).map(|s| s.wins as f64 / (s.wins + s.losses).max(1) as f64).sum::<f64>() / 2.0;
    let room = 1.0 - prog.facilities;
    let yes =
        clamp(0.15 + 0.4 * room + 0.25 * nil_share + 0.3 * (wp - 0.5) + clamp(reserves / 30.0e6, -0.2, 0.2), 0.05, 0.9);
    let ad = prog.ad.as_ref().map_or("The athletic director".to_string(), |a| a.name.clone());
    let name = prog.name(w.options.names).to_string();
    if draw(w, 0xA5C0, p as u64, year) >= yes {
        // Remember the ask, so it can't be asked again this year.
        w.finance.college[p].asked = year;
        let why = if reserves < 0.0 {
            "The department ran in the red last year."
        } else if wp < 0.45 {
            "Donors want to see the team win first."
        } else {
            "The donors aren't there for it yet."
        };
        return Ok(format!("{ad}: \"Not this year.\" {why}"));
    }
    // Once the rooms live a yes opens a drive's study (Capital lane C3).
    if crate::world::capital::live(w) {
        w.finance.college[p].asked = year;
        crate::world::capital::drive::ask_drive(w, p)?;
        return Ok(format!(
            "{ad}: \"Let's run a drive.\" The development office opens a feasibility study this fall; you set the goal with me when it reports."
        ));
    }
    let step = clamp(0.06 + 0.4 * room * 0.3, 0.05, 0.16);
    let (kind, base) = match t {
        0 => ("football building", 140.0e6),
        1 => ("football operations center", 40.0e6),
        2 => ("indoor practice facility", 14.0e6),
        _ => ("weight room and locker room", 3.0e6),
    };
    let cost = base * (step / 0.12) * data::college_index(year);
    let step = if prog.campus.live { crate::world::capital::rooms::rise(prog, kind, cost, year) } else { step };
    let pledged = cost * clamp(0.35 + 0.3 * nil_share, 0.2, 0.8);
    w.finance.projects.push(Project {
        owner: Owner::College(p),
        kind: ProjectKind::Facility,
        name: kind.to_string(),
        cost: cost as f32,
        public: 0.0,
        pledged: pledged as f32,
        started: year,
        opens: year + 2,
        capacity: 0,
        step: step as f32,
        done: false,
        asked: true,
    });
    crate::world::staff::facilities_grade_now(w, p);
    let text = format!("{name} approves a {} {kind} you asked for, opening in {}.", dollars(cost), year + 2);
    let e = story(w, Level::College, Loudness::Big, text.clone()).program(p);
    super::post(w, e);
    Ok(format!("{ad}: \"Let's build it.\" {text}"))
}
