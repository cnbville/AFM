//! Real NFL tables (nflverse, 2021-2025): expected points, situational pass
//! rates, fourth-down go rates and win probability. Coordinators start from
//! how real teams call games and bend it by their own scheme and judgment;
//! EPA in the stats uses the expected points.

use crate::same::Same;
use std::collections::HashMap;
use std::sync::LazyLock;

const EP_CSV: &str = include_str!("../../../../data/real-world/nfl_expected_points.csv");
// College expected points (update 3, F30): cfbfastR's `ep_before`, FBS-vs-FBS
// 2023-24, in the NFL table's buckets (`college_expected_points.py`). Every
// level below the NFL reads it; high school has no real table (proposed,
// not confirmed).
const COLLEGE_EP_CSV: &str = include_str!("../../../../data/real-world/college_expected_points.csv");
const PASS_CSV: &str = include_str!("../../../../data/real-world/nfl_pass_rate.csv");
const PASS_YARDS_CSV: &str = include_str!("../../../../data/real-world/nfl_pass_rate_yards.csv");
// College calling (trial 4 topic 5): FBS-vs-FBS cfbfastR play-by-play,
// 2023-24, in the same buckets (`college_situations.py`). College teams pass
// half their snaps, the NFL 58%; high school reads the college habit leaned
// to its own share (`SCHOOL_LEAN`; it has no play-by-play for a table).
const COLLEGE_PASS_CSV: &str = include_str!("../../../../data/real-world/college_pass_rate.csv");
const COLLEGE_PASS_YARDS_CSV: &str = include_str!("../../../../data/real-world/college_pass_rate_yards.csv");
/// Real fourth-down calls, NFL and FBS (`fourth_calls.py`).
const GO_CALLS_CSV: &str = include_str!("../../../../data/real-world/fourth_go_calls.csv");
const WP_CSV: &str = include_str!("../../../../data/real-world/nfl_win_prob.csv");
/// How often real NFL teams go for two (engine gaps item 19), by the time
/// and the score after the touchdown (`nfl_two_point_habit.csv`,
/// `nfl_two_point.py`).
const TWO_CSV: &str = include_str!("../../../../data/real-world/nfl_two_point_habit.csv");
/// How often real FBS teams go for two (realism audit item 19), the same
/// way (`college_two_point_habit.csv`, `college_two_point.py`).
const COLLEGE_TWO_CSV: &str = include_str!("../../../../data/real-world/college_two_point_habit.csv");
/// How often real offenses fake the run before a throw (scheme-fit item 3):
/// FTN charting with nflverse play-by-play, 2022-2025, as a logistic model
/// on the down and distance, the score and clock, and the field
/// (`play_action_rate.py`). College and high school read it too (no
/// college charting on file; proposed, not confirmed).
const PLAY_ACTION_CSV: &str = include_str!("../../../../data/real-world/nfl_play_action_rate.csv");
/// How often real NFL sides call a timeout after a play that leaves the
/// clock running (the clock between snaps, `GAPS.md`): the defense behind or
/// tied in the fourth quarter, the defense in the second, the offense in the
/// hurry-up, by the time left in the half (`nfl_timeout_habit.csv`,
/// `nfl_timeouts.py`). Every level reads it: no college or high school
/// count on file (proposed, not confirmed).
const TIMEOUT_CSV: &str = include_str!("../../../../data/real-world/nfl_timeout_habit.csv");
/// A one-score game's last five minutes by what a field goal does and where
/// the ball is (`last_drive.py`): the lean on the pass rate, the defense's
/// timeouts and the kneel that centers the ball.
const LAST_DRIVE_CSV: &str = include_str!("../../../../data/real-world/last_drive.csv");

fn rows(csv: &str) -> impl Iterator<Item = Vec<&str>> {
    csv.lines().skip(1).filter(|l| !l.trim().is_empty()).map(|l| l.split(',').collect())
}

fn togo_bucket(t: f64) -> i32 {
    if t <= 1.0 {
        1
    } else if t <= 3.0 {
        3
    } else if t <= 6.0 {
        6
    } else if t <= 10.0 {
        10
    } else {
        15
    }
}

/// The expected points tables' distance buckets, as the files write them.
const EP_TOGO: [i32; 7] = [1, 2, 3, 6, 10, 15, 20];

/// The distance's place in `EP_TOGO`: the first bucket it fits in.
fn ep_togo_bucket(t: f64) -> usize {
    EP_TOGO[..6].iter().position(|&b| t <= b as f64).unwrap_or(6)
}

fn score_bucket(s: i32) -> i32 {
    match s {
        i32::MIN..=-15 => -15,
        -14..=-8 => -8,
        -7..=-1 => -1,
        0 => 0,
        1..=7 => 7,
        8..=14 => 14,
        _ => 15,
    }
}

/// EP by down, distance bucket and 5-yard row (a win chance reads it a
/// hundred times), plus a coarse fallback by down and row.
struct Ep {
    cells: [[[Option<f64>; 20]; 7]; 4],
    /// The spot's average over distances, or the nearest row's that has one.
    by_field: [[Option<f64>; 20]; 4],
}

static EP: LazyLock<Ep> = LazyLock::new(|| ep_table(EP_CSV));
static COLLEGE_EP: LazyLock<Ep> = LazyLock::new(|| ep_table(COLLEGE_EP_CSV));

fn ep_table(csv: &str) -> Ep {
    let mut cells = HashMap::new();
    let mut by_field: HashMap<(i32, i32), (f64, f64)> = HashMap::new();
    for r in rows(csv) {
        let (d, t, y): (i32, i32, i32) = (r[0].parse().unwrap(), r[1].parse().unwrap(), r[2].parse().unwrap());
        let (ep, n): (f64, f64) = (r[3].parse().unwrap(), r[4].parse().unwrap());
        cells.insert((d, t, y), ep);
        let e = by_field.entry((d, y)).or_insert((0.0, 0.0));
        e.0 += ep * n;
        e.1 += n;
    }
    let mut ep = Ep { cells: [[[None; 20]; 7]; 4], by_field: [[None; 20]; 4] };
    for (d, down) in (0..4).zip(1..) {
        for (k, y) in (0..20).zip((0..).step_by(5)) {
            for (t, togo) in EP_TOGO.into_iter().enumerate() {
                ep.cells[d][t][k] = cells.get(&(down, togo, y)).copied();
            }
            ep.by_field[d][k] =
                [0, 5, -5, 10, -10, 15, -15].iter().find_map(|dy| by_field.get(&(down, y + dy))).map(|&(s, n)| s / n);
        }
    }
    ep
}

/// Expected points for the offense before a snap: down, yards to go, and
/// yards from the opponent's goal line, from the NFL table.
pub fn expected_points(down: u8, togo: f64, yardline_100: f64) -> f64 {
    expected_points_in(false, down, togo, yardline_100)
}

/// Expected points from the level's own table: the NFL's, or the college
/// one below the NFL.
pub fn expected_points_in(college: bool, down: u8, togo: f64, yardline_100: f64) -> f64 {
    let ep: &Ep = if college { &COLLEGE_EP } else { &EP };
    let d = down.clamp(1, 4) as usize - 1;
    let y = yardline_100.clamp(1.0, 99.0) as usize / 5;
    if let Some(e) = ep.cells[d][ep_togo_bucket(togo)][y] {
        return e;
    }
    // Rare cells: average over distances at that spot, else the nearest spot.
    ep.by_field[d][y].map_or(0.0, |e| e - 0.08 * (togo - 10.0).max(-9.0) * if d >= 2 { 1.5 } else { 1.0 })
}

type PassTable = HashMap<(i32, i32, i32, u8), (f64, f64)>;

static PASS: LazyLock<PassTable> = LazyLock::new(|| pass_table(PASS_CSV, 4));
static COLLEGE_PASS: LazyLock<PassTable> = LazyLock::new(|| pass_table(COLLEGE_PASS_CSV, 4));
static SCHOOL_PASS: LazyLock<PassTable> = LazyLock::new(|| pass_table(COLLEGE_PASS_CSV, 6));

/// Whose real calls a pass rate is read from. The NFL's and college's count a
/// scramble as the called pass it was. High school has no play-by-play of its
/// own: it reads the college table as the feed writes the plays, every
/// scramble a run, leaned to the share real high schools throw
/// (`SCHOOL_LEAN`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Book {
    Nfl,
    College,
    School,
}

impl Book {
    pub fn of(level: crate::player::Level) -> Book {
        use crate::player::Level;
        match level {
            Level::NFL => Book::Nfl,
            Level::HS => Book::School,
            _ => Book::College,
        }
    }
}

/// A pass rate table's cells, the rate read from column `rate`.
fn pass_table(csv: &str, rate: usize) -> PassTable {
    let mut m = HashMap::new();
    for r in rows(csv) {
        let time = match r[3] {
            "late" => 1,
            "two_minute" => 2,
            "q1" => 3,
            "q2" => 4,
            "q3" => 5,
            "q4" => 6,
            _ => 0,
        };
        m.insert(
            (r[0].parse().unwrap(), r[1].parse().unwrap(), r[2].parse().unwrap(), time),
            (r[rate].parse().unwrap(), r[5].parse().unwrap()),
        );
    }
    m
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Clock {
    Normal,
    /// Fourth quarter, last seven minutes.
    Late,
    /// Last two minutes of a half.
    TwoMinute,
}

/// How often real offenses pass in this situation (downs 1-3): the NFL's
/// habit, the college one, or college's leaned to high school's share, by down, distance, score and
/// the clock. The clock is the quarter before the fourth quarter's last
/// 7:00 (late) and a half's last 2:00 (two-minute) (late-game calling,
/// realism audit item 11): real sides read the score against the time left,
/// so down 10 in the first quarter (NFL 50% on first and second down) and
/// down 10 with 12 minutes left (66%) are different calls, and so is up 10
/// in the third quarter (46%) and early in the fourth (38%). A lead or
/// deficit of 22 or more reads its own rows where real snaps fill them. A thin cell
/// reads the nearest quarter (the late row the fourth's first part), then
/// all of them together (`normal`).
pub fn real_pass_rate(down: u8, togo: f64, score_diff: i32, quarter: u8, half_left: f64, book: Book) -> f64 {
    let togo = official(togo);
    let rate = cell_pass_rate(down, togo, score_diff, quarter, half_left, book);
    let yard = (down.clamp(1, 3) as i32, togo as i32);
    let leans = match book {
        Book::Nfl => PASS_YARDS.get(&yard),
        Book::College => COLLEGE_PASS_YARDS.get(&yard),
        Book::School => None,
    };
    let rate = if book == Book::School { super::calling::lean_odds(rate, SCHOOL_LEAN) } else { rate };
    match leans {
        Some(&x) if half_left > if quarter >= 4 { 420.0 } else { 120.0 } => super::calling::lean_odds(rate, x),
        _ => rate,
    }
}

/// How far a high school's odds of a pass sit from college's on every down,
/// distance, score and clock (high school sacks lane): real high schools
/// throw on 36.3% of plays as MaxPreps counts them (`hs_games.json`, sacks
/// and scrambles as runs), and the college table alone had them at 41.9%.
/// Proposed, not confirmed.
const SCHOOL_LEAN: f64 = -0.4;

fn cell_pass_rate(down: u8, togo: f64, score_diff: i32, quarter: u8, half_left: f64, book: Book) -> f64 {
    let table = match book {
        Book::Nfl => &*PASS,
        Book::College => &*COLLEGE_PASS,
        Book::School => &*SCHOOL_PASS,
    };
    let d = down.clamp(1, 3) as i32;
    let t = togo_bucket(togo);
    let s = score_bucket(score_diff);
    let (c, near): (u8, &[u8]) = if half_left <= 120.0 {
        (2, &[])
    } else if quarter >= 4 && half_left <= 420.0 {
        (1, &[6])
    } else {
        match quarter {
            1 => (3, &[4]),
            2 => (4, &[3, 5]),
            3 => (5, &[4, 6]),
            4 => (6, &[5]),
            _ => (0, &[]),
        }
    };
    // Three scores or more has its own rows (22+ points, quarter and late
    // rows only): the widest bucket pools up 15 with up 35, and real sides
    // run more the bigger the lead.
    let blowout = if score_diff.abs() >= 22 { Some(22 * score_diff.signum()) } else { None };
    let rows = || std::iter::once(c).chain(near.iter().copied()).chain(std::iter::once(0));
    for ss in blowout.into_iter().chain(std::iter::once(s)) {
        for cc in rows() {
            if let Some(&(rate, _)) = table.get(&(d, t, ss, cc)) {
                return rate;
            }
        }
    }
    for (cc, ss) in [(c, 0), (0, 0)] {
        if let Some(&(rate, _)) = table.get(&(d, t, ss, cc)) {
            return rate;
        }
    }
    if book == Book::Nfl { 0.58 } else { 0.5 }
}

/// Yards to go as the scorer writes them, whole yards and never under one:
/// the real tables count third and 1.3 as third and one, second and 10.4 as
/// second and ten.
fn official(togo: f64) -> f64 {
    togo.round().max(1.0)
}

/// How far each distance parts from its bucket's rate on second and third
/// down, on the log odds: second and 9 is thrown more than the bucket of 7
/// to 10 says, second and 10 less. Read before the clock takes over (not in
/// the late or two-minute rows), as it was measured.
static PASS_YARDS: LazyLock<HashMap<(i32, i32), f64>> = LazyLock::new(|| pass_yards(PASS_YARDS_CSV));
/// The same in college: third and 2 is a run far more often than third and
/// 3, both in the bucket of two and three.
static COLLEGE_PASS_YARDS: LazyLock<HashMap<(i32, i32), f64>> = LazyLock::new(|| pass_yards(COLLEGE_PASS_YARDS_CSV));

fn pass_yards(csv: &str) -> HashMap<(i32, i32), f64> {
    rows(csv).map(|r| ((r[0].parse().unwrap(), r[1].parse().unwrap()), r[2].parse().unwrap())).collect()
}

/// The play-action model's parts: log odds by (down, togo bucket), by
/// (score bucket, clock) and by field zone (yards from the end zone: 5, 10,
/// 20, 99).
struct PlayAction {
    down_togo: HashMap<(i32, i32), f64>,
    score_time: HashMap<(i32, i32), f64>,
    field: HashMap<i32, f64>,
}

static PLAY_ACTION: LazyLock<PlayAction> = LazyLock::new(|| {
    let mut t = PlayAction { down_togo: HashMap::new(), score_time: HashMap::new(), field: HashMap::new() };
    for r in rows(PLAY_ACTION_CSV) {
        let logit: f64 = r[3].parse().unwrap_or(0.0);
        match r[0] {
            "down_togo" => {
                t.down_togo.insert((r[1].parse().unwrap_or(1), r[2].parse().unwrap_or(10)), logit);
            }
            "score_time" => {
                let time = match r[2] {
                    "late" => 1,
                    "two_minute" => 2,
                    _ => 0,
                };
                t.score_time.insert((r[1].parse().unwrap_or(0), time), logit);
            }
            _ => {
                t.field.insert(r[1].parse().unwrap_or(99), logit);
            }
        }
    }
    t
});

/// How often real NFL offenses throw off a run fake here: the share of
/// dropbacks (screens in, RPOs out) by down and distance, score and clock,
/// and the field. Half of them on first and ten in a close game, under one
/// in fifty on third and long, one in twenty in the two-minute drill.
pub fn real_play_action_rate(down: u8, togo: f64, yardline_100: f64, score_diff: i32, clock: Clock) -> f64 {
    let t = &*PLAY_ACTION;
    let d = down.clamp(1, 3) as i32;
    let c = match clock {
        Clock::Normal => 0,
        Clock::Late => 1,
        Clock::TwoMinute => 2,
    };
    let zone = if yardline_100 <= 5.0 {
        5
    } else if yardline_100 <= 10.0 {
        10
    } else if yardline_100 <= 20.0 {
        20
    } else {
        99
    };
    let x = t.down_togo.get(&(d, togo_bucket(official(togo)))).copied().unwrap_or(-1.3)
        + t.score_time.get(&(score_bucket(score_diff), c)).copied().unwrap_or(0.0)
        + t.field.get(&zone).copied().unwrap_or(0.0);
    1.0 / (1.0 + (-x).same_exp())
}

/// The real coaches' fourth-down fit (`fourth_calls.py`): the log odds of
/// going by the spot and by the score and the clock, NFL then FBS.
struct GoCalls {
    /// By yards to go (`GO_KNOTS`) and zone (`GO_ZONES`).
    spot: [[f64; 13]; 9],
    /// By lead (`GO_LEADS`), time (`go_time`), whether the spot is within a
    /// kick (38 yards) and whether it is long (past five to go).
    clock: [[[[f64; 2]; 2]; 12]; 10],
    /// A timeout of its own about 1.5, down one score in the last 5:00.
    timeout: f64,
}

/// The exact yards to go each distance step of the fit stands for: a fourth
/// and 1 in the book is a yard and a half and less, a fourth and 2 one and a
/// half to two and a half. The rate falls along a bend, so a step sits a
/// little short of its band's middle; set so each band of the engine's own
/// fourth downs goes at the fit's rate for it.
const GO_KNOTS: [f64; 9] = [0.75, 1.85, 2.85, 3.9, 4.95, 6.35, 8.9, 12.5, 19.0];
const GO_ZONES: [f64; 12] = [4.0, 10.0, 20.0, 27.0, 32.0, 35.0, 38.0, 42.0, 50.0, 60.0, 70.0, 85.0];
const GO_LEADS: [i32; 9] = [-17, -12, -9, -4, -1, 0, 3, 8, 16];

static GO_CALLS: LazyLock<[GoCalls; 2]> = LazyLock::new(|| {
    let mut t = [(); 2].map(|_| GoCalls { spot: [[0.0; 13]; 9], clock: [[[[0.0; 2]; 2]; 12]; 10], timeout: 0.0 });
    for r in rows(GO_CALLS_CSV) {
        let at = |i: usize| r[i].parse::<usize>().unwrap();
        let v: f64 = r[6].parse().unwrap();
        let t = &mut t[(r[0] == "fbs") as usize];
        match r[1] {
            "spot" => t.spot[at(2)][at(3)] = v,
            "clock" => t.clock[at(2)][at(3)][at(4)][at(5)] = v,
            _ => t.timeout = v,
        }
    }
    t
});

/// The fit's time step: the first quarter, the second to 2:00, to 0:40 and
/// its end, the third, and the fourth to 10:00, 7:00, 5:00, 3:30, 2:00, 1:00
/// and its end. Overtime reads the fourth quarter by the time it has left.
fn go_time(quarter: u8, half_left: f64) -> usize {
    match quarter {
        0 | 1 => 0,
        2 => 1 + (half_left <= 120.0) as usize + (half_left <= 40.0) as usize,
        3 => 4,
        _ => 5 + [600.0, 420.0, 300.0, 210.0, 120.0, 60.0].iter().filter(|&&s| half_left <= s).count(),
    }
}

/// How often real coaches go for it on this fourth down, as log odds: by the
/// exact yards to go, the spot, the score, the quarter and its clock, and
/// late, down one score, their own timeouts (nflverse NFL and cfbfastR FBS
/// 2021-25, `fourth_go_calls.csv`). Every college and high school level
/// reads FBS's, the only one with a real clock on file. The old table took
/// ten-yard spots, bands of yards to go and the score, with every quarter in
/// one: a side down two scores went for it in the first quarter as real
/// ones do in the fourth, a side down two with a minute left kicked or
/// punted as in the first, and fourth and 1.3 read as fourth and 2 or 3.
pub fn real_fourth_go(
    togo: f64,
    yardline_100: f64,
    lead: i32,
    quarter: u8,
    half_left: f64,
    timeouts: f64,
    college: bool,
) -> f64 {
    let t = &GO_CALLS[college as usize];
    let y = yardline_100.clamp(1.0, 99.0);
    let zone = GO_ZONES.iter().filter(|&&e| y > e).count();
    // The log odds run straight between the steps' distances, and on past
    // the shortest.
    let k = GO_KNOTS[1..8].iter().filter(|&&e| togo > e).count();
    let f = ((togo.max(0.1) - GO_KNOTS[k]) / (GO_KNOTS[k + 1] - GO_KNOTS[k])).min(1.0);
    let spot = t.spot[k][zone] + f * (t.spot[k + 1][zone] - t.spot[k][zone]);
    let time = go_time(quarter, half_left);
    let score = GO_LEADS.iter().filter(|&&e| lead > e).count();
    let near = (y <= 38.0) as usize;
    let long = clamp01((togo - GO_KNOTS[4]) / (GO_KNOTS[5] - GO_KNOTS[4]));
    let c = &t.clock[score][time][near];
    let own = if time >= 8 && (3..=4).contains(&score) { t.timeout * (timeouts - 1.5) } else { 0.0 };
    spot + c[0] + long * (c[1] - c[0]) + own
}

/// `real_fourth_go` as a rate.
pub fn real_fourth_go_share(
    togo: f64,
    yardline_100: f64,
    lead: i32,
    quarter: u8,
    half_left: f64,
    timeouts: f64,
    college: bool,
) -> f64 {
    1.0 / (1.0 + (-real_fourth_go(togo, yardline_100, lead, quarter, half_left, timeouts, college)).same_exp())
}

fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// How often real coaches go for it on fourth down in overtime with a field
/// goal in range, by what the possession needs and the yards to go
/// (`overtime_calls.json`, `overtime_calls.py`: FBS 2018-2025, 253 games,
/// and the NFL 2012-2025). First in a round, with the other side still to
/// answer, college coaches go on fourth and 1 four times in five (13 of 16)
/// and past it one in nine (9 of 85). Level with any score winning, they
/// kick: in college 2 of 6 go on fourth and 1 and 4 of 56 past it, in the
/// NFL 1 of 11 and none of 40. Behind by a field goal at most, college
/// coaches kick (1 of 27 go); NFL coaches go on fourth and 1 or 2 (5 of 7)
/// and kick past it (none of 11). High school has no play by play on file
/// and reads college's.
pub fn overtime_go_habit(ball: super::calling::OvertimeBall, togo: f64, level: crate::player::Level) -> f64 {
    use super::calling::OvertimeBall as B;
    let nfl = level == crate::player::Level::NFL;
    let by = |short: bool, rates: [f64; 2]| if short { rates[0] } else { rates[1] };
    match ball {
        B::First => by(togo <= 1.5, [0.81, 0.11]),
        B::AnyScoreWins if nfl => by(togo <= 1.5, [0.09, 0.02]),
        B::AnyScoreWins => by(togo <= 1.5, [0.33, 0.07]),
        B::MustScore if nfl => by(togo <= 2.5, [0.71, 0.04]),
        B::MustScore => 0.04,
    }
}

static TWO: LazyLock<[HashMap<(i32, i32), f64>; 2]> = LazyLock::new(|| {
    [TWO_CSV, COLLEGE_TWO_CSV]
        .map(|csv| rows(csv).map(|r| ((r[0].parse().unwrap(), r[1].parse().unwrap()), r[2].parse().unwrap())).collect())
});

/// The real share of tries that go for two (engine gaps item 19), by the
/// score after the touchdown (the scoring side's lead) and the time: the
/// first half, the third quarter, the fourth with more than 7:00 left and
/// the last 7:00. A score too rare in its time to count (under 8 tries)
/// reads the time before it; 1.5% where none has it. Overtime reads the
/// last 7:00. College reads real FBS teams' habit (2022-2025, 6.7% of
/// tries in regulation), every other level the NFL's (2021-2025, 9.8%):
/// college staffs go for two less (realism audit item 19: on the NFL's
/// habit world seed 321's FBS teams went for two on 10.3% of tries, 0.38 a
/// team game against a real 0.15 to 0.26, which took finals off 7 and 3).
/// High school has no real table yet and reads the NFL's.
pub fn real_two_point_habit(level: crate::player::Level, diff_after_td: i32, quarter: u8, game_left: f64) -> f64 {
    let time = match quarter {
        1 | 2 => 0,
        3 => 1,
        4 if game_left > 420.0 => 2,
        _ => 3,
    };
    let d = diff_after_td.clamp(-25, 25);
    let table = &TWO[level.is_college() as usize];
    (0..=time).rev().find_map(|t| table.get(&(t, d)).copied()).unwrap_or(0.015)
}

/// Keyed by (the offense's, the quarter, the margin, the down, the play, the
/// time), -1 where a row reads any.
type TimeoutKey = (bool, u8, i8, i8, i8, u8);

static TIMEOUTS: LazyLock<HashMap<TimeoutKey, f64>> = LazyLock::new(|| {
    rows(TIMEOUT_CSV)
        .map(|r| {
            let n = |i: usize| r[i].parse::<i8>().unwrap();
            ((r[0] == "off", n(1) as u8, n(2), n(3), n(4), n(5) as u8), r[6].parse().unwrap())
        })
        .collect()
});

/// The time bin of the timeout table: 7:00-5:00 left in the half is 0, then
/// 5:00-4:00, 4:00-3:00, 3:00-2:30, 2:30-2:00, 2:00-1:40, 1:40-1:00,
/// 1:00-0:25 and 0:25-0 (each bin's upper bound counted in it); none
/// before 7:00. Without a two-minute stop in the book (high school, college
/// before 2024) nobody waits for one, so 2:30-2:00 reads 3:00-2:30 (real
/// NFL sides let the clock run to the warning; proposed, not confirmed).
fn timeout_bin(half_left: f64, warning: bool) -> Option<u8> {
    const EDGES: [f64; 9] = [300.0, 240.0, 180.0, 150.0, 120.0, 100.0, 60.0, 25.0, 0.0];
    if half_left > 420.0 {
        return None;
    }
    let bin = EDGES.iter().position(|&e| half_left > e).unwrap_or(8) as u8;
    Some(if bin == 4 && !warning { 3 } else { bin })
}

/// The real NFL defense's timeout after a play that leaves the clock
/// running, the offense now at `next_down` with `lead` points: in the
/// fourth quarter only behind or tied, by how far it trails (tied, 1-8,
/// 9-16, 17 or more) and whether the offense has a new set of downs; in the
/// second at any score, by the next down and whether the play was a run (an
/// offense running late in the half is playing it out). Real NFL 2021-25
/// with 1:00-0:25 left: a defense down 1-8 stops it after 98-100% of such
/// plays, down 17 or more after 5-7%; before the half after 5-9% of plays
/// that leave a first down and 35-56% that leave a third.
pub fn real_defense_timeout(quarter: u8, half_left: f64, lead: i32, next_down: u8, run: bool, warning: bool) -> f64 {
    let Some(t) = timeout_bin(half_left, warning) else { return 0.0 };
    let key = match quarter {
        4 if lead >= 0 => {
            let margin = match lead {
                0 => 0,
                1..=8 => 1,
                9..=16 => 2,
                _ => 3,
            };
            (false, 4, margin, if next_down <= 1 { 1 } else { 2 }, -1, t)
        }
        2 => (false, 2, -1, next_down.clamp(1, 3) as i8, run as i8, t),
        _ => return 0.0,
    };
    TIMEOUTS.get(&key).copied().unwrap_or(0.0)
}

/// The real NFL offense's timeout in the hurry-up after a play that leaves
/// the clock running, one that stops it (called within 15 s of the snap),
/// by the time left: real NFL 2021-25 behind or tied in the fourth quarter,
/// 3% of such plays from 2:00 to 1:40, 13% to 1:00, 45% to 0:25 and 76%
/// after, under 1% before 2:00; in the second quarter 1%, 8%, 53% and 84%
/// (its count mixes in offenses playing the half out, which call none, so
/// a drive going for points calls them a little more; proposed, not
/// confirmed). Overtime reads the fourth quarter.
pub fn real_offense_timeout(quarter: u8, half_left: f64, warning: bool) -> f64 {
    let Some(t) = timeout_bin(half_left, warning) else { return 0.0 };
    let q = if quarter == 2 { 2 } else { 4 };
    TIMEOUTS.get(&(true, q, -1, -1, -1, t)).copied().unwrap_or(0.0)
}

/// The last drive's fits (`last_drive.py`), log odds at each spot of
/// `DRIVE_SPOTS`.
struct LastDrive {
    /// By level (NFL, FBS), need (`drive_need`) and time band.
    pass: [[[[f64; 7]; 5]; 4]; 2],
    /// By need (tied, down one or two, down three) and time band.
    defense: [[[f64; 7]; 5]; 3],
    /// By whether the defense has a timeout left and time band.
    kneel: [[[f64; 7]; 5]; 2],
}

/// The yards from the end zone each column of the fits stands for, and the
/// time bands' lower bounds, for the calls and for the clock.
const DRIVE_SPOTS: [f64; 7] = [5.0, 15.0, 25.0, 34.0, 42.0, 53.0, 75.0];
const DRIVE_CALLS: [f64; 4] = [180.0, 120.0, 80.0, 40.0];
const DRIVE_CLOCK: [f64; 4] = [120.0, 80.0, 45.0, 20.0];

static LAST_DRIVE: LazyLock<LastDrive> = LazyLock::new(|| {
    let mut t = LastDrive { pass: [[[[0.0; 7]; 5]; 4]; 2], defense: [[[0.0; 7]; 5]; 3], kneel: [[[0.0; 7]; 5]; 2] };
    for r in rows(LAST_DRIVE_CSV) {
        let at = |i: usize| r[i].parse::<usize>().unwrap();
        let (need, time, spot) = (at(2), at(3), at(4));
        let v: f64 = r[5].parse().unwrap();
        match r[0] {
            "pass" => t.pass[(r[1] == "fbs") as usize][need][time][spot] = v,
            "defense" => t.defense[need][time][spot] = v,
            _ => t.kneel[need][time][spot] = v,
        }
    }
    t
});

/// What the side with the ball needs: 0 tied, 1 down one or two (a field
/// goal wins both), 2 down three (it ties), 3 down four to eight.
fn drive_need(lead: i32) -> usize {
    match lead {
        0.. => 0,
        -2..=-1 => 1,
        -3 => 2,
        _ => 3,
    }
}

fn drive_band(left: f64, bands: &[f64; 4]) -> usize {
    bands.iter().position(|&b| left > b).unwrap_or(4)
}

/// A fit's row read at a spot, straight between its columns.
fn at_spot(row: &[f64; 7], spot: f64) -> f64 {
    let s = spot.clamp(DRIVE_SPOTS[0], DRIVE_SPOTS[6]);
    let k = DRIVE_SPOTS[1..6].iter().position(|&x| s <= x).unwrap_or(5);
    let f = (s - DRIVE_SPOTS[k]) / (DRIVE_SPOTS[k + 1] - DRIVE_SPOTS[k]);
    row[k] + f * (row[k + 1] - row[k])
}

fn odds_share(x: f64) -> f64 {
    1.0 / (1.0 + (-x).same_exp())
}

/// How far real offenses tied or down one score with `left` seconds of the
/// game to play, five minutes or less, lean from the pass rate table by
/// where the ball is, on the log odds: in the kicker's range when a field
/// goal wins they run it (NFL sides tied or down one or two threw 5% to 25%
/// of such snaps from inside the 30 in the last 80 seconds, the table says
/// 75% to 85%), short of it they throw nearly every down. `spot` is the
/// yards to go to the end zone, moved by how much farther or nearer his
/// kicker's range is than the level's typical one.
pub fn last_drive_pass(lead: i32, left: f64, spot: f64, college: bool) -> f64 {
    at_spot(&LAST_DRIVE.pass[college as usize][drive_need(lead)][drive_band(left, &DRIVE_CALLS)], spot)
}

/// How often a real NFL defense with a timeout left stops the clock after a
/// play in the last three minutes, the offense tied or down three or less
/// and now `spot` yards out: two times in three once the offense is in the
/// kicker's range, seldom before.
pub fn last_drive_timeout(lead: i32, left: f64, spot: f64) -> f64 {
    odds_share(at_spot(&LAST_DRIVE.defense[drive_need(lead).min(2)][drive_band(left, &DRIVE_CLOCK)], spot))
}

/// How often a real NFL offense in range of the winning field goal kneels
/// on first to third down of the last two minutes: it centers the ball and
/// risks nothing.
pub fn last_drive_kneel(stops: bool, left: f64, spot: f64) -> f64 {
    odds_share(at_spot(&LAST_DRIVE.kneel[stops as usize][drive_band(left, &DRIVE_CLOCK)], spot))
}

static WP: LazyLock<HashMap<(i32, i32, i32), f64>> = LazyLock::new(|| {
    rows(WP_CSV)
        .map(|r| ((r[0].parse().unwrap(), r[1].parse().unwrap(), r[2].parse().unwrap()), r[3].parse().unwrap()))
        .collect()
});

/// The offense's win probability from score, game seconds left and field
/// position (nflfastR's model, averaged). Used by coaches' clock and fourth
/// down judgment, and for the win-probability graph.
pub fn win_probability(score_diff: i32, game_seconds_left: f64, yardline_100: f64) -> f64 {
    let s = (score_diff.div_euclid(4) * 4).clamp(-28, 28);
    let g = ((game_seconds_left.clamp(0.0, 3599.0) as i32) / 300) * 300;
    let y = ((yardline_100.clamp(0.0, 99.0) as i32) / 25).min(3);
    for (ds, dg) in [(0, 0), (0, 300), (0, -300), (4, 0), (-4, 0), (0, 600)] {
        if let Some(&w) = WP.get(&(s + ds, g + dg, y)) {
            return w;
        }
    }
    // Outside the table: a logistic on the margin per remaining possession.
    let poss = (game_seconds_left / 330.0).max(0.4);
    1.0 / (1.0 + (-(score_diff as f64) / (4.5 * poss.sqrt())).same_exp())
}
