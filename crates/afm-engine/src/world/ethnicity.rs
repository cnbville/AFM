//! Ethnicity (trial 1 note 2). It never changes a rating, development or any
//! hidden trait. It shapes names (note 3) and, for coaches, the hiring bias in
//! the AI's decisions, which the player sees through the news and a yearly
//! diversity report.
//!
//! Players get an ethnicity that matches who really plays at each level: the
//! state's child population, who goes to school in his own town (`town_mix`), how often each group plays high school football,
//! and the real shares in FBS (NCAA 2023: 48.9% Black). Because those shares
//! differ by level, the draw leans on how far the player will go; his ratings
//! never depend on it. It also reads every spot he may end up at, by how he rates
//! at each when he is made (A20, A25): real rosters stack groups by position
//! (FBS running backs 74% Black, kickers 84% white), and his ratings are
//! built first.
//!
//! Asian Americans are three groups (faces item F4, so a face matches its
//! name): East Asian (Chinese, Korean, Japanese), Southeast Asian
//! (Vietnamese, Filipino, Hmong, Cambodian, Mien) and South Asian. Polynesian
//! is its own group. The split rides on the same draw as before: the old
//! Asian share is cut into three pieces at the end of the list, so one
//! uniform number still picks every other group exactly as it did, and every
//! seed's White, Black, Hispanic and Polynesian players stay who they were.

use super::geo;
use crate::positions::{POSITION_COUNT, Position};
use crate::rng::Rng;
use crate::same::Same;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Ethnicity {
    White,
    Black,
    Hispanic,
    /// Samoan, Tongan, Hawaiian and other Pacific Islanders.
    Polynesian,
    /// Chinese, Korean and Japanese families. A world written before the
    /// split stored "Asian", which loads here and is split again by surname
    /// in `World::faces_after_load`.
    #[serde(alias = "Asian")]
    EastAsian,
    /// Vietnamese, Filipino, Hmong, Cambodian and Mien families.
    SoutheastAsian,
    /// Indian, Pakistani, Bangladeshi, Nepali and Sri Lankan families.
    SouthAsian,
}

pub const ETHNICITY_COUNT: usize = 7;

/// The three Asian groups' shares of Asian Americans (Census 2023, from the
/// faces research `asian-faces.md`): East 38.5%, Southeast 35.1%, South 26.4%.
pub const ASIAN_SPLIT: [f64; 3] = [0.385, 0.351, 0.264];

impl Ethnicity {
    pub const ALL: [Ethnicity; ETHNICITY_COUNT] = [
        Ethnicity::White,
        Ethnicity::Black,
        Ethnicity::Hispanic,
        Ethnicity::Polynesian,
        Ethnicity::EastAsian,
        Ethnicity::SoutheastAsian,
        Ethnicity::SouthAsian,
    ];
    pub const ASIAN: [Ethnicity; 3] = [Ethnicity::EastAsian, Ethnicity::SoutheastAsian, Ethnicity::SouthAsian];

    pub fn name(self) -> &'static str {
        match self {
            Ethnicity::White => "white",
            Ethnicity::Black => "Black",
            Ethnicity::Hispanic => "Hispanic",
            Ethnicity::Polynesian => "Polynesian",
            Ethnicity::EastAsian => "East Asian",
            Ethnicity::SoutheastAsian => "Southeast Asian",
            Ethnicity::SouthAsian => "South Asian",
        }
    }

    /// The key the screens and the face renderer use.
    pub fn key(self) -> &'static str {
        match self {
            Ethnicity::White => "white",
            Ethnicity::Black => "black",
            Ethnicity::Hispanic => "hispanic",
            Ethnicity::Polynesian => "polynesian",
            Ethnicity::EastAsian => "east_asian",
            Ethnicity::SoutheastAsian => "southeast_asian",
            Ethnicity::SouthAsian => "south_asian",
        }
    }

    pub fn from_key(k: &str) -> Option<Ethnicity> {
        Some(match k {
            "white" => Ethnicity::White,
            "black" => Ethnicity::Black,
            "hispanic" => Ethnicity::Hispanic,
            "polynesian" => Ethnicity::Polynesian,
            // The setup page's single Asian choice before the split.
            "east_asian" | "asian" => Ethnicity::EastAsian,
            "southeast_asian" => Ethnicity::SoutheastAsian,
            "south_asian" => Ethnicity::SouthAsian,
            _ => return None,
        })
    }

    pub fn is_asian(self) -> bool {
        matches!(self, Ethnicity::EastAsian | Ethnicity::SoutheastAsian | Ethnicity::SouthAsian)
    }
}

/// Each Asian group's share of a state's Asian children (East, Southeast,
/// South). Where a state's mix is far from the nation's: Japanese and
/// Filipino Hawaii, Filipino Nevada and Alaska, Hmong Minnesota and
/// Wisconsin, Vietnamese and Indian Texas, Indian New Jersey (Census ACS
/// shares as Claude knows them, rounded; proposed, not confirmed).
fn asian_split(code: &str) -> [f64; 3] {
    match code {
        "HI" => [0.42, 0.55, 0.03],
        "AK" => [0.30, 0.65, 0.05],
        "NV" => [0.30, 0.58, 0.12],
        "CA" => [0.37, 0.42, 0.21],
        "WA" | "OR" => [0.40, 0.38, 0.22],
        "TX" => [0.27, 0.37, 0.36],
        "NJ" => [0.30, 0.17, 0.53],
        "NY" => [0.45, 0.10, 0.45],
        "MN" => [0.22, 0.55, 0.23],
        "WI" => [0.18, 0.62, 0.20],
        "IL" | "MD" | "GA" => [0.35, 0.25, 0.40],
        "VA" => [0.30, 0.35, 0.35],
        "PA" | "MA" | "CT" => [0.45, 0.18, 0.37],
        _ => ASIAN_SPLIT,
    }
}

/// Child population shares per state: Black, Hispanic, Asian, Pacific Islander
/// (white is the rest). Approximate, from Census child-population figures as
/// Claude knows them; no Census download was reachable (proposed, not confirmed).
const STATE_SHARES: [(&str, f64, f64, f64, f64); 51] = [
    ("AL", 0.31, 0.09, 0.015, 0.001),
    ("AK", 0.03, 0.13, 0.07, 0.025),
    ("AZ", 0.05, 0.45, 0.035, 0.003),
    ("AR", 0.18, 0.14, 0.02, 0.006),
    ("CA", 0.05, 0.52, 0.13, 0.005),
    ("CO", 0.05, 0.34, 0.035, 0.002),
    ("CT", 0.12, 0.25, 0.05, 0.001),
    ("DE", 0.27, 0.18, 0.04, 0.001),
    ("DC", 0.55, 0.17, 0.04, 0.001),
    ("FL", 0.20, 0.32, 0.03, 0.001),
    ("GA", 0.34, 0.15, 0.04, 0.001),
    ("HI", 0.02, 0.20, 0.30, 0.25),
    ("ID", 0.01, 0.19, 0.015, 0.003),
    ("IL", 0.15, 0.27, 0.05, 0.001),
    ("IN", 0.11, 0.12, 0.025, 0.001),
    ("IA", 0.05, 0.12, 0.025, 0.002),
    ("KS", 0.07, 0.19, 0.03, 0.001),
    ("KY", 0.09, 0.08, 0.015, 0.001),
    ("LA", 0.37, 0.09, 0.02, 0.001),
    ("ME", 0.02, 0.03, 0.015, 0.001),
    ("MD", 0.31, 0.17, 0.06, 0.001),
    ("MA", 0.08, 0.20, 0.07, 0.001),
    ("MI", 0.17, 0.10, 0.035, 0.001),
    ("MN", 0.10, 0.11, 0.07, 0.001),
    ("MS", 0.43, 0.05, 0.01, 0.001),
    ("MO", 0.14, 0.07, 0.02, 0.003),
    ("MT", 0.01, 0.07, 0.01, 0.001),
    ("NE", 0.06, 0.20, 0.03, 0.001),
    ("NV", 0.10, 0.41, 0.08, 0.010),
    ("NH", 0.02, 0.08, 0.03, 0.001),
    ("NJ", 0.14, 0.28, 0.10, 0.001),
    ("NM", 0.02, 0.61, 0.015, 0.001),
    ("NY", 0.16, 0.26, 0.09, 0.001),
    ("NC", 0.22, 0.17, 0.035, 0.001),
    ("ND", 0.04, 0.09, 0.015, 0.001),
    ("OH", 0.15, 0.08, 0.025, 0.001),
    ("OK", 0.08, 0.17, 0.025, 0.002),
    ("OR", 0.03, 0.23, 0.05, 0.008),
    ("PA", 0.12, 0.13, 0.04, 0.001),
    ("RI", 0.07, 0.27, 0.03, 0.001),
    ("SC", 0.30, 0.11, 0.02, 0.001),
    ("SD", 0.03, 0.13, 0.015, 0.001),
    ("TN", 0.19, 0.12, 0.02, 0.001),
    ("TX", 0.12, 0.50, 0.05, 0.0015),
    ("UT", 0.015, 0.19, 0.025, 0.020),
    ("VT", 0.02, 0.03, 0.02, 0.001),
    ("VA", 0.21, 0.16, 0.07, 0.001),
    ("WA", 0.05, 0.23, 0.10, 0.012),
    ("WV", 0.04, 0.02, 0.01, 0.001),
    ("WI", 0.09, 0.13, 0.04, 0.001),
    ("WY", 0.01, 0.14, 0.01, 0.001),
];

/// How often boys in each group play high school football, relative to white
/// boys (proposed, not confirmed: no national source splits participation by
/// race). Re-fit with `level_lean` (A23) so each level's mix on final rosters
/// lands on the real one: FBS 48.9% Black (NCAA 2023) and 2.7% Hispanic
/// (TIDES 2018-19), the NFL 53.5% Black (TIDES 2023).
fn participation(e: Ethnicity) -> f64 {
    match e {
        Ethnicity::White => 1.0,
        Ethnicity::Black => PART_BLACK,
        Ethnicity::Hispanic => PART_HISPANIC,
        Ethnicity::Polynesian => 2.5,
        Ethnicity::EastAsian | Ethnicity::SoutheastAsian | Ethnicity::SouthAsian => 0.3,
    }
}

/// How the group's share changes with how far a player goes (A23, see
/// `participation`; 2007-08 FBS: 0.9% Pacific Islander, which has grown
/// since). It grows with his talent draw over `LEAN_RAMP` and is full where
/// FBS players start: real rosters change a lot from high school to FBS and
/// little from FBS to the NFL (48.9% to 53.5% Black), which a lean that kept
/// growing with talent could not give.
fn level_lean(e: Ethnicity) -> f64 {
    match e {
        Ethnicity::White => 0.0,
        Ethnicity::Black => LEAN_BLACK,
        Ethnicity::Hispanic => LEAN_HISPANIC,
        Ethnicity::Polynesian => 0.95,
        Ethnicity::EastAsian | Ethnicity::SoutheastAsian | Ethnicity::SouthAsian => -0.6,
    }
}

const PART_BLACK: f64 = 1.5;
const LEAN_BLACK: f64 = 1.91;
const PART_HISPANIC: f64 = 0.65;
const LEAN_HISPANIC: f64 = -1.88;
/// The talent draws over which the lean grows from none to full (an
/// average boy's draw is 0; FBS players' median is about 1.9).
const LEAN_RAMP: (f64, f64) = (0.5, 1.4);
/// The talent draws where the position odds are `ODDS_LOW`, `ODDS_MID` and
/// `ODDS_HIGH`, moving smoothly between them (players' median draw is about
/// 1.4 at FCS, 1.9 at FBS and 2.9 in the NFL).
const ODDS_AT: [f64; 3] = [1.0, 2.0, 3.0];

/// The talent draws over which a state's Black lean grows from its value
/// at FCS talent to its value at FBS talent (`STATE_LEAN`; FCS players'
/// median draw is about 1.4, FBS players' about 2.0).
const STATE_TOP_RAMP: (f64, f64) = (1.4, 2.4);

/// Each state's own lean (minor bug 245), in log odds at full talent on top
/// of the nation's: Black at FCS talent, the Black lean's growth by FBS
/// talent, and Hispanic. Real rosters show it and one national lean can't:
/// FBS players from Mississippi are 86% Black and from Wisconsin 8%
/// (2025 rosters, race from names), against 43% and 9% of the states'
/// children, so a state's best players are not its children's mix times
/// one factor. Who plays, where, and how far a state's schools take them
/// differs by state, and the reasons (where families live and which
/// schools play strong football, private academies, other sports) are
/// outside the game, so the table carries them. In the Northeast and the
/// industrial Midwest the lean grows with the level: Pennsylvania's FBS
/// players are 40% Black and its FCS players 26%. Fitted by least squares
/// on a full-scale world's rosters (seed 64, after minor bug 246's reach
/// and talent fixes; a first fit on seed 63), every boy's draw reweighted:
/// real FBS and FCS players by home state (FBS scaled to the NCAA's 48.9%
/// Black), each position at FBS, FCS and the NFL (the position tables moved
/// at most about 0.15 in log odds a step), the levels' mixes (Division III
/// pulled toward 25%, minor bug 241), small states pulled toward their
/// Census division. Proposed, not confirmed.
///
/// Refitted 2026-12-25 on the test world (seed 7, 27,654 FBS, FCS and NFL
/// players), with the position odds and each state pulled toward its last
/// lean: which boys reach each level had moved since seed 64, and every
/// state's players had drifted toward the nation's mix. Players from Florida
/// at FBS read 63% Black (real 69), from Georgia 68 (72), from Minnesota at
/// FCS 31 (10), from Utah at FBS 26 (13) and from Iowa 20 (8); after, 64,
/// 69, 19, 16 and 10, and the states' average squared miss fell from 2.5 to
/// 0.7 of its error.
const STATE_LEAN: [(&str, f64, f64, f64); 51] = [
    ("AL", 2.53, -1.33, -0.28),
    ("AK", -0.32, 0.34, 0.22),
    ("AZ", -0.49, -0.19, 0.02),
    ("AR", 3.01, -1.25, -0.32),
    ("CA", -0.20, 0.73, 0.38),
    ("CO", -1.23, -1.53, -0.14),
    ("CT", -2.91, 0.49, 0.12),
    ("DE", 0.31, -0.29, 0.07),
    ("DC", -0.14, 0.46, 0.09),
    ("FL", 1.28, -0.20, 0.22),
    ("GA", 0.93, 0.23, 0.11),
    ("HI", -0.75, 0.56, 0.23),
    ("ID", 0.01, -0.59, -0.08),
    ("IL", -4.22, 2.82, -0.44),
    ("IN", -2.22, 3.39, -0.43),
    ("IA", -3.01, 0.10, -0.20),
    ("KS", -1.45, 0.53, -0.22),
    ("KY", 1.06, -0.96, -0.27),
    ("LA", 2.15, -0.57, -0.31),
    ("ME", -1.43, 0.94, 0.09),
    ("MD", 1.24, -0.09, 0.07),
    ("MA", -2.36, 1.12, 0.06),
    ("MI", -2.04, 3.37, -0.43),
    ("MN", -3.82, 1.40, -0.22),
    ("MS", 4.52, 0.10, -0.28),
    ("MO", -0.34, 1.00, -0.22),
    ("MT", -2.12, -0.83, -0.04),
    ("NE", -2.16, 0.39, -0.23),
    ("NV", 0.03, -0.65, -0.10),
    ("NH", -2.24, 0.68, 0.09),
    ("NJ", -2.67, 3.44, 0.38),
    ("NM", -1.70, -1.23, 0.03),
    ("NY", -2.87, 4.46, 0.12),
    ("NC", 0.79, -0.16, 0.06),
    ("ND", -2.49, 0.29, -0.22),
    ("OH", -2.70, 3.38, -0.43),
    ("OK", 1.39, -0.71, -0.31),
    ("OR", -1.53, -0.18, 0.14),
    ("PA", -2.84, 3.27, 0.16),
    ("RI", -1.11, 1.41, 0.07),
    ("SC", 1.42, 0.40, 0.08),
    ("SD", -3.72, -0.30, -0.22),
    ("TN", 0.87, -1.37, -0.28),
    ("TX", 1.44, -1.17, -0.31),
    ("UT", -0.41, -0.61, -0.01),
    ("VT", -2.06, 0.72, 0.09),
    ("VA", 0.27, 0.77, 0.09),
    ("WA", -1.13, 1.03, 0.14),
    ("WV", 1.17, -0.05, 0.10),
    ("WI", -4.73, 1.34, -0.42),
    ("WY", 0.06, -0.57, -0.04),
];

/// A long snapper's knack: how far his long snapping ceiling stands over his
/// talent, a little more for more talent. Nobody's body is built as a
/// snapper, so the knack is what marks him; about 4% of boys have it.
pub const SNAPPER_KNACK: f64 = 1.25;
/// The snapping rating a boy's talent has to be beaten by, at a talent draw
/// of 0 and for each point of it, before snapping is as good a road as his
/// own position (even chances), and the points from never to always. Of the
/// boys with the knack in FBS, FCS and the NFL these keep 9 in 10 who snapped
/// and 1 in 3 of those who played elsewhere (four full worlds).
const SNAPPER_BAR: (f64, f64) = (26.0, 18.0);
const SNAPPER_WIDTH: f64 = 14.0;

/// Whether a boy has a snapper's knack when he is made (see `SNAPPER_KNACK`).
pub fn snapper_knack(long_snapping_ceiling: f64, talent: f64, talent_z: f64) -> bool {
    long_snapping_ceiling / talent.max(1.0) * (0.1 * talent_z).same_exp() >= SNAPPER_KNACK
}

/// Whether a boy with the knack takes up snapping as his craft, the way real
/// snappers work at it for years with their own coaches and camps: likelier
/// the better his snapping is headed (`snapping`, his long snapper's rating
/// in `athlete::rates_at`), rarer the better he is, since a college wants
/// him at his own spot. `roll` is his own keyed number, 0 to 1. A boy who
/// does draws with the snapper's odds, and the camps find their snappers
/// among these boys only (`recruiting::camp_rankings`), so the odds and the
/// spot go together. Before, every boy with the knack carried the snapper's
/// odds (real ones are 94% white) and four in five college players with it
/// played another position. Nothing here reads his ethnicity.
pub fn takes_up_snapping(snapping: f64, talent_z: f64, roll: f64) -> bool {
    let over = snapping - SNAPPER_BAR.0 - SNAPPER_BAR.1 * talent_z;
    roll < 0.5 + over / SNAPPER_WIDTH
}

/// How much likelier a group is among the men who end up at a position than
/// its share of the boys drawn there (A20). Columns: white, Black, Hispanic,
/// Asian or Pacific Islander. Rows: QB, RB, WR, TE, OL, DL, LB, DB, K, P,
/// LS. From 2025 rosters with race estimated from names
/// (`afm/race-check/report.md`), so that every position at FBS, FCS and the
/// NFL lands on its real mix at once with the overall FBS and NFL mixes held.
/// Real stacking grows with the level at receiver, linebacker and the line
/// (receivers 52% Black at FCS, 64% at FBS, 77% in the NFL), so one table
/// can't fit every level. The high table's Black column sits lower than the
/// middle one at the skill spots, which keeps the NFL near 53.5% Black while
/// FBS is at 48.9%. Boys who stay in high school read the low table (A21).
///
/// Until 2026-12-28 a row was read for the one spot a boy's body fit best at
/// 14, though coaches place him by his ratings at every spot: 9% of FBS
/// quarterbacks, 15% of its tight ends and 24% of its defensive backs carried
/// another spot's odds, so FBS quarterbacks read 27% Black (real 21) and the
/// tables had to be fitted again whenever a lane moved who plays where. A row
/// now means the men who end up there (`spot_chances`), which changed what
/// the white and Black columns stand for, so those were set once more, on two
/// full worlds together (188,000 FBS, FCS and NFL players on seeds 7, 859,
/// 863, 877 and 887), so that no one world's luck is in them. On 2026-12-29
/// walk-ons began to come from their school's own state, so fewer of them come
/// from the South and FBS read half a point less Black at the same odds: one
/// small step on the white and Black columns of the eight field spots (0.18
/// in log odds at the most) from six full worlds of that day (seeds 7, 883,
/// 937, 941, 947 and 953).
/// Sizes proposed, not confirmed.
const ODDS_LOW: [[f64; 4]; 11] = [
    [1.28, 0.0991, 0.74, 0.74],
    [0.719, 1.77, 0.377, 0.58],
    [1.25, 0.566, 0.488, 0.53],
    [3.87, 0.116, 0.136, 0.63],
    [1.77, 0.262, 1.76, 1.53],
    [0.556, 0.562, 0.324, 1.84],
    [1.47, 0.429, 0.343, 1.11],
    [0.26, 3.66, 0.308, 0.58],
    [5.89, 0.00802, 9.04, 1.42],
    [2.95, 0.00828, 0.333, 0.11],
    [2.84, 0.00905, 0.682, 0.58],
];
const ODDS_MID: [[f64; 4]; 11] = [
    [3.76, 0.0462, 0.684, 0.74],
    [0.42, 2.6, 0.408, 0.58],
    [0.478, 1.02, 0.491, 0.53],
    [7.67, 0.0662, 0.135, 0.63],
    [2.1, 0.156, 1.61, 1.53],
    [0.303, 0.565, 0.33, 1.84],
    [2.62, 0.31, 0.33, 1.11],
    [0.262, 2.01, 0.288, 0.58],
    [5.87, 0.00775, 9.92, 1.42],
    [2.93, 0.0081, 0.395, 0.11],
    [3.92, 0.00885, 0.698, 0.58],
];
const ODDS_HIGH: [[f64; 4]; 11] = [
    [2.14, 0.0829, 0.638, 0.74],
    [0.74, 1.31, 0.438, 0.58],
    [0.48, 1.03, 0.499, 0.53],
    [4.05, 0.0889, 0.133, 0.63],
    [2.37, 0.122, 1.6, 1.53],
    [0.212, 0.456, 0.342, 1.84],
    [1.17, 0.438, 0.324, 1.11],
    [0.316, 2.13, 0.279, 0.58],
    [8.42, 0.00758, 8.96, 1.42],
    [3.32, 0.00732, 0.465, 0.11],
    [3.63, 0.00828, 0.716, 0.58],
];

/// Where a talent draw sits on a ramp, 0 to 1.
fn ramp(z: f64, (from, to): (f64, f64)) -> f64 {
    ((z - from) / (to - from)).clamp(0.0, 1.0)
}

/// A position's row in the odds tables: QB, RB, WR, TE, OL, DL, LB, DB, K,
/// P, LS.
fn row_of(pos: Position) -> usize {
    match pos {
        Position::QB => 0,
        Position::RB => 1,
        Position::WR => 2,
        Position::TE => 3,
        Position::OT | Position::IOL => 4,
        Position::EDGE | Position::DT => 5,
        Position::LB => 6,
        Position::CB | Position::S => 7,
        Position::K => 8,
        Position::P => 9,
        Position::LS => 10,
    }
}
const ROWS: usize = 11;

/// What is known of where he plays when his ethnicity is drawn.
#[derive(Clone, Copy, Debug)]
pub enum Plays<'a> {
    /// Nothing: the plain draw of his state and talent.
    Anywhere,
    /// A grown man at his spot, a boy set on one craft (`takes_up_snapping`),
    /// or an athlete from another sport, whose tools say where he'll play.
    At(Position),
    /// A boy who hasn't played yet, by how he rates at every spot
    /// (`athlete::rates_at`).
    Rated(&'a [f64; POSITION_COUNT]),
}

/// How sharply a boy's ratings settle where he ends up, in log odds a rating
/// point, and what each spot is worth to his coaches past his rating there,
/// in points (`SPOT_ROOM`: college rosters carry more linebackers, backs and
/// tight ends than boys suit those spots best). Read off where 58,000 FBS,
/// FCS and NFL players of two full worlds ended up (seeds 859 and 863): the
/// same sizes hold at every level, and once they are known the spot his body
/// fit best at 14 says nothing more.
const SPOT_SHARP: f64 = 1.06;
const SPOT_ROOM: [f64; 8] = [0.0, -0.5, -0.1, 1.3, 0.6, 0.8, 1.7, 1.2];

/// How likely a boy is to end up at each spot as a grown player, by row, from
/// how he rates at every spot.
fn spot_chances(rates: &[f64; POSITION_COUNT]) -> [f64; ROWS] {
    let mut best = [f64::MIN; ROWS];
    for p in Position::ALL {
        let r = row_of(p);
        best[r] = best[r].max(rates[p.index()]);
    }
    let score = |r: usize| best[r] + SPOT_ROOM[r];
    let top = (0..SPOT_ROOM.len()).map(score).fold(f64::MIN, f64::max);
    let mut out = [0.0; ROWS];
    for (r, x) in out.iter_mut().enumerate().take(SPOT_ROOM.len()) {
        *x = (SPOT_SHARP * (score(r) - top)).same_exp();
    }
    let all: f64 = out.iter().sum();
    out.map(|x| x / all)
}

/// A group's odds for a boy of this talent by where he plays, or by every
/// spot he may end up at. Polynesian players read the Asian and Pacific
/// Islander column (more linemen); the three Asian American groups are too
/// few on rosters to measure and get none (A22).
fn place_odds(plays: Plays, e: Ethnicity, talent_z: f64) -> f64 {
    match plays {
        Plays::Anywhere => 1.0,
        Plays::At(p) => position_odds(row_of(p), e, talent_z),
        Plays::Rated(rates) => {
            spot_chances(rates).iter().enumerate().map(|(r, c)| c * position_odds(r, e, talent_z)).sum()
        }
    }
}

/// A group's odds at a position's row for a boy of this talent.
fn position_odds(row: usize, e: Ethnicity, talent_z: f64) -> f64 {
    let col = match e {
        Ethnicity::White => 0,
        Ethnicity::Black => 1,
        Ethnicity::Hispanic => 2,
        Ethnicity::Polynesian => 3,
        Ethnicity::EastAsian | Ethnicity::SoutheastAsian | Ethnicity::SouthAsian => return 1.0,
    };
    let (from, to, r) = if talent_z <= ODDS_AT[1] {
        (&ODDS_LOW, &ODDS_MID, ramp(talent_z, (ODDS_AT[0], ODDS_AT[1])))
    } else {
        (&ODDS_MID, &ODDS_HIGH, ramp(talent_z, (ODDS_AT[1], ODDS_AT[2])))
    };
    from[row][col].same_powf(1.0 - r) * to[row][col].same_powf(r)
}

fn shares(state: usize) -> [f64; ETHNICITY_COUNT] {
    let code = geo::STATE_CENTERS[state].0;
    let row = STATE_SHARES.iter().find(|r| r.0 == code).copied().unwrap_or(("", 0.12, 0.2, 0.04, 0.002));
    let (_, b, h, a, pi) = row;
    let [e, se, so] = asian_split(code);
    [(1.0 - b - h - a - pi).max(0.02), b, h, pi, a * e, a * se, a * so]
}

/// A high school player's ethnicity. `talent_z` is his talent draw; the lean
/// only reflects who reaches each level, and nothing about him is changed by
/// it. `plays` says where he may end up, from ratings that are already built
/// (A25). `home` is his high school, whose own boys tell his town from the
/// rest of his state (`town_mix`); None where he has none. A later move keeps
/// his ethnicity.
pub fn player_ethnicity(
    state: usize,
    talent_z: f64,
    plays: Plays,
    home: Option<super::town_mix::Home>,
    rng: &mut Rng,
) -> Ethnicity {
    let s = shares(state);
    let up = ramp(talent_z, LEAN_RAMP);
    let (black, hispanic) = state_lean(state, talent_z);
    let mut w: [f64; ETHNICITY_COUNT] = std::array::from_fn(|k| {
        let e = Ethnicity::ALL[k];
        let odds = place_odds(plays, e, talent_z);
        let home = match e {
            Ethnicity::Black => black,
            Ethnicity::Hispanic => hispanic,
            _ => 0.0,
        };
        s[k] * participation(e) * ((level_lean(e) + home) * up).same_exp() * odds
    });
    if let Some(home) = home {
        // The three Asian groups go to school together.
        let lean = home.lean([w[0], w[1], w[2], w[3], w[4] + w[5] + w[6]]);
        for (k, x) in w.iter_mut().enumerate() {
            *x *= lean[k.min(super::town_mix::GROUPS - 1)];
        }
    }
    let entries: [(Ethnicity, f64); ETHNICITY_COUNT] = std::array::from_fn(|k| (Ethnicity::ALL[k], w[k]));
    rng.weighted(&entries)
}

/// His home state's own lean for Black and Hispanic boys (minor bug 245),
/// added to the nation's (`level_lean`) and grown over the same ramp: the
/// Black lean at FCS talent plus its growth up to FBS talent
/// (`STATE_TOP_RAMP`), and the Hispanic lean.
fn state_lean(state: usize, talent_z: f64) -> (f64, f64) {
    let code = geo::STATE_CENTERS[state.min(50)].0;
    let (_, black, top, hispanic) = STATE_LEAN.iter().find(|r| r.0 == code).copied().unwrap_or(("", 0.0, 0.0, 0.0));
    (black + top * ramp(talent_z, STATE_TOP_RAMP), hispanic)
}

/// Where a new coach comes from. Coaches are mostly former players, so the
/// pool entering coaching is diverse; who gets hired is where the gap opens
/// (see `hiring_bias`). `head_job_start` covers the head coaches already in
/// place when the world begins (1990): about 3% of major-college head coaches
/// were Black then. `age` is the new coach's age this year (the high school
/// pool reads the state he grew up in when he was born). Shares are
/// proposed, not confirmed.
pub fn coach_ethnicity(kind: CoachPool, year: i32, age: u32, rng: &mut Rng) -> Ethnicity {
    // Young coaches entering the college ranks (trial 4 topic 9, traced
    // 2026-10-17): FBS assistants below coordinator were 34% Black and 5%
    // other minorities in 2012, 44% and 9% in 2022 (NCAA demographics, via
    // AP). Entrants run from about 27% of color by 1990 to 50% by 2015
    // (proposed, not confirmed); of them 82% Black, 8% Hispanic, 6%
    // Polynesian, 4% Asian.
    let entering = |year: i32| {
        let color = 0.27 + 0.23 * ((year - 1990) as f64 / 25.0).clamp(0.0, 1.0);
        [1.0 - color, 0.82 * color, 0.08 * color, 0.06 * color, 0.04 * color]
    };
    let w: [f64; 5] = match kind {
        CoachPool::Entering => entering(year),
        CoachPool::HighSchool(state) => return hs_coach_ethnicity(state, year - age as i32, rng),
        CoachPool::CollegeHead1990 => [0.96, 0.03, 0.005, 0.004, 0.001],
        // The NFL's head coaches when the world starts (minor bug 244): 3
        // of 30 were Black in 1996 (Dennis Green, Ray Rhodes, Tony Dungy),
        // far more than the college ranks' 3% the college pool holds.
        CoachPool::NflHeadStart => [0.9, 0.1, 0.0, 0.0, 0.0],
        // The staffs already in place when the world starts (proposed, not confirmed).
        CoachPool::CollegeAssistant1990 => [0.8, 0.17, 0.015, 0.01, 0.005],
    };
    rng.weighted(&with_asian_split(w))
}

/// A high school coach's group (minor bug 242). High school coaches are
/// the state's own men, almost all of them teachers at the school, so the
/// pool is the state's people of his generation, not the college players':
/// the state's shares (`STATE_SHARES`) moved back to the year he was born
/// (`born_share`), times how often men of each group teach and coach
/// football against white men (`hs_lean`). Set against Texas 6A in 2018,
/// 18% Black, 11% Hispanic and 71% white among 253 head coaches (Dave
/// Campbell's Texas Football; 6A is the big city and suburban schools,
/// where Texas's Black families live, so the state as a whole sits lower),
/// and Georgia's 424 GHSA head coaches in 2021, 29.5% of color (23% in
/// 2010; AJC). Black men are about 2% of American teachers, so the lean
/// sits under 1 although Black boys play far more than white boys.
fn hs_coach_ethnicity(state: usize, born: i32, rng: &mut Rng) -> Ethnicity {
    let s = shares(state);
    let entries: Vec<(Ethnicity, f64)> =
        Ethnicity::ALL.iter().enumerate().map(|(k, &e)| (e, s[k] * born_share(e, born))).collect();
    // What the other groups' past shares leave was white then.
    let white = 1.0 - entries.iter().skip(1).map(|x| x.1).sum::<f64>();
    let entries: Vec<(Ethnicity, f64)> = entries
        .into_iter()
        .map(|(e, x)| if e == Ethnicity::White { (e, white.max(0.02)) } else { (e, x * hs_lean(e)) })
        .collect();
    rng.weighted(&entries)
}

/// How often men of each group teach and coach high school football,
/// against white men (minor bug 242; proposed, not confirmed: set on Texas
/// 6A in 2018 and Georgia in 2021, see `hs_coach_ethnicity`).
fn hs_lean(e: Ethnicity) -> f64 {
    match e {
        Ethnicity::White => 1.0,
        Ethnicity::Black => 0.8,
        Ethnicity::Hispanic => 0.6,
        Ethnicity::Polynesian => 1.5,
        Ethnicity::EastAsian | Ethnicity::SoutheastAsian | Ethnicity::SouthAsian => 0.3,
    }
}

/// A group's share of births in `born` against its share of children today
/// (`STATE_SHARES`), from the national births (NCHS, as Claude knows them:
/// Hispanic about 4.5% of births in 1960, 6.5% in 1970, 11% in 1980, 15%
/// in 1990, 20% in 2000 and 24% since 2010; Asian about 2% in 1980, 3.5%
/// in 1990, 5% in 2000 and 6.5% since 2010). Black and Polynesian shares
/// have held. Proposed, not confirmed.
fn born_share(e: Ethnicity, born: i32) -> f64 {
    const HISPANIC: [(i32, f64); 6] =
        [(1960, 0.18), (1970, 0.27), (1980, 0.45), (1990, 0.62), (2000, 0.83), (2010, 1.0)];
    const ASIAN: [(i32, f64); 6] = [(1960, 0.15), (1970, 0.2), (1980, 0.3), (1990, 0.55), (2000, 0.8), (2010, 1.0)];
    let table: &[(i32, f64)] = match e {
        Ethnicity::Hispanic => &HISPANIC,
        e if e.is_asian() => &ASIAN,
        _ => return 1.0,
    };
    let (first, last) = (table[0], table[table.len() - 1]);
    if born <= first.0 {
        return first.1;
    }
    if born >= last.0 {
        return last.1;
    }
    let k = table.iter().position(|x| x.0 > born).unwrap_or(table.len() - 1);
    let (a, b) = (table[k - 1], table[k]);
    a.1 + (b.1 - a.1) * (born - a.0) as f64 / (b.0 - a.0) as f64
}

/// Weights over White, Black, Hispanic, Polynesian and Asian, with the Asian
/// weight cut into its three groups at the end (the national split): one
/// draw picks every other group exactly as the five-group list did.
pub fn with_asian_split(w: [f64; 5]) -> [(Ethnicity, f64); ETHNICITY_COUNT] {
    let [e, se, so] = ASIAN_SPLIT;
    [
        (Ethnicity::White, w[0]),
        (Ethnicity::Black, w[1]),
        (Ethnicity::Hispanic, w[2]),
        (Ethnicity::Polynesian, w[3]),
        (Ethnicity::EastAsian, w[4] * e),
        (Ethnicity::SoutheastAsian, w[4] * se),
        (Ethnicity::SouthAsian, w[4] * so),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CoachPool {
    Entering,
    /// A high school's coaches, from its state (the state's index; minor bug 242).
    HighSchool(usize),
    CollegeHead1990,
    /// The NFL's head coaches when the world starts (minor bug 244).
    NflHeadStart,
    CollegeAssistant1990,
}

/// The hidden "fit" bias an AI search committee carries against a coach of
/// color, in hiring-score points (trial 1 note 2). It is strongest in the
/// history, eases from 2005 and keeps fading slowly after the save starts. Bigger jobs carry more of
/// it, so coaches of color more often get the harder jobs. Calibrated toward
/// TIDES counts: 7 Black FBS head coaches of 120 in 2009, 16 of 134 in 2024
/// (proposed, not confirmed). The player's own hires never carry it.
pub fn hiring_bias(e: Ethnicity, year: i32, prestige: f64) -> f64 {
    if e == Ethnicity::White {
        return 0.0;
    }
    // Flat through the early 2000s, then easing as the Rooney Rule era and
    // pressure on hiring grow. Real progress stalled after the mid-2010s
    // (about 13 Black FBS head coaches in 2016, 16 in 2024), so the ease stops in
    // 2016; it fades slowly again after the save starts.
    let eased = 4.2 - 0.08 * (year.clamp(2005, 2016) - 2005) as f64;
    let base = (eased - 0.05 * (year - 2026).max(0) as f64).max(0.3);
    base * (0.5 + prestige.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A20: the draw reads his position's odds. In Georgia an average boy
    /// built as a back is far likelier Black than the state's players as a
    /// whole, a quarterback or tight end far less, a kicker almost never;
    /// with no position the draw is the plain one.
    #[test]
    fn the_draw_follows_each_positions_odds() {
        let ga = geo::STATE_CENTERS.iter().position(|c| c.0 == "GA").expect("Georgia");
        let black = |plays: Plays| {
            let mut rng = Rng::new(11);
            let n = 20_000;
            (0..n).filter(|_| player_ethnicity(ga, 0.0, plays, None, &mut rng) == Ethnicity::Black).count() as f64
                / n as f64
        };
        let any = black(Plays::Anywhere);
        let (rb, cb, qb, te, k) = (
            black(Plays::At(Position::RB)),
            black(Plays::At(Position::CB)),
            black(Plays::At(Position::QB)),
            black(Plays::At(Position::TE)),
            black(Plays::At(Position::K)),
        );
        assert!(rb > any + 0.15 && cb > any + 0.15, "backs {rb:.2}, corners {cb:.2}, all {any:.2}");
        assert!(qb < any - 0.15 && te < any - 0.15, "quarterbacks {qb:.2}, tight ends {te:.2}, all {any:.2}");
        assert!(k < 0.05, "kickers {k:.2}");
    }

    /// A boy who rates about the same at two spots draws with both spots'
    /// odds, one far better at a spot with that spot's own, whatever spot
    /// his body fits a hair better today (2026-12-28).
    #[test]
    fn the_draw_reads_every_spot_he_may_end_up_at() {
        let rates = |best: &[(Position, f64)]| {
            let mut r = [40.0; POSITION_COUNT];
            for &(p, x) in best {
                r[p.index()] = x;
            }
            r
        };
        let black = |r: &[f64; POSITION_COUNT]| place_odds(Plays::Rated(r), Ethnicity::Black, 1.9);
        let at = |p: Position| place_odds(Plays::At(p), Ethnicity::Black, 1.9);
        let passer = black(&rates(&[(Position::QB, 60.0)]));
        assert!((passer / at(Position::QB) - 1.0).abs() < 0.01, "a plain passer {passer:.3}");
        let (a, b) = (
            black(&rates(&[(Position::QB, 60.0), (Position::S, 58.9)])),
            black(&rates(&[(Position::QB, 60.0), (Position::S, 58.7)])),
        );
        assert!(a > at(Position::QB) && a < at(Position::S), "between a passer and a safety: {a:.3}");
        assert!(b < a && b > 0.8 * a, "a hair's difference moves him a hair: {a:.3}, {b:.3}");
        let all: f64 = spot_chances(&rates(&[(Position::LB, 55.0), (Position::EDGE, 54.0)])).iter().sum();
        assert!((all - 1.0).abs() < 1e-9);
    }

    /// The better a boy with a snapper's knack is, the rarer he makes
    /// snapping his craft, down to never.
    #[test]
    fn the_best_boys_leave_snapping_to_others() {
        let share = |ls: f64, z: f64| (0..1000).filter(|k| takes_up_snapping(ls, z, *k as f64 / 1000.0)).count();
        assert_eq!((share(60.0, 1.0), share(56.0, 2.5)), (1000, 0));
        assert!(share(58.0, 1.9) < share(62.0, 1.9) && share(62.0, 1.9) < share(62.0, 1.7));
        assert!(snapper_knack(60.0, 45.0, 1.0) && !snapper_knack(50.0, 45.0, 1.0));
    }

    /// Minor bug 242: a high school coach comes from his state's own
    /// people. A Texas coach of 2018's age (born about 1975) is about 11%
    /// Black and 12% Hispanic, a Georgia coach about 30% Black, a Vermont
    /// coach almost always white; a Texan born in 2000 is likelier Hispanic
    /// than one born in 1975.
    #[test]
    fn high_school_coaches_follow_their_state() {
        let at = |code: &str| geo::STATE_CENTERS.iter().position(|c| c.0 == code).expect("state");
        let share = |code: &str, born: i32, e: Ethnicity| {
            let mut rng = Rng::new(7);
            let n = 40_000;
            let pool = CoachPool::HighSchool(at(code));
            (0..n).filter(|_| coach_ethnicity(pool, 2018, (2018 - born) as u32, &mut rng) == e).count() as f64
                / n as f64
        };
        let (tx_b, tx_h) = (share("TX", 1975, Ethnicity::Black), share("TX", 1975, Ethnicity::Hispanic));
        assert!(
            (0.08..0.14).contains(&tx_b) && (0.09..0.16).contains(&tx_h),
            "Texas {tx_b:.3} Black, {tx_h:.3} Hispanic"
        );
        let ga = share("GA", 1978, Ethnicity::Black);
        assert!((0.26..0.34).contains(&ga), "Georgia {ga:.3} Black");
        assert!(share("VT", 1975, Ethnicity::White) > 0.95);
        assert!(share("TX", 2000, Ethnicity::Hispanic) > tx_h + 0.05);
    }

    /// Minor bug 245: every state has its own lean, inside a few log odds
    /// (Wisconsin's, the largest, about cancels the nation's at FCS talent).
    #[test]
    fn every_state_has_its_own_lean() {
        for (code, ..) in geo::STATE_CENTERS.iter() {
            let row = STATE_LEAN.iter().find(|r| r.0 == *code);
            let Some(&(_, black, top, hispanic)) = row else { panic!("{code} has no lean") };
            assert!(
                black.abs() <= 5.0 && top.abs() <= 5.0 && hispanic.abs() <= 5.0,
                "{code}: {black} {top} {hispanic}"
            );
        }
        assert_eq!(STATE_LEAN.len(), 51);
    }

    /// The split keeps every seed's White, Black, Hispanic and Polynesian
    /// players: the old five-group draw, with Asian as one, picks the same.
    #[test]
    fn the_asian_split_leaves_every_other_draw_unchanged() {
        for state in 0..51 {
            let s = shares(state);
            for seed in 0..400u32 {
                let z = (seed % 7) as f64 * 0.5;
                let mut a = Rng::new(seed ^ ((state as u32) << 20));
                let mut b = a.clone();
                let new = player_ethnicity(state, z, Plays::Anywhere, None, &mut a);
                let up = ramp(z, LEAN_RAMP);
                let (black, hispanic) = state_lean(state, z);
                let home = |e: Ethnicity| match e {
                    Ethnicity::Black => black,
                    Ethnicity::Hispanic => hispanic,
                    _ => 0.0,
                };
                let w = |k: usize, e: Ethnicity| s[k] * participation(e) * ((level_lean(e) + home(e)) * up).same_exp();
                let old: Vec<(usize, f64)> = vec![
                    (0, w(0, Ethnicity::White)),
                    (1, w(1, Ethnicity::Black)),
                    (2, w(2, Ethnicity::Hispanic)),
                    (3, w(3, Ethnicity::Polynesian)),
                    (4, w(4, Ethnicity::EastAsian) + w(5, Ethnicity::SoutheastAsian) + w(6, Ethnicity::SouthAsian)),
                ];
                let was = b.weighted(&old);
                assert_eq!(was == 4, new.is_asian(), "state {state} seed {seed}");
                if was < 4 {
                    assert_eq!(new as usize, was);
                }
                assert_eq!(a.next_u32(), b.next_u32());
            }
        }
    }
}
