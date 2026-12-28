//! College football's rules by era, and the NCAA (dynasty items 11.4-11.8,
//! Raichel 2026-10-15). Scholarship and signing limits follow each era, NIL
//! money starts in July 2021 and has a ceiling, revenue sharing starts in
//! 2025, and before NIL a few programs have a rogue booster who pays recruits
//! under the table, at a real risk of NCAA penalties. Sources and the
//! proposed numbers are in `docs/world-model.md` ("Era limits, NIL and
//! prestige").

use super::coach::Group;
use super::data::Division;
use super::infractions::{self, Org, Party};
use super::program::Program;
use super::season::key_uniform;
use super::{Stage, World};
use crate::calendar::Date;
use crate::calendar::infractions::RuleId;
use crate::positions::Position;
use crate::same::Same;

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

/// The service academies (Army, Navy, Air Force): the academy pays every
/// cadet's and midshipman's way, football or not, for his years of service
/// after, so none of them gives an athletic scholarship (`Aid::Academy`).
/// Their players are federal service members: the government ethics rules
/// bar them from NIL money, and the academies stayed out of the House
/// settlement (no revenue sharing; Yahoo Sports, "We are a unicorn", 2025).
/// With no athletic aid none of their players is a counter, so no
/// scholarship or roster limit binds them (`roster_limits`).
pub fn service_academy(prog: &Program) -> bool {
    super::program::SERVICE_ACADEMIES.contains(&prog.real_name.as_str())
}

/// Years of active duty a service academy graduate owes once commissioned:
/// five at all three (Army five active and three in the reserve, Navy and
/// Air Force five active; a pilot owes ten from his wings). A cadet takes
/// the obligation on at the start of his third year, so one who leaves
/// before it owes nothing.
pub const SERVICE_YEARS: u8 = 5;

/// Whether a cadet or midshipman at a service academy has taken on his
/// service obligation in the football year `season`: from the first day
/// of his third year (Army's affirmation at the start of Cow year, Navy's
/// and Air Force's at the start of the second-class year), leaving costs
/// him active enlisted service or paying back his schooling, so he stays.
/// Before it, after plebe year or his second, he may resign and owe
/// nothing (`season::academy_leave`), and he may enter the transfer
/// portal like anyone. Every portal entry path and every staff's read of
/// who leaves read it here.
pub fn service_owed(prog: &Program, p: &super::Person, season: i32) -> bool {
    service_academy(prog) && season - p.class_of >= FREE_YEARS
}

/// The years at an academy before the obligation: the first and second.
pub const FREE_YEARS: i32 = 2;

/// How much more or less likely than the typical cadet a cadet is to
/// resign in his first two years (`season::academy_leave`), by his call to
/// serve (`recruiting::service_call`): plebe summer, the plebe year's
/// regimen and the academic load send home most of those not drawn to the
/// life. The weight is 1 at the typical cadet's call, `CADET_CALL`: only
/// boys who apply become cadets (`recruiting::academy_applicant`), whose
/// call averages 0.43, and more among those who pick an academy over their
/// other offers (`recruiting::service_cost`).
pub fn leave_weight(p: &super::Person) -> f64 {
    let at = |call: f64| crate::rng::clamp(1.6 - 2.0 * call, 0.2, 1.6);
    at(super::recruiting::service_call(p)) / at(CADET_CALL)
}

/// The typical cadet's call to serve ([`leave_weight`]): on a seed 701
/// world the cadets' weight averaged 0.73 against a call of 0.45, so the
/// typical cadet sits at 0.54. Proposed, not confirmed.
pub const CADET_CALL: f64 = 0.54;

/// How much of a scholarship player's lean toward the portal a cadet in his
/// first two years carries (`college::lean_checkpoint`): leaving for
/// playing time or a new coach costs him his appointment, the commission
/// and a free schooling, so few go for football alone, and most who leave
/// an academy resign for the life itself (`season::academy_leave`, whose
/// total the portal's share comes out of). Real: the academies are the
/// three least active FBS programs in the portal (Navy's 2024 cycle had
/// four departures with new schools; Air Force's January 2026 window
/// "minimal impact"), while about 28% of a class leaves after plebe year.
/// Sized so the portal carries about a third of their leaving in the open
/// portal era. Proposed, not confirmed.
pub const ACADEMY_LEAN: f64 = 0.15;

/// How much of the road to the pros an academy graduate good enough to
/// play keeps, 0-1, for a recruit who would arrive in `season`. He decides
/// on the rule he knows that winter: the draft's own rule (`service_wait`)
/// for the draft whose rule stood on his signing day (`known_draft`). Each
/// active year he would serve first costs him a share of the road
/// ([`DOOR_KEEP`]), and where the defense acts open places to the Selected
/// Reserve he counts on one by how many there are ([`RESERVE_DOUBT`]). A
/// man who goes straight on still owes his service when his career ends,
/// so even an open door keeps only [`DOOR_OPEN`]. Sizes proposed, not
/// confirmed.
pub fn pro_door(season: i32) -> f64 {
    let draft = known_draft(season);
    let door = |years: u8| DOOR_OPEN * DOOR_KEEP.same_powi(i32::from(years));
    let shut = door(service_wait(draft, usize::MAX));
    match reserve_places(draft) {
        Some(n) => {
            let place = f64::from(n) / (f64::from(n) + RESERVE_DOUBT);
            place * door(service_wait(draft, 0)) + (1.0 - place) * shut
        }
        None => shut,
    }
}

/// The draft whose rule stood on the signing day of the class arriving in
/// `season`: that spring's own, since each change but two was written
/// before its class signed (the November 2019 memorandum, the FY2023,
/// FY2025 and FY2026 defense acts each in December). The May 2016 policy
/// came after the class of 2016 signed, and its April 2017 rescission
/// after the class of 2017 did, so each of those classes knew the year
/// before's rule.
pub fn known_draft(season: i32) -> i32 {
    match season {
        2016 | 2017 => season - 1,
        _ => season,
    }
}

/// The share of the road to the pros a graduate who goes straight on
/// keeps ([`pro_door`]): his service waits, but is still owed when his
/// career ends.
const DOOR_OPEN: f64 = 0.85;
/// The share of the road each year of active duty served first leaves
/// him: two years leave about 0.35 of it, five years under a tenth.
const DOOR_KEEP: f64 = 0.64;
/// How far a recruit trusts a reserve place to come to him: with `n`
/// places an academy a year he counts on one at n / (n + this), since
/// each is "up to" and his service's Secretary approves it man by man
/// (three places about 0.7, five about 0.8).
const RESERVE_DOUBT: f64 = 1.3;

/// Years of active duty an academy graduate who goes to the pros serves
/// first, by the rule of his draft year, when no straight place to the
/// reserve is open to him (`reserve_places`). Through the 2004 draft he
/// owed his full five years. The 2005 Alternative Service Option let him
/// go to the reserve after two, and two years stayed the rule after the
/// 2008 reversal. The May 2016 policy let the class of 2016 go straight
/// (Keenan Reynolds), until the April 2017 rescission put the two years
/// back. The November 2019 memorandum's deferral sent the classes of 2020
/// to 2022 straight on, until the FY2023 defense act (December 2022) put
/// the two years back for the class of 2023. Sizes proposed, not
/// confirmed.
pub fn active_first(draft_year: i32) -> u8 {
    match draft_year {
        y if y <= 2004 => SERVICE_YEARS,
        2016 | 2020..=2022 => 0,
        _ => 2,
    }
}

/// How many of an academy's graduates a year may go straight to the
/// Selected Reserve to play pro sports, or None where no such route is
/// written: the FY2025 defense act (December 2024, section 557) let the
/// Secretary send up to three a year from each academy, and the FY2026 act
/// (December 2025) up to five, with the full service owed when the sports
/// career ends (CRS IN12718, July 2026). The cap counts every sport; the
/// world plays only football, so football has all of it. The House's FY2027
/// bill would lift the cap; until it is law the five stand.
pub fn reserve_places(draft_year: i32) -> Option<u8> {
    match draft_year {
        2025 => Some(3),
        y if y >= 2026 => Some(5),
        _ => None,
    }
}

/// Years an academy graduate signing a pro contract in `draft_year` serves
/// before he plays, once `taken` men from his academy have already signed
/// this year: none while a reserve place is open, else the year's rule.
pub fn service_wait(draft_year: i32, taken: usize) -> u8 {
    match reserve_places(draft_year) {
        Some(n) if taken < n as usize => 0,
        _ => active_first(draft_year),
    }
}

/// The service academy a draft prospect played at, if he is a graduate of
/// one (`service_academy`).
pub fn academy_of(w: &World, i: usize) -> Option<usize> {
    w.people[i].college.filter(|&c| service_academy(&w.programs[c]))
}

/// Years an academy graduate serves before he plays if he signs now, with
/// `signed` this year's pro signings so far (each a man's index): the
/// reserve places go to his academy's men in the order they sign
/// (`service_wait`). 0 for everyone else.
pub fn service_years(w: &World, signed: impl Iterator<Item = usize>, i: usize, draft_year: i32) -> u8 {
    let Some(c) = academy_of(w, i) else { return 0 };
    let taken = signed.filter(|&j| j != i && academy_of(w, j) == Some(c)).count();
    service_wait(draft_year, taken)
}

/// Whether a program takes a player who has played college football
/// somewhere else: a four-year transfer or a junior college mover. Every
/// school does but the service academies (`service_academy`). An academy
/// gives no transfer credit, so a man who comes in starts over as a
/// first-year (a plebe at Army and Navy, a doolie at Air Force) through
/// the summer's basic training, with the service years after; the three
/// take none in football and fill their rosters from high school and
/// their own prep schools (ESPN, "Army, Navy and the changing college
/// landscape", 2022; Denver Gazette on Air Force's portal, January 2026).
/// Their own players can still leave: a cadet who goes before his third
/// year owes no service.
pub fn takes_transfers(prog: &Program) -> bool {
    !service_academy(prog)
}

/// Whether a program's players may take NIL money in a year's offseason:
/// from July 2021 everywhere but the service academies (`service_academy`).
pub fn nil_open(prog: &Program, year: i32) -> bool {
    nil_era(year) && !service_academy(prog)
}

// --- Roster and signing limits (11.4) ------------------------------------------------

/// FCS programs that stayed out of the House settlement (SI, July 15, 2025;
/// Saint Francis is not in the world). They keep the old scholarship rules,
/// as the service academies do (`opted_out`).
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
///   105-man roster, every player may be on scholarship, no yearly cap. The
///   service academies give no athletic aid, so neither limit binds them
///   (`roster_limits`, `ACADEMY_SQUAD`).
/// - FCS: 63 equivalencies over at most 85 players on aid, 30 initial
///   counters a year (Bylaw 15.5.6.2; 63 since 1994, 70 before). From 2025
///   the programs that opted in follow the FBS rule; the rest keep the old one.
/// - D2: 36 equivalencies and no cap on players on aid, so rosters keep the
///   world's earlier 110 (proposed, not confirmed).
/// - JUCO: the NJCAA's 85 scholarships.
pub fn scholarship_rules(d: Division, season: i32, opted_out: bool) -> (usize, Option<usize>) {
    match d {
        Division::FBS if season >= HOUSE_START && !opted_out => (105, None),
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
    let cut = prog.era.cut_in(season) as usize;
    // A service academy gives no athletic aid (`Aid::Academy`), so none of
    // its players is a counter: the NCAA's 85 and its 25 a year never bound
    // it, and the House limit doesn't either (it stayed out). Its squad is
    // what it carries ([`ACADEMY_SQUAD`]), and the holes at each position
    // decide the class, as below where no cap is set. Before 2026-12-20 the
    // academies kept the 85 and the 25, so a class stopped near 40 with its
    // walk-ons (real 66-68 freshmen a year at Army and Navy).
    if service_academy(prog) {
        let squad = opening(prog, season, ACADEMY_SQUAD).saturating_sub(cut);
        return (squad, squad);
    }
    let (limit, yearly) = scholarship_rules(prog.division, season, opted_out(prog));
    // Where the NCAA sets no yearly cap (the House limit from 2025, Division
    // II, the NAIA, Division III, junior colleges) nothing caps a class: the
    // roster limit is the only bound, and the holes at each position decide
    // the class (realism audit item 13, Cain 2026-11-15). Before, a staff
    // stopped at about 1.4 normal classes (FBS 39, FCS 33, D2 and the NAIA
    // 42, D3 45, junior colleges 56), a stand-in from the world's first build.
    let yearly = yearly.unwrap_or(limit);
    let limit = if whole_roster_limit(prog, season) { limit } else { opening(prog, season, limit) };
    (limit.saturating_sub(cut), yearly.min(limit).saturating_sub(cut))
}

/// The part of its limit and of its squad a program may fill in a season:
/// all of it, but in a new world's first falls. Its colleges open with empty
/// rosters, though their schools have played for years, and fill them the
/// way a roster is made, a class at a time: a quarter in the first fall, all
/// of it in the fourth (a junior college in the second). Until 2026-12-27
/// two classes, their transfers and the walk-ons who earned a scholarship
/// filled them and left together, so every fourth class after them found few
/// places in the whole country: a power program had 1 for the class of the
/// fourth fall and 8 for the eighth's, and four-stars signed with junior
/// colleges.
pub(crate) fn opening_share(prog: &Program, season: i32) -> f64 {
    let classes = if prog.division == Division::JUCO { 2 } else { 4 };
    let on_campus = season - prog.opens;
    if prog.opens == 0 || on_campus >= classes { 1.0 } else { on_campus.max(1) as f64 / classes as f64 }
}

fn opening(prog: &Program, season: i32, limit: usize) -> usize {
    (limit as f64 * opening_share(prog, season)).ceil() as usize
}

/// The squad a service academy carries, every class in (`roster_limits`):
/// Army 190 and Navy 194 on ESPN's 2026 rosters, with 68 and 66 freshmen,
/// 48 and 49 sophomores, 39 juniors each and 35 and 40 seniors (Air Force
/// lists 130 with only 12 freshmen, its first-year cadets apart). Proposed,
/// not confirmed.
pub const ACADEMY_SQUAD: usize = 190;

/// Whether a program's limit counts its whole roster, walk-ons included:
/// the House settlement's roster limit. Before it (and at the FCS programs
/// that stayed out, D2 and junior colleges) the limit counts players on
/// aid, and walk-ons sit outside it.
pub fn whole_roster_limit(prog: &Program, season: i32) -> bool {
    season >= HOUSE_START && matches!(prog.division, Division::FBS | Division::FCS) && !opted_out(prog)
}

/// A Division I program that stayed out of the House settlement: the FCS
/// programs that didn't opt in (`FCS_OPTED_OUT`) and the service academies
/// (`service_academy`), which can't pay their players. They share no
/// revenue; the FCS programs keep the old scholarship and roster rules, and
/// the academies, with no counters, carry their own squad (`roster_limits`).
pub fn opted_out(prog: &Program) -> bool {
    match prog.division {
        Division::FBS => service_academy(prog),
        Division::FCS => FCS_OPTED_OUT.contains(&prog.real_name.as_str()),
        _ => false,
    }
}

/// What a program's football players get to pay for school beyond what any
/// student gets, where a conference's own rule sets it (minor bug 297).
/// Division III is its own rule (no athletic aid) and is left out here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aid {
    /// Athletic scholarships, the NCAA's limits.
    Athletic,
    /// A service academy (`service_academy`): the academy pays every
    /// cadet's way, tuition, room, board and a monthly pay, for his years of
    /// service after. Nobody is on an athletic scholarship and nobody's
    /// family pays.
    Academy,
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
    if service_academy(prog) {
        return Aid::Academy;
    }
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
/// it for athletic reasons, and from August 1, 2024 the NCAA's core
/// guarantees do at every Division I school. Everywhere else it still ends
/// with the school year (until the college sports law, `sports_act::
/// aid_rule`), and Division III gives no athletic aid at all. A service
/// academy's cadet keeps his paid way off the team as on it: it never came
/// from football (`Aid::Academy`).
pub fn aid_kept(prog: &Program, season: i32) -> bool {
    aid(prog, season) == Aid::Academy || aid_rule(prog, season).is_some()
}

/// The NCAA rule that keeps his athletic aid, by its name (`aid_kept`).
pub fn aid_rule(prog: &Program, season: i32) -> Option<&'static str> {
    if season >= 2015 && prog.division == Division::FBS && prog.power_conference(season) {
        return Some("the power conferences' 2015 rule");
    }
    let one = matches!(prog.division, Division::FBS | Division::FCS);
    (season >= 2024 && one && no_aid_words(prog, season).is_none()).then_some("the NCAA's 2024 rule for Division I")
}

/// What a program's offer to a recruit is, by its name: a scholarship where
/// it gives them, a roster place where it gives none (Division III, the Ivy
/// League, the service academies: `no_aid_words`).
pub fn offer_word(prog: &Program, season: i32) -> &'static str {
    if no_aid_words(prog, season).is_none() { "scholarship" } else { "roster place" }
}

/// Why a program gives no athletic scholarships in a season, in the staff's
/// words for the screens, or None where it gives them (`aid`; Division III
/// gives none at all).
pub fn no_aid_words(prog: &Program, season: i32) -> Option<String> {
    if prog.division == Division::D3 {
        return Some("Division III gives no athletic aid".into());
    }
    match aid(prog, season) {
        Aid::Athletic => None,
        Aid::Academy => Some(format!(
            "{} gives no athletic scholarships: the academy pays every {}'s way, football or not, for {} years of service after",
            prog.real_name,
            if prog.real_name == "Navy" { "midshipman" } else { "cadet" },
            SERVICE_YEARS
        )),
        Aid::NeedBased => Some(format!("{} gives no athletic scholarships, only need-based aid", prog.real_name)),
        Aid::None => Some(format!("{} gives no athletic scholarships: the family pays", prog.real_name)),
    }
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
/// cap grows by the settlement's rule, `revenue_cap` (proposed sizes,
/// fitted on seed 41).
pub fn nil_market(year: i32) -> f64 {
    match year {
        y if y < NIL_START => 0.0,
        2021 => 0.39,
        2022 => 0.67,
        2023 => 0.84,
        ..=2026 => 1.0,
        y => MARKET_GROWTH.same_powi(y - 2026),
    }
}

/// The third-party pot's yearly growth after 2026 (item 2).
pub const MARKET_GROWTH: f64 = 1.05;

/// The share of a school's revenue share that goes to football: about 75%
/// at the Power 4 (the Texas model, $15.37M of $20.5M).
pub const FOOTBALL_SHARE: f64 = 0.75;

/// The House settlement's cap on what a school shares with its athletes,
/// one figure a money year for every school (the settlement's own rule,
/// Knight Commission brief of 12 February 2025 and the NCAA's overview of
/// April 2025): 22% of the average "Pool Revenue" of the defendant
/// conferences' schools (media rights, tickets, sponsorships, licensing,
/// conference and NCAA money; never donations, student fees or the
/// university's support), worked out again every three years, with the
/// second and third year of each cycle 4% over the year before. The first
/// cycle's figures are the real ones: $20.5M for 2025-26 and the College
/// Sports Commission's $21.58M for 2026-27 (AP and ESPN, January 2026;
/// some outlets wrote $21.3M, the bare 4%), then 4% for 2027-28. From
/// 2028-29 each reset season reads the world's own books
/// (`finance::college::cap_resets`) and is kept on `ChangeState`, so a
/// ruling on the cap (`Change::RevenueCap`) and every reset reach the money
/// through this one door. The settlement runs ten years, to 2034-35; the
/// game keeps the same cycle after it (proposed, not confirmed: no report
/// says what follows).
pub fn revenue_cap(rules: &crate::calendar::ChangeState, season: i32) -> Option<f64> {
    rules.revenue_cap(season)
}

/// The first cycle's real caps (2025-26 and 2026-27).
pub const CAP_FIRST: f64 = 20.5e6;
pub const CAP_SECOND: f64 = 21.58e6;
/// The settlement's rise in the second and third year of each cycle.
pub const CAP_ESCALATOR: f64 = 1.04;
/// Years between the settlement's resets of the cap.
pub const CAP_CYCLE: i32 = 3;
/// A reset reads the books this many money years before its season: the
/// 2025-26 cap was set in spring 2025 on the 2023-24 reports, the last
/// ones filed (`CAP_BASE_BOOKS`).
pub const CAP_LAG: i32 = 2;
/// The money year whose books the first cap read (2023-24).
pub const CAP_BASE_BOOKS: i32 = HOUSE_START - CAP_LAG;

/// Whether the settlement works the cap out again for `season`: 2028-29,
/// 2031-32, 2034-35 and every third year after.
pub fn cap_reset(season: i32) -> bool {
    season > HOUSE_START && (season - HOUSE_START) % CAP_CYCLE == 0
}

/// The cap by the settlement's formula alone, before any ruling: a reset
/// season reads its stored figure (`resets`, the world's books), a season
/// whose reset could not be read (no books) and every other season is 4%
/// over the year before.
pub(crate) fn formula_cap(resets: &[(i32, f64)], season: i32) -> Option<f64> {
    if season < HOUSE_START {
        return None;
    }
    let mut cap = CAP_FIRST;
    for s in HOUSE_START + 1..=season {
        cap = match resets.iter().find(|r| r.0 == s) {
            Some(&(_, v)) if cap_reset(s) => v,
            _ if s == HOUSE_START + 1 => CAP_SECOND,
            _ => cap * CAP_ESCALATOR,
        };
    }
    Some(cap)
}

/// Whether a school shares revenue with its athletes that year: every FBS
/// school from 2025 but the service academies, which stayed out
/// (`opted_out`), and from 2026 the FCS programs that opted into the House
/// settlement (item 4); below FCS none.
pub fn shares_revenue(prog: &Program, year: i32) -> bool {
    year >= HOUSE_START
        && match prog.division {
            Division::FBS => !opted_out(prog),
            Division::FCS => year > HOUSE_START && !opted_out(prog),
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
pub fn revenue_share(prog: &Program, year: i32, earned: f64, rules: &crate::calendar::ChangeState) -> f64 {
    let Some(cap) = revenue_cap(rules, year) else { return 0.0 };
    if !shares_revenue(prog, year) {
        return 0.0;
    }
    // The sizes below are 2025's dollars. They grow with college money, as
    // the cap does: held flat, a Group of 5 school's share stood still while
    // its budget grew by a third in eight years.
    let index = super::finance::data::college_index;
    let grown = index(year) / index(HOUSE_START);
    match prog.division {
        Division::FBS if prog.power_four() => FOOTBALL_SHARE * cap,
        Division::FBS if year == HOUSE_START => FOOTBALL_SHARE * 10.0e6 / 3.0,
        Division::FBS => (G5_SHARE * (earned / G5_AT).same_powi(3)).clamp(G5_LOW, G5_HIGH) * grown,
        _ => (FCS_SHARE * earned).clamp(0.1e6, 1.0e6) * grown,
    }
}

/// What a school pays all its athletes in revenue share in money year
/// `year`, its books' line: football's part (`revenue_share`) over
/// football's share of the whole (`FOOTBALL_SHARE`). One figure for both,
/// so the books pay what the players are paid: the pot set for the year
/// where it is this year's (`w_year`, the world's), without the college
/// sports law's retention fund, which the books add for every sport
/// (`sports_act::department_fund`); else the year's rule on what the
/// department earns. What NIL Go moved in during the year comes on top as
/// it moves (`nil_bid::moved_in`).
pub fn department_share(
    prog: &Program,
    year: i32,
    w_year: i32,
    earned: f64,
    rules: &crate::calendar::ChangeState,
) -> f64 {
    if !shares_revenue(prog, year) {
        return 0.0;
    }
    let c = &prog.collective;
    let set = if year == w_year { (c.school - c.retention).max(0.0) } else { 0.0 };
    (if set > 0.0 { set } else { revenue_share(prog, year, earned, rules) }) / FOOTBALL_SHARE
}

/// A Group of 5 school's football revenue share at $29M earned, about the
/// middle one's (item 3; $35M before its books' income came down to real),
/// and how it moves with the money.
const G5_SHARE: f64 = 1.0e6;
const G5_AT: f64 = 29.0e6;
const G5_LOW: f64 = 0.3e6;
const G5_HIGH: f64 = 3.0e6;
/// An opted-in FCS program's share of what it earns (item 4).
const FCS_SHARE: f64 = 0.044;

/// What denied third-party money could still move into football's
/// revenue share this money year (item 11): the room under the cap. A
/// Power 4 school already shares the whole cap (football's 75% and the
/// other sports' 25%), so it has none; a Group of 5 or opted-in FCS school
/// sharing far less has the rest of the cap, less what moved already. A
/// winter's deal pays from next July, when a Power 4 school shares that
/// year's whole cap too: read against this year's share, the cap's yearly
/// growth looked like room.
pub fn share_room(prog: &Program, year: i32, rules: &crate::calendar::ChangeState) -> f64 {
    let Some(cap) = revenue_cap(rules, year) else { return 0.0 };
    if !shares_revenue(prog, year) || prog.division == Division::FBS && prog.power_four() {
        return 0.0;
    }
    (cap - prog.collective.school / FOOTBALL_SHARE - prog.collective.moved).max(0.0)
}

/// NIL money a program can pay its players in a year's offseason (the
/// portal and signing day): its third-party pot (the boosters and, from
/// 2026, the school's marketing partners, `program::nil_lift`) at the
/// market as it stood that year, plus revenue sharing. None before July
/// 2021.
pub fn nil_budget(prog: &Program, year: i32, earned: f64, rules: &crate::calendar::ChangeState) -> f64 {
    if !nil_open(prog, year) {
        return 0.0;
    }
    nil_market(year) * super::program::third_party(prog, year) + revenue_share(prog, year, earned, rules)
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

/// The donors' part of a program's NIL money: what its collective has to
/// spend, without the school's revenue share. The money year's budget holds
/// both from the February it is set, so this takes the share out before its
/// first 1 July too.
pub fn donor_pot(prog: &Program, d: Date) -> f64 {
    (prog.collective.budget - school_pot(prog, d).max(prog.collective.school)).max(0.0)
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
    // Such a file is from before any ruling or reset (B18, 2026), so the
    // settlement's own cap is the world's.
    let s = if prog.collective.school > 0.0 {
        prog.collective.school
    } else if prog.power_four() {
        revenue_share(prog, d.year(), 0.0, &crate::calendar::ChangeState::default())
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
    /// Penalties for a low Academic Progress Rate, a season each (`apr`).
    #[serde(default)]
    pub apr: Vec<super::apr::Ruling>,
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
        let case = if season <= self.cut_until { self.cut } else { 0 };
        case + self.progress(season).map_or(0, |r| r.cut)
    }

    /// Whether a season's postseason is off limits.
    pub fn banned(&self, season: i32) -> bool {
        season <= self.ban_until || self.progress(season).is_some_and(|r| r.ban)
    }

    /// The penalty for a low Academic Progress Rate in a season.
    pub fn progress(&self, season: i32) -> Option<&super::apr::Ruling> {
        self.apr.iter().find(|r| r.season == season)
    }

    /// The practice penalty in a season: 0 none, 1 less time in season, 2
    /// out of season too and no spring practice.
    pub fn practice_cut(&self, season: i32) -> u8 {
        self.progress(season).map_or(0, |r| r.level)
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
            cands.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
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
            covers: None,
            go_between: false,
        },
    )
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

/// The NCAA each offseason, before the coaching carousel. Since lane IF5
/// every case runs at the college desks day by day
/// (`infractions::case`): here a coach under a show-cause order still in a
/// college job leaves, so the carousel fills his seat. Then the donors who
/// pay come and go by their own makeup, the pressure on their program and
/// what the era allows (`infractions::acts::payers`), those whose payments
/// went into a case this year cut off; then the year's other acts
/// (`infractions::acts::year`).
pub(crate) fn enforcement(w: &mut World) {
    infractions::case::sweep(w);
    let today = w.today;
    let mut found_now = vec![false; w.programs.len()];
    for c in &w.infractions.cases {
        if let Org::Program(j) = c.at
            && c.opened.is_some_and(|d| d.days_to(today) <= 365)
            && c.acts.iter().any(|&a| {
                let x = &w.infractions.acts[a as usize];
                x.rule == RuleId::RecruitInducement && matches!(x.by, Party::Booster(_) | Party::Donor(_))
            })
            && j < found_now.len()
        {
            found_now[j] = true;
        }
    }
    infractions::acts::payers(w, &found_now);
    infractions::acts::year(w);
}
