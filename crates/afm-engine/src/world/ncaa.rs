//! College football's rules by era, and the NCAA (dynasty items 11.4-11.8,
//! Raichel 2026-10-15). Scholarship and signing limits follow each era, NIL
//! money starts in July 2021 and has a ceiling, revenue sharing starts in
//! 2025, and before NIL a few programs have a rogue booster who pays recruits
//! under the table, at a real risk of NCAA penalties. Sources and the
//! proposed numbers are in `docs/world-model.md` ("Era limits, NIL and
//! prestige").

use super::coach::{Employer, Group};
use super::data::Division;
use super::infractions::{self, Forum, Org, Party, Penalty};
use super::news::{Channel, NewsItem, NewsKind};
use super::program::Program;
use super::season::key_uniform;
use super::{Stage, World};
use crate::calendar::Date;
use crate::calendar::infractions::{Body, RuleId};
use crate::positions::Position;
use crate::rng::clamp;

/// The first offseason with legal NIL money (the NCAA's interim policy, July 1, 2021).
pub const NIL_START: i32 = 2021;
/// The first season under the House settlement (from July 1, 2025): roster
/// limits replace scholarship limits, and schools may share revenue.
pub const HOUSE_START: i32 = 2025;

/// Whether players may take NIL money in a year's offseason: the portal and
/// signing day after that season. The class of 2021 signed without it; the
/// class of 2022 was the first.
pub fn nil_era(year: i32) -> bool {
    year >= NIL_START
}

// --- Roster and signing limits (11.4) ------------------------------------------------

/// FCS programs that stayed out of the House settlement (SI, July 15, 2025;
/// Saint Francis is not in the world). They keep the old scholarship rules.
const FCS_OPTED_OUT: [&str; 35] = [
    "Eastern Washington",
    "Idaho",
    "Idaho State",
    "Northern Arizona",
    "Portland State",
    "UC Davis",
    "Brown",
    "Columbia",
    "Cornell",
    "Dartmouth",
    "Harvard",
    "Penn",
    "Princeton",
    "Yale",
    "North Carolina Central",
    "Central Connecticut",
    "Mercyhurst",
    "Stonehill",
    "Wagner",
    "Charleston Southern",
    "Gardner-Webb",
    "Tennessee State",
    "Bucknell",
    "Colgate",
    "Holy Cross",
    "Lafayette",
    "Lehigh",
    "Presbyterian",
    "Stetson",
    "The Citadel",
    "VMI",
    "Houston Christian",
    "Incarnate Word",
    "Central Arkansas",
    "West Georgia",
];

/// What a level's rules allow in a season: players on scholarship (or on
/// aid), and new signees a year (None: no NCAA cap). The world has no
/// walk-ons yet, so its rosters are the scholarship players.
/// - FBS: 95 scholarships until 1991, 85 from 1992 (the 1991 convention),
///   and 25 initial counters a year. From 2025 the House settlement's
///   105-man roster, every player may be on scholarship, no yearly cap.
/// - FCS: 63 equivalencies over at most 85 players on aid, 30 initial
///   counters a year (Bylaw 15.5.6.2; 63 since 1994, 70 before). From 2025
///   the programs that opted in follow the FBS rule; the rest keep the old one.
/// - D2: 36 equivalencies and no cap on players on aid, so rosters keep the
///   world's earlier 110 (proposed, not confirmed).
/// - JUCO: the NJCAA's 85 scholarships.
pub fn scholarship_rules(d: Division, season: i32, opted_out: bool) -> (usize, Option<usize>) {
    match d {
        Division::FBS if season >= HOUSE_START => (105, None),
        // The yearly cap before 1992 isn't in the sources; only the spin-up
        // years use it.
        Division::FBS if season < 1992 => (95, Some(25)),
        Division::FBS => (85, Some(25)),
        Division::FCS if season >= HOUSE_START && !opted_out => (105, None),
        Division::FCS => (85, Some(30)),
        Division::D2 => (110, None),
        // NAIA: 24 equivalencies, no cap on players (proposed, not
        // confirmed: rosters like Division II's). Division III gives no
        // athletic aid and carries the biggest rosters, about 115.
        Division::NAIA => (110, None),
        Division::D3 => (115, None),
        Division::JUCO => (85, None),
    }
}

/// A program's roster limit for a season, and the most new signees it may
/// add, after any NCAA scholarship penalty. Every roster rule reads them here.
pub fn roster_limits(prog: &Program, season: i32) -> (usize, usize) {
    // No team that season or the next (college history): nobody to sign. A
    // new program signs its first class a year early and practices.
    if !prog.plays(season) && !prog.plays(season + 1) {
        return (0, 0);
    }
    let opted_out = prog.division == Division::FCS && FCS_OPTED_OUT.contains(&prog.real_name.as_str());
    let (limit, yearly) = scholarship_rules(prog.division, season, opted_out);
    let cut = prog.era.cut_in(season) as usize;
    // Where the NCAA sets no yearly cap (the House limit from 2025, Division
    // II, the NAIA, Division III, junior colleges) nothing caps a class: the
    // roster limit is the only bound, and the holes at each position decide
    // the class (realism audit item 13, Cain 2026-11-15). Before, a staff
    // stopped at about 1.4 normal classes (FBS 39, FCS 33, D2 and the NAIA
    // 42, D3 45, junior colleges 56), a stand-in from the world's first build.
    let yearly = yearly.unwrap_or(limit);
    (limit.saturating_sub(cut), yearly.saturating_sub(cut))
}

/// Whether a program's limit counts its whole roster, walk-ons included:
/// the House settlement's roster limit. Before it (and at the FCS programs
/// that stayed out, D2 and junior colleges) the limit counts players on
/// aid, and walk-ons sit outside it.
pub fn whole_roster_limit(prog: &Program, season: i32) -> bool {
    let opted_out = prog.division == Division::FCS && FCS_OPTED_OUT.contains(&prog.real_name.as_str());
    season >= HOUSE_START && (prog.division == Division::FBS || (prog.division == Division::FCS && !opted_out))
}

/// What a program's football players get to pay for school beyond what any
/// student gets, where a conference's own rule sets it (minor bug 297).
/// Division III is its own rule (no athletic aid) and is left out here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aid {
    /// Athletic scholarships, the NCAA's limits.
    Athletic,
    /// Need-based aid only, the same as any student's: the Ivy League; the
    /// Colonial League from 1986 and the Patriot League (its name from 1990)
    /// until the 2012 season, Fordham until 2009 and Georgetown always.
    NeedBased,
    /// No athletic aid and little need-based help, the family pays: the
    /// Pioneer League (from 1993) and MAAC football (1993-2007).
    None,
}

/// The aid rule a program plays under in a season (minor bug 297). Real:
/// the Colonial League began in 1986 on the Ivy model of need-based aid,
/// the Patriot League kept football to it through 2012 and gave
/// scholarships from the 2013 season (15 a class, to 60); Fordham gave them
/// from 2010 (barred from the league title until the league followed);
/// Georgetown never has. The Patriot League's football associates (Richmond
/// from 2025, Villanova and William & Mary from 2026) keep theirs.
pub fn aid(prog: &Program, season: i32) -> Aid {
    match prog.conference.as_str() {
        "PFL" | "MAAC" => Aid::None,
        "Ivy" | "Colonial League" => Aid::NeedBased,
        "Patriot" => match prog.real_name.as_str() {
            "Georgetown" => Aid::NeedBased,
            "Fordham" if season >= 2010 => Aid::Athletic,
            _ if season >= 2013 => Aid::Athletic,
            "Richmond" | "Villanova" | "William & Mary" => Aid::Athletic,
            _ => Aid::NeedBased,
        },
        _ => Aid::Athletic,
    }
}

/// Whether a scholarship player his coach cuts keeps his aid while he
/// stays in school (minor bug 60). Athletic aid was a one-year award,
/// renewed or not each year (multi-year awards allowed from 2012); from
/// 2015-16 the power conferences' autonomy rule bars reducing or cancelling
/// it for athletic reasons. Everywhere else it still ends with the school
/// year, and Division III gives no athletic aid at all.
pub fn aid_kept(prog: &Program, season: i32) -> bool {
    season >= 2015 && prog.division == Division::FBS && prog.power_conference(season)
}

// --- NIL money (11.5, 11.7, 11.8) ---------------------------------------------------------

/// How big the third-party NIL market was each year against a donor base's
/// money (Opendorse's Power 4 totals: $393M in 2021, $667M in 2022, $840M
/// in 2023, $1.0B in 2024; collectives formed and grew over the first
/// years). The 2026 refit (the new NIL scheme, item 1: Cain 2026-11-15)
/// is the marketing partners' lift on top (`program::nil_lift`), so the
/// years through 2025 keep their sizes. After 2026 the
/// third-party pot grows about 5% a year (item 2; Opendorse puts the whole
/// market at $4.5B in 2026-27 and over $5B by 2028-29), where the revenue
/// cap grows 4% (proposed sizes, fitted on seed 41).
pub fn nil_market(year: i32) -> f64 {
    match year {
        y if y < NIL_START => 0.0,
        2021 => 0.39,
        2022 => 0.67,
        2023 => 0.84,
        ..=2026 => 1.0,
        y => MARKET_GROWTH.powi(y - 2026),
    }
}

/// The third-party pot's yearly growth after 2026 (item 2).
pub const MARKET_GROWTH: f64 = 1.05;

/// The share of a school's revenue share that goes to football: about 75%
/// at the Power 4 (the Texas model, $15.37M of $20.5M).
pub const FOOTBALL_SHARE: f64 = 0.75;

/// The House settlement's yearly cap on what a school shares with its
/// athletes: $20.5M in 2025-26, then the College Sports Commission's
/// $21.58M for 2026-27, growing 4% a year (minor bug B17).
pub fn revenue_cap(season: i32) -> Option<f64> {
    match season {
        ..HOUSE_START => None,
        HOUSE_START => Some(20.5e6),
        _ => Some(21.58e6 * 1.04f64.powi(season - HOUSE_START - 1)),
    }
}

/// Whether a school shares revenue with its athletes that year: every FBS
/// school from 2025, and from 2026 the FCS programs that opted into the
/// House settlement (item 4); below FCS none.
pub fn shares_revenue(prog: &Program, year: i32) -> bool {
    revenue_cap(year).is_some()
        && match prog.division {
            Division::FBS => true,
            Division::FCS => year > HOUSE_START && !FCS_OPTED_OUT.contains(&prog.real_name.as_str()),
            _ => false,
        }
}

/// Football's revenue share for a year (House settlement). Power 4 schools
/// pay the full cap and give football about 75% (the Texas model). In
/// 2025 the Group of 5 used the American's floor, $10M over three years.
/// From 2026 (the new NIL scheme, items 3 and 4) a Group of 5 school pays
/// football from its own money: $1M × (what its department earns /
/// $35M)³, held to $0.3-3M. The 2b fit (a proxy decision for Cain
/// 2026-11-18) puts the pay where the College Sports Commission's
/// payments are, not the press's $1-8M estimates of what schools set
/// aside (item 3's first sizes, $3M inside $1-8M): non-Power 4 revenue
/// share among the paid a median $31K for a quarterback (the top tenth
/// over $260K) and $14-19K at the other spots, a Group of 5 starter about
/// $10-100K in all. An FCS program that opted in pays
/// 4.4% of what its department earns, held to $0.1-1M (thin evidence: no
/// FCS-only figures, and the College Sports Commission's non-Power 4
/// numbers include FCS). Sizes proposed, not confirmed, fitted on seed 41.
/// `earned` is what the school's department earns a year in today's dollars,
/// read off its books (`staff::program_earned`; realism audit item 10: it
/// was a budget guessed from prestige, $1M at $80M and 2.5% of a budget). The
/// two constants were refitted so the mean pot stays where it was on seed
/// 381's world: the books' American schools now pay about three times a
/// MAC school's.
pub fn revenue_share(prog: &Program, year: i32, earned: f64) -> f64 {
    let Some(cap) = revenue_cap(year) else { return 0.0 };
    if !shares_revenue(prog, year) {
        return 0.0;
    }
    match prog.division {
        Division::FBS if prog.power_four() => FOOTBALL_SHARE * cap,
        Division::FBS if year == HOUSE_START => FOOTBALL_SHARE * 10.0e6 / 3.0,
        Division::FBS => (G5_SHARE * (earned / G5_AT).powi(3)).clamp(G5_LOW, G5_HIGH),
        _ => (FCS_SHARE * earned).clamp(0.1e6, 1.0e6),
    }
}

/// A Group of 5 school's football revenue share at $35M earned (item 3),
/// and how it moves with the money.
const G5_SHARE: f64 = 1.0e6;
const G5_AT: f64 = 35.0e6;
const G5_LOW: f64 = 0.3e6;
const G5_HIGH: f64 = 3.0e6;
/// An opted-in FCS program's share of what it earns (item 4).
const FCS_SHARE: f64 = 0.044;

/// What denied third-party money could still move into football's
/// revenue share this money year (item 11): the room under the cap. A
/// Power 4 school already shares the whole cap (football's 75% and the
/// other sports' 25%), so it has none; a Group of 5 or opted-in FCS school
/// sharing far less has the rest of the cap, less what moved already.
pub fn share_room(prog: &Program, year: i32) -> f64 {
    let Some(cap) = revenue_cap(year) else { return 0.0 };
    if !shares_revenue(prog, year) {
        return 0.0;
    }
    (cap - prog.collective.school / FOOTBALL_SHARE - prog.collective.moved).max(0.0)
}

/// NIL money a program can pay its players in a year's offseason (the
/// portal and signing day): its third-party pot (the boosters and, from
/// 2026, the school's marketing partners, `program::nil_lift`) at the
/// market as it stood that year, plus revenue sharing. None before July
/// 2021.
pub fn nil_budget(prog: &Program, year: i32, earned: f64) -> f64 {
    nil_market(year) * super::program::third_party(prog, year) + revenue_share(prog, year, earned)
}

/// Two pots from July 1, 2025, the House settlement's first day (B18): the
/// school pays its revenue share itself, under the cap, and the collective
/// is a third party whose deals go through NIL Go. Before, a program's NIL
/// money was the collective's alone.
pub fn two_pots(d: Date) -> bool {
    d >= Date::ymd(HOUSE_START, 7, 1)
}

/// NIL Go, the College Sports Commission's clearinghouse run by Deloitte,
/// opened June 11, 2025.
pub fn nil_go_open(d: Date) -> bool {
    d >= Date::ymd(HOUSE_START, 6, 11)
}

/// Whether NIL Go reviews a third-party deal (a collective's or a
/// booster's; B18). From its opening every deal of $600 or more; from
/// April 2026 a deal up to $2,500 skips review while his year's deals stay
/// at $15,000 or less; from July 1, 2026 deals of $600 to $15,000 are
/// reviewed only once his deals pass $50,000 in the year. `year_total` is
/// his third-party money for the year with this deal.
pub fn nil_go_reviews(d: Date, deal: f64, year_total: f64) -> bool {
    if !nil_go_open(d) || deal < 600.0 {
        false
    } else if d >= Date::ymd(2026, 7, 1) {
        deal > 15_000.0 || year_total > 50_000.0
    } else if d >= Date::ymd(2026, 4, 1) {
        deal > 2_500.0 || year_total > 15_000.0
    } else {
        true
    }
}

/// The school's own revenue share inside a program's NIL money on a day
/// (B18): nothing before July 1, 2025. An old save without the stored
/// figure reads the year's share.
pub fn school_pot(prog: &Program, d: Date) -> f64 {
    if !two_pots(d) {
        return 0.0;
    }
    // An old save without the stored figure reads a Power 4 school's cap
    // share; a school below it has its figure from its books each year.
    let s = if prog.collective.school > 0.0 {
        prog.collective.school
    } else if prog.power_four() {
        revenue_share(prog, d.year(), 0.0)
    } else {
        0.0
    };
    s.clamp(0.0, prog.collective.budget.max(0.0))
}

/// The top of the real 2024 range for a starter at a major program (CBS
/// via SI; `data/real-world/rates.json`), shown on the screens as a
/// reference. Since the new NIL scheme (item 5, Cain 2026-11-15) it caps
/// nothing: every player is priced by bidding (`nil_bid`). Tight ends and
/// specialists aren't in the data (proposed, not confirmed: tight ends at
/// the receivers' top, specialists at twice their market rate).
pub fn position_nil_max(pos: Position) -> f64 {
    match pos {
        Position::QB => 800_000.0,
        Position::OT | Position::IOL => 500_000.0,
        Position::EDGE | Position::DT => 600_000.0,
        Position::RB | Position::WR | Position::TE | Position::LB => 300_000.0,
        Position::CB | Position::S => 225_000.0,
        _ => 50_000.0,
    }
}

// --- Rogue boosters and the NCAA (11.6) ----------------------------------------------------

/// A program's standing with the NCAA, and its yearly record for trials.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ProgramEra {
    /// A rogue booster paying recruits under the table (hidden), before NIL.
    pub rogue: Option<RogueBooster>,
    /// An older file's payments not yet found and its NCAA cases: moved to
    /// the one store on load (`infractions::ensure`), never written.
    #[serde(rename = "paid", default, skip_serializing)]
    pub(crate) old_paid: Vec<Payment>,
    #[serde(rename = "cases", default, skip_serializing)]
    pub(crate) old_cases: Vec<Case>,
    /// Scholarships, and signees, taken away each season through `cut_until`.
    pub cut: u32,
    pub cut_until: i32,
    /// The last season with no postseason: no conference title, no playoff.
    pub ban_until: i32,
    /// Roster size when signing day began.
    pub(crate) roster_before: usize,
    /// Season by season: limit, roster, signees and money (trial tooling).
    pub ledger: Vec<EraYear>,
    /// NIL offers signed: (year, position, stars, dollars a year) (trial tooling).
    pub offers: Vec<(i32, Position, u8, f64)>,
}

impl ProgramEra {
    /// Scholarships taken away for a season.
    pub fn cut_in(&self, season: i32) -> u32 {
        if season <= self.cut_until { self.cut } else { 0 }
    }

    /// Whether a season's postseason is off limits.
    pub fn banned(&self, season: i32) -> bool {
        season <= self.ban_until
    }
}

/// A donor paying recruits under the table (lane IF2: one of the
/// program's own donors, by his makeup, the pressure on the program and
/// what his era allows; `infractions::acts::payers`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct RogueBooster {
    pub since: i32,
    /// What he is willing to pay a year, in dollars.
    pub pot: f64,
    /// This signing day's targets: (person index, dollars).
    pub(crate) targets: Vec<(usize, f64)>,
    /// The donor (Capital's `donors`, by id); none from an older file,
    /// whose booster was drawn by the old yearly roll.
    #[serde(default)]
    pub donor: Option<u32>,
}

/// A payment as an older file kept it (the one store keeps them now, as
/// acts: `infractions`).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Payment {
    pub year: i32,
    pub player: u32,
    pub amount: f64,
    pub head_coach: Option<usize>,
    pub position_coach: Option<usize>,
}

/// An NCAA case as an older file kept it (the one store keeps them now:
/// `infractions`).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Case {
    pub year: i32,
    /// What investigators found within four years: dollars and players.
    pub money: f64,
    pub players: usize,
    /// Scholarships taken away in all, over three seasons.
    pub scholarships: u32,
    pub postseason_years: u32,
    /// The coach named in a show-cause order, its years, and whether he was the head coach.
    pub show_cause: Option<(usize, u32, bool)>,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct EraYear {
    pub season: i32,
    pub limit: u32,
    pub roster: u32,
    pub signees: u32,
    pub nil_budget: f64,
    pub boosters: f64,
    pub banned: bool,
}

/// What a rogue booster pays a recruit, by stars: Alabama booster Logan
/// Young paid about $150,000 to land a top defensive lineman in 2000
/// (proposed, not confirmed: $50K for a 4-star, $15K for a 3-star).
pub(crate) fn booster_price(stars: u8) -> f64 {
    match stars {
        5 => 150_000.0,
        4 => 50_000.0,
        _ => 15_000.0,
    }
}


/// Signing day, before the offers: every program notes its roster, and each
/// rogue booster picks the recruits he will pay. He goes after the best his
/// program recruits hardest, in its own footprint.
pub(crate) fn before_matching(w: &mut World, recruits: &[usize]) {
    let year = w.year;
    let seed = w.options.seed as u64 ^ ((year as u64) << 20) ^ 0x0B00;
    let ranked: Vec<usize> = recruits.iter().copied().filter(|&i| w.people[i].stars >= 3).collect();
    for j in 0..w.programs.len() {
        w.programs[j].era.roster_before = w.programs[j].roster.len();
        let Some(pot) = w.programs[j].era.rogue.as_ref().map(|r| r.pot) else { continue };
        let mut targets: Vec<(usize, f64)> = Vec::new();
        // Cash goes under the table when the era leaves no other road for
        // it: before NIL, and past the cap and NIL Go (lane IF2).
        if infractions::acts::cash(w.today) > 0.0 {
            let pseed = seed ^ (j as u64).wrapping_mul(0x1000_0001);
            // Lane G9: the kids whose coaches its staff knows.
            let gindex = super::ground::ai::index(w);
            let mut cands: Vec<(f64, usize)> = ranked
                .iter()
                .filter_map(|&i| {
                    let p = &w.people[i];
                    let reach = super::ground::ai::knows(w, &gindex, j, p.hs);
                    (reach >= 0.3).then(|| (p.stars as f64 + reach + 0.5 * key_uniform(pseed, p.player.id as u64), i))
                })
                .collect();
            cands.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let mut left = pot;
            for &(_, i) in &cands {
                let amount = booster_price(w.people[i].stars);
                if amount <= left {
                    left -= amount;
                    targets.push((i, amount));
                }
                if targets.len() >= 4 || left < booster_price(3) {
                    break;
                }
            }
        }
        if let Some(r) = w.programs[j].era.rogue.as_mut() {
            r.targets = targets;
        }
    }
}

/// The booster's cash a program can put into its offer to a recruit.
pub(crate) fn booster_cash(prog: &Program, person: usize) -> f64 {
    prog.era.rogue.as_ref().and_then(|r| r.targets.iter().find(|t| t.0 == person)).map_or(0.0, |t| t.1)
}

/// A booster's payment to a recruit: an act in the one store, hidden until
/// the NCAA finds it (`infractions`). `by` is the donor who paid (lane
/// IF2), or the program's booster from an older file. Its number.
#[allow(clippy::too_many_arguments)]
pub(crate) fn keep_payment(
    w: &mut World,
    j: usize,
    by: Party,
    year: i32,
    date: Option<Date>,
    player: u32,
    amount: f64,
    head: Option<usize>,
    staff: Option<usize>,
) -> u32 {
    infractions::act(
        w,
        infractions::Act {
            rule: RuleId::RecruitInducement,
            year,
            date,
            at: Org::Program(j),
            by,
            other: Some(Party::Player(player)),
            head,
            staff,
            there: Vec::new(),
            dollars: amount,
            what: Vec::new(),
            out: None,
            case: None,
            gained: infractions::Gain::Signed,
            willful: true,
            against: None,
            goes_on: false,
            through: None,
            knew: Vec::new(),
        },
    )
}

/// The payments the NCAA can still find at a program: a booster's or a
/// donor's, not in a case, inside the four-year limit, in the order they
/// were made. (A family's ask or a staff's own payment comes out as a lead
/// like any act; its case waits for lane IF5.)
fn findable(w: &World, j: usize, year: i32) -> Vec<u32> {
    infractions::hidden(w, Org::Program(j), RuleId::RecruitInducement)
        .filter(|(_, a)| year - a.year < 4 && matches!(a.by, Party::Booster(_) | Party::Donor(_)))
        .map(|(k, _)| k)
        .collect()
}

/// After signing day: rogue boosters pay the targets who signed, and the
/// season's roster, class and money go on the record.
pub(crate) fn after_signing(w: &mut World) {
    let year = w.year;
    for j in 0..w.programs.len() {
        let by = w.programs[j].era.rogue.as_ref().map(|r| r.donor.map_or(Party::Booster(j), Party::Donor));
        let targets = w.programs[j].era.rogue.as_mut().map(|r| std::mem::take(&mut r.targets)).unwrap_or_default();
        for (i, amount) in targets {
            let p = &w.people[i];
            if p.stage != Stage::College || p.college != Some(j) || p.path.len() != 1 {
                continue;
            }
            let prog = &w.programs[j];
            let (player, head, staff) =
                (p.player.id, prog.head_coach, prog.position_coaches[Group::of(p.player.position) as usize]);
            let today = w.today;
            let a = keep_payment(w, j, by.unwrap_or(Party::Booster(j)), year, Some(today), player, amount, head, staff);
            infractions::acts::payment_form(w, a, i);
        }
        if w.recording {
            let prog = &w.programs[j];
            let season = year + 1;
            let rec = EraYear {
                season,
                limit: roster_limits(prog, season).0 as u32,
                roster: prog.roster.len() as u32,
                signees: prog.roster.len().saturating_sub(prog.era.roster_before) as u32,
                nil_budget: prog.collective.budget,
                boosters: prog.collective.boosters(),
                banned: prog.era.banned(season),
            };
            w.programs[j].era.ledger.push(rec);
        }
    }
}

/// The NCAA each offseason, before the coaching carousel. A booster's
/// payments come out through the men who know of them (lane IF3,
/// `infractions::knowers`): a lead on one of them that holds up opens the
/// program's case (`holds`), which takes every payment still inside the
/// four-year limit (FBS and FCS: lane IF2 brings payers to both). A lead to
/// your own compliance office waits for you (lanes IF4 and IF6). Then the
/// donors who pay come and go by their own makeup, the pressure on their
/// program and what the era allows (`infractions::acts::payers`): before
/// NIL, and again past the cap and NIL Go from July 2025; old payments can
/// still surface (Tennessee's 2023 case covered 2018-20). Then the year's
/// other acts (`infractions::acts::year`).
pub(crate) fn enforcement(w: &mut World) {
    let year = w.year;
    let mine = match crate::world::folk::Team::seat(w) {
        Some(crate::world::folk::Team::College(p)) => Some(p),
        _ => None,
    };
    let mut found_now = vec![false; w.programs.len()];
    for j in 0..w.programs.len() {
        if !matches!(w.programs[j].division, Division::FBS | Division::FCS) {
            continue;
        }
        let found = findable(w, j, year);
        if found.is_empty() {
            continue;
        }
        // The first lead on one of them that holds up, each looked at once
        // (keyed to the lead).
        let lead = w
            .infractions
            .leads
            .iter()
            .enumerate()
            .find(|(n, l)| {
                found.contains(&l.act)
                    && !(l.channel == infractions::Channel::Office && mine == Some(j))
                    && lead_holds(w, *n, l)
            })
            .map(|(_, l)| *l);
        if let Some(l) = lead {
            ncaa_case(w, j, &l);
            found_now[j] = true;
        }
    }
    infractions::acts::payers(w, &found_now);
    infractions::acts::year(w);
}

/// How often the NCAA's look at a lead on a booster's payments holds up, by
/// where it came from (proposed, not confirmed; the investigation itself is
/// lane IF5's): the school's own report nearly always, a record or the law
/// most times, the booster, the kid or his family telling it first-hand
/// more often than not; a man who only heard of it, a story with no source
/// or a rival's complaint seldom. Most leads die: 348 in 2025, 75 cases
/// opened and 12 with allegations, across every sport.
pub(crate) fn holds(l: &infractions::Lead) -> f64 {
    use infractions::{Channel as C, Part};
    match (l.channel, l.part) {
        (C::Office, _) => 0.9,
        (C::Paper | C::Law, _) => 0.75,
        (_, Some(Part::Did | Part::Gained)) => 0.6,
        (C::Rival, _) => 0.15,
        (C::Press, None) => 0.3,
        _ => 0.25,
    }
}

/// Whether the NCAA's look at the `n`th lead in the store holds up: keyed
/// to the lead, so a lead is the same each time it's looked at.
pub(crate) fn lead_holds(w: &World, n: usize, l: &infractions::Lead) -> bool {
    key_uniform(w.options.seed as u64 ^ 0x1EAD_0C0A, n as u64) < holds(l)
}

/// An NCAA case: the real penalty types, acting through the world's own
/// systems. Scholarships and signees are cut for three seasons (Alabama 2002:
/// 21 over three years; USC 2010: 30; Ohio State 2011: 9; Miami 2013: 9), the
/// postseason is closed for a year or two (Alabama, USC, Ole Miss: two; Ohio
/// State: one), and one coach gets a show-cause order (USC's McNair one
/// year, Miami's assistants two, Tressel five, Ole Miss assistants five and
/// eight), which ends his college job. Penalties grow with the money found
/// (proposed, not confirmed: one scholarship per $15K, 3 to 30; a one-year
/// ban from $100K and two from $300K; the head coach is named in one case
/// in four, otherwise the recruit's position coach, for 1 year plus one per
/// $100K, up to 8). The program disassociates the booster. The case opens
/// through the lead that held up, and says how it came out.
fn ncaa_case(w: &mut World, j: usize, lead: &infractions::Lead) {
    let year = w.year;
    let seed = w.options.seed as u64 ^ ((year as u64) << 20) ^ 0x0CA5E;
    let found = findable(w, j, year);
    w.programs[j].era.rogue = None;
    let paid: Vec<(u32, f64, Option<usize>, Option<usize>)> = found
        .iter()
        .map(|&a| {
            let x = &w.infractions.acts[a as usize];
            let player = match x.other {
                Some(Party::Player(id)) => id,
                _ => u32::MAX,
            };
            (player, x.dollars, x.head, x.staff)
        })
        .collect();
    let money: f64 = paid.iter().map(|p| p.1).sum();
    let scholarships = clamp((money / 15_000.0).round(), 3.0, 30.0) as u32;
    let ban: u32 = if money >= 300_000.0 {
        2
    } else if money >= 100_000.0 {
        1
    } else {
        0
    };
    let biggest = paid.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
    let head = key_uniform(seed, j as u64) < 0.25;
    let named = biggest.and_then(|b| if head { b.2 } else { b.3.or(b.2) });
    let years = clamp(1.0 + (money / 100_000.0).round(), 1.0, 8.0) as u32;
    {
        let era = &mut w.programs[j].era;
        era.cut = scholarships.div_ceil(3);
        era.cut_until = year + 3;
        era.ban_until = era.ban_until.max(year + ban as i32);
    }
    let mut show_cause = None;
    if let Some(c) = named {
        let was_head = biggest.is_some_and(|b| b.2 == Some(c));
        w.coaches[c].show_cause = Some(year + years as i32);
        show_cause = Some((c, years, was_head));
        if matches!(w.coaches[c].job, Some(job) if matches!(job.employer, Employer::College(_)))
            && !super::front_office::market::spared(w, c, "left under an NCAA show-cause order")
        {
            super::staff::leave(w, c, "left under an NCAA show-cause order");
        }
    }
    for pay in &paid {
        if let Some(p) = w.people.iter_mut().find(|p| p.player.id == pay.0) {
            p.note(format!(
                "NCAA investigators found that a booster paid his family about ${:.0}K during his recruitment.",
                pay.1 / 1e3
            ));
        }
    }
    let mut penalties =
        vec![Penalty::Scholarships { total: scholarships, a_season: scholarships.div_ceil(3), until: year + 3 }];
    if ban > 0 {
        penalties.push(Penalty::Postseason { years: ban, until: year + ban as i32 });
    }
    if let Some((coach, years, head)) = show_cause {
        penalties.push(Penalty::ShowCause { coach, years, until: year + years as i32, head });
    }
    penalties.push(Penalty::Disassociation);
    let mut case =
        infractions::Case::new(w, Forum::Rules(Body::Ncaa), Org::Program(j), lead.channel).ruled(w, penalties);
    case.how = infractions::knowers::told(w, lead);
    let how = case.how.clone();
    infractions::open(w, case, &found);
    if w.recording {
        let name = w.programs[j].name(w.options.names).to_string();
        let ban_text = match ban {
            0 => String::new(),
            1 => ", a one-year postseason ban".to_string(),
            n => format!(", {}-year postseason ban", crate::text::with_article(&n.to_string())),
        };
        let coach_text = show_cause.map_or(String::new(), |(c, y, _)| {
            format!(
                " and {}-year show-cause order for {}",
                crate::text::with_article(&y.to_string()),
                w.coaches[c].name
            )
        });
        let line = format!(
            "NCAA penalties for a booster's payments to recruits: {scholarships} scholarships over three seasons{ban_text}{coach_text}."
        );
        w.programs[j].story.push((year, line));
        let text = format!(
            "The NCAA penalizes {name} for a booster's payments to {} {} (about ${:.0}K): {scholarships} scholarships over three seasons{ban_text}{coach_text}. It came out when {how}.",
            paid.len(),
            crate::world::folk::noun(paid.len(), "recruit"),
            money / 1e3
        );
        w.news.push(
            NewsItem {
                date: None,
                at: None,
                year,
                kind: NewsKind::NcaaPenalty,
                channel: Channel::News,
                program: Some(j),
                text,
                refs: Vec::new(),
            }
            .link(crate::calendar::Link::Program(j as u32), &name),
        );
    }
}
