//! The game (topics 4-9): downs, the clock, scoring, penalties, overtime,
//! substitutions, fatigue, injuries, momentum and play calling, snap by
//! snap. Every game is reproducible from its seed (topic 9.2).

use super::books::Rouge;
use super::calling::{self, FourthDown, Memory, Situation};
use super::experiment;
use super::first_look::{self, Look, LookWhy, Tag};
use super::fouls;
use super::garbage;
use super::geom::{FieldGuard, V2, goal, mid, v2};
use super::kicking::{self, KickTeams};
use super::live::{
    self, Ask, CloseCall, Control, Input, Officiating, Pending, Replay, Reviewer, StopCtx, Tempo, TossChoice, View,
};
use super::playbook::*;
use super::pull::{self, Change, Offer, Span, Today, Why};
use super::roster::*;
use super::roster_fit;
use super::rules::{FirstDownStop, Overtime, Rules};
use super::scrimmage::{self, DSlot, Drill, KeepSnap, Snap, SnapResult};
use super::sideline;
use super::sim::{
    ClockRun, Conditions, Crew, Foul, FoulKind, Frame, Injury, InjuryKind, LooseEnd, Mood, Notes, TACKLE_DOWN,
};
use super::standing::{Excuse, Standing};
use super::stats::*;
use super::tables::{self, Book};
use super::wants_ball::{Answer, Wait};
use super::week::WeekPlan;
use crate::attributes::Attr;
use crate::calendar::sky::{Resume, Sky};
use crate::player::Level;
use crate::positions::Position;
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::spots::{self, Spot, best_order, fill_in};

/// The defense's plan keeping a usage promise (`roster::Keep`; proposed,
/// not confirmed): a four-man rush becomes a stunt with the man promised
/// to be freed up 42 in 100 times, and a blitz with the man promised to be
/// sent on half the four-man calls: enough that a game gives him 1 in 4
/// (the agreed floor) in 3 of every 4 games (`tests/usage.rs`; on 2,000
/// games of its teams 90% for the freed man, 2026-12-08; on its 200 games
/// 89% for the sent linebacker, 2026-12-21). It was 33 in 100 until the
/// inside rushers and blitzers lane: coordinators call fewer linebacker
/// blitzes now (`calling::BLITZ_LB`), and the plan's own lean makes up his
/// share (66% of games kept at 33). Deep calls lean half again as much
/// toward the man promised shots.
pub const FREE_UP: f64 = 0.42;
pub const SEND: f64 = 0.5;
pub const SHOTS_LEAN: f64 = 0.5;

/// The calls' lean for the rest of the plan's settings (lane N2; proposed,
/// not confirmed): 6 points more passing for the quarterback promised his
/// throws, play action, screens and the quick game half again or double,
/// the gun or under center a quarter more, the run family promised double,
/// the quarterback's designed runs two and a half times, jet sweeps
/// treble, seven-man protections double.
pub const PASS_LEAN: f64 = 0.06;
pub const PA_LEAN: f64 = 1.0;
pub const GUN_LEAN: f64 = 0.25;
pub const FAMILY_LEAN: f64 = 2.0;
pub const QB_RUNS_LEAN: f64 = 1.5;
pub const SCREENS_LEAN: f64 = 1.0;
pub const QUICK_LEAN: f64 = 0.6;
pub const JET_LEAN: f64 = 2.0;
pub const PROTECT_LEAN: f64 = 1.0;

/// How much more the offense calls deep shots for the man your word promised
/// them, while he can go (`up`), in the game and on the sheet it drafts.
pub(crate) fn shots_lean(prep: &super::roster::Prep, up: impl Fn(u32) -> bool) -> f64 {
    if prep.keep.shots.iter().any(|&id| up(id)) { SHOTS_LEAN } else { 0.0 }
}

/// The calls' lean for your promises on usage (lane N2), from the men
/// promised who can go (`up`): nothing for a plan without one. The game's
/// calls and the sheet they are drafted to read the same one.
pub(crate) fn plan_lean(prep: &super::roster::Prep, up: impl Fn(u32) -> bool) -> calling::Lean {
    let k = &prep.keep;
    // Your own goal line offense (section 6b) asks for its heavy sets.
    let mut l = calling::Lean { goal_line: prep.package(3).is_some(), ..Default::default() };
    if k.is_empty() {
        return l;
    }
    let any = |ids: &[u32]| ids.iter().any(|&id| up(id));
    if k.pass {
        l.pass = PASS_LEAN;
    }
    l.pass -= k.run as f64;
    if k.play_action {
        l.play_action = PA_LEAN;
    }
    l.gun = GUN_LEAN * k.backfield as f64;
    l.personnel = match k.personnel {
        21 => Some(Personnel::P21),
        12 => Some(Personnel::P12),
        13 => Some(Personnel::P13),
        22 => Some(Personnel::P22),
        11 => Some(Personnel::P11),
        10 => Some(Personnel::P10),
        _ => None,
    };
    l.family = k.family.map(|f| FAMILY_LEAN * f as f64);
    l.qb_runs = match k.qb_runs {
        1 => QB_RUNS_LEAN,
        -1 => -1.0,
        _ => 0.0,
    };
    if any(&k.screens) {
        l.screens = SCREENS_LEAN;
    }
    if any(&k.quick) {
        l.quick = QUICK_LEAN;
    }
    if any(&k.gadget) {
        l.jet = JET_LEAN;
    }
    if k.protect {
        l.protect = PROTECT_LEAN;
    }
    l
}

/// The quarterback's freedom at the line (plays and tactics 3.3): from a
/// kill call (two plays in the huddle) up, and full audibles (the staff's
/// own lines). A promise of either sets him at least there.
pub const KILL_FREEDOM: f64 = 0.35;
pub const FULL_FREEDOM: f64 = 0.7;

/// His freedom at the line and the chance he sees and gets a check across:
/// his coach's trust (a promise of a kill call or full audibles sets him at
/// least there), then his Play Recognition and Football IQ, less a road
/// crowd.
fn at_the_line(team: &GameTeam, qp: &GamePlayer, crowd: f64) -> (f64, f64) {
    let mut freedom = clamp(0.85 - 0.035 * team.staff.strictness + 0.04 * qp.experience.min(5.0), 0.1, 0.95);
    if let Some(&(_, lv)) = team.prep.keep.freedom.iter().find(|x| x.0 == qp.id) {
        freedom = freedom.max(if lv >= 3 { FULL_FREEDOM } else { KILL_FREEDOM });
    }
    let iq = 0.5 * qp.a(Attr::PlayRecognition) + 0.5 * qp.a(Attr::FootballIq);
    (freedom, clamp((iq - 40.0) / 50.0, 0.05, 0.95) * line_noise(crowd))
}

/// A road crowd drowns out checks at the line: hand signals carry fewer of
/// them.
fn line_noise(crowd: f64) -> f64 {
    1.0 - 0.5 * crowd
}

/// How much of what he could kill on their two-deep share he does: the rest
/// has an extra man in the box he counts or no second play in the huddle
/// (0.63 and 0.60 on two worlds' NFL clubs; proposed, not confirmed).
const KILL_TAKEN: f64 = 0.62;

/// The share of throws called on a kill down (`calling::kill_down`) his
/// quarterback will take to a run with the check against two high on
/// (`CHECKS`' last), from how often this defense plays two deep (`two`).
pub(crate) fn kill_share(team: &GameTeam, qp: &GamePlayer, checks: u8, two: f64, crowd: f64) -> f64 {
    let (freedom, sees) = at_the_line(team, qp, crowd);
    if checks >> 3 & 1 == 0 || freedom < KILL_FREEDOM { 0.0 } else { KILL_TAKEN * two * sees }
}

/// Who lines up where on a snap: the offense by role, the defense by slot.
type Lineup = (Vec<(ORole, usize)>, Vec<(DSlot, usize)>);

/// Seconds from the end of a play until the ball is spotted (and the chains
/// set) and the referee's ready signal starts a stopped clock again
/// (proposed, not confirmed).
const BALL_SPOTTED: f64 = 7.0;
/// Seconds the NFL game clock runs past the end of a play that stops it,
/// before the official's signal stops it (minor bug 254). The engine's
/// incompletions took 3.7 s of game clock snap to snap and its touchdowns
/// 4.2, against nflverse's 5.0 and 5.9 (2021-25), so a stopped play was
/// followed by the next snap 12.6 s later in normal time (real 15.2), 6.0
/// late in a half (8.4) and 4.1 in the two-minute drill (5.4), and teams ran
/// 63.4 plays a game (61.9). With it: 4.95 s after an incompletion, 5.4 in
/// the two-minute drill, 14.0 and 7.4 in normal and late time (short still
/// because too few plays end out of bounds, the route and run paths of
/// minor bug 253 and S6.2), 61.9 plays a team game and 23.6 points (24.5
/// before, real 22.5), `match_check nfl 2000`. High school keeps none: no
/// snap-to-snap data says how long its takes. Proposed, not confirmed.
const NFL_WHISTLE: f64 = 1.3;
/// The same in college: real FBS incompletions take 5.8 seconds of clock
/// from snap to snap (`college_clock.json`), the engine's took 3.95.
/// None on a touchdown, whose clock stops at the goal line: 4.6 seconds,
/// the engine's 4.5. Proposed, not confirmed.
const COLLEGE_WHISTLE: f64 = 1.7;
/// College offenses between snaps with the clock running, in seconds from
/// the end of a play: a usual snap and a hurried one, each with its spread
/// (`guide::habit_pace` says how often one is hurried). Real FBS snaps come
/// 32.5 and 21 seconds after the end of the last play as the official
/// scorer stamps it, about 3 seconds after the engine's end of it
/// (`college_clock.json`). Proposed, not confirmed.
const COLLEGE_SNAP: (f64, f64) = (35.6, 3.5);
const COLLEGE_HURRY: (f64, f64) = (24.0, 5.0);
/// After a first down a college offense hurries more (the clock then runs
/// 2.7 seconds less to its next snap), after any other play less; two scores
/// behind in the fourth quarter it hurries more. On the log odds; proposed,
/// not confirmed.
const HURRY_FIRST: f64 = 0.85;
const HURRY_OTHER: f64 = -0.35;
const HURRY_BEHIND: f64 = 0.6;
/// The rules of 2006 (`Rules::quick_change`): seconds of clock from the ready
/// signal to the first snap after the ball changed hands. In 2006 plays after
/// punts, kickoffs and interceptions took 8.2, 9.5 and 10.8 more seconds of
/// clock than in 2005 and 2007.
const CHANGE_READY: f64 = 9.5;
/// The same after an NFL kick, on the kicks' own clock: field goals 3.93 s
/// (real 3.98), returned kickoffs 5.85 (5.97) and punts 9.0 (9.4), nflverse
/// 2025-26. Proposed, not confirmed.
const KICK_WHISTLE: f64 = 0.8;

/// A typical man's chance to false start on a snap, before the noise, the
/// crew, tiredness and the calls (`Game::false_start_chance`). It was
/// 0.00162 until his typical man was the league's own (`Crew::standard`),
/// which took NFL false starts from 1.09 to 1.25 a team game (real 1.13).
/// Proposed, not confirmed.
const FALSE_START: f64 = 0.00147;

/// A man's game-to-game form, rating points of sd at Consistency 10 (minor
/// bug 287; proposed, not confirmed).
const FORM_SD: f64 = 3.0;

/// How edges rotate on fatigue (bug 358): the energy line he comes out
/// under, and the points of rating a coach gives up per unit of energy
/// under it to spell him (60 for every other spot). At 0.84 and 60 the
/// best edges played 88-90% of the team's snaps and AI teams used 3.2
/// edges a season; real NFL edges are 3.84 a team season, median 47% and
/// the 90th percentile 77% of team snaps (nflverse 2018-25, 200+ snaps).
/// At 0.90 and 600 the top 1% of sack seasons play 79% and the top 10%
/// 76% of team snaps (real 77% and 74%), the 90th percentile edge 79%.
/// Teams still use 3.1 edges with 200+ snaps a season, since fatigue alone
/// brings the fourth edge on rarely (bug 368: real staffs rotate the line
/// by plan). A user's own rotation plan (G15) still overrides it.
/// Proposed, not confirmed.
const EDGE_LINE: f64 = 0.90;
const EDGE_ALLOW: f64 = 600.0;

/// The staff's rotation of the inside line (engine gaps item 29, the
/// tackles' side of bug 368). Fatigue alone never rotated them: a tired
/// starter sits only for a backup above the same energy line, and once the
/// whole room is under it nobody is fresh, so the top two tackles played
/// 82% and 74% of snaps however the line or the allowance was set (bug 368's
/// sweep; this lane's, up to 0.99 and 9,000 points). Real staffs rotate the
/// tackles by plan, in waves. Each man's planned share of the room's snaps
/// falls off as e^(-gap / `DT_WAVE_SPREAD`) with his rating gap to the best
/// man, and on each snap the men furthest behind their share go in, a man on
/// the field staying `DT_WAVE_STAY` snaps longer, so they come in waves.
/// The energy rule still spells a man who is spent. Real NFL tackles in a
/// team game, ranks 1-4 (nflverse snap counts 2021-25, DT and NT): 68%,
/// 50%, 31%, 16%; on 4-3 teams (ends listed DE, 2023-24) 68%, 54%, 36%, 23%.
/// Proposed, not confirmed.
const DT_WAVE_SPREAD: f64 = 40.0;
const DT_WAVE_STAY: f64 = 2.0;

/// The passing-down front (the nickel and dime sacks lane, 2026-12-22): how
/// often a real NFL defense has a third edge on for its second tackle, by
/// five or six backs and the down (`calling::package_down`: early, third
/// and fourth with 1-2, 3-6 and 7 or more to go). nflverse participation
/// 2023-25 by PFF position, `data/real-world/package_rush.json`
/// (`edge_inside`). An edge listed behind the tackles used to share their
/// snaps on every down alike: the clubs of two built worlds had one at
/// tackle on 33% of early nickel dropbacks (real 8%) and no more often on
/// third and 7 or more (real 36%).
const EDGE_INSIDE: [[f64; 4]; 2] = [[0.069, 0.083, 0.229, 0.317], [0.291, 0.32, 0.355, 0.371]];
/// How far the staff's own men move it on the log odds, a point of
/// `inside_rush` between the spare edge and the tackle he would replace.
/// Proposed, not confirmed.
const EDGE_INSIDE_LEAN: f64 = 0.15;

/// How fast a tackle's planned share falls with his gap as a pass rusher
/// (`inside_rush`) to the room's best on a passing down (`line_waves`).
/// Real tackles on the field on third and 7 or more had hit the passer 11%
/// more often in their other games than the ones on for first and second
/// down, and weigh 4 pounds less (nflverse 2023-25). Proposed, not
/// confirmed.
const PASS_WAVE_SPREAD: f64 = 12.0;

/// What a man gives as a pass rusher from inside, as the engine pays it
/// (`Sim::rush_power`, `Sim::engage`): his best move, and his first step
/// off the ball at his weight, so a staff can set a tackle and an edge
/// beside each other.
fn inside_rush(level: crate::player::Level, p: &GamePlayer) -> f64 {
    let speed = 0.4 * p.a(Attr::FinesseRush)
        + 0.2 * p.a(Attr::Speed)
        + 0.15 * p.a(Attr::Acceleration)
        + 0.15 * p.a(Attr::Flexibility)
        + 0.1 * p.a(Attr::HandUse);
    let power = 0.4 * p.a(Attr::PowerRush)
        + 0.15 * p.a(Attr::LowerBody)
        + 0.1 * p.a(Attr::Strength)
        + 0.15 * p.a(Attr::HandUse)
        + 0.1 * p.a(Attr::Balance)
        + 0.1 * p.a(Attr::BlockShedding)
        + (p.weight - 280.0) * 0.08;
    let finesse = 0.45 * p.a(Attr::FinesseRush)
        + 0.25 * p.a(Attr::Agility)
        + 0.2 * p.a(Attr::HandUse)
        + 0.1 * p.a(Attr::BlockShedding);
    let body = |pos| super::synthetic::typical_body(level, pos).1;
    let over = p.weight - body(p.position);
    let two_gap = if p.position == Position::DT { super::sim::TWO_GAP } else { 0.0 };
    let heft = 0.64 * over + two_gap * over.max((body(Position::EDGE) - body(p.position)).min(0.0));
    0.8 * speed.max(power).max(finesse) + 0.2 * (p.a(Attr::Acceleration) - heft)
}

/// What a kickoff coverage man is picked on: Speed, Tackling and Block
/// Shedding (realism audit item 3). It was 0.4, 0.35 and 0.25 with a
/// starter counted 10 points less, and Block Shedding is a lineman's
/// rating: on world seed 321's NFL clubs edges made 24% of the tackles on
/// kicks and tackles 7%, 31% of them by men who start on defense, and the
/// best edges and tackles added 10 to 16 tackles a season there. Real
/// coverage units are linebackers, backs, receivers and tight ends off the
/// bench. Now edges make 14% and tackles 3%, starters 17% (linebackers and
/// corners: the punt team's, and the third linebacker and the nickel, who
/// are bench men to the depth chart), and the best linemen none. Proposed,
/// not confirmed.
const KICK_COVER: [f64; 3] = [0.6, 0.3, 0.1];
/// How many points worse at it a backup must be before a starter takes his
/// place on a kickoff or kickoff return unit (10 before; the same audit
/// item). At 20 a thin roster's best linebackers still covered kicks: on
/// the NFL test league, whose backups fall off steeply, the best one added
/// 16 tackles a season on kickoffs. At 30 a starter covers only when the
/// bench runs out of men who can (40 and over play the same games).
/// Proposed, not confirmed.
const KICK_UNIT_STARTER: f64 = 30.0;
/// How far a man who gave his word to play special teams goes ahead of a
/// backup as good at it: his coach asked for him by name (proposed, not
/// confirmed).
const KICK_UNIT_WORD: f64 = 15.0;

/// The play clock after an administrative stoppage such as a penalty,
/// from the ready signal (40 seconds otherwise, from the end of the play).
const ADMIN_PLAY_CLOCK: f64 = 25.0;

/// The half's last snap (engine gaps item 15, `Game::last_call`): no snap
/// can follow one with this much time or less, nor one with the clock
/// stopped, no timeouts and `LAST_STOPPED` or less. Kicks are tried from
/// up to `LONG_TRY` past the kicker's range, and a Hail Mary scores about
/// one time in fourteen (`HAIL_TD`; real NFL 2021-2025: 6.5% of 62 throws
/// of 35+ air yards on a half's last snap from 30-70 yards out, the
/// engine's 6.4%; proposed, not confirmed).
const LAST_SNAP: f64 = 6.0;
/// Seconds from the whistle to the snap on the clock play, the offense
/// rushing to the line to spike it or run its last play (engine gaps item
/// 15; proposed, not confirmed).
const CLOCK_PLAY: f64 = 7.0;

/// A kneel's time and the yard it loses (`scrimmage`'s kneel), and the
/// seconds a side running out the clock lets go by to the next snap (real
/// NFL kneels with no timeout between them are 37 s apart at the median,
/// 41 at the 75th percentile, nflverse 2022-24), for the sum of whether it
/// can kneel out the game (`Game::kneels_out`).
const KNEEL_PLAY: f64 = 1.0;
const KNEEL_LOSS: f64 = 1.0;
const RUN_DOWN: f64 = 38.0;
/// Seconds a sideline takes to call a timeout after the whistle (minor bug
/// 407; proposed, not confirmed).
const CALL_LAG: f64 = 3.0;
const LAST_STOPPED: f64 = 15.0;
/// Playing for the winning kick (`Game::plays_for_kick`): with more than 45 s
/// left every staff does from `KICK_PLAY_IN` yards out and none from
/// `KICK_PLAY_OUT`; later all do from `KICK_PLAY_CLOSE`, half at
/// `KICK_PLAY_LATE` and none past it. The clock stops with `KICK_STOP`
/// seconds left (real NFL: 2 to 4 s, nflverse 2016-25).
const KICK_PLAY_IN: f64 = 33.0;
const KICK_PLAY_OUT: f64 = 42.0;
const KICK_PLAY_CLOSE: f64 = 20.0;
const KICK_PLAY_LATE: f64 = 36.0;
const KICK_STOP: f64 = 3.0;
/// A staff's range sits this far inside where the kicker's leg carries it
/// (`Game::kicker_range`).
const RANGE_CARE: f64 = 6.0;
const LONG_TRY: f64 = 6.0;
const HAIL_TD: f64 = 0.07;
/// Inside this many yards out the last snap is fades to the end zone, not
/// a Hail Mary (real Hail Marys are 35+ air yard throws; proposed, not
/// confirmed).
const HAIL_FROM: f64 = 30.0;
/// How far short of the goal line a Hail Mary may come down when the side
/// throwing it is behind at the end of the game (`last_call`): past that it
/// calls the laterals (real NFL teams switch at about 60 yards out: from
/// 50-60 yards 13 deep shots and 2 laterals in five seasons, from 60-80
/// yards 4 and 13, nflverse 2021-2025; proposed, not confirmed).
const HAIL_SHORT: f64 = 5.0;

/// The fourth-down sums' read of the two teams (engine gaps item 20,
/// `Game::fourth_read`): the log odds a point of the matchup at the point of
/// attack, as the engine's own fourth downs answer to it; each level's real gross punt (NFL 46.5, FBS 42.3, FCS and below
/// 40.0 yards: the repo's college targets; high school 36) and the yards of
/// return and touchback it gives back (proposed, not confirmed, but the
/// real gross punts).
const CONV_EDGE: f64 = 0.01;
/// The passing half of the same read, on the log odds a point about the
/// level's typical starters: the passer's hand and head, his receivers'
/// routes and hands, the coverage, and the line against the rush, each as
/// the engine's own fourth downs answer to them, and the share of it with a
/// yard and a half or less to go, where most of them run (proposed, not
/// confirmed).
const CONV_QB: f64 = 0.014;
const CONV_TARGETS: f64 = 0.022;
const CONV_COVER: f64 = 0.043;
const CONV_RUSH: f64 = 0.009;
const CONV_SHORT: f64 = 0.6;
const PUNT_GROSS: [f64; 4] = [46.5, 42.3, 40.0, 36.0];
const PUNT_COST: f64 = 5.5;
/// A defense's timeout after a play that leaves the clock running is the
/// real NFL habit (`tables::real_defense_timeout`) moved on its odds by
/// this much a point of the staff's game management about its level's
/// norm: a sharper staff stops the clock more readily (proposed, not
/// confirmed; it was 0.4 + 0.03 a point in the fourth quarter and 0.16 +
/// 0.02 a point before halftime, on the raw rating).
const TIMEOUT_GM: f64 = 0.1;
/// A staff's fake punt rides on its read of the look (engine gaps item 21):
/// the share of punts where the return team shows it and the staff reads
/// it in the engine (0.156, `match_check nfl 2000`), and the lift that puts
/// the fakes at the real NFL rate a punt (0.93%; 0.66% at 1.66).
const LOOK_READ: f64 = 0.156;
const FAKE_LIFT: f64 = 2.34;
/// A staff's fake field goal (engine gaps item 21, `Game::fake_field_goal`):
/// the share of the tries it may fake at a coach's average boldness, about
/// one in 290 (real NFL 0.0044 fake field goals a team game, 2021-2025;
/// the engine 0.0031 at 0.003 and 0.0060 at 0.004 on seeds 1 and 2;
/// proposed, not confirmed).
const FAKE_FG: f64 = 0.0035;

/// The half's last snap's call (`Game::last_call`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    Kick,
    Kneel,
    Hail,
    Laterals,
    /// Fades to the end zone from inside `HAIL_FROM`.
    Shot,
    /// The last down too far out for a Hail Mary: a deep ball that takes the
    /// time left.
    Heave,
}
/// Pre-snap fouls (engine gaps lane EG5; proposed, not confirmed). The
/// snap count on third and fourth down lifts the line's false starts by
/// this share at home (real NFL 2021-25: x1.95 at home, x1.46 on the
/// road, where a crowd puts half the line on a silent count).
const CADENCE: f64 = 0.95;
/// The same under the NCAA's and the NFHS's books, where more offenses snap
/// on a clap or a sideline signal: real FBS 2023-24 false starts a snap on
/// third down 1.65 times first down's, against the NFL's 1.76 (cfbfastR,
/// FBS against FBS; EG5, proposed, not confirmed).
const CADENCE_COLLEGE: f64 = 0.66;
/// Of the defense's jumps, the share in the neutral zone before the snap
/// (a dead ball: neutral zone infraction, encroachment), without and with
/// a hard count; the rest are offside at the snap (real NFL 2021-25: 0.38
/// of 0.61 flagged jumps a team game offside).
const JUMP_EARLY: f64 = 0.3;
const JUMP_EARLY_HARD: f64 = 0.55;
/// The defense's twelfth man a snap (real NFL 0.083 flagged a team game),
/// and the share the crew whistles dead before the snap (real 49%; the
/// rest are on the field when it comes, a live ball).
const TWELVE_MEN: f64 = 0.00105;
const TWELVE_DEAD: f64 = 0.49;
/// Delay of game a snap before the down's share (real NFL a snap 0.0014 on
/// first down, 0.0022 on second, 0.0053 on third), and the offense's
/// alignment fouls (real 0.353 flagged a team game together).
const DELAY: f64 = 0.0033;
const FORMATION: f64 = 0.0059;
/// A coach punting from the other side's 30 to its 50 takes a delay of
/// game first to give his punter room, the more the closer he is: half the
/// time from the 33 in the NFL, the odds falling by e^0.2 a yard back (real
/// NFL 2021-25: 50% of punts from the 30-35, 26% from the 36-40, 10% from
/// the 41-45, 5% from the 46-50, 0.066 a team game). College and high
/// school coaches, whose whole punt team may leave at the snap, do it at
/// e^-0.8 the odds (real FBS 2023-24: 30%, 14%, 5% and 6%, 0.052 a team
/// game). Read on his game management (EG5; proposed, not confirmed).
const BACK_UP_MID: f64 = 33.0;
const BACK_UP_SLOPE: f64 = 0.2;
const BACK_UP_COLLEGE: f64 = 0.8;
/// The fouls before a kick (`kick_snap_foul`; EG5, proposed, not
/// confirmed). Real NFL 2021-25 a kick snap, read from the formation on
/// each no-play (nflverse): false starts 0.0128 before a punt, 0.0039
/// before a field goal and 0.0036 before a try; delays of game not backing
/// up a punt 0.0055, 0.0043 and 0.0036; the other side's jumps into the
/// neutral zone 0.0015, 0.0032 and 0.0028 (counted again for item 21, the
/// place kicks split by the play that came next). Each man's false start is his
/// scrimmage chance on first down times his unit's share: the punt team's
/// wings and gunners split out as on a scrimmage down, a field goal wall
/// set tight with no motion and no count. The jumps are a lineman's
/// scrimmage chance with no hard count times the unit's share: a field
/// goal rush timing the snap to block it, a punt return front mostly
/// holding up. The kicking unit's delay is the play clock running out on
/// it, read on the head coach's game management: most often on a punt,
/// the unit running on after a third-down stop with the play clock going,
/// least on a try, after the stoppage of a score.
const KICK_FALSE_PUNT: f64 = 0.77;
const KICK_FALSE_FG: f64 = 0.21;
/// The jumps (item 21): every jump the other side makes at a kick's snap,
/// before it or at it, a lineman's scrimmage chance with no hard count
/// times the kick's share: real NFL 2021-25 a kick snap 0.0048 before or
/// at a punt's, 0.0141 at a field goal's (the rush timing the snap to
/// block it) and 0.0083 at a try's (nflverse: neutral zone infractions,
/// encroachment and offside, flagged; 8,000 NFL test games 0.0048, 0.0144
/// and 0.0083). As on a scrimmage down (`JUMP_EARLY`) about three in ten
/// are in the neutral zone before the snap, a dead ball (real 16 of 51 on
/// punts, 17 of 76 on field goals, 17 of 51 on tries), and the rest
/// offside at the snap, a live-ball foul of the kick itself; under NFHS
/// rules all of it is encroachment, dead. Proposed, not confirmed.
const KICK_JUMP_PUNT: f64 = 0.25;
const KICK_JUMP_FG: f64 = 1.32;
const KICK_JUMP_TRY: f64 = 0.71;
const KICK_DELAY_PUNT: f64 = 0.0054;
const KICK_DELAY_FG: f64 = 0.0044;
const KICK_DELAY_TRY: f64 = 0.0032;
/// The snaps of a try that can draw a flag (item 21): after this many the
/// try goes off clean, so a run of fouls can't go on for ever.
const TRY_FLAGS: usize = 4;
/// What a kick's snap is for (`kick_snap_foul`).
#[derive(Clone, Copy, PartialEq)]
enum KickSnap {
    Punt,
    FieldGoal,
    Try,
}
/// A foul at a kick's snap (`kick_snap_foul`): one that kills the play
/// before it starts, or a man offside as the ball is snapped, a live-ball
/// foul of the kick itself (item 21).
enum SnapFlag {
    Dead(Foul),
    Live(Foul),
}
/// The hard count on fourth and short (`hard_count_gambit`; EG5, proposed,
/// not confirmed): a coach set to kick on fourth and 3 or less first leaves
/// his offense out with a hard count, this share of the time at his
/// level's typical game management. Real NFL 2021-25: 65 delays of game by
/// an offense on fourth and 3 or less before a kick, outside the punt's
/// back-up, 0.024 a team game, on 2,697 such kicks.
const GAMBIT: f64 = 0.037;
const GAMBIT_TOGO: f64 = 3.0;
/// The field a coach counts on from 15 yards on the kickoff, in yards back
/// from the receiving team's usual start (`Game::place_td_foul`): real NFL
/// kickoffs from the 50 start 3.9 yards farther back than from the 35 (89
/// and 17,784, nflverse 2019-25). In high school a kick from the other
/// team's 45 is often a touchback at the 20 where the usual one comes back
/// to the 27 (the engine's own games; no national count). Texas, whose
/// touchback is the 25, is read as college.
const TD_FOUL_KICKOFF: f64 = 3.9;
/// The same where a touchback on that kick comes out to the 20
/// (`Rules::touchback_from`, the NFL from 2026): the three real ones of 2026
/// all started there, 10.1 yards back from the 30.1 after a kick from the 35
/// (2,058; nflverse 2026 through week 15).
const TD_FOUL_KICKOFF_20: f64 = 10.1;
const TD_FOUL_KICKOFF_HS: f64 = 8.0;
/// A flag that sends a try back to be played again (`Game::pat`).
#[derive(Clone, Copy)]
struct TryFlag {
    /// The side that fouled (0 the scoring side, 1 the defense); None: both.
    side: Option<usize>,
    kind: FoulKind,
    player: u32,
    /// The foul's own yards, before half the distance.
    yards: f64,
    /// Where the same try is snapped from next, yards from the goal line.
    from: f64,
}
/// A touchdown's try while it is still to be settled (`Game::one_try`).
struct Try {
    team: usize,
    /// The points a play from scrimmage is for.
    pts: i32,
    /// The next try is a play from scrimmage, not a kick.
    scrimmage: bool,
    /// Where each is snapped from, yards from the goal line: the play and
    /// the kick.
    from: [f64; 2],
    /// After a flag the coach may switch between them.
    pick: bool,
    /// The rules, his chart or the score hold him to the play (true) or the
    /// kick (false).
    only: Option<bool>,
    /// What a foul kept with the score is marked off on.
    later: Option<live::TdFoulLater>,
    /// The snaps so far that drew a flag.
    flags: usize,
}
/// Unsportsmanlike conduct after a play's big moment (`after_play_conduct`):
/// the chance a moment for a man of typical temper and no showman streak
/// (each book's base times `CONDUCT_ANY`), a showman's ego adding its share
/// (EG5; proposed, not confirmed).
const CONDUCT_NFL: f64 = 0.004;
const CONDUCT_COLLEGE: f64 = 0.03;
const CONDUCT_ANY: f64 = 0.25;

/// Everything needed to play one game.
#[derive(Clone, Debug)]
pub struct GameSetup<'a> {
    pub home: &'a GameTeam,
    pub away: &'a GameTeam,
    pub rules: Rules,
    pub cond: Conditions,
    /// How the weather turns during the game (`calendar::sky`).
    pub sky: Sky,
    pub seed: u64,
    /// No home crowd.
    pub neutral: bool,
    pub playoff: bool,
    /// Keep the full tracking of every play (the user's games).
    pub record: bool,
    /// Rating points a player from the other side of the ball must beat a
    /// starter by to play both ways (topic 5.1), per team.
    pub two_way_margin: [f64; 2],
    /// What the season does to each head coach's read of a decided game.
    pub context: [garbage::Context; 2],
    /// Road wear per team (home first), extra fatigue per play as a share:
    /// travel, time zones against the body clock and thin air for a team
    /// not used to it (trial 4 topic 3).
    pub wear: [f64; 2],
    /// Per team, 0-1: how unused it is to this game's cold.
    pub cold_unused: [f64; 2],
    /// The season, for rules that changed by era (celebrations); 0 reads
    /// as today's rules.
    pub year: i32,
    /// Keep this game's setup in the result so it can be watched back
    /// (your games; `replay.rs`).
    pub keep: bool,
    /// For the views only: the local kickoff hour (0 when unknown) and a
    /// roof over the field.
    pub kickoff: f32,
    pub indoor: bool,
    /// Note how far each route is from the man on it as the ball comes out
    /// (`PlayRecord::man_routes`): the draft grade's film reads it. Only
    /// watches; every play comes out the same.
    pub routes: bool,
}

impl<'a> GameSetup<'a> {
    pub fn new(home: &'a GameTeam, away: &'a GameTeam, level: Level, seed: u64) -> GameSetup<'a> {
        let margin = two_way_margin(level);
        GameSetup {
            home,
            away,
            rules: Rules::for_level(level),
            cond: Conditions::default(),
            sky: Sky::default(),
            seed,
            neutral: false,
            playoff: false,
            record: false,
            two_way_margin: [margin, margin],
            context: [garbage::Context::default(); 2],
            wear: [0.0; 2],
            cold_unused: [0.0; 2],
            year: 0,
            keep: false,
            kickoff: 0.0,
            indoor: false,
            routes: false,
        }
    }
}

/// Rating points a player from the other side of the ball must beat a
/// starter by to play both ways at a level: small high schools only (fix
/// list 3.10, 3.11).
pub fn two_way_margin(level: Level) -> f64 {
    match level {
        Level::HS => 4.0,
        _ => 99.0,
    }
}

/// A finished game: the stats database for it, the injuries, how each
/// freelancer's trust moved, and tracking for recorded plays.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct GameResult {
    pub stats: GameStats,
    pub injuries: Vec<(usize, Injury)>,
    /// Men pulled for a concussion check who were cleared (engine gaps item
    /// 3): (team, player id, the game's plays he was off for; None when he
    /// sat the rest of the game).
    #[serde(default)]
    pub checks: Vec<(usize, u32, Option<u16>)>,
    /// (team, player id, trust change)
    pub trust: Vec<(usize, u32, f64)>,
    pub frames: Vec<(u32, Vec<Frame>)>,
    pub crew: Option<Crew>,
    /// Garbage-time calls and why: (play number, team, what he did).
    pub decisions: Vec<(u32, usize, String)>,
    /// What each team showed on film this game (home, away).
    pub film: [calling::Film; 2],
    /// The setup, when it was asked to be kept (`GameSetup::keep`), so the
    /// game can be played again from its seed.
    #[serde(skip)]
    pub replay: Option<Box<super::replay::ReplaySetup>>,
    /// The coin toss: the winner and his choice (game day topic 3).
    #[serde(default)]
    pub toss: Option<(usize, TossChoice)>,
    /// Timeouts, challenges and the other moments between plays: (after
    /// play number, team, what happened).
    #[serde(default)]
    pub log: Vec<(u32, usize, String)>,
    /// The talks (dialogue D4-D6): each side's pregame and halftime talk and
    /// every sideline word.
    #[serde(default)]
    pub talks: super::talk::Record,
}

/// The staff's call on a hurt man who comes off (engine gaps item 3): the
/// chance it sends him back in, a logistic of `BACK_A` less `BACK_B` a week
/// it reads he will miss, `BACK_TOUGH` a toughness point over 10 (the
/// player's wish to go back); 0.95 for a knock that costs nothing, 70% at
/// three days, half at four, 12% at a week, in a plain regular-season game
/// (the day's stakes and the staff's read: `sideline`). Back in after one play (the rule for a man the
/// trainers came out to) and an exponential draw of `OFF_BASE` plays and
/// `OFF_WEEKS` a week he will miss on average: about four plays for a
/// knock, a series or two at three days. A man pulled for a concussion
/// check is back after `CHECK_OFF` plays and a draw of five on average
/// (the NFL's sideline exam takes eight to twelve minutes, about nine
/// plays). Proposed, not confirmed: every size.
pub const BACK_A: f64 = 3.0;
pub const BACK_B: f64 = 5.0;
pub const BACK_TOUGH: f64 = 0.1;
/// The log odds a man's word to play hurt adds to the staff's call to send
/// him back in, for each point of his chance to stay in it adds: he argues
/// for it (at most 0.15, so 0.6; proposed, not confirmed).
const GRIT_BACK: f64 = 4.0;
pub const OFF_BASE: f64 = 3.0;
pub const OFF_WEEKS: f64 = 40.0;
pub const CHECK_OFF: f64 = 8.0;

/// A lightning delay (`Game::sky_turns`): the snaps it takes legs to be warm
/// again after a short warm-up, and how safe a lead both teams agree to end
/// a game on that can't finish the same night (`garbage::comeback_z`; about
/// 17 points with ten minutes left, 10 with five). Proposed, not confirmed.
const STIFF_SNAPS: u32 = 12;
const SAFE_LEAD: f64 = 1.6;

/// A field after the rain (`Conditions::soaked`): how wet the ball still
/// plays when it stops, against a ball in the rain, on grass and on turf
/// (which drains, and is brushed), and the snaps it takes to dry to a third
/// of that: about an hour and a half on grass and 20 minutes on turf, at a
/// snap every 70 seconds or so. Proposed, not confirmed.
const DAMP_GRASS: (f64, f64) = (0.6, 75.0);
const DAMP_TURF: (f64, f64) = (0.4, 17.0);

/// How a game that can't go on tonight ends there.
#[derive(Clone, Copy, PartialEq)]
enum Stopped {
    /// Both teams agree that it is decided.
    Agreed,
    /// Nobody can come back, and it is past halftime.
    Stands,
    /// Nobody can come back, and it counts for nobody.
    NoContest,
}

/// A man off the field being looked at who goes back in (engine gaps item
/// 3): he goes back in after the game's play `at`; he came off after play
/// `from`; his entry in the game's injury list, or its concussion checks.
/// `bar` is where the head coach's hold on a hurt man keeps him out
/// (`sideline::hold` over it; a man cleared of a concussion check is whole
/// and never held).
#[derive(Clone, Copy, Debug)]
struct Sideline {
    at: u32,
    from: u32,
    injury: Option<usize>,
    check: Option<usize>,
    bar: f64,
}

struct Side<'a> {
    team: &'a GameTeam,
    depth: Depth,
    /// Each position's depth list rated at that position, in list order.
    /// The game's players and depth chart never change, so `pick` reads
    /// these instead of working each rating out again (world speed lane).
    rated: [Vec<f64>; crate::positions::POSITION_COUNT],
    /// Each man as a pass rusher from inside (`inside_rush`), read once a
    /// game.
    inside: Vec<f64>,
    /// The men of the tackles' room: the tackles, a man from the edge room
    /// who works inside too (`GamePlayer::cross_cost`) and anyone your own
    /// order lists there. An edge the staff's chart lists behind them comes
    /// inside with the passing-down front (`EDGE_INSIDE`), not on every
    /// down.
    tackle: Vec<bool>,
    energy: Vec<f64>,
    /// On the field for the defense's last scrimmage snap (the inside
    /// line's waves, `line_waves`).
    last_on: Vec<bool>,
    /// Lungs (Dynamic Links), read once a game: each man's recovery factor
    /// between plays, and his wind (stamina plus the link's edge). His
    /// attributes and links never change during a game.
    lungs: Vec<f64>,
    wind: Vec<f64>,
    edge: Vec<f64>,
    /// His form today in rating points (minor bug 287): drawn once a game,
    /// its spread falling with his hidden Consistency.
    form: Vec<f64>,
    trust: Vec<f64>,
    out: Vec<bool>,
    hurt: Vec<Option<InjuryKind>>,
    /// Men off the field being looked at, who go back in (engine gaps
    /// item 3).
    sideline: Vec<Option<Sideline>>,
    timeouts: u8,
    mem: Memory,
    /// The head coach's read of a decided game, and who sits because of it.
    coach: garbage::Coach,
    rest: Vec<bool>,
    /// Who sits by a change made during this game (`pull`), and everyone
    /// off the field for either reason.
    sat: Vec<bool>,
    benched: Vec<bool>,
    /// The changes in force, in the order they were made, and the chart as
    /// it stood at kickoff once there has been one.
    subs: Vec<Sub>,
    base: Option<Box<Chart>>,
    /// What his staff has seen of each man today, as it stood when it last
    /// looked at him, and what he had cost when it last decided on him.
    today: Vec<Today>,
    looked: Vec<Today>,
    settled: Vec<f64>,
    /// Can't substitute this snap (the offense went no-huddle).
    frozen: bool,
    /// Per player, the spots he knows (bits of `Spot`): his listed spots,
    /// and the spot he worked at in this week's practice (fix list 3.3).
    familiar: Vec<u32>,
    /// The job each linebacker, corner and safety is named to this week
    /// (L1, C1): yours from your board's order, else the staff's pick.
    /// On game day a named man plays his job; the engine doesn't re-sort.
    job: Vec<Option<Spot>>,
    /// The line spot each tackle, guard and center is named to this week
    /// (playtest bug 12): yours from your board's order, LT and RT, then
    /// LG, C and RG. None for every man of a staff that sets its own line:
    /// the engine seats those by fit on each snap, as before.
    line: Vec<Option<ORole>>,
    /// Snaps played this game, and the most he may play (update 2, G17:
    /// a snap limit back from injury; u16::MAX none).
    snaps: Vec<u16>,
    limit: Vec<u16>,
    /// Kept to base downs this week (G14), and the line rotation's role
    /// (G15: 1 the whole series, 2 every other series, 3 rush downs only).
    base_only: Vec<bool>,
    rot: Vec<u8>,
    /// This snap is a passing down, and the other team's drives so far (the
    /// defense's series).
    passing: bool,
    series: u16,
    /// The plan's lines that have fired (G20, bits by kind) and the tricks
    /// used (1 a fake punt, 2 a surprise onside kick, 4 a fake field goal).
    fired: u8,
    tricks: u8,
    /// The quarterback's checks and the "if" lines this game (G19, G20):
    /// your plan's, else what this staff reads from the other team's film.
    checks: u8,
    ifs: Vec<u8>,
    /// The call sheets this game: your week's, else what this staff drafts
    /// at kickoff (`world::plans::kickoff_card`).
    card: super::sheet::Card,
    /// The roster's lean (lane SF10) for the men it last read, on offense
    /// and on defense: who they were and what each call gains or gives up
    /// with them. A game's players never change, so the same men give the
    /// same fit, and it is worked out again only when the men change.
    off_memo: std::cell::Cell<Option<(roster_fit::Men, roster_fit::OffFit)>>,
    /// Its league's typical receiver, tight end and back as receivers
    /// (`scrimmage::feed_refs`).
    feed_refs: Option<[f64; 3]>,
    def_memo: std::cell::Cell<Option<(roster_fit::Men, roster_fit::DefFit)>>,
    /// Script calls used this game, offense then defense (G11): a script
    /// call counts once it is run.
    scripted: [usize; 2],
    /// Each "every other series" man's turn (G15): they split the series
    /// by their order on the board, the first playing the first series.
    turn: Vec<u8>,
    /// The men with a number from you this game (`Keep::counts`), each with
    /// what `pace` last read (behind it, or at his ceiling), and so who goes
    /// in and who sits. Nobody for a team without one.
    counts: Vec<(usize, Quota, bool)>,
    owed: Vec<bool>,
    capped: Vec<bool>,
    /// The drive the quarterbacks' numbers were last read on: a passer
    /// comes in for a series, not for a snap.
    qb_drive: Option<u32>,
    /// The scrimmage lineup is being picked (the week's plan sits men only
    /// there, never on a kick unit), and this side is on defense (the line
    /// rotation is a defense's).
    scrimmage: bool,
    defending: bool,
    /// What the talks do to each player on the field (dialogue D4-D6),
    /// fading snap by snap.
    pulse: Vec<super::talk::Pulse>,
    /// The passer this side's caller just saw go down (`passer_hit`): what
    /// he calls on the next dropback reads it.
    shaken: Option<live::Rattled>,
    /// Small mistakes today (drops, missed tackles, small fouls, busts),
    /// and the words each player has had.
    small: Vec<u8>,
    worded: Vec<u8>,
    /// Each player's small mistakes today with their plays, for the card
    /// that names what a pattern word counts (lane J24).
    slips: Vec<Vec<(super::talk::Slip, u32)>>,
    /// Its men who need the ball, each with his wait today (`wants_ball`).
    waits: Vec<Wait>,
}

/// A change of the lineup in force (`pull`): who sits, who took his place,
/// the last of his unit's series he misses (none: the game) and its note on
/// the game's record.
#[derive(Clone, Copy)]
struct Sub {
    out: usize,
    inn: Option<usize>,
    until: Option<u32>,
    note: usize,
}

/// The parts of a side's chart a change moves, as they stood at kickoff.
#[derive(Clone)]
struct Chart {
    depth: Depth,
    rated: [Vec<f64>; crate::positions::POSITION_COUNT],
    job: Vec<Option<Spot>>,
    line: Vec<Option<ORole>>,
}

/// Offense's men by position (a kicker counts with them).
fn on_offense(pos: Position) -> bool {
    !matches!(pos, Position::EDGE | Position::DT | Position::LB | Position::CB | Position::S)
}

/// Blitz rate added per 10 lb of named linebacker and of named corner
/// weight on the field over the level's typical men (L1, C1: real NFL
/// defenses blitz 1.1 pts more per 10 lb of linebacker and 2 pts per 10 lb
/// of corner; with the blitzer choice reading weight too, the engine lands
/// at +1.0 a 10 lb of linebacker). Capped at 6 pts; proposed, not confirmed.
const BLITZ_LEAN: f64 = 0.02;

/// A number you gave a man is reached by this much of the game, which
/// leaves the end of a close one to your best men. Proposed, not confirmed.
const COUNT_BY: f64 = 0.75;
/// How many snaps past his pace he stays on before he comes out again.
/// Proposed, not confirmed.
const COUNT_STAY: f64 = 3.0;
/// A ceiling is spread nearly to the end instead: he is wanted for the last
/// drive.
const CAP_BY: f64 = 0.92;
/// How far a ceiling may run ahead of its pace early in the game, falling to
/// nothing by the end. Proposed, not confirmed.
const COUNT_SLACK: f64 = 6.0;
/// Snaps a share is kept clear of, ahead of a floor and short of a ceiling, so
/// the last drive can't put him on the wrong side of it.
/// Proposed, not confirmed.
const COUNT_EDGE: f64 = 1.5;

impl<'a> Side<'a> {
    fn new(team: &'a GameTeam, margin: f64, timeouts: u8) -> Side<'a> {
        let n = team.players.len();
        let mut depth = depth_chart(team, margin);
        // He returns (the promises on usage, lane N2): first on kickoff
        // returns and the punt returner.
        if let Some(i) = team.prep.keep.returner.iter().find_map(|id| team.players.iter().position(|p| p.id == *id)) {
            depth.kick_returners.retain(|&j| j != i);
            depth.kick_returners.insert(0, i);
            depth.kick_returners.truncate(2);
            depth.punt_returner = i;
        }
        // The week's practice: the starters work at the spots they will
        // play, so a backup stepping in for a man out this week knows his
        // spot by Saturday. A coach keeps a man where he knows the job
        // unless moving him is clearly better.
        let mut familiar: Vec<u32> = team.players.iter().map(|p| p.spots_played | p.spot.bit()).collect();
        let mut job: Vec<Option<Spot>> = vec![None; n];
        let mut line: Vec<Option<ORole>> = vec![None; n];
        // A left-handed starter's blind side is his right (`spots::blind_side`).
        let lefty = depth.list(Position::QB).first().is_some_and(|&i| team.players[i].left_handed);
        for pos in Position::ALL {
            let spots = spots::starter_spots(pos);
            if spots.len() < 2 {
                continue;
            }
            let list: Vec<usize> = depth.list(pos).iter().take(spots.len()).copied().collect();
            // Your order names the jobs (L1): the board's slots by depth
            // order, kept as you set them.
            if spots::named_jobs(pos) && team.order.iter().any(|(p, _)| *p == pos) {
                for (&i, &sp) in list.iter().zip(spots::board_jobs(pos)) {
                    job[i] = Some(sp);
                    familiar[i] |= sp.bit();
                }
                continue;
            }
            let value = |i: usize, sp: Spot| {
                let p = &team.players[i];
                let cost = if familiar[i] & sp.bit() != 0 { 0.0 } else { fill_in(sp, p.spot) };
                p.spot_r[spots::blind_side(sp, lefty).index()] - 0.5 * cost
            };
            // Your order names the line (playtest bug 12): the board's
            // slots as you filled them, so the man you put at left tackle
            // plays left tackle and your center stays at center when a
            // guard can't dress. A slot whose man can't dress, or that your
            // order doesn't reach, goes to the next men up, each at the
            // open slot that suits him as his staff would seat him.
            let named = team.order.iter().find(|(p, _)| *p == pos && !team.ranked.contains(p));
            if let (Some(slots), Some((_, ids))) = (line_slots(pos), named) {
                let mut at: Vec<Option<usize>> = Vec::with_capacity(slots.len());
                for k in 0..slots.len() {
                    let i = ids.get(k).and_then(|id| team.players.iter().position(|p| p.id == *id));
                    let i = i.filter(|i| line[*i].is_none() && !at.contains(&Some(*i)));
                    at.push(i);
                }
                let open: Vec<usize> = (0..slots.len()).filter(|&k| at[k].is_none()).collect();
                if !open.is_empty() {
                    // A man your order names on the line's other half (a
                    // backup tackle you put at guard) stays for his spot.
                    let elsewhere = |i: usize| {
                        let id = team.players[i].id;
                        team.order.iter().any(|(p, v)| {
                            *p != pos
                                && !team.ranked.contains(p)
                                && line_slots(*p).is_some_and(|s| v.iter().take(s.len()).any(|&x| x == id))
                        })
                    };
                    let next: Vec<usize> = depth
                        .list(pos)
                        .iter()
                        .copied()
                        .filter(|i| line[*i].is_none() && !at.contains(&Some(*i)) && !elsewhere(*i))
                        .take(open.len())
                        .collect();
                    let want: Vec<Spot> = open.iter().map(|&k| orole_spot(slots[k])).collect();
                    for (j, i) in best_order(&next, &want, &value).into_iter().enumerate() {
                        at[open[j]] = i;
                    }
                }
                for (k, i) in at.into_iter().enumerate() {
                    if let Some(i) = i {
                        line[i] = Some(slots[k]);
                        familiar[i] |= orole_spot(slots[k]).bit();
                    }
                }
                continue;
            }
            // A job counts by what it is worth over a game: the best
            // linebacker isn't the Sam, who comes off for the nickel back
            // (`spots::job_worth`).
            let order = best_order(&list, spots, &|i, sp| spots::job_worth(sp) * value(i, sp));
            for (k, i) in order.into_iter().enumerate() {
                if let Some(i) = i {
                    familiar[i] |= spots[k].bit();
                    if spots::named_jobs(pos) {
                        job[i] = Some(spots[k]);
                    }
                }
            }
        }
        let mut rated: [Vec<f64>; crate::positions::POSITION_COUNT] = Default::default();
        for pos in Position::ALL {
            rated[pos.index()] = depth.list(pos).iter().map(|&i| seen_at(&team.players[i], pos)).collect();
        }
        let lung = [crate::links::Link::Lungs];
        Side {
            team,
            depth,
            rated,
            inside: vec![0.0; n],
            tackle: (team.players.iter())
                .map(|p| {
                    p.position == Position::DT
                        || p.cross_cost(Position::DT) <= 0.0
                        || team.order.iter().any(|(pos, ids)| *pos == Position::DT && ids.contains(&p.id))
                })
                .collect(),
            energy: vec![team.prep.fresh.clamp(0.5, 1.0); n],
            last_on: vec![false; n],
            lungs: team.players.iter().map(|p| 1.0 + 0.1 * p.links.share(&lung)).collect(),
            wind: team.players.iter().map(|p| p.a(Attr::Stamina) + p.links.edge(&lung)).collect(),
            edge: vec![0.0; n],
            form: vec![0.0; n],
            trust: team.players.iter().map(|p| p.trust).collect(),
            out: vec![false; n],
            hurt: vec![None; n],
            sideline: vec![None; n],
            timeouts,
            mem: Memory::default(),
            coach: garbage::Coach::default(),
            rest: vec![false; n],
            sat: vec![false; n],
            benched: vec![false; n],
            subs: Vec::new(),
            base: None,
            today: vec![Today::default(); n],
            looked: vec![Today::default(); n],
            settled: vec![0.0; n],
            frozen: false,
            familiar,
            job,
            line,
            snaps: vec![0; n],
            // Keep him on (the promises on usage, lane N2): never base downs
            // only, and on for the whole series like the rotation's first men.
            base_only: team
                .players
                .iter()
                .map(|p| team.prep.base_only.contains(&p.id) && !team.prep.keep.on.contains(&p.id))
                .collect(),
            rot: team
                .players
                .iter()
                .map(|p| {
                    if team.prep.keep.on.contains(&p.id) {
                        1
                    } else {
                        team.prep.rotation.iter().find(|r| r.0 == p.id).map_or(0, |r| r.1)
                    }
                })
                .collect(),
            passing: false,
            series: 0,
            fired: 0,
            tricks: 0,
            checks: team.prep.checks,
            ifs: team.prep.ifs.clone(),
            card: super::sheet::Card::of(&team.prep),
            off_memo: std::cell::Cell::new(None),
            feed_refs: scrimmage::feed_refs(team.league.as_deref()),
            def_memo: std::cell::Cell::new(None),
            scripted: [0, 0],
            turn: team
                .players
                .iter()
                .map(|p| {
                    let order = team.prep.rotation.iter().filter(|r| r.1 == 2).position(|r| r.0 == p.id);
                    order.map_or(0, |k| (k % 2) as u8)
                })
                .collect(),
            counts: (team.prep.keep.counts.iter())
                .filter_map(|q| Some((team.players.iter().position(|p| p.id == q.id)?, *q, false)))
                .collect(),
            owed: vec![false; n],
            capped: vec![false; n],
            qb_drive: None,
            scrimmage: false,
            defending: false,
            pulse: vec![super::talk::Pulse::default(); n],
            shaken: None,
            small: vec![0; n],
            worded: vec![0; n],
            slips: vec![Vec::new(); n],
            waits: Vec::new(),
            limit: team
                .players
                .iter()
                .map(|p| team.prep.limits.iter().find(|l| l.0 == p.id).map_or(u16::MAX, |l| l.1))
                .collect(),
        }
    }

    /// The chart with this game's changes on it: the kickoff's, then each
    /// change in the order it was made. The man coming in takes the other's
    /// place on the list and his job; the man coming out sits.
    fn reseat(&mut self) {
        let base = self.base.get_or_insert_with(|| {
            Box::new(Chart {
                depth: self.depth.clone(),
                rated: self.rated.clone(),
                job: self.job.clone(),
                line: self.line.clone(),
            })
        });
        let Chart { depth, rated, job, line } = (**base).clone();
        (self.depth, self.rated, self.job, self.line) = (depth, rated, job, line);
        self.sat.fill(false);
        for k in 0..self.subs.len() {
            let Sub { out, inn, .. } = self.subs[k];
            self.sat[out] = !self.covers(&self.subs[k]);
            let Some(inn) = inn else { continue };
            let pos = self.team.players[out].position;
            let list = &mut self.depth.at[pos.index()];
            if let Some(a) = list.iter().position(|&i| i == out) {
                match list.iter().position(|&i| i == inn) {
                    Some(b) => list.swap(a, b),
                    None => list.insert(a, inn),
                }
                self.rated[pos.index()] = list.iter().map(|&i| seen_at(&self.team.players[i], pos)).collect();
            }
            if self.job[out].is_some() {
                self.job[inn] = self.job[out];
            }
            if self.line[out].is_some() {
                self.line[inn] = self.line[out];
            }
        }
        self.sit();
    }

    /// The man who came in is hurt and may still return: until then the man
    /// he replaced fills in like any next man up.
    fn covers(&self, s: &Sub) -> bool {
        s.inn.is_some_and(|i| self.out[i] && self.sideline[i].is_some())
    }

    /// Who is off the field: resting in a decided game, or sat.
    fn sit(&mut self) {
        for i in 0..self.benched.len() {
            self.benched[i] = self.rest[i] || self.sat[i];
        }
    }

    /// The chart as it stood at kickoff.
    fn first_chart(&self) -> &Depth {
        self.base.as_ref().map_or(&self.depth, |b| &b.depth)
    }

    /// The man who would come in for him: the next on his position's list
    /// who isn't starting.
    fn next_up(&self, i: usize) -> Option<usize> {
        let pos = self.team.players[i].position;
        let list = self.depth.list(pos);
        let at = list.iter().position(|&j| j == i)?;
        let from = self.team.places(pos).starters.max(at + 1);
        list.iter().skip(from).copied().find(|&j| self.can_go(j))
    }

    /// He has played his snap limit (G17): he stays on the sideline.
    fn spent(&self, i: usize) -> bool {
        self.snaps[i] >= self.limit[i]
    }

    /// He sits this snap by the week's plan: his snap limit; at scrimmage,
    /// base downs only on a passing down, and on defense the line rotation
    /// (G14, G15, G17). The series is the other team's drive, the first
    /// one 1: an "every other series" man plays his turn's series.
    fn held(&self, i: usize) -> bool {
        if self.spent(i) {
            return true;
        }
        if !self.scrimmage || self.owed[i] {
            return false;
        }
        if self.capped[i] {
            return true;
        }
        (self.base_only[i] && self.passing)
            || (self.defending
                && match self.rot[i] {
                    2 => (self.series.max(1) - 1 + self.turn[i] as u16) % 2 == 1,
                    3 => !self.passing,
                    _ => false,
                })
    }

    /// Reads each man's number from you before a snap (`Keep::counts`):
    /// `book` his team's lines so far, `gone` the share of the game played,
    /// `drive` the offense's drives so far. A count is spread over the game
    /// and reached by `COUNT_BY` of it, a share follows his side's snaps.
    /// He goes in once he is a snap behind and stays in until he is
    /// `COUNT_STAY` ahead, so nobody runs on and off every down; a ceiling
    /// is spread the same way and is never passed. Against a no-huddle
    /// nobody changes, and a quarterback changes only between drives.
    fn pace(&mut self, book: &std::collections::BTreeMap<u32, StatLine>, gone: f64, drive: u32) {
        let off = !self.defending;
        let snaps = |l: &StatLine| if off { l.snaps_off } else { l.snaps_def };
        let of = book.values().map(snaps).max().unwrap_or(0) as f64;
        let new_drive = self.qb_drive != Some(drive);
        if off {
            self.qb_drive = Some(drive);
        }
        for k in 0..self.counts.len() {
            let (i, q, was) = self.counts[k];
            let p = &self.team.players[i];
            if on_offense(p.position) != off {
                continue;
            }
            if self.frozen || p.position == Position::QB && !new_drive {
                continue;
            }
            let had = book.get(&p.id).map_or(0, |l| match q.what {
                Counted::Snaps => snaps(l),
                Counted::Carries => l.rush,
                Counted::Touches => l.rush + l.targets,
            }) as f64;
            let n = q.n as f64;
            let over = if q.what == Counted::Snaps { COUNT_STAY } else { 0.0 };
            if q.most {
                let due = if q.share { n * (of + 1.0) - COUNT_EDGE } else { n * (gone / CAP_BY).min(1.0) };
                let slack = COUNT_SLACK * (1.0 - gone);
                let room = if was { slack - over } else { slack };
                self.counts[k].2 = had + 1.0 > due + room.max(0.0) || !q.share && had >= n;
            } else {
                let due = if q.share { n * (of + 1.0) + COUNT_EDGE } else { n * (gone / COUNT_BY).min(1.0) };
                let behind = if was { had < due + over } else { had + 1.0 <= due };
                self.counts[k].2 = behind && (q.share || had < n);
            }
        }
        for &(i, ..) in &self.counts {
            let on = |most: bool| self.counts.iter().any(|x| x.0 == i && x.1.most == most && x.2);
            self.owed[i] = on(false);
            self.capped[i] = on(true);
        }
    }

    /// The men behind their number at a position, in the chart's order, who
    /// can go this snap and aren't on yet.
    fn owed_at(&self, pos: Position, on: &[usize]) -> Vec<usize> {
        if self.counts.is_empty() || !self.scrimmage {
            return Vec::new();
        }
        let ok = |&i: &usize| self.owed[i] && !self.out[i] && !self.benched[i] && !self.held(i) && !on.contains(&i);
        self.depth.list(pos).iter().copied().filter(ok).collect()
    }

    /// The man back for a punt: the chart's, or once he is hurt, sat down or at
    /// his snap limit the next returner, then the fastest man at receiver or
    /// corner who can go.
    fn punt_returner(&self) -> usize {
        let first = self.depth.punt_returner;
        let ok = |i: usize| !self.out[i] && !self.sat[i] && !self.spent(i);
        if ok(first) {
            return first;
        }
        let next = self.depth.kick_returners.iter().copied().find(|&i| ok(i));
        let fast = || {
            [Position::WR, Position::CB]
                .iter()
                .flat_map(|&p| self.depth.list(p).iter().copied())
                .filter(|&i| ok(i) && !self.benched[i] && !self.starts(i))
                .max_by(|&a, &b| {
                    let v = |i: usize| self.team.players[i].a(Attr::Speed);
                    v(a).same_cmp(&v(b)).then(b.cmp(&a))
                })
        };
        next.or_else(fast).unwrap_or(first)
    }

    /// A kick unit's `n` men: the returner or the kicker first, then the
    /// backups who fit the job.
    fn kick_unit(&self, receiving: bool, n: usize) -> Vec<usize> {
        let ps = &self.team.players;
        let mut used = Vec::new();
        let mut on = Vec::new();
        if receiving {
            let rets = self
                .depth
                .kick_returners
                .iter()
                .copied()
                .filter(|&i| !self.out[i] && !self.sat[i] && !self.spent(i))
                .collect::<Vec<_>>();
            on.extend(rets.iter().take(1));
        } else {
            on.push(self.kickoff_kicker());
        }
        used.extend(on.iter().copied());
        // Coverage and return units: fast backups first.
        let mut pool: Vec<usize> = (0..ps.len())
            .filter(|&i| {
                !self.out[i]
                    && !used.contains(&i)
                    && !ps[i].position.is_specialist()
                    && !self.benched[i]
                    && !self.spent(i)
            })
            .collect();
        let starter = self.depth.list(Position::QB).iter().copied().find(|&i| !self.spent(i));
        pool.retain(|&i| Some(i) != starter);
        // A starter only beats a backup who is far worse at it (part C 3:
        // real units are backups and young players; `KICK_UNIT_STARTER`).
        // A return unit wants men who can block in space (tight ends,
        // linebackers, fullbacks; under the 2025 NFL kickoff, bigger bodies
        // in the setup zone); a coverage unit wants men who run the kick
        // down and tackle in space, with a little for the hands to get off
        // a block (`KICK_COVER`).
        let score: Vec<f64> = (0..ps.len())
            .map(|i| {
                let p = &ps[i];
                let skill = if receiving {
                    0.3 * p.a(Attr::Speed) + 0.4 * p.a(Attr::BlockingInSpace) + 0.3 * p.whole()
                } else {
                    KICK_COVER[0] * p.a(Attr::Speed)
                        + KICK_COVER[1] * p.a(Attr::Tackling)
                        + KICK_COVER[2] * p.a(Attr::BlockShedding)
                };
                skill + self.unit_lean(i)
            })
            .collect();
        pool.sort_by(|&a, &b| score[b].same_cmp(&score[a]));
        on.extend(pool.into_iter().take(n - on.len()));
        // A thin roster in a decided game (an arena team's 20-odd, a small
        // school's): the pulled starters come back before a unit takes the
        // field short, as they do on offense and defense, and a kick always
        // has someone to field it.
        if on.len() < n {
            let mut back: Vec<usize> = (0..ps.len())
                .filter(|&i| !self.out[i] && !on.contains(&i) && !ps[i].position.is_specialist())
                .collect();
            back.sort_by(|&a, &b| score[b].same_cmp(&score[a]));
            on.extend(back.into_iter().take(n - on.len()));
        }
        if on.is_empty() {
            on.push((0..ps.len()).find(|&i| !self.out[i]).unwrap_or(0));
        }
        // Your kickoff units (section 6b): your returner first on a return.
        if receiving {
            match self.package(4).first() {
                Some(&kr) => self.with_package(4, &[kr], on),
                None => on,
            }
        } else {
            let k = on[0];
            self.with_package(5, &[k], on)
        }
    }

    /// Rating points he gives up at a spot he doesn't know (3.3): footwork
    /// from the other side, the center's snap and calls, the middle
    /// linebacker's calls.
    fn unfamiliar(&self, i: usize, sp: Spot) -> f64 {
        if self.familiar[i] & sp.bit() != 0 { 0.0 } else { fill_in(sp, self.team.players[i].spot) }
    }

    /// His safeties' hitter read (S-A): the mean over the men named to the
    /// safety jobs who can play.
    fn safety_hitter(&self, level: Level) -> f64 {
        let v: Vec<f64> = (0..self.team.players.len())
            .filter(|&i| matches!(self.job[i], Some(Spot::FS | Spot::SS)) && !self.out[i])
            .map(|i| super::scrimmage::hitter(level, &self.team.players[i]))
            .collect();
        // Read against the typical pair, so a typical FS and SS call the
        // safeties' shells as before: his league's own when the world gave
        // it one (realism audit, the run lean), since a league whose safeties
        // are all faster than the test league's would read every pair as
        // rangy, else the level's.
        let league = |spot: Spot| self.team.league.as_deref().and_then(|l| l.hitter_at(spot));
        let typ = match (league(Spot::FS), league(Spot::SS)) {
            (Some(fs), Some(ss)) => 0.5 * (fs + ss),
            _ => {
                0.5 * (super::synthetic::typical_hitter(level, Spot::FS)
                    + super::synthetic::typical_hitter(level, Spot::SS))
            }
        };
        if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 - typ }
    }

    /// The blitz lean from the weight of his named linebackers and corners
    /// over the typical men at their positions (L1, C1), in blitz-rate
    /// points: his league's own when the world gave it one (realism audit,
    /// the run lean), else his level's.
    fn blitz_lean(&self, level: Level) -> f64 {
        let mean = |pos: Position| {
            let v: Vec<f64> = (0..self.team.players.len())
                .filter(|&i| self.job[i].is_some_and(|s| s.position() == pos) && !self.out[i])
                .map(|i| self.team.players[i].weight)
                .collect();
            let typ = self
                .team
                .league
                .as_deref()
                .and_then(|l| l.weight_at(pos))
                .unwrap_or_else(|| super::synthetic::typical_body(level, pos).1);
            if v.is_empty() { 0.0 } else { (v.iter().sum::<f64>() / v.len() as f64 - typ) / 10.0 }
        };
        clamp(BLITZ_LEAN * (mean(Position::LB) + mean(Position::CB)), -0.06, 0.06)
    }

    /// How new he is to a job, 0-1 (L1): nothing at a spot he has been
    /// listed at; else what he lacks of it (the fill-in cost over 3: a Will
    /// at Sam a half, a safety at linebacker all of it), 0.6 of that once
    /// he has worked there in this week's practice. It goes when his staff
    /// lists him there (each spring in college, at training camp in the
    /// NFL; your named jobs are listed too).
    fn new_to_job(&self, i: usize, sp: Spot) -> f64 {
        let p = &self.team.players[i];
        if p.spots_played & sp.bit() != 0 || p.spot == sp {
            return 0.0;
        }
        let lacks = (fill_in(sp, p.spot) / 3.0).min(1.0);
        lacks * if self.familiar[i] & sp.bit() != 0 { 0.6 } else { 1.0 }
    }

    /// What he gives at a spot this snap.
    fn at_spot(&self, i: usize, sp: Spot) -> f64 {
        self.team.players[i].spot_r[sp.index()] - self.unfamiliar(i, sp)
    }

    /// A lineman at a spot on the line, facing the demands of the blind side
    /// when his quarterback is a lefty.
    fn on_line(&self, i: usize, sp: Spot, lefty: bool) -> f64 {
        self.team.players[i].spot_r[spots::blind_side(sp, lefty).index()] - self.unfamiliar(i, sp)
    }

    /// The fullback (3.4): a back or a tight end, never anyone else; the
    /// one who plays it best.
    fn pick_fb(&self, used: &mut Vec<usize>) -> Option<usize> {
        let th = if self.frozen { 0.0 } else { self.threshold(Position::RB) };
        let ok = |i: &usize| !self.out[*i] && !used.contains(i) && !self.benched[*i] && !self.held(*i);
        let cands: Vec<usize> = self
            .depth
            .list(Position::RB)
            .iter()
            .chain(self.depth.list(Position::TE))
            .copied()
            .filter(|i| ok(i) && matches!(self.team.players[*i].position, Position::RB | Position::TE))
            .collect();
        let fresh = cands.iter().copied().filter(|&i| self.energy[i] >= th);
        let pick =
            fresh.max_by(|&a, &b| self.at_spot(a, Spot::FB).same_cmp(&self.at_spot(b, Spot::FB))).or_else(|| {
                cands.iter().copied().max_by(|&a, &b| self.at_spot(a, Spot::FB).same_cmp(&self.at_spot(b, Spot::FB)))
            });
        if let Some(i) = pick {
            used.push(i);
        }
        pick
    }

    /// Fatigue threshold for swapping a player out (topic 6): defensive
    /// linemen rotate, backs share, linemen and quarterbacks rarely come out.
    /// A strict coach rides his starters harder.
    fn threshold(&self, pos: Position) -> f64 {
        let base = match pos {
            Position::EDGE => EDGE_LINE,
            Position::DT => 0.84,
            Position::RB => 0.60,
            Position::WR | Position::TE => 0.74,
            Position::LB | Position::CB | Position::S => 0.68,
            _ => 0.5,
        };
        base - 0.006 * (self.team.staff.strictness - 10.0)
    }

    /// The best `n` available at a spot, swapping out tired starters when a
    /// fresh backup isn't much worse.
    /// Whether a player starts at his own position.
    fn starts(&self, i: usize) -> bool {
        let pos = self.team.players[i].position;
        self.depth.list(pos).iter().take(self.team.places(pos).starters).any(|&j| j == i)
    }

    /// A coverage or return unit's men at a spot (part C 3): the backups
    /// first, as real units are mostly backups and young players, then the
    /// starters when the backups run out.
    /// Your package for a board (section 6b): the players you put on it,
    /// in slot order, who can go.
    fn package(&self, board: u8) -> Vec<usize> {
        let Some(ids) = self.team.prep.package(board) else { return Vec::new() };
        ids.iter()
            .filter_map(|&id| self.team.players.iter().position(|p| p.id == id))
            .filter(|&i| !self.out[i] && !self.benched[i])
            .collect()
    }

    /// A unit with your package's men on it: `keep` stays (the kicker, the
    /// punter), then your men, then the staff's own choice fills the rest.
    fn with_package(&self, board: u8, keep: &[usize], default: Vec<usize>) -> Vec<usize> {
        let mine = self.package(board);
        if mine.is_empty() {
            return default;
        }
        let n = default.len();
        let mut out: Vec<usize> = keep.to_vec();
        for i in mine.into_iter().chain(default) {
            if out.len() >= n {
                break;
            }
            if !out.contains(&i) {
                out.push(i);
            }
        }
        out
    }

    /// Picks at a position with your package's men first (a safety you
    /// listed as the nickel plays there).
    fn pick_pref(&self, pos: Position, n: usize, used: &mut Vec<usize>, board: Option<u8>) -> Vec<usize> {
        let mut out: Vec<usize> = self.pick_package(pos, n, used, board).into_iter().map(|x| x.1).collect();
        if out.len() < n {
            out.extend(self.pick(pos, n - out.len(), used));
        }
        out
    }

    /// Your package's men at a position for a board, each with the slot
    /// you put him in (its label on the board), in slot order; nothing
    /// when you set no package.
    fn pick_package(
        &self,
        pos: Position,
        n: usize,
        used: &mut Vec<usize>,
        board: Option<u8>,
    ) -> Vec<(&'static str, usize)> {
        let Some(b) = board else { return Vec::new() };
        let Some(ids) = self.team.prep.package(b) else { return Vec::new() };
        let slots = crate::training::seat::Board::ALL.get(b as usize).map_or(&[][..], |x| x.slots());
        let mut out: Vec<(&'static str, usize)> = Vec::new();
        // Package depth (G15): the slot's second and third man when the
        // first can't go.
        let backs = self.team.prep.backups.iter().find(|(x, _)| *x == b).map_or(&[][..], |(_, v)| v.as_slice());
        for (k, &id) in ids.iter().enumerate() {
            if out.len() >= n || slots.get(k).is_none_or(|s| s.1 != pos) {
                continue;
            }
            let first = [id, backs.get(2 * k).copied().unwrap_or(0), backs.get(2 * k + 1).copied().unwrap_or(0)];
            let pick = first.into_iter().filter(|&id| id != 0).find_map(|id| {
                self.team.players.iter().position(|p| p.id == id).filter(|&i| {
                    !self.out[i]
                        && !self.benched[i]
                        && !self.held(i)
                        && !used.contains(&i)
                        && !out.iter().any(|x| x.1 == i)
                })
            });
            if let Some(i) = pick {
                out.push((slots[k].0, i));
                used.push(i);
            }
        }
        out
    }

    /// The men at a named-job position (linebackers, corners, safeties;
    /// L1, C1) for the slots this call puts on the field: your package's
    /// men in the slots you gave them, then each job's named man while he
    /// is fresh, then the staff's next men by fit for what is left. Nobody
    /// named is re-sorted.
    fn pick_jobs(&self, pos: Position, want: &[DSlot], used: &mut Vec<usize>, board: Option<u8>) -> Vec<Option<usize>> {
        let mut at: Vec<Option<usize>> = vec![None; want.len()];
        let mut loose: Vec<usize> = Vec::new();
        for (label, i) in self.pick_package(pos, want.len(), used, board) {
            match (0..want.len()).find(|&k| at[k].is_none() && board_slot(label, want[k])) {
                Some(k) => at[k] = Some(i),
                None => loose.push(i),
            }
        }
        // A man behind the number you gave him takes the job he plays best
        // against the man named to it (his own, if he is named).
        for i in self.owed_at(pos, used) {
            let gives = |k: usize| {
                let sp = dslot_spot(want[k]);
                let named = (0..self.job.len()).find(|&j| self.job[j] == Some(sp));
                self.at_spot(i, sp) - named.map_or(0.0, |j| self.at_spot(j, sp))
            };
            let mine = (0..want.len()).find(|&k| at[k].is_none() && self.job[i] == Some(dslot_spot(want[k])));
            let open = (0..want.len()).filter(|&k| at[k].is_none());
            if let Some(k) = mine.or_else(|| open.max_by(|&a, &b| gives(a).same_cmp(&gives(b)))) {
                at[k] = Some(i);
                used.push(i);
            }
        }
        // The named men, the jobs the defense can't do without first.
        let th = if self.frozen { 0.0 } else { self.threshold(pos) };
        let mut order: Vec<usize> = (0..want.len()).collect();
        order.sort_by_key(|&k| job_priority(want[k]));
        for k in order {
            if at[k].is_some() {
                continue;
            }
            let sp = dslot_spot(want[k]);
            let named = (0..self.team.players.len()).find(|&i| {
                self.job[i] == Some(sp)
                    && !self.out[i]
                    && !self.benched[i]
                    && !self.held(i)
                    && !used.contains(&i)
                    && !loose.contains(&i)
                    && !at.contains(&Some(i))
                    && (self.energy[i] >= th || self.rot[i] == 1)
            });
            if let Some(i) = named {
                at[k] = Some(i);
                used.push(i);
            }
        }
        let open: Vec<usize> = (0..want.len()).filter(|&k| at[k].is_none()).collect();
        if !open.is_empty() {
            let need = open.len().saturating_sub(loose.len());
            let mut got = loose;
            got.extend(self.pick(pos, need, used));
            let spots: Vec<Spot> = open.iter().map(|&k| dslot_spot(want[k])).collect();
            let fit = best_order(&got, &spots, &|i, sp| self.at_spot(i, sp));
            for (j, i) in fit.into_iter().enumerate() {
                at[open[j]] = i;
            }
        }
        at
    }

    /// The line's men at a position (the tackles; the guards and the
    /// center) for the slots on the field. Your package's men go to the
    /// slots you gave them, then the men your order names go to theirs
    /// (playtest bug 12); nobody named is re-sorted. Whoever is left takes
    /// the open slots, each man where he plays best together with the
    /// others, a fill-in paying for a spot he doesn't know (3.3). A staff
    /// that names nobody (every AI staff, and yours until you set the
    /// position) has all its men seated that way, as before.
    fn pick_line(
        &self,
        pos: Position,
        rs: &[ORole],
        used: &mut Vec<usize>,
        board: Option<u8>,
        lefty: bool,
    ) -> Vec<Option<usize>> {
        let mut at: Vec<Option<usize>> = vec![None; rs.len()];
        let mut loose: Vec<usize> = Vec::new();
        let mine = self.pick_package(pos, rs.len(), used, board);
        let n = mine.len();
        for (label, i) in mine {
            match (0..rs.len()).find(|&k| at[k].is_none() && super::scrimmage::orole_label(rs[k]) == label) {
                Some(k) => at[k] = Some(i),
                None => loose.push(i),
            }
        }
        if n < rs.len() {
            // The men your order names at the line's other spots stay
            // there: a backup tackle you put at guard isn't taken to spell
            // a tackle, and a named tackle resting a snap isn't pulled
            // inside when the center or a guard is out (a thin roster takes
            // a man nobody named first). An AI staff names nobody: nothing
            // held.
            let held: Vec<usize> = (0..self.line.len())
                .filter(|&i| self.line[i].is_some_and(|r| !rs.contains(&r)) && !used.contains(&i))
                .collect();
            used.extend(held.iter().copied());
            let got = self.pick(pos, rs.len() - n, used);
            used.retain(|i| !held.contains(i));
            for i in got {
                match self.line[i].and_then(|r| rs.iter().position(|&x| x == r)).filter(|&k| at[k].is_none()) {
                    Some(k) => at[k] = Some(i),
                    None => loose.push(i),
                }
            }
        }
        let open: Vec<usize> = (0..rs.len()).filter(|&k| at[k].is_none()).collect();
        if !open.is_empty() && !loose.is_empty() {
            let spots: Vec<Spot> = open.iter().map(|&k| orole_spot(rs[k])).collect();
            let fit = best_order(&loose, &spots, &|i, sp| self.on_line(i, sp, lefty));
            for (j, i) in fit.into_iter().enumerate() {
                at[open[j]] = i;
            }
        }
        at
    }

    /// The punt team's gunners (speed update S10): the two backups who play
    /// fastest and get off a jam best, receivers, corners or safeties (the
    /// burner among them), corners from the cover list when short.
    fn gunners(&self, used: &mut Vec<usize>) -> Vec<usize> {
        let score = |i: usize| {
            let p = &self.team.players[i];
            0.5 * super::roster::deep_speed(p)
                + 0.3 * p.a(Attr::Release)
                + 0.2 * p.a(Attr::Strength)
                + if p.units { KICK_UNIT_WORD } else { 0.0 }
        };
        let theirs = |i: usize| !self.starts(i) || self.team.players[i].units;
        let mut pool: Vec<usize> = [Position::WR, Position::CB, Position::S]
            .iter()
            .flat_map(|&pos| self.depth.list(pos).iter().copied())
            .filter(|&i| !self.out[i] && !used.contains(&i) && !self.benched[i] && !self.held(i) && theirs(i))
            .collect();
        pool.sort_by(|&a, &b| score(b).same_cmp(&score(a)));
        pool.dedup();
        let mut out: Vec<usize> = pool.into_iter().take(2).collect();
        used.extend(out.iter().copied());
        if out.len() < 2 {
            out.extend(self.cover_pick(Position::CB, 2 - out.len(), used));
        }
        out
    }

    /// How much more the offense calls deep shots for the man your word
    /// promised them (the promises on usage), while he can go.
    fn shots_lean(&self) -> f64 {
        shots_lean(&self.team.prep, |id| self.up(id))
    }

    /// The calls' lean for your promises on usage (lane N2), from the men
    /// promised who can go: nothing for a plan without one.
    fn lean(&self) -> calling::Lean {
        plan_lean(&self.team.prep, |id| self.up(id))
    }

    /// He is on the team and can go.
    fn up(&self, id: u32) -> bool {
        self.team.players.iter().position(|p| p.id == id).is_some_and(|i| !self.out[i] && !self.benched[i])
    }

    /// How much the offense leans on its burner, while he can go (S10).
    fn burner_lean(&self) -> f64 {
        match self.depth.burner {
            Some(b) if !self.out[b] && !self.benched[b] => self.depth.burner_lean,
            _ => 0.0,
        }
    }

    /// He can play this snap for the roster's read: dressed, not benched,
    /// not at his snap limit.
    fn can_go(&self, i: usize) -> bool {
        !self.out[i] && !self.benched[i] && !self.spent(i)
    }

    /// The offense's men as its play caller reads them (lane SF10,
    /// `roster_fit`): each position's first men by the depth chart who can
    /// go, the back the staff puts on for this down (`back`), and the
    /// fullback it would seat (a back or tight end past the first, the one
    /// who plays it best, as `pick_fb`).
    fn off_men(&self, back: Option<usize>) -> roster_fit::Men {
        use roster_fit::Slot as S;
        let mut m: roster_fit::Men = [None; roster_fit::SLOTS];
        let fill = |pos: Position, slots: &[S], m: &mut roster_fit::Men| {
            let mut it = self.depth.list(pos).iter().copied().filter(|&i| self.can_go(i));
            for &s in slots {
                m[s as usize] = it.next();
            }
        };
        fill(Position::QB, &[S::Qb], &mut m);
        fill(Position::WR, &[S::Wr1, S::Wr2, S::Wr3], &mut m);
        fill(Position::TE, &[S::Te1, S::Te2, S::Te3], &mut m);
        fill(Position::OT, &[S::Ot1, S::Ot2], &mut m);
        fill(Position::IOL, &[S::Iol1, S::Iol2, S::Iol3], &mut m);
        let rb = back.or_else(|| self.depth.list(Position::RB).iter().copied().find(|&i| self.can_go(i)));
        m[S::Rb as usize] = rb;
        let taken = [rb, m[S::Te1 as usize]];
        m[S::Fb as usize] = self
            .depth
            .list(Position::RB)
            .iter()
            .chain(self.depth.list(Position::TE))
            .copied()
            .filter(|&i| {
                self.can_go(i)
                    && !taken.contains(&Some(i))
                    && matches!(self.team.players[i].position, Position::RB | Position::TE)
            })
            .max_by(|&a, &b| self.at_spot(a, Spot::FB).same_cmp(&self.at_spot(b, Spot::FB)));
        m
    }

    /// The defense's men as its coordinator reads them (lane SF10): the
    /// line by the depth chart, the linebackers, corners and safeties by
    /// the job each is named to (L1, C1), the depth chart filling a job
    /// nobody who can go is named to.
    fn def_men(&self) -> roster_fit::Men {
        use roster_fit::Slot as S;
        let mut m: roster_fit::Men = [None; roster_fit::SLOTS];
        for (pos, slots) in [(Position::EDGE, &[S::Edge1, S::Edge2][..]), (Position::DT, &[S::Dt1, S::Dt2][..])] {
            let mut it = self.depth.list(pos).iter().copied().filter(|&i| self.can_go(i));
            for &s in slots {
                m[s as usize] = it.next();
            }
        }
        let jobs: [(Position, &[(S, Spot)]); 3] = [
            (Position::LB, &[(S::Sam, Spot::SAM), (S::Mike, Spot::MLB), (S::Will, Spot::OLB)]),
            (Position::CB, &[(S::Cb1, Spot::CB), (S::Cb2, Spot::CB), (S::Nb, Spot::NB)]),
            (Position::S, &[(S::Fs, Spot::FS), (S::Ss, Spot::SS)]),
        ];
        for (pos, list) in jobs {
            let mut used: Vec<usize> = Vec::new();
            for &(slot, sp) in list {
                let named = (0..self.team.players.len())
                    .find(|&i| self.job[i] == Some(sp) && self.can_go(i) && !used.contains(&i));
                if let Some(i) = named {
                    m[slot as usize] = Some(i);
                    used.push(i);
                }
            }
            for &(slot, _) in list {
                if m[slot as usize].is_none() {
                    let next = self.depth.list(pos).iter().copied().find(|&i| self.can_go(i) && !used.contains(&i));
                    if let Some(i) = next {
                        m[slot as usize] = Some(i);
                        used.push(i);
                    }
                }
            }
        }
        m
    }

    /// What a man's place on the team is worth to a kick unit's pick: a
    /// starter is kept off, one who gave his word to play them comes first.
    fn unit_lean(&self, i: usize) -> f64 {
        match () {
            _ if self.team.players[i].units => KICK_UNIT_WORD,
            _ if self.starts(i) => -KICK_UNIT_STARTER,
            _ => 0.0,
        }
    }

    /// The `n` who cover a kick best among these positions' men
    /// (`KICK_COVER`, a starter only when the backups are far worse, as on
    /// kickoffs), for a punt team's spot more than one position plays.
    fn cover_best(&self, from: &[Position], n: usize, used: &mut Vec<usize>) -> Vec<usize> {
        let score = |i: usize| {
            let p = &self.team.players[i];
            KICK_COVER[0] * p.a(Attr::Speed)
                + KICK_COVER[1] * p.a(Attr::Tackling)
                + KICK_COVER[2] * p.a(Attr::BlockShedding)
                + self.unit_lean(i)
        };
        let mut pool: Vec<usize> = from
            .iter()
            .flat_map(|&pos| self.depth.list(pos).iter().copied())
            .filter(|&i| !self.out[i] && !used.contains(&i) && !self.benched[i] && !self.held(i))
            .collect();
        pool.sort_by(|&a, &b| score(b).same_cmp(&score(a)));
        pool.dedup();
        let mut out: Vec<usize> = pool.into_iter().take(n).collect();
        used.extend(out.iter().copied());
        // A thin bench, or a decided game with the starters pulled: the
        // next men up at the first of these positions, found as any other
        // pick finds them, so the unit is never a man short.
        if out.len() < n {
            out.extend(self.pick(from[0], n - out.len(), used));
        }
        out
    }

    fn cover_pick(&self, pos: Position, n: usize, used: &mut Vec<usize>) -> Vec<usize> {
        let list: Vec<usize> = self
            .depth
            .list(pos)
            .iter()
            .copied()
            .filter(|&i| !self.out[i] && !used.contains(&i) && !self.benched[i] && !self.held(i))
            .collect();
        let (sworn, list): (Vec<usize>, Vec<usize>) = list.iter().partition(|&&i| self.team.players[i].units);
        let (starters, backups): (Vec<usize>, Vec<usize>) = list.iter().partition(|&&i| self.starts(i));
        let out: Vec<usize> = sworn.into_iter().chain(backups).chain(starters).take(n).collect();
        if out.len() < n {
            return self.pick(pos, n, used);
        }
        used.extend(out.iter().copied());
        out
    }

    /// The staff's rotation of the inside line (item 29, `DT_WAVE_SPREAD`):
    /// the room's men put in the order they go in on this snap, the man
    /// furthest behind his planned share first. Only on defense at
    /// scrimmage; against a no-huddle the men already on stay on; and not
    /// at all when your own rotation plan (G15) names a man of the room.
    fn line_waves(&self, pos: Position, list: &mut [(usize, f64)]) {
        if !self.scrimmage || !self.defending || list.len() < 2 {
            return;
        }
        let room = self.depth.list(pos);
        if room.iter().any(|&i| self.rot[i] != 0) {
            return;
        }
        if self.frozen {
            list.sort_by_key(|x| !self.last_on[x.0]);
            return;
        }
        // The room's tackles share the plan; an edge listed behind them
        // fills in after them (the passing-down front, `edge_inside`, is
        // where he comes inside).
        let own = |x: &(usize, f64)| self.tackle[x.0];
        list.sort_by_key(|x| !own(x));
        let men = list.iter().filter(|x| own(x)).count();
        let list = &mut list[..men];
        if men < 2 {
            return;
        }
        // On a passing down the staff wants its best pass rushers inside,
        // whatever they give against the run; the snaps they play there
        // count against their share, so the run stoppers play more of the
        // early downs.
        let (value, spread): (Vec<f64>, f64) = if self.passing {
            (list.iter().map(|x| self.inside[x.0]).collect(), PASS_WAVE_SPREAD)
        } else {
            (list.iter().map(|x| x.1).collect(), DT_WAVE_SPREAD)
        };
        let best = value.iter().copied().fold(f64::MIN, f64::max);
        let w: Vec<f64> = value.iter().map(|v| (-(best - v) / spread).same_exp()).collect();
        let sum: f64 = w.iter().sum();
        let played: f64 = list.iter().map(|x| self.snaps[x.0] as f64).sum();
        let key: Vec<f64> = list
            .iter()
            .zip(&w)
            .map(|(x, wk)| {
                wk / sum * played - self.snaps[x.0] as f64 + if self.last_on[x.0] { DT_WAVE_STAY } else { 0.0 }
            })
            .collect();
        let mut idx: Vec<usize> = (0..list.len()).collect();
        idx.sort_by(|&a, &b| key[b].same_cmp(&key[a]).then(a.cmp(&b)));
        let sorted: Vec<(usize, f64)> = idx.iter().map(|&k| list[k]).collect();
        list.copy_from_slice(&sorted);
    }

    fn pick(&self, pos: Position, n: usize, used: &mut Vec<usize>) -> Vec<usize> {
        // Each man with his rating here, read once a game (`rated`): the
        // same numbers `rating` gives.
        let mut list: Vec<(usize, f64)> = self
            .depth
            .list(pos)
            .iter()
            .copied()
            .zip(self.rated[pos.index()].iter().copied())
            .filter(|&(i, _)| !self.out[i] && !used.contains(&i) && !self.benched[i] && !self.held(i))
            .collect();
        if pos == Position::DT {
            self.line_waves(pos, &mut list);
        }
        let th = if self.frozen { 0.0 } else { self.threshold(pos) };
        let mut out = Vec::new();
        let mut skipped = Vec::new();
        // The fresh men already named to spell someone: one backup spells
        // one starter (bug 358's review: with edges spelled readily, one
        // fresh edge sat both tired starters and the fourth edge played).
        let mut claimed = Vec::new();
        for &(i, ri) in &list {
            if out.len() == n {
                break;
            }
            // The rotation's whole-series men stay on (G15).
            if self.energy[i] < th && self.rot[i] != 1 && !(self.scrimmage && self.owed[i]) {
                // The more worn he is, the bigger the drop a coach accepts to
                // spell him, so a star back or rusher still comes out for a
                // breather. It used to be a flat 9 points: a star never came
                // out and took nine of ten carries (trial 7 finding 2). Now
                // the lead back takes about 65% of the backs' carries in an
                // NFL game (real 70%, 59% over a season with the games he
                // misses), 53% in FBS, and a star 15 points better about 82%
                // (real stars about 80-85%; proposed, not confirmed).
                // Edges come out more readily (bug 358): a star edge played
                // 90% of the team's snaps and the top sack seasons were
                // all volume (real top 1% 77%).
                let allow = if pos == Position::EDGE { EDGE_ALLOW } else { 60.0 } * (th - self.energy[i]);
                let next = list.iter().copied().find(|&(j, rj)| {
                    j != i
                        && !out.contains(&j)
                        && !skipped.contains(&j)
                        && !claimed.contains(&j)
                        && self.energy[j] >= th
                        && rj >= ri - allow
                });
                if let Some((j, _)) = next {
                    skipped.push(i);
                    claimed.push(j);
                    continue;
                }
            }
            out.push(i);
        }
        for &i in &skipped {
            if out.len() < n {
                out.push(i);
            }
        }
        // A thin roster: a rested man from the same position group (fix
        // list 3.2); in a decided game the pulled starters come back before
        // anyone plays out of his group, the least important first; only
        // then the best athlete left from anywhere, an emergency (3.6).
        let all = 0..self.team.players.len();
        let group = spots::group(pos);
        let in_group = |i: usize| spots::group(self.team.players[i].position) == group;
        while out.len() < n {
            let free = |i: usize| !self.out[i] && !used.contains(&i) && !out.contains(&i);
            // Each man rated once, not on every comparison: the same
            // numbers, so `max_by` keeps the same man.
            let best = |f: &dyn Fn(usize) -> bool| {
                all.clone()
                    .filter(|&i| free(i) && f(i))
                    .map(|i| (i, self.rating(i, pos)))
                    .max_by(|a, b| a.1.same_cmp(&b.1))
                    .map(|x| x.0)
            };
            // The week's plan holds until the group runs out: a man at his
            // snap limit, kept to base downs or resting his series comes
            // back only before anyone from outside the group.
            let any = best(&|i| !self.benched[i] && !self.held(i) && in_group(i))
                .or_else(|| self.depth.list(pos).iter().rev().copied().find(|&i| free(i) && !self.held(i)))
                .or_else(|| best(&|i| !self.benched[i] && in_group(i)))
                .or_else(|| self.depth.list(pos).iter().rev().copied().find(|&i| free(i)))
                .or_else(|| best(&in_group))
                .or_else(|| best(&|i| !self.benched[i]))
                .or_else(|| best(&|_| true));
            match any {
                Some(i) => out.push(i),
                None => break,
            }
        }
        // A man behind the number you gave him goes in for the last man on
        // who isn't (`pace`).
        let on: Vec<usize> = used.iter().chain(&out).copied().collect();
        for i in self.owed_at(pos, &on) {
            match out.iter_mut().rev().find(|j| !self.owed[**j]) {
                Some(j) => *j = i,
                None => break,
            }
        }
        used.extend(out.iter().copied());
        out
    }

    fn rating(&self, i: usize, pos: Position) -> f64 {
        seen_at(&self.team.players[i], pos)
    }

    /// The first player on a list who is still in the game.
    fn first_up(&self, list: &[usize]) -> Option<usize> {
        list.iter().copied().find(|&i| !self.out[i] && !self.sat[i])
    }

    /// The best leg left in the game at a kicking job.
    fn best_leg(&self, pos: Position) -> usize {
        (0..self.team.players.len())
            .filter(|&i| !self.out[i])
            .max_by(|&a, &b| self.rating(a, pos).same_cmp(&self.rating(b, pos)))
            .unwrap_or(0)
    }

    /// The field goal kicker (fix list 1.9): the K list, then the punter's
    /// leg, then whoever kicks best.
    fn fg_kicker(&self) -> usize {
        self.first_up(self.depth.list(Position::K))
            .or_else(|| self.first_up(self.depth.list(Position::P)))
            .unwrap_or_else(|| self.best_leg(Position::K))
    }

    /// The punter (fix list 1.9): the P list, then the kicker's leg.
    fn punter(&self) -> usize {
        self.first_up(self.depth.list(Position::P))
            .or_else(|| self.first_up(self.depth.list(Position::K)))
            .unwrap_or_else(|| self.best_leg(Position::P))
    }

    /// The kickoff kicker (fix list 1.8): the best leg among the kickers.
    fn kickoff_kicker(&self) -> usize {
        self.first_up(&self.depth.kickoff).unwrap_or_else(|| self.fg_kicker())
    }

    /// The long snapper: the depth chart's; if he is hurt, or kicking or
    /// punting after an injury to a leg, the next listed long snapper, else
    /// the best snap left in the game who is not kicking or punting.
    fn snapper(&self) -> usize {
        let d = &self.depth;
        let legs = [self.fg_kicker(), self.punter()];
        if !self.out[d.snapper] && !legs.contains(&d.snapper) {
            return d.snapper;
        }
        let ps = &self.team.players;
        let free = |i: usize| !self.out[i] && !legs.contains(&i);
        let snap = |i: usize| ps[i].a(Attr::LongSnapping) + 0.1 * ps[i].a(Attr::FootballIq);
        d.list(Position::LS)
            .iter()
            .copied()
            .find(|&i| free(i) && ps[i].position == Position::LS)
            .or_else(|| (0..ps.len()).filter(|&i| free(i)).max_by(|&a, &b| snap(a).same_cmp(&snap(b))))
            .unwrap_or(d.snapper)
    }

    /// The holder for a kick: the depth chart's (the punter, or the backup
    /// quarterback); if he is hurt, kicking or snapping, a quarterback (the
    /// backup first), else the surest hands left. A man sat for the game
    /// holds only when none of the others can: the chart lists him behind
    /// the man who took his place (`reseat`), so he reads as the backup.
    fn holder(&self, kicker: usize, snapper: usize) -> usize {
        let free = |i: usize| !self.out[i] && i != kicker && i != snapper;
        let ps = &self.team.players;
        let qbs = self.depth.list(Position::QB);
        let hands = |i: usize| ps[i].a(Attr::Catching) + ps[i].a(Attr::Concentration);
        let mut order = vec![self.depth.holder];
        order.extend(qbs.iter().skip(1).chain(qbs.iter().take(1)));
        order
            .iter()
            .copied()
            .find(|&i| free(i) && !self.sat[i])
            .or_else(|| order.iter().copied().find(|&i| free(i)))
            .or_else(|| (0..ps.len()).filter(|&i| free(i)).max_by(|&a, &b| hands(a).same_cmp(&hands(b))))
            .unwrap_or(self.depth.holder)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Next {
    Kickoff { team: usize, from: f64, onside: bool },
    Pat(usize),
    Scrimmage,
}

/// A fake punt's two units on the field, by their scrimmage roles, and
/// whether the return unit showed the look (G18).
type FakeUnits = (Vec<(ORole, usize)>, Vec<(DSlot, usize)>, bool);

struct Game<'a> {
    s: &'a GameSetup<'a>,
    /// The weather now: the kickoff's until it turns (`sky_turns`).
    cond: Conditions,
    /// How many of the sky's turns have come, and the snap by which legs
    /// gone cold in a lightning delay are warm again.
    turned: usize,
    warm_by: u32,
    /// How wet the field was when the rain stopped, and the snap it did.
    damp: (f64, u32),
    sides: [Side<'a>; 2],
    rng: Rng,
    crew: Crew,
    stats: GameStats,
    res: GameResult,
    quarter: u8,
    clock: f64,
    running: bool,
    poss: usize,
    x: f64,
    down: u8,
    togo: f64,
    ball_y: f64,
    next: Next,
    over: bool,
    receive_first: usize,
    n: u32,
    after_turnover: bool,
    two_min_warned: bool,
    /// The two-minute warning came while this play was on (engine gaps
    /// item 27): the clock stops where the play ended and starts again on
    /// the snap.
    warned_in_play: bool,
    /// Seconds the clock ran after the last play ended, before this snap's
    /// ask (minor bug 407): a timeout called there gives them back.
    ran_off: f64,
    /// The period goes on for an untimed down (engine gaps item 22).
    untimed: bool,
    /// The last kick was fair caught and the book has the fair catch kick:
    /// the next snap may be a free kick at the posts instead.
    free_kick: bool,
    /// This snap may be that free kick.
    free_now: bool,
    // overtime
    ot: bool,
    ot_round: u32,
    ot_poss: [u32; 2],
    ot_first: usize,
    drive_start_poss: usize,
    /// The coaches' own judgment calls draw from their own stream, so a game
    /// that never gets out of hand plays out the same with or without them.
    mind: Rng,
    /// The last garbage-time review: (drives started, quarter).
    reviewed: Option<(u32, u8)>,
    /// Time since the last snap as a share of a normal huddle's (S10):
    /// players get their breath back with time, not per play.
    pace: f64,
    /// The offense went to the line without a huddle (S10): the defense
    /// can't substitute.
    no_huddle: bool,
    /// Drives begun by both sides at the last snap (`quick_change`).
    drives_seen: u32,
    /// Game day control (section 9): your link to the game, set only on a
    /// game you play live.
    ctl: Option<Control>,
    /// The game stopped for you; everything after is thrown away.
    paused: bool,
    /// A point that stops for you: the game plays on until your staff's
    /// choice is known, then stops.
    probe: Option<Ask>,
    /// The staffs put their situational backs on (scheme-fit item 11): off
    /// in a bare game for the tools, whose snaps read one back.
    subs: bool,
    /// Your answer for this snap.
    snap_input: Option<Input>,
    /// The model's numbers for this snap's 4th down, for its play record.
    fourth_note: Option<[f32; 4]>,
    /// Your marks for the snap's record: (you called the offense, you
    /// called the defense, off the sheet, the staff's call you replaced).
    mark: (bool, bool, bool, String),
    /// The officials (game day topic 6): their eye and their own stream.
    eye: live::Eye,
    refs: Rng,
    replay: Replay,
    challenges: [u8; 2],
    challenge_wins: [u8; 2],
    /// The ends were swapped at the toss (a winner took the wind).
    flipped: bool,
    /// Your offense's tempo.
    tempo: Tempo,
    /// The coin toss and overtime toss draw here.
    toss_rng: Rng,
    /// Yards the next kickoff moves back: an excessive celebration after a
    /// touchdown is enforced on it. Below 0: up the field, for the other
    /// side's foul.
    kick_back: f64,
    /// Yards the second half's kickoff moves for a foul on the first half's
    /// last touchdown: (the team that scored, yards back for it).
    half_back: Option<(usize, f64)>,
    /// The scored-on team's foul on the touchdown whose try comes next
    /// (`td_foul`): the kind, its man and its yards.
    td_foul: Option<(FoulKind, u32, f64)>,
    /// That foul, waiting for your choice (`Pending::td_foul`).
    td_offer: Option<live::TdFoulOffer>,
    /// A flag on the try just snapped that plays it again.
    try_flag: Option<TryFlag>,
    /// A flag on your try, waiting for your choice (`Pending::try_foul`).
    try_offer: Option<live::TryFoulOffer>,
    /// Yards the next overtime series starts back for one.
    series_back: f64,
    /// A try after a touchdown is being played: untimed, and it scores
    /// only as a try (one, two or three points), never as a touchdown.
    trying: bool,
    /// This snap must be played, not punted or kicked: the other leagues'
    /// fourth-down play in place of an onside kick (X7).
    must_go: bool,
    /// The defense's call this snap came off its script (G11).
    def_script: bool,
    /// What everyone's tape said of this snap's look (`guess`).
    guessed: super::guess::Guess,
    /// The return team showed the look on this punt (G18), for its record.
    kick_look: bool,
    /// Five yards already given up before this kick (EG5): a delay of game
    /// to back up the punt, or one at the end of a hard count, so the coach
    /// doesn't take another. Cleared when a kick or a snap is played.
    kick_delay: bool,
    /// A fake punt's two units on the field and the look (G18): the next
    /// scrimmage snap is played with them.
    fake: Option<FakeUnits>,
    /// The fake's units are the field goal unit's (engine gaps item 21).
    fake_kick: bool,
    /// Players waiting for a sideline word (dialogue D6), the plays read
    /// for mistakes so far, and this drive's offensive fouls (team, id).
    due: Vec<super::talk::WordDue>,
    scanned: usize,
    drive_fouls: Vec<(usize, u32)>,
    /// The one word that comes to you at this stoppage, the costliest
    /// (lane J24): its player's id, chosen when the plays are read.
    word_pick: Option<u32>,
    /// The men who need the ball whom a staff hasn't seen to yet (team, his
    /// place in its `Side::waits`), and the plays read for their waits so
    /// far (`wants_ball`).
    ball_due: Vec<(usize, usize)>,
    waited: Option<usize>,
    /// The one of them who comes to you at this stoppage (his place in your
    /// side's `Side::waits`), chosen when the plays are read.
    ball_pick: Option<usize>,
    /// Changing the lineup (`pull`): the plays read into each man's day so
    /// far, the drive each side's offense and defense was last looked at,
    /// the changes each staff wants that haven't been made or turned down,
    /// and how much surer each has to be to change quarterbacks again.
    seen: usize,
    looks: [[u32; 2]; 2],
    offers: [Vec<Offer>; 2],
    qb_changes: [u8; 2],
    /// A practice drill's rep and its number at its station (practice
    /// drills): who works it rotates by the number.
    drill: Drill,
    drill_rep: u32,
}

/// Whether a plan's "if they do this" line (`roster::IFS`) shows in a
/// game's snaps so far, for team `t`: its words and the man it names (the
/// receiver to bracket, the corner to attack). `on` says a man is on the
/// other team's roster, `cb` that he is one of its corners. The engine
/// checks it at each new drive (`Game::plan_lines`); the plan's look back
/// reads a line you took off against the whole game (lane J21).
pub fn plan_trigger(
    k: u8,
    plays: &[PlayRecord],
    t: usize,
    on: impl Fn(u32) -> bool,
    cb: impl Fn(u32) -> bool,
) -> Option<(String, Option<u32>)> {
    let them = 1 - t;
    let real = |r: &&PlayRecord| matches!(r.kind, PlayType::Run | PlayType::Pass) && !r.nullified;
    match k {
        0 => {
            let pd: Vec<&PlayRecord> = plays
                .iter()
                .filter(|r| r.offense == t)
                .filter(real)
                .filter(|r| (r.down >= 3 && r.togo >= 4.0) || (r.down == 2 && r.togo >= 8.0))
                .collect();
            let b = pd.iter().filter(|r| r.blitz).count();
            if pd.len() < 8 || (b as f64) < 0.4 * pd.len() as f64 {
                return None;
            }
            Some((format!("they blitzed on {b} of {} passing downs", pd.len()), None))
        }
        1 => {
            let n = plays.iter().filter(|r| r.offense == them && r.scramble).count();
            if n < 3 {
                return None;
            }
            Some((format!("their quarterback has scrambled {n} times"), None))
        }
        2 => {
            let mut by: Vec<(u32, f64)> = Vec::new();
            for r in plays.iter().filter(|r| r.offense == them && r.complete && !r.nullified) {
                if let Some(id) = r.target {
                    match by.iter_mut().find(|x| x.0 == id) {
                        Some(x) => x.1 += r.yards,
                        None => by.push((id, r.yards)),
                    }
                }
            }
            let &(id, y) = by.iter().max_by(|a, b| a.1.same_cmp(&b.1))?;
            if !on(id) || y < 60.0 {
                return None;
            }
            Some((format!("their top receiver has {y:.0} yards"), Some(id)))
        }
        3 => {
            let runs: Vec<&PlayRecord> =
                plays.iter().filter(|r| r.offense == them && r.kind == PlayType::Run && !r.nullified).collect();
            let ypc = runs.iter().map(|r| r.yards).sum::<f64>() / runs.len().max(1) as f64;
            if runs.len() < 10 || ypc < 5.0 {
                return None;
            }
            Some((format!("they are running for {ypc:.1} a carry"), None))
        }
        4 => {
            let ours: Vec<&PlayRecord> = plays.iter().filter(|r| r.offense == t).filter(real).collect();
            let light = ours.iter().filter(|r| r.box_count > 0 && r.box_count <= 6).count();
            if ours.len() < 12 || (light as f64) < 0.6 * ours.len() as f64 {
                return None;
            }
            Some((format!("they have shown six or fewer in the box on {light} of {} snaps", ours.len()), None))
        }
        _ => {
            let mut by: Vec<(u32, u32)> = Vec::new();
            for r in plays.iter().filter(|r| r.offense == t && r.complete && r.yards >= 15.0) {
                if let Some(d) = r.defender {
                    match by.iter_mut().find(|x| x.0 == d) {
                        Some(x) => x.1 += 1,
                        None => by.push((d, 1)),
                    }
                }
            }
            let c = by.iter().filter(|x| x.1 >= 2).find(|x| cb(x.0))?;
            Some(("one of their corners has given up two catches of 15 yards".to_string(), Some(c.0)))
        }
    }
}

/// Play a game.
pub fn play_game(setup: &GameSetup) -> GameResult {
    play_game_ctl(setup, Control { team: 9, ..Control::default() }).0
}

/// Play a game with your control (`live`): to the end, or to the next
/// point that waits for you. Returns what has been played, the control
/// (with the decision that waits, if any) and where the game stands.
pub fn play_game_ctl(setup: &GameSetup, ctl: Control) -> (GameResult, Control, View) {
    // The field this game is played on (the other leagues' books, X7).
    let _field = FieldGuard::set(setup.rules.code.field);
    let mut rng = Rng::new(((setup.seed >> 32) as u32) ^ (setup.seed as u32) ^ 0x9E37_79B9);
    let mut crew = Crew::draw(&mut rng);
    if let [Some(a), Some(b)] = [setup.home, setup.away].map(|t| t.league.as_ref().and_then(|l| l.discipline())) {
        crew.standard = 0.5 * (a + b);
    }
    let t = setup.rules.timeouts;
    let mut sides =
        [Side::new(setup.home, setup.two_way_margin[0], t), Side::new(setup.away, setup.two_way_margin[1], t)];
    // Form (minor bug 287): each man's level today, drawn once a game on his
    // own stream, N(0, 3) rating points at Consistency 10, 4.1 at 4 and 1.9
    // at 16 (proposed, not confirmed). The engine's passers already varied
    // from game to game a little more than real ones (EPA a dropback, true
    // sd 0.167 against nflverse's 0.154), so form stays small: at 5 points
    // it added 1.4 points of runs stuffed at or behind the line (a run is
    // stuffed by the one block that loses) and widened the score spread.
    for side in sides.iter_mut() {
        side.inside = side.team.players.iter().map(|p| inside_rush(setup.rules.level, p)).collect();
        for (i, p) in side.team.players.iter().enumerate() {
            let mut r = Rng::new(((setup.seed >> 21) as u32) ^ (setup.seed as u32).rotate_left(9) ^ p.id ^ 0x0F0E_2870);
            let steady = clamp(1.0 + 0.6 * (10.0 - p.traits.consistency) / 10.0, 0.2, 2.0);
            side.form[i] = FORM_SD * steady * r.normal(0.0, 1.0);
        }
    }
    // Game prep: each staff studies the other's film (plays and tactics
    // topic 5.1) and makes its matchup plan (5.4).
    let (hs, as_) = (setup.home.staff, setup.away.staff);
    let mut prep = Rng::new(((setup.seed >> 17) as u32) ^ (setup.seed as u32).rotate_left(5) ^ 0x3C6E_F372);
    let book = Book::of(setup.rules.level);
    sides[0].mem.prepare(&as_, &setup.away.film, &hs, book, &mut prep);
    sides[1].mem.prepare(&hs, &setup.home.film, &as_, book, &mut prep);
    // The quarterback's checks and the "if" lines (G19, G20): each staff
    // reads them off the other team's film, the same way for every team;
    // your week's plan sets yours.
    for (k, side) in sides.iter_mut().enumerate() {
        if !side.team.prep.planned {
            let film = if k == 0 { &setup.away.film } else { &setup.home.film };
            side.checks = staff_checks(film);
            side.ifs = staff_ifs(film);
        }
    }
    // What each team shows more and less of this week (`week`), before the
    // sheets, which are drafted to it: your coordinators made theirs with
    // your week. Own stream, so the draws around it stay.
    let mut week_rng = Rng::new(((setup.seed >> 13) as u32) ^ (setup.seed as u32).rotate_left(19) ^ 0x5BE0_CD19);
    let weeks = [0, 1].map(|k| {
        let (me, them) = (&sides[k], &sides[1 - k]);
        let men = roster_fit::depth_men(them.team, &them.depth);
        let fit = roster_fit::DefFit::of(&them.team.players, &men, setup.rules.level, them.team.league.as_deref());
        let made = WeekPlan::make(&me.team.staff, &them.team.film, &fit, book, &mut week_rng);
        me.team.prep.week.unwrap_or_else(|| made.held(&me.team.staff, &plan_lean(&me.team.prep, |_| true)))
    });
    // The call sheets (update 2, G7-G13): a team whose week gave it none
    // has its coordinators draft one now, from the other team's film and
    // the tells in its own, the same draft as yours. Its own key, so the
    // game's stream is the one it was.
    for (k, side) in sides.iter_mut().enumerate() {
        if side.team.prep.planned || !side.card.is_empty() || !super::sheet::drafts_at_kickoff(k, setup.rules.level) {
            continue;
        }
        let (opp, own) = if k == 0 { (setup.away, setup.home) } else { (setup.home, setup.away) };
        let qb_run = side
            .depth
            .list(Position::QB)
            .iter()
            .copied()
            .find(|&i| !side.out[i])
            .map_or(0.0, |i| qb_run(&side.team.players[i]));
        let qb_legs = side
            .depth
            .list(Position::QB)
            .iter()
            .copied()
            .find(|&i| !side.out[i])
            .map_or(0.0, |i| qb_legs(&side.team.players[i], setup.rules.level, side.team.league.as_deref()));
        let inp = crate::world::plans::DraftIn {
            film: opp.film.clone(),
            level: setup.rules.level,
            two_from: setup.rules.two_point_from,
            qb_run,
            qb_legs,
            kill: side.depth.list(Position::QB).iter().copied().find(|&i| !side.out[i]).map_or(0.0, |i| {
                let crowd = if setup.neutral || k == 0 { 0.0 } else { setup.cond.crowd * side.team.prep.noise };
                kill_share(side.team, &side.team.players[i], side.checks, two_high_share(&opp.film) as f64, crowd)
            }),
            seed: ((setup.seed >> 29) as u32) ^ (setup.seed as u32).rotate_left(11) ^ 0x51EE_7000 ^ k as u32,
            favs: Vec::new(),
            tells: crate::world::plans::film_tells(&own.film),
            designs: Vec::new(),
            players: setup.rules.code.players,
            plan: weeks[k],
        };
        side.card = crate::world::plans::kickoff_card(side.team, &inp);
    }
    let plans: Vec<calling::Plan> = (0..2)
        .map(|k| {
            let (me, them) = (&sides[k], &sides[1 - k]);
            let rated = |side: &Side, pos: Position, n: usize, sp: Spot| -> Vec<(usize, f64)> {
                side.depth.list(pos).iter().take(n).map(|&i| (i, side.team.players[i].spot_r[sp.index()])).collect()
            };
            let their_cbs = rated(them, Position::CB, 2, Spot::CB);
            let their_wrs = rated(them, Position::WR, 3, Spot::WR);
            let our_cbs: Vec<f64> = rated(me, Position::CB, 2, Spot::CB).iter().map(|x| x.1).collect();
            let qb_run = them.depth.list(Position::QB).first().map_or(0.0, |&i| qb_spy(&them.team.players[i]));
            // Their rushers on our pass blockers (A8).
            let mut rushers = rated(them, Position::EDGE, 2, Spot::EDGE);
            rushers.extend(rated(them, Position::DT, 2, Spot::DT));
            let our_ol: Vec<f64> = rated(me, Position::OT, 2, Spot::LT).iter().map(|x| x.1).collect();
            // Their receivers' and our corners' deep speed (S10a-S10d): their
            // top three and their burner against our top two.
            let deep = |side: &Side, i: usize| super::roster::deep_speed(&side.team.players[i]);
            let mut their_deep: Vec<(usize, f64)> = their_wrs.iter().map(|&(i, _)| (i, deep(them, i))).collect();
            if let Some(b) = them.depth.burner.filter(|b| !their_deep.iter().any(|x| x.0 == *b)) {
                their_deep.push((b, deep(them, b)));
            }
            let our_deep: Vec<f64> = me.depth.list(Position::CB).iter().take(2).map(|&i| deep(me, i)).collect();
            let fed: Vec<(usize, f64)> =
                their_wrs.iter().map(|&(i, _)| (i, them.team.film.first_share(them.team.players[i].id))).collect();
            calling::make_plan(
                &me.team.staff,
                &their_cbs,
                &their_wrs,
                &our_cbs,
                qb_run,
                &rushers,
                &our_ol,
                (&their_deep, &our_deep),
                &fed,
                &mut prep,
            )
        })
        .collect();
    for (side, (plan, week)) in sides.iter_mut().zip(plans.into_iter().zip(weeks)) {
        side.mem.plan = calling::Plan { week, ..plan };
    }
    // Your answers to their personnel groups this week (update 2, G16) and
    // your word on their shells.
    for side in sides.iter_mut() {
        side.mem.plan.stand(&side.team.prep);
    }
    // Moves against the other team's habits (tendencies topic 4.4), from
    // what each staff's film study reads of them. Own stream, so the plans
    // above keep their draws.
    let mut habit_rng = Rng::new(((setup.seed >> 23) as u32) ^ (setup.seed as u32).rotate_left(7) ^ 0x7E4D_A11B);
    for k in 0..2 {
        let them = &sides[1 - k];
        let study = sides[k].team.staff.film_study;
        let mean = |pos: &[Position], n: usize, t: crate::tendencies::Tend| {
            let v: Vec<f64> = pos
                .iter()
                .flat_map(|&p| them.depth.list(p).iter().take(n).map(|&i| them.team.players[i].tend.get(t)))
                .collect();
            if v.is_empty() { crate::tendencies::MID } else { v.iter().sum::<f64>() / v.len() as f64 }
        };
        use crate::tendencies::Tend;
        let snap = mean(&[Position::EDGE, Position::DT], 2, Tend::SnapTiming);
        let jump = mean(&[Position::CB, Position::S], 2, Tend::JumpRoutes);
        let up = mean(&[Position::EDGE], 2, Tend::Upfield);
        let ret = them
            .depth
            .kick_returners
            .first()
            .map_or(crate::tendencies::MID, |&i| them.team.players[i].tend.get(Tend::ReturnRisk));
        sides[k].mem.plan.vs = calling::VsHabits {
            hard_count: calling::read_habit(snap, study, &mut habit_rng),
            double_moves: calling::read_habit(jump, study, &mut habit_rng),
            draws: calling::read_habit(up, study, &mut habit_rng),
            kick_deep: calling::read_habit(ret, study, &mut habit_rng),
        };
    }
    // Your own film study (game day topic 1): no draws.
    if ctl.team < 2
        && let Some(f) = &ctl.prep.study
    {
        sides[ctl.team].mem.study(f, book);
    }
    // The box each coordinator plans for this opponent (`answers::box_plan`):
    // how much they lean to the pass on film past the league on the same
    // downs, and how much more their men gain running than throwing as his
    // scouts read them. Own stream, so the draws above stay.
    let mut box_rng = Rng::new(((setup.seed >> 19) as u32) ^ (setup.seed as u32).rotate_left(13) ^ 0x2B7E_1516);
    for k in 0..2 {
        let them = &sides[1 - k];
        let men = roster_fit::depth_men(them.team, &them.depth);
        let fit = roster_fit::OffFit::of(&them.team.players, &men, setup.rules.level, them.team.league.as_deref());
        let gap = fit.runs_over_passes();
        let mem = &sides[k].mem;
        let lean = (mem.opp_pass - mem.opp_pass_xp) / mem.opp_plays.max(1.0);
        let c = sides[k].team.staff.defense;
        let (load, light, high) = super::answers::box_plan(lean, gap, &c, &mut box_rng);
        sides[k].mem.plan.load = load;
        sides[k].mem.plan.light = light;
        sides[k].mem.plan.high = high;
    }
    let mut mind = Rng::new(((setup.seed >> 29) as u32) ^ (setup.seed as u32).rotate_left(11) ^ 0x6A09_E667);
    let habits = garbage::habits(setup.rules.level);
    for (k, side) in sides.iter_mut().enumerate() {
        let st = side.team.staff;
        side.coach = garbage::Coach::new(st.game_management, st.sportsmanship, setup.context[k], &habits, &mut mind);
    }
    let mut g = Game {
        s: setup,
        cond: setup.cond,
        turned: 0,
        warm_by: 0,
        damp: (0.0, 0),
        sides,
        rng,
        crew,
        stats: GameStats { level: Some(setup.rules.level), ..Default::default() },
        res: GameResult::default(),
        quarter: 1,
        clock: setup.rules.quarter,
        running: false,
        poss: 0,
        x: 25.0,
        down: 1,
        togo: 10.0,
        ball_y: mid(),
        next: Next::Scrimmage,
        over: false,
        receive_first: 0,
        n: 0,
        after_turnover: false,
        two_min_warned: false,
        warned_in_play: false,
        ran_off: 0.0,
        untimed: false,
        free_kick: false,
        free_now: false,
        pace: 1.0,
        no_huddle: false,
        drives_seen: 0,
        kick_back: 0.0,
        half_back: None,
        td_foul: None,
        td_offer: None,
        try_flag: None,
        try_offer: None,
        series_back: 0.0,
        ot: false,
        ot_round: 0,
        ot_poss: [0, 0],
        ot_first: 0,
        drive_start_poss: 0,
        mind,
        reviewed: None,
        ctl: if ctl.team < 2 { Some(ctl) } else { None },
        paused: false,
        probe: None,
        subs: true,
        snap_input: None,
        fourth_note: None,
        mark: (false, false, false, String::new()),
        eye: live::Eye { miss: 1.0 },
        refs: Rng::new(live::ref_seed(setup.seed)),
        replay: Replay::of(setup.rules.level, setup.home.staff.year),
        challenges: [0; 2],
        challenge_wins: [0; 2],
        flipped: false,
        tempo: Tempo::Normal,
        toss_rng: Rng::new(live::toss_seed(setup.seed)),
        trying: false,
        must_go: false,
        def_script: false,
        guessed: Default::default(),
        kick_look: false,
        kick_delay: false,
        fake: None,
        fake_kick: false,
        due: Vec::new(),
        scanned: 0,
        drive_fouls: Vec::new(),
        word_pick: None,
        ball_due: Vec::new(),
        ball_pick: None,
        waited: None,
        seen: 0,
        looks: [[0; 2]; 2],
        offers: [Vec::new(), Vec::new()],
        qb_changes: [0; 2],
        drill: Drill::Team,
        drill_rep: 0,
    };
    if let Some(c) = g.ctl.as_mut() {
        c.asked = 0;
        c.pending = None;
        c.pause_at = None;
    }
    // Your matchup plan and tempo for the game (topic 2).
    if let Some(c) = g.ctl.as_ref() {
        let (team, plan, tempo) = (c.team, c.prep.plan, c.prep.tempo);
        if plan != live::PlanChange::default() {
            g.apply_plan(team, plan);
        }
        g.tempo = tempo;
    }
    // The pregame talks (dialogue D4): yours, or each head coach's own.
    let mine = g.ctl.as_ref().and_then(|c| c.prep.talk.map(|p| (c.team, p, c.prep.tilts.clone())));
    for k in 0..2 {
        let (pick, tilts) = match mine.as_ref().filter(|m| m.0 == k) {
            Some(m) => (Some(m.1), m.2.clone()),
            None => (None, Vec::new()),
        };
        g.room_talk(k, super::talk::Moment::Pregame, pick, &tilts);
    }
    // Sitting the first half (coach fire, item 4): a targeting ejection in
    // the second half of his last game.
    for k in 0..2 {
        let team: &GameTeam = g.sides[k].team;
        for id in &team.day.first_half {
            if let Some(i) = team.players.iter().position(|p| p.id == *id) {
                g.sides[k].out[i] = true;
            }
        }
    }
    g.sky_turns();
    g.eye = live::draw_eye(&mut g.refs);
    g.challenges = [g.replay.challenges; 2];
    let drawn = if g.rng.chance(0.5) { 0 } else { 1 };
    // No toss for a game called off before it.
    g.receive_first = if g.over { drawn } else { g.coin_toss(drawn) };
    let kick_from = setup.rules.kickoff_from;
    g.next = Next::Kickoff { team: 1 - g.receive_first, from: kick_from, onside: false };
    g.stats.quarters.push([0, 0]);
    let mut guard = 0;
    while !g.over && guard < 600 {
        guard += 1;
        if g.paused {
            break;
        }
        g.sky_turns();
        if g.over || g.paused {
            break;
        }
        g.field_dries();
        g.sideline_returns();
        if g.next == Next::Scrimmage && g.quick_change() {
            g.end_of_period();
            continue;
        }
        match g.next {
            Next::Kickoff { team, from, onside } => g.kickoff(team, from, onside),
            Next::Pat(team) => g.pat(team),
            Next::Scrimmage => {
                let before = g.stats.plays.len();
                g.scrimmage();
                // The 4th down's numbers go on the snap that was played.
                if let Some(v) = g.fourth_note.take()
                    && let Some(r) = g.stats.plays[before..].iter_mut().find(|r| r.kind != PlayType::NoPlay)
                {
                    r.fourth = Some(v);
                }
            }
        }
        if g.paused {
            break;
        }
        g.end_of_period();
    }
    let view = g.view();
    g.stats.score = g.stats.team.each_ref().map(|t| t.points);
    g.res.crew = Some(g.crew);
    for side in 0..2 {
        for (i, p) in g.sides[side].team.players.iter().enumerate() {
            let d = g.sides[side].trust[i] - p.trust;
            if d.abs() > 1e-9 {
                g.res.trust.push((side, p.id, d));
            }
            if let Some(l) = g.stats.players[side].get_mut(&p.id) {
                l.games = 1;
            }
        }
    }
    // Red zone trips and the clock each side held the ball (counts only).
    g.stats.count_drives();
    g.res.stats = g.stats;
    let mut ctl = g.ctl.take().unwrap_or_default();
    if !g.paused {
        ctl.pending = None;
        ctl.pause_at = None;
    }
    // Your game keeps its setup and, when you played it live, your answers,
    // so its film plays again exactly (`replay.rs`).
    if setup.keep && !g.paused {
        let live = (ctl.team < 2).then(|| ctl.clone());
        g.res.replay = Some(Box::new(super::replay::ReplaySetup::of(setup, live)));
    }
    (g.res, ctl, view)
}

impl<'a> Game<'a> {
    fn rules(&self) -> &Rules {
        &self.s.rules
    }

    /// Below the NFL: the college expected-points table (update 3, F30).
    fn below_nfl(&self) -> bool {
        self.rules().level != Level::NFL
    }

    /// College, at every division.
    fn college(&self) -> bool {
        !matches!(self.rules().level, Level::NFL | Level::HS)
    }

    /// Late in a half, when the clock waits for the snap after a stoppage:
    /// the last two minutes of each half, and at the NFL the last five of
    /// the game (NFL rule 4-3; NCAA and high school rule 3-3).
    fn clock_late(&self) -> bool {
        let second_half = if self.rules().level == Level::NFL { 300.0 } else { 120.0 };
        (self.quarter == 2 && self.half_left() <= 120.0) || (self.quarter >= 4 && self.half_left() <= second_half)
    }

    fn half_left(&self) -> f64 {
        if self.ot {
            return self.clock;
        }
        self.clock + if self.quarter % 2 == 1 { self.rules().quarter } else { 0.0 }
    }

    fn game_left(&self) -> f64 {
        if self.ot {
            return self.clock;
        }
        self.clock + (4 - self.quarter.min(4)) as f64 * self.rules().quarter
    }

    /// The time left as the players feel it: `game_left`, and none in an
    /// overtime that runs without a clock, where any series can end it.
    fn crunch_left(&self) -> f64 {
        if self.ot && !self.ot_timed() { 0.0 } else { self.game_left() }
    }

    fn diff(&self, team: usize) -> i32 {
        self.stats.team[team].points - self.stats.team[1 - team].points
    }

    /// What the score and the clock do to habits (tendencies topics 3.7 and
    /// 3.8), team `a` first: down two scores late every player gambles
    /// more, protecting a lead every player protects the ball; a playoff
    /// game or a close one late is a big moment, when old habits come back
    /// (sizes proposed, not confirmed).
    fn mood(&self, a: usize) -> Mood {
        let q = self.rules().quarter;
        let left = self.crunch_left();
        let late = clamp((q - left) / (0.67 * q), 0.0, 1.0);
        let gamble = |t: usize| match self.diff(t) {
            d if d <= -9 => 2.5 * late,
            d if d < 0 && left < q / 3.0 => 1.5 * late,
            d if d >= 9 => -2.0 * late,
            d if d > 0 && left < q / 3.0 => -1.5 * late,
            _ => 0.0,
        };
        let stakes = (if self.s.playoff { 0.5 } else { 0.0 }) + self.moment();
        Mood {
            gamble: [gamble(a), gamble(1 - a)],
            stakes: [stakes; 2],
            strict: [self.sides[a].team.staff.strictness, self.sides[1 - a].team.staff.strictness],
            flags: [self.sides[a].team.staff.flags, self.sides[1 - a].team.staff.flags],
            line: None,
            snap_y: self.ball_y,
        }
    }

    /// The big moment of a close game late, 0 to 0.4 (tendencies topic
    /// 3.8): within 8 points with under 55% of a quarter left, rising as the
    /// fourth quarter runs down.
    fn moment(&self) -> f64 {
        let q = self.rules().quarter;
        let left = self.crunch_left();
        let late = clamp((q - left) / (0.67 * q), 0.0, 1.0);
        let close = self.diff(0).abs() <= 8 && left < 0.55 * q;
        if close { 0.4 * late } else { 0.0 }
    }

    /// What the day asks of a team's sideline call (`sideline`), 0-1: the
    /// game's stakes for it (`talk::stakes`: the world's read, else the
    /// playoffs and the season's push) and the moment, a close game late.
    fn call_stakes(&self, team: usize) -> f64 {
        let game = super::talk::stakes(&self.sides[team].team.day, self.s.playoff, &self.s.context[team]);
        clamp(game + self.moment(), 0.0, 1.0)
    }

    fn situation(&self) -> Situation {
        let o = self.poss;
        Situation {
            down: nfl_down(self.down),
            togo: self.togo,
            yardline_100: if self.rules().code.american() { goal() - self.x } else { (goal() - self.x).min(99.0) },
            score_diff: self.diff(o),
            quarter: self.quarter,
            half_left: self.half_left(),
            game_left: self.game_left(),
            timeouts: self.sides[o].timeouts,
            opp_timeouts: self.sides[1 - o].timeouts,
            ease: self.sides[o].coach.read.ease,
            concede: self.sides[o].coach.read.concede,
            def_ease: self.sides[1 - o].coach.read.ease,
            def_concede: self.sides[1 - o].coach.read.concede,
            typical_ease: self.sides[o].coach.read.typical_ease,
            typical_concede: self.sides[o].coach.read.typical_concede,
            college: self.rules().level != Level::NFL,
            school: self.rules().level == Level::HS,
            lean: self.rules().code.pass_lean,
            weather: self.weather_lean(),
            half_go: self.quarter == 2 && self.half_left() <= 120.0 && self.half_go(),
            fourth: if self.down >= self.rules().downs() { self.fourth_read(o) } else { Default::default() },
            trying: self.trying,
            kick_reach: if self.quarter == 4 { self.kick_reach(o) } else { 0.0 },
            for_kick: self.plays_for_kick(),
        }
    }

    /// How many yards farther than the level's typical kicker this side's
    /// kicks from today, his leg in the day's air and wind (`kicker_range`).
    /// The real last drives are the NFL's and FBS's (`last_drive.csv`), so
    /// every level below the NFL reads FBS's typical leg.
    fn kick_reach(&self, team: usize) -> f64 {
        let level = if self.below_nfl() { Level::FBS } else { Level::NFL };
        let typical = super::synthetic::typical_starter(level, Position::K, Attr::KickPower);
        self.kicker_range(team) - kicking::plain_reach(typical) + RANGE_CARE
    }

    /// Whether the side with the ball plays for the field goal that wins the
    /// game: tied or down one or two in the last two minutes, in its
    /// kicker's range. Real NFL sides there let the clock run and stop it
    /// with about three seconds left to kick (nflverse 2016-25: after a play
    /// in bounds with more than 45 s left all of them inside the 33, few
    /// from the 42 out; later the ones past the 20 stop it at once half the
    /// time, to get closer first). How near this staff wants to be is one
    /// draw a drive.
    fn plays_for_kick(&self) -> bool {
        let o = self.poss;
        let left = self.half_left();
        if self.quarter != 4 || self.ot || self.trying || !(-2..=0).contains(&self.diff(o)) || left > 120.0 {
            return false;
        }
        let spot = goal() - self.x - self.kick_reach(o);
        let share = if left > 45.0 {
            (KICK_PLAY_OUT - spot) / (KICK_PLAY_OUT - KICK_PLAY_IN)
        } else if spot <= KICK_PLAY_LATE {
            1.0 - 0.5 * (spot - KICK_PLAY_CLOSE) / (KICK_PLAY_LATE - KICK_PLAY_CLOSE)
        } else {
            0.0
        };
        let drive = (self.stats.team[0].drives + self.stats.team[1].drives) as u64;
        crate::world::season::key_uniform(self.s.seed ^ 0x4B49_434B, drive) < share
    }

    /// Whether the offense kneels here to center the ball for the winning
    /// kick (`tables::last_drive_kneel`), a draw a snap on its own key.
    fn centers_ball(&self) -> bool {
        self.down < self.rules().downs()
            && self.plays_for_kick()
            && crate::world::season::key_uniform(self.s.seed ^ 0x4345_4E54, self.n as u64)
                < tables::last_drive_kneel(
                    self.stops() > 0,
                    self.half_left(),
                    goal() - self.x - self.kick_reach(self.poss),
                )
    }

    /// The two teams and the level in this side's fourth-down sums (engine
    /// gaps item 20). The chance to convert moves with the matchup at the
    /// point of attack: the offense's five starting linemen's run blocking
    /// and its lead back's leg drive against the defense's four starting
    /// linemen's block shedding and its first linebacker's tackling, and the
    /// passing side the same way: the passer, his receivers, the coverage
    /// and the rush, each about its level's typical starter (`CONV_EDGE`,
    /// `CONV_QB` and the rest on the log odds a point). The punt is the punter's own: his level's real gross punt
    /// (`PUNT_GROSS`) less `PUNT_COST` yards of return and touchback, and
    /// the engine's 0.14 yards a point of punt power about his level's
    /// typical punter (`kicking::punt`). A miss goes back the level's way
    /// (`miss_back`).
    fn fourth_read(&self, o: usize) -> calling::FourthRead {
        let level = self.rules().level;
        let mean = |k: usize, picks: &[(Position, usize)], a: Attr| -> f64 {
            let side = &self.sides[k];
            let (mut sum, mut n) = (0.0, 0.0);
            for &(pos, want) in picks {
                let list = side.depth.list(pos);
                for &i in list.iter().filter(|&&i| i < side.team.players.len() && !side.out[i]).take(want) {
                    sum += side.team.players[i].a(a) - super::synthetic::typical(level, pos, a);
                    n += 1.0;
                }
            }
            if n > 0.0 { sum / n } else { 0.0 }
        };
        let line = mean(o, &[(Position::OT, 2), (Position::IOL, 3)], Attr::RunBlocking);
        let back = mean(o, &[(Position::RB, 1)], Attr::LegDrive);
        let front = mean(1 - o, &[(Position::DT, 2), (Position::EDGE, 2)], Attr::BlockShedding);
        let lb = mean(1 - o, &[(Position::LB, 1)], Attr::Tackling);
        let many = |k: usize, picks: &[(Position, usize)], attrs: &[Attr]| -> f64 {
            attrs.iter().map(|&a| mean(k, picks, a)).sum::<f64>() / attrs.len() as f64
        };
        let run = CONV_EDGE * (line + 0.5 * back - front - 0.5 * lb);
        let qb = many(
            o,
            &[(Position::QB, 1)],
            &[Attr::ShortAccuracy, Attr::MediumAccuracy, Attr::Decisions, Attr::FootballIq],
        );
        let targets = many(o, &[(Position::WR, 3), (Position::TE, 1)], &[Attr::RouteRunning, Attr::Catching]);
        let man = many(1 - o, &[(Position::CB, 3)], &[Attr::ManCoverage, Attr::PlayRecognition]);
        let zone = many(1 - o, &[(Position::S, 2)], &[Attr::ZoneCoverage, Attr::PlayRecognition]);
        let protect = mean(o, &[(Position::OT, 2), (Position::IOL, 3)], Attr::PassBlocking)
            - many(1 - o, &[(Position::EDGE, 2), (Position::DT, 2)], &[Attr::PowerRush, Attr::FinesseRush]);
        let pass = CONV_QB * qb + CONV_TARGETS * targets - CONV_COVER * 0.5 * (man + zone) + CONV_RUSH * protect;
        let edge = run + pass * if self.togo <= 1.5 { CONV_SHORT } else { 1.0 };
        let side = &self.sides[o];
        let p = &side.team.players[side.punter()];
        let gross = match level {
            Level::NFL => PUNT_GROSS[0],
            Level::FBS => PUNT_GROSS[1],
            Level::FCS | Level::SmallCollege => PUNT_GROSS[2],
            Level::HS => PUNT_GROSS[3],
        };
        let leg = 0.14 * (p.a(Attr::PuntPower) - super::synthetic::typical(level, Position::P, Attr::PuntPower));
        let read =
            calling::FourthRead { conv: edge, punt: gross - PUNT_COST + leg, miss_back: self.miss_back(), ot: None };
        calling::FourthRead { ot: self.overtime_fourth(o, &read), ..read }
    }

    /// What the side with the ball needs from this possession in overtime
    /// (`calling::OvertimeBall`). Behind, the other side has scored and this
    /// is the answer. Level, any score wins once the other side has had its
    /// chance (under the old sudden death from the first snap). None on a
    /// timed overtime's first possession and in regulation.
    fn overtime_ball(&self) -> Option<calling::OvertimeBall> {
        use calling::OvertimeBall as B;
        if !self.ot || self.trying {
            return None;
        }
        let o = self.poss;
        let (mine, theirs) = (self.ot_poss[o], self.ot_poss[1 - o]);
        let timed = self.ot_timed();
        let answers = if timed { theirs > 0 } else { theirs > mine };
        match self.diff(o) {
            d if d < 0 => Some(B::MustScore),
            _ if answers || self.rules().overtime == Overtime::SuddenDeath => Some(B::AnyScoreWins),
            _ if !timed => Some(B::First),
            _ => None,
        }
    }

    /// A fourth down in overtime: what the possession needs, the kick's
    /// chance from here (0 from past the staff's range) and the win chance
    /// of each choice.
    fn overtime_fourth(&self, o: usize, read: &calling::FourthRead) -> Option<calling::Overtime4th> {
        let ball = self.overtime_ball()?;
        let yl = goal() - self.x;
        let dist = yl + kick_add();
        let make = if dist <= self.kicker_range(o) + 3.0 { self.fg_make_estimate(o, dist) } else { 0.0 };
        let untimed = !self.ot_timed();
        let p = super::win_chance::Params {
            ot_spot: untimed.then(|| self.ot_from()),
            ..super::win_chance::Params::for_year(self.rules().level, self.s.year)
        };
        let s = super::win_chance::State {
            quarter: 5,
            clock: self.clock.max(0.0),
            lead: self.diff(o) as f64,
            down: 4,
            togo: self.togo,
            yl,
            timeouts: [self.sides[o].timeouts, self.sides[1 - o].timeouts],
            spread: 0.0,
            answering: ball != calling::OvertimeBall::First,
        };
        let conv = calling::fourth_conv(self.togo, read.conv, self.below_nfl());
        let back = |x: f64| x.clamp(1.0, 99.0);
        let over = [
            back(100.0 - yl),
            back(calling::punt_start_net(yl, read.punt)),
            back((100.0 - yl - read.miss_back).min(80.0)),
        ];
        let win = super::win_chance::overtime_fourth(&p, &s, conv, make, over);
        Some(calling::Overtime4th { ball, untimed, make, win })
    }

    /// What this fourth down is worth: the win chance after each way it can
    /// end (`calling::fourth_wins`), with this kicker's chance from here
    /// (none past his range, or at worse than three in ten while there is
    /// time for something better) and this punter's net. An overtime of
    /// series has no clock to read, so it reads the expected points.
    fn fourth_worth(&self, o: usize) -> calling::FourthWorth {
        let yl = (goal() - self.x).clamp(1.0, 99.0);
        let dist = goal() - self.x + self.kick_yards();
        let read = self.fourth_read(o);
        let make = self.fg_make_estimate(o, dist);
        let try_it = dist <= self.kicker_range(o) + 3.0 && (make > 0.3 || self.half_left() <= 120.0);
        if self.ot && !self.ot_timed() {
            let w = calling::fourth_ev_worth(yl, self.togo, make, self.below_nfl(), read);
            return calling::FourthWorth { kick: w.kick.filter(|_| try_it), ..w };
        }
        let state = super::win_chance::State {
            quarter: self.quarter,
            clock: self.clock.max(0.0),
            lead: self.diff(o) as f64,
            down: 4,
            togo: self.togo,
            yl,
            timeouts: [self.sides[o].timeouts, self.sides[1 - o].timeouts],
            spread: 0.0,
            answering: false,
        };
        let p = super::win_chance::Params {
            quarter: self.rules().quarter,
            warning: self.rules().two_minute_warning,
            ..super::win_chance::Params::for_level(self.rules().level)
        };
        calling::fourth_wins(&p, &state, read, try_it.then_some(make))
    }

    /// How the man with the ball plays the clock on this snap (engine gaps
    /// item 18): the side ahead in the last 5:00 keeps it running; when a
    /// first down lets it kneel out the game (`should_kneel`'s sum with a
    /// new set of downs, after six seconds of play), its man goes down past
    /// the line to gain, short of the goal line.
    fn clock_run(&self) -> ClockRun {
        let o = self.poss;
        // Playing for the winning kick he stays in bounds too (real NFL runs
        // there end out of bounds 1.0% of the time, nflverse 2016-25).
        if self.plays_for_kick() {
            return ClockRun::Stay;
        }
        if self.ot || self.quarter < 4 || self.diff(o) <= 0 || self.game_left() > 300.0 || self.trying {
            return ClockRun::Normal;
        }
        let line = self.x + self.togo;
        if self.kneels_out(self.game_left() - 6.0, self.rules().downs(), self.stops(), KNEEL_PLAY)
            && line < goal() - 1.0
        {
            ClockRun::Down(line)
        } else {
            ClockRun::Stay
        }
    }

    /// How far behind the line of scrimmage the other side takes over after
    /// a missed field goal, for the fourth-down sums, by the level's rule
    /// (engine gaps item 25, `fouls::missed_fg_spot`): the NFL's spot of
    /// the kick, 7 yards back; college's line of scrimmage; and high
    /// school's touchback at the 20 (a try there is a scrimmage kick), as
    /// yards back from the line.
    fn miss_back(&self) -> f64 {
        match self.rules().foul_book() {
            fouls::Fouls::Nfl => 7.0,
            fouls::Fouls::Ncaa => 0.0,
            fouls::Fouls::Nfhs => 20.0 - (goal() - self.x),
        }
    }

    /// The second quarter's last two minutes (engine gaps item 17): whether
    /// the offense goes for points before the half, from the snaps it needs
    /// to get to its kicker's range and the time they take. A two-minute
    /// drive gains about six yards a snap; a snap takes about six seconds
    /// of play and, unless a timeout or the two-minute warning stops the
    /// clock (or, in college and high school, a first down sets the
    /// chains), the hurry-up's time to the next one (`win_chance` reckons a
    /// drive the same way). A bold coach goes with a little less time, a
    /// careful one wants more (proposed, not confirmed: a tenth of the time
    /// for each point of boldness from the typical 10). Inside the range it
    /// always goes.
    fn half_go(&self) -> bool {
        let o = self.poss;
        let yl = goal() - self.x;
        let need = (yl + kick_add() - self.kicker_range(o)).max(0.0);
        if need <= 0.0 {
            return true;
        }
        let snaps = (need / 6.0).ceil() + 1.0;
        let warning = (self.rules().two_minute_warning && !self.two_min_warned) as u8 as f64;
        // College and high school stop the clock to set the chains after a
        // first down in a half's last two minutes: about one each ten yards.
        let chains = if self.rules().first_down_stop == FirstDownStop::Never { 0.0 } else { (need / 10.0).floor() };
        let stops = self.sides[o].timeouts as f64 + warning + chains;
        let gap = if self.rules().level == Level::NFL { 19.0 } else { 13.0 };
        let secs = 6.0 * snaps + gap * (snaps - 1.0 - stops).max(0.0);
        let bold = clamp(1.0 + 0.1 * (self.sides[o].team.staff.bold().aggressiveness - 10.0), 0.5, 1.5);
        secs <= self.half_left() * bold
    }

    /// The seconds under which this side kneels out the half from here
    /// rather than try a play (engine gaps item 15): the second quarter at
    /// any score, and the end of regulation when tied. Real NFL sides on
    /// first down in their own half before halftime, where the kneels run
    /// the half out, knelt half the time with 15 s left at their own 25 and
    /// about 0.8 s sooner for each yard farther back, with a spread of 7.8 s
    /// (nflverse 2021-2025, 1,258 snaps, `kneel_half.py`); the score didn't
    /// matter, and tied at the end of regulation they do the same (28 of 98
    /// knelt, 31 by that line), so a tied side no longer kneels 12 s sooner.
    /// A bold coach waits longer, a second for each point of boldness; the
    /// coach's own lean is drawn once a drive on its own key and fills the
    /// rest of the spread (proposed, not confirmed).
    fn kneel_time(&self) -> f64 {
        let o = self.poss;
        let yl = goal() - self.x;
        let drive = (self.stats.team[0].drives + self.stats.team[1].drives) as u64;
        let noise = 7.0 * crate::world::season::key_normal(self.s.seed ^ 0x4B4E_EE15, drive * 4 + self.quarter as u64);
        let agg = self.sides[o].team.staff.bold().aggressiveness;
        15.0 + 0.77 * (yl - 75.0) - (agg - 10.0) + noise
    }

    /// Garbage time (`garbage`): at each new drive and each new quarter both
    /// head coaches look at the score and the clock and decide whether the
    /// game is won or lost, and who plays.
    fn review(&mut self) {
        if self.ot {
            return;
        }
        let tag = (self.stats.team[0].drives + self.stats.team[1].drives, self.quarter);
        if Some(tag) == self.reviewed {
            return;
        }
        self.reviewed = Some(tag);
        self.plan_lines();
        let habits = garbage::habits(self.rules().level);
        let len = 4.0 * self.rules().quarter;
        let left = self.game_left();
        for t in 0..2 {
            let z = garbage::comeback_z(self.diff(t), left, len);
            let before = self.sides[t].coach.read;
            let read = self.sides[t].coach.review(z, self.quarter, &habits, &mut self.mind);
            if read.rest_back != before.rest_back || read.step != before.step {
                let side = &mut self.sides[t];
                side.rest = garbage::benched(side.first_chart(), side.team.players.len(), &read);
                side.sit();
            }
            if read.step != before.step {
                let side = &self.sides[t];
                let clock =
                    format!("Q{} {}:{:02}", self.quarter, (self.clock / 60.0) as i32, (self.clock % 60.0) as i32);
                let lead = self.diff(t);
                let what = if read.concede || (before.concede && read.step == 0) { "behind" } else { "ahead" };
                let odds = garbage::comeback_odds(read.seen);
                let why = format!(
                    "{clock}: {} {} {} by {}, as he reads it a comeback is about 1 in {:.0}.",
                    side.team.name,
                    garbage::step_name(read.step),
                    what,
                    lead.abs(),
                    odds
                );
                self.res.decisions.push((self.n + 1, t, why));
            }
        }
    }

    /// Your four-minute plan when this is your team's offense (G4).
    fn four_minute_rule(&self, o: usize) -> Option<live::FourMinute> {
        self.ctl.as_ref().filter(|c| c.team == o).map(|c| c.prep.four).filter(|f| *f != live::FourMinute::Staff)
    }

    /// Your timeout rule (G4): whether a timeout beats the play clock
    /// instead of a delay of game. Keep two for the end spends only the
    /// third, keep one the second too; use them freely spends any but in
    /// the last two minutes of a half. The staff's call takes the five.
    fn timeout_saves_delay(&self, o: usize) -> bool {
        let Some(rule) = self.ctl.as_ref().filter(|c| c.team == o).map(|c| c.prep.timeouts) else { return false };
        let t = self.sides[o].timeouts;
        let late = self.half_left() <= 120.0;
        match rule {
            live::TimeoutRule::Staff => false,
            live::TimeoutRule::KeepTwo => t >= 3 && !late,
            live::TimeoutRule::KeepOne => t >= 2 && !late,
            live::TimeoutRule::Free => t >= 1 && !late,
        }
    }

    /// The return team's habits on a kick, with your plan's return rule
    /// (G18): bring it out, or take the touchback and the fair catch.
    fn return_mood(&self, kicking: usize, rec: usize, punt: bool) -> super::sim::Mood {
        let mut m = self.mood(kicking);
        let t = self.sides[rec].team.prep.teams;
        let rule = if punt { t.pret } else { t.ret };
        m.gamble[1] += match rule {
            1 => 2.5,
            2 => -4.0,
            _ => 0.0,
        };
        m
    }

    /// The return team's look on this kick (G18), from the men on the
    /// field: on a punt, set up for the return with nobody home (a returner
    /// who wants the ball gets returns set up for him); on a kickoff, the
    /// front line turning to run before the ball is kicked. Men short on
    /// discipline for their level leave early more often (proposed, not
    /// confirmed: about one punt in seven and one kickoff in fifteen from
    /// an average unit). Drawn from its own key, so the game's stream stays
    /// as it was; the play log keeps it for the film.
    fn return_look(&self, rec: usize, punt: bool) -> bool {
        use crate::tendencies::{MID, Tend};
        let side = &self.sides[rec];
        let ps = &side.team.players;
        let (ret, front) = if punt {
            let pr = side.punt_returner();
            let mut used = vec![pr];
            let mut front = side.cover_pick(Position::LB, 3, &mut used);
            front.extend(side.cover_pick(Position::DT, 2, &mut used));
            front.extend(side.cover_pick(Position::EDGE, 2, &mut used));
            (Some(pr), front)
        } else {
            let on = side.kick_unit(true, self.rules().code.players as usize);
            (on.first().copied(), on.into_iter().skip(1).take(5).collect())
        };
        let ret = ret.filter(|&i| i < ps.len()).map_or(MID, |i| ps[i].tend.get(Tend::ReturnRisk));
        let norm = self.crew.typical(self.s.rules.level);
        let disc = if front.is_empty() {
            norm
        } else {
            front.iter().map(|&i| ps[i].a(Attr::Discipline)).sum::<f64>() / front.len() as f64
        };
        let loose = clamp(1.0 + (norm - disc) / 20.0, 0.5, 1.6);
        let p = if punt { clamp(0.15 * (ret / MID) * loose, 0.04, 0.35) } else { clamp(0.07 * loose, 0.02, 0.16) };
        crate::world::season::key_uniform(self.s.seed ^ 0x4C00_C0DE, self.n as u64 * 2 + punt as u64) < p
    }

    /// Whether the kicking team's staff sees the look and makes the call:
    /// its film study of the return team (the week's tape) sets how ready
    /// it is (proposed, not confirmed: half to nineteen in twenty).
    fn sees_look(&self, team: usize) -> bool {
        let study = self.sides[team].team.staff.film_study;
        crate::world::season::key_uniform(self.s.seed ^ 0x5EE5_100C, self.n as u64)
            < clamp(0.45 + 0.025 * study, 0.5, 0.95)
    }

    /// A fake punt (G18). Your plan's rules: fourth and four or less
    /// between your own 25 and their 40, not protecting a late lead; only
    /// when their return team shows the look and your staff reads it
    /// (`return_look`), or called at the first chance. The staff's usual
    /// (rule 0: every AI staff, and yours when the plan leaves it to them)
    /// is `staff_fake_punt`. Once a game.
    fn fake_punt(&mut self, o: usize, look: bool) -> bool {
        let rule = self.sides[o].team.prep.teams.fake;
        if self.sides[o].tricks & 1 != 0 || self.ot {
            return false;
        }
        let yl = goal() - self.x;
        let read = look && self.sees_look(o);
        let go = if rule == 0 {
            self.staff_fake_punt(o, read, yl)
        } else {
            let protecting = self.quarter >= 4 && self.diff(o) > 0;
            if self.togo > 4.0 || !(40.0..=75.0).contains(&yl) || protecting {
                return false;
            }
            rule == 2 || read
        };
        if go {
            self.sides[o].tricks |= 1;
            let say = if rule != 0 || read {
                "Fake punt: their return team left the middle open."
            } else {
                "Fake punt: the staff rolls the dice."
            };
            self.log(o, say.to_string());
        }
        go
    }

    /// The staff's own fake punt (engine gaps item 21), at the NFL's rate
    /// (2021-25: 98 fakes from punt formation against 10,520 punts): 3.6%
    /// of punts on fourth and two or less, 1.1% on three or four, 0.8% on
    /// five or six, 0.5% on seven to ten and 0.34% beyond; 1.4 times that
    /// behind, 0.57 tied, 1.04 ahead by up to 8 and 0.35 by more; 0.54 in
    /// the fourth quarter; never from inside his own 10 or past their 40,
    /// nor protecting a lead in the last five minutes. A staff fakes only
    /// when the return team shows the look and it reads it (real fakes
    /// convert 55%, the engine's into the look 53% and its others 13%), at
    /// that rate over the share of punts it reads one on (`LOOK_READ`,
    /// `FAKE_LIFT`); a bold coach more (his aggressiveness over 10;
    /// proposed, not confirmed: the boldness and the look).
    fn staff_fake_punt(&self, o: usize, read: bool, yl: f64) -> bool {
        let d = self.diff(o);
        if !(40.0..=90.0).contains(&yl) || self.quarter >= 4 && d > 0 && self.game_left() < 300.0 {
            return false;
        }
        let t = self.togo;
        let base = if t <= 2.0 {
            0.036
        } else if t <= 4.0 {
            0.011
        } else if t <= 6.0 {
            0.008
        } else if t <= 10.0 {
            0.005
        } else {
            0.0034
        };
        let score = match d {
            ..=-1 => 1.4,
            0 => 0.57,
            1..=8 => 1.04,
            _ => 0.35,
        };
        let q4 = if self.quarter >= 4 { 0.54 } else { 1.0 };
        let bold = clamp(self.sides[o].team.staff.bold().aggressiveness / 10.0, 0.3, 2.0);
        read && crate::world::season::key_uniform(self.s.seed ^ 0xFA4E_9007, self.n as u64)
            < base * score * q4 * bold * FAKE_LIFT / LOOK_READ
    }

    /// A fake field goal (engine gaps item 21), the staff's usual for
    /// every staff: fourth and ten or less, never in a half's last two
    /// minutes, in overtime or on a kick that decides a close game late;
    /// about one try in 290 times the coach's boldness, the NFL's
    /// rate of called fakes (2021-25: 12 plays from field goal formation
    /// in 1,423 games, half of them aborted kicks; proposed, not
    /// confirmed). Once a game.
    fn fake_field_goal(&mut self, o: usize) -> bool {
        let d = self.diff(o);
        if self.sides[o].tricks & 4 != 0
            || self.ot
            || self.togo > 10.0
            || self.half_left() < 120.0
            || self.quarter >= 4 && self.game_left() < 300.0 && (-3..=0).contains(&d)
        {
            return false;
        }
        let bold = clamp(self.sides[o].team.staff.bold().aggressiveness / 10.0, 0.3, 2.0);
        let go = crate::world::season::key_uniform(self.s.seed ^ 0xFA4E_9009, self.n as u64) < FAKE_FG * bold;
        if go {
            self.sides[o].tricks |= 4;
            self.log(o, "Fake field goal: the holder keeps it.".to_string());
        }
        go
    }

    /// A surprise onside kick (G18): when their front line bails early and
    /// your staff reads it (`return_look`); called, at the first kickoff
    /// after the opening one. Once a game, never in overtime, and only
    /// where the rules let it be kicked.
    fn surprise_onside(&mut self, team: usize, look: bool) -> bool {
        let rule = self.sides[team].team.prep.teams.onside;
        if rule == 0 || self.sides[team].tricks & 2 != 0 || self.ot || !self.onside_allowed(team) {
            return false;
        }
        // Declared (the NFL since 2024), it surprises nobody: the plan's
        // "if the look shows" has nothing to spring.
        if rule == 1 && self.rules().onside_declared() {
            return false;
        }
        if self.sides[team].coach.read.ease > 0.0 {
            return false;
        }
        let kicked = self.stats.plays.iter().any(|r| r.kind == PlayType::Kickoff && r.offense == team);
        rule == 2 && kicked || rule == 1 && look && self.sees_look(team)
    }

    /// The plan's "if they do this, we go to that" lines (update 2, G20),
    /// checked at each new drive: a line fires once, when its trigger shows
    /// in this game's snaps (`plan_trigger`). A planned team's (yours) is
    /// kept with the game for the plan's look back (lane J21).
    fn plan_lines(&mut self) {
        for t in 0..2 {
            if self.sides[t].ifs.is_empty() {
                continue;
            }
            let them = 1 - t;
            let roster: Vec<(u32, Position)> =
                self.sides[them].team.players.iter().map(|p| (p.id, p.position)).collect();
            let at = |id: u32| roster.iter().position(|x| x.0 == id);
            let mut fire: Vec<(u8, live::PlanChange, String, u32)> = Vec::new();
            let ifs = self.sides[t].ifs.clone();
            for &k in &ifs {
                if k >= 6 || self.sides[t].fired & (1 << k) != 0 {
                    continue;
                }
                let on = |id: u32| at(id).is_some();
                let cb = |id: u32| at(id).is_some_and(|i| roster[i].1 == Position::CB);
                let Some((why, man)) = plan_trigger(k, &self.stats.plays, t, on, cb) else { continue };
                let mut pc = live::PlanChange::default();
                match k {
                    0 => pc.draws = Some(true),
                    1 => pc.spy = Some(true),
                    2 => pc.bracket = Some(man.and_then(at)),
                    5 => pc.target_cb = Some(man.and_then(at)),
                    _ => {}
                }
                fire.push((k, pc, why, man.unwrap_or(0)));
            }
            for (k, pc, why, man) in fire {
                self.sides[t].fired |= 1 << k;
                if self.sides[t].team.prep.planned {
                    self.stats.fired.push((t as u8, k, self.n, man));
                }
                match k {
                    3 => self.sides[t].mem.plan.box_up = true,
                    4 => self.sides[t].mem.plan.run_more = 0.08,
                    _ => {}
                }
                let then = crate::text::lower(crate::game::roster::IFS[k as usize].1);
                self.log(t, format!("The plan's line: {why}, so {then}."));
                if pc != live::PlanChange::default() {
                    self.apply_plan(t, pc);
                }
                // A staff's own line has two men on him as often as a plan
                // ever does, not on every snap like yours.
                if k == 2 && !self.sides[t].team.prep.planned {
                    self.sides[t].mem.plan.bracket_rate = super::calling::BRACKET_MAX;
                }
            }
        }
    }

    /// Rain, snow or a wind of 15 miles an hour or more: the call sheets'
    /// bad-weather versions (update 2, G13).
    fn bad_weather(&self) -> bool {
        self.cond.rain || self.cond.snow || self.cond.wind >= 15.0
    }

    /// The share of regulation played, as `calendar::sky` counts it: over 1
    /// in overtime.
    fn played_share(&self) -> f64 {
        let len = self.rules().quarter;
        let quarters = if !self.ot {
            (self.quarter.min(4) - 1) as f64 + (len - self.clock.max(0.0)) / len
        } else if self.ot_timed() {
            4.0 + (self.ot_period() - self.clock.max(0.0)).max(0.0) / len
        } else {
            4.0 + 0.15 * self.ot_round as f64
        };
        quarters / 4.0
    }

    /// The weather turning (`calendar::sky`), with the ball dead between
    /// two plays and never between a touchdown and its try.
    fn sky_turns(&mut self) {
        while let Some(t) = self.s.sky.turns.get(self.turned).copied().flatten() {
            if matches!(self.next, Next::Pat(_)) || self.played_share() < t.at {
                return;
            }
            self.turned += 1;
            let before = self.cond;
            self.cond = t.over(before);
            let next_day = t.resume == Resume::Tomorrow;
            let ends = self.stopped_for_good(t.resume);
            if next_day && ends.is_none() {
                self.sleep_on_it();
            }
            if self.paused {
                return;
            }
            // Rain leaves the field wet, one that came and went while they
            // waited too; by the next day it is dry again.
            let falls = |c: &Conditions| c.rain || c.snow;
            let rained = falls(&before) || t.hold > 0;
            let (damp, _) = if self.cond.turf { DAMP_TURF } else { DAMP_GRASS };
            self.damp = (if rained && !falls(&self.cond) && !next_day { damp } else { 0.0 }, self.n);
            self.cond.soaked = self.damp.0;
            let called = ends.is_some();
            if t.hold > 0 && !called {
                self.lightning_delay(t.hold as f64, next_day);
            }
            // The weather they kick off in isn't news.
            if t.hold > 0 || self.n > 0 {
                self.sky_words(before, t.hold, next_day, ends);
            }
            self.stats.skies.push(SkyNote {
                from: self.n + 1,
                temperature: self.cond.temperature as f32,
                wind: self.cond.wind as f32,
                wind_along: self.cond.wind_along as f32,
                rain: self.cond.rain,
                snow: self.cond.snow,
                hold: t.hold,
                next_day: next_day && !called,
                called: called.then_some((self.quarter, self.clock.max(0.0) as f32)),
                void: ends == Some(Stopped::NoContest),
                soaked: self.cond.soaked as f32,
            });
            if called {
                self.stats.timeouts_left[1] = [self.sides[0].timeouts, self.sides[1].timeouts];
                self.over = true;
                return;
            }
        }
    }

    /// The field dries from the snap the rain stopped.
    fn field_dries(&mut self) {
        let (damp, from) = self.damp;
        if damp > 0.0 {
            let (_, snaps) = if self.cond.turf { DAMP_TURF } else { DAMP_GRASS };
            self.cond.soaked = damp * (-((self.n - from) as f64) / snaps).same_exp();
        }
    }

    /// Whether a game that can't go on tonight ends there (NCAA 3-3-3, NFHS
    /// 3-1-4). With nobody to come back for it, the score stands from
    /// halftime on; before it, or level, it is a no contest. Otherwise it
    /// takes both teams: past halftime and outside the playoffs, a staff
    /// agrees once the lead is safe, and one that leads always does. Yours
    /// is your call wherever the other side would.
    fn stopped_for_good(&mut self, resume: Resume) -> Option<Stopped> {
        let lead = self.diff(0);
        let counts = self.played_share() >= 0.5 && lead != 0;
        match resume {
            Resume::Tonight => None,
            Resume::Never => Some(if counts { Stopped::Stands } else { Stopped::NoContest }),
            Resume::Tomorrow if !counts || self.ot || self.s.playoff => None,
            Resume::Tomorrow => {
                let z = garbage::comeback_z(lead.abs(), self.game_left(), 4.0 * self.rules().quarter);
                let safe = z >= SAFE_LEAD;
                let k = self.ctl_team();
                let asked = if k < 2 && (safe || self.diff(k) < 0) { self.ask(Ask::EndEarly, false) } else { None };
                if self.probe == Some(Ask::EndEarly) {
                    let mut p = self.pending(Ask::EndEarly);
                    p.staff_end = safe;
                    self.hold(p);
                    return None;
                }
                let ends = match asked {
                    Some(Input::EndEarly(yes)) => yes,
                    _ => safe,
                };
                ends.then_some(Stopped::Agreed)
            }
        }
    }

    /// Your live game stops until the next day.
    fn sleep_on_it(&mut self) {
        if self.paused {
            return;
        }
        self.ask(Ask::Overnight, false);
        if self.probe == Some(Ask::Overnight) {
            self.hold(self.pending(Ask::Overnight));
        }
    }

    /// What a lightning delay does: everyone is rested, the men the trainers
    /// were looking at have had the time it takes, and legs go cold in the
    /// locker room. Some of the crowd goes home.
    fn lightning_delay(&mut self, minutes: f64, next_day: bool) {
        self.running = false;
        self.no_huddle = false;
        self.recover(1.0);
        let n = self.n;
        for s in self.sides.iter_mut().flat_map(|s| s.sideline.iter_mut()).flatten() {
            s.at = s.at.min(n);
        }
        if n > 0 {
            self.warm_by = n + STIFF_SNAPS;
        }
        let left = if next_day { 0.4 } else { (1.0 - minutes / 300.0).max(0.5) };
        self.cond.crowd *= left;
    }

    /// The turn in words, on the game's log.
    fn sky_words(&mut self, before: Conditions, hold: u16, next_day: bool, ends: Option<Stopped>) {
        let now = self.cond;
        let start = if self.n == 0 { "The kickoff is held" } else { "Play is stopped" };
        if let Some(how) = ends {
            let how = match how {
                Stopped::Agreed => "both teams agree to end it: the score stands.",
                Stopped::Stands => "it's too late to go on, and they can't come back for the rest: the score stands.",
                Stopped::NoContest => {
                    "it's too late to go on, and they can't come back for the rest: it's a no contest."
                }
            };
            self.log(0, format!("Lightning nearby. {start}, and after {hold} minutes {how}"));
            return;
        }
        let sky = |c: &Conditions| if c.snow { "snow" } else { "rain" };
        let (wet, was) = (now.rain || now.snow, before.rain || before.snow);
        if hold > 0 {
            let field = if wet { format!("in the {}", sky(&now)) } else { "with the sky clear".to_string() };
            let back = if next_day {
                format!("It's too late to go on after {hold} minutes: the rest is played the next day, {field}.")
            } else {
                format!("Back after {hold} minutes, {field}.")
            };
            self.log(0, format!("Lightning nearby. {start} until 30 minutes after the last strike. {back}"));
            return;
        }
        let wind = format!("Wind {:.0} mph, {:.0} degrees.", now.wind, now.temperature);
        let what = match (was, wet) {
            (false, true) => format!("It starts to {}.", sky(&now)),
            (true, false) if now.turf => format!("The {} stops.", sky(&before)),
            (true, false) => format!("The {} stops. The grass is still wet.", sky(&before)),
            _ => "A front comes through and the wind changes.".to_string(),
        };
        self.log(0, format!("{what} {wind}"));
    }

    /// How far the weather moves a call toward the run (minor bug 144).
    /// Real offenses on 1st and 2nd down within 7 points throw 51.8% in
    /// 0-4 mph, about the same to 14 mph, 49.7% at 15-19 (16.4 on average)
    /// and 44.9% at 20+ (23.2), 47.4% in rain and 42.6% in snow (nflverse
    /// 2021-2025, outdoor and open-roof games; snow 11 games). Proposed,
    /// not confirmed.
    fn weather_lean(&self) -> f64 {
        let c = &self.cond;
        let wind = 0.007 * (c.wind - 13.0).max(0.0);
        let sky = if c.snow { 0.08 } else { 0.04 * c.wet() };
        wind.max(sky)
    }

    fn wind_along(&self, team: usize) -> f64 {
        // Teams switch ends each quarter.
        let toward = if (self.quarter % 2 == 1) == (team == 0) { 1.0 } else { -1.0 };
        let flip = if self.flipped { -1.0 } else { 1.0 };
        self.cond.wind_along * toward * flip
    }

    fn home_crowd(&self, team: usize) -> f64 {
        // A week practising with the speakers on gets a road team used to it.
        if self.s.neutral || team == 0 { 0.0 } else { self.cond.crowd * self.sides[team].team.prep.noise }
    }

    fn add_points(&mut self, team: usize, pts: i32) {
        self.stats.team[team].points += pts;
        let q = self.stats.quarters.len() - 1;
        self.stats.quarters[q][team] += pts;
    }

    fn new_record(&mut self, kind: PlayType) -> PlayRecord {
        self.n += 1;
        let mut r = PlayRecord::new(self.n, self.quarter, self.clock, self.poss, kind);
        r.down = self.down;
        r.togo = self.togo;
        r.yardline_100 = goal() - self.x;
        r.score = [self.stats.team[0].points, self.stats.team[1].points];
        r.ep_before = ep_at(self.below_nfl(), self.down.max(1), self.togo, goal() - self.x);
        r.wp_before = wp_at(self.diff(self.poss), self.game_left(), goal() - self.x);
        r.timeouts = Some([self.sides[0].timeouts, self.sides[1].timeouts]);
        r.after_turnover = self.after_turnover;
        r.garbage = [self.sides[0].coach.read.step, self.sides[1].coach.read.step];
        r.hash = match super::sheet::hash_of(self.ball_y) {
            0 => 3,
            h => h,
        };
        r.hurry = self.no_huddle;
        r
    }

    /// Run the clock between plays: dead-ball time.
    fn tick(&mut self, secs: f64) {
        self.tick_at(secs, false);
    }

    /// Run the clock for a play's own time. The two-minute warning (engine
    /// gaps item 27): when the clock reaches it with the ball dead the
    /// clock stops at 2:00, and when a play is on the warning comes at the
    /// end of the play, with the clock where the play ended (the NFL book;
    /// the CFL's three-minute warning the same). It stops the clock until
    /// the snap in both. It set 2:00 for a play that ran through it, so the
    /// seconds the play took came back, and the clock then ran on after the
    /// play as if no warning had come: real NFL halves have their first
    /// snap after the warning at 2:00 83% of the time (nflverse 2022-24),
    /// the rest after a play that ran through it.
    fn tick_play(&mut self, secs: f64) {
        self.tick_at(secs, true);
    }

    fn tick_at(&mut self, secs: f64, in_play: bool) {
        if in_play {
            self.warned_in_play = false;
        }
        if self.trying || self.ot && !self.ot_timed() {
            return;
        }
        let before = self.clock;
        self.clock -= secs;
        // Two-minute warning (NFL; the CFL's comes at three minutes).
        let warning = self.warning_at();
        if self.rules().two_minute_warning
            && warning > 0.0
            && (self.quarter == 2 || self.quarter == 4)
            && before > warning
            && self.clock <= warning
            && !self.two_min_warned
        {
            self.two_min_warned = true;
            if in_play {
                self.warned_in_play = true;
            } else {
                self.clock = warning;
            }
            self.running = false;
            self.recover(0.02);
            // The CFL: only one timeout may be used after the three-minute
            // warning of the fourth quarter.
            if self.quarter == 4 && self.rules().code.timeouts_per_game {
                for s in self.sides.iter_mut() {
                    s.timeouts = s.timeouts.min(1);
                }
            }
        }
    }

    /// The clock stops on the official's signal, a beat after a dead ball,
    /// never on a quarter's last second.
    fn signal(&mut self, secs: f64) {
        self.tick(secs.min((self.clock - 1.0).max(0.0)));
    }

    /// The signal that stops the clock after a kick (`KICK_WHISTLE`).
    fn kick_signal(&mut self) {
        if self.rules().level == Level::NFL {
            self.signal(KICK_WHISTLE);
        }
    }

    /// The seconds left in a half at its warning: two minutes, the CFL's
    /// three.
    fn warning_at(&self) -> f64 {
        if self.rules().code.american() { 120.0 } else { self.rules().code.warning }
    }

    /// Mercy rule (high school): with a big enough lead in the second half the
    /// clock keeps running through incompletions, first downs and out of
    /// bounds; only scores, turnovers and timeouts stop it.
    fn mercy_running(&self) -> bool {
        self.rules().mercy.is_some_and(|(lead, q)| self.quarter >= q && self.diff(0).abs() >= lead)
    }

    fn recover(&mut self, amt: f64) {
        for s in self.sides.iter_mut() {
            for e in s.energy.iter_mut() {
                *e = (*e + amt).min(1.0);
            }
        }
    }

    /// Whether the clock runs out on a play of this length (engine gaps
    /// item 22), and if so whether that ends a half (or the game) rather
    /// than the first or third quarter.
    fn ends_period(&self, dur: f64) -> Option<bool> {
        if self.trying || self.ot && !self.ot_timed() || self.clock - dur > 0.0 {
            return None;
        }
        Some(self.ot || self.quarter == 2 || self.quarter >= 4)
    }

    /// The 10-second runoff (engine gaps item 22): in a half's last minute
    /// a foul by `fouler` that stops a running clock costs 10 seconds where
    /// the book has it (the NFL the offense's fouls, college from 2011
    /// either team's). The other team takes it when the clock is its
    /// friend (the defense unless it trails in the fourth quarter, the
    /// offense only ahead in the fourth); the fouling team saves the time
    /// with a timeout when it needs it (proposed, not confirmed: who takes
    /// it and who saves it). Returns whether the runoff was taken.
    fn runoff(&mut self, fouler: usize) -> bool {
        let book = self.rules().period_end();
        let o = self.poss;
        let late = !self.ot && (self.quarter == 2 || self.quarter == 4) && self.half_left() <= 60.0;
        if !late || book.runoff == 0 || book.runoff == 1 && fouler != o {
            return false;
        }
        let other = 1 - fouler;
        let q4 = self.quarter == 4;
        let takes = if other == o { q4 && self.diff(o) > 0 } else { !q4 || self.diff(other) >= 0 };
        if !takes {
            return false;
        }
        let needs = if fouler == o { !q4 || self.diff(o) <= 0 } else { q4 && self.diff(fouler) < 0 };
        if needs && self.sides[fouler].timeouts > 0 {
            self.sides[fouler].timeouts -= 1;
            self.running = false;
            let left = self.sides[fouler].timeouts;
            self.log(fouler, format!("Timeout to save the 10-second runoff ({left} left)."));
            return false;
        }
        let secs = 10.0f64.min(self.clock.max(0.0));
        self.tick(secs);
        self.log(other, format!("10-second runoff: {secs:.0} seconds off the clock."));
        true
    }

    fn end_of_period(&mut self) {
        if self.over || self.clock > 0.0 {
            return;
        }
        if matches!(self.next, Next::Pat(_)) {
            return;
        }
        // An untimed down (engine gaps item 22): the period goes on for
        // one more snap.
        if std::mem::take(&mut self.untimed) && self.next == Next::Scrimmage {
            return;
        }
        if self.ot {
            // A timed overtime period ends: the game with it in the regular
            // season, whoever has had the ball; in the playoffs another
            // period, and a side still answering a score plays on.
            if self.ot_timed() {
                if !self.s.playoff {
                    self.over = true;
                } else {
                    self.clock = self.ot_period();
                    self.ot_round += 1;
                    if self.ot_round.is_multiple_of(2) {
                        self.ot_timeouts();
                    }
                }
            }
            return;
        }
        match self.quarter {
            2 => {
                // Halftime (topic 9): one stop with no clock. Your talk
                // (dialogue D5) comes first and the stop asks again.
                // Both staffs look at their lineups first (`pull`): what
                // yours wants to change waits for you here.
                self.read_day();
                for k in 0..2 {
                    self.look_over(k, true, true);
                    self.look_over(k, false, true);
                }
                let mut again = false;
                let mut stay = false;
                let mut talked: Option<super::talk::Pick> = None;
                loop {
                    match self.ask(Ask::Halftime, again) {
                        Some(Input::Talk(pick)) if talked.is_none() => {
                            let k = self.ctl_team();
                            let margin = self.diff(k);
                            self.room_talk(k, super::talk::Moment::Halftime { margin }, Some(pick), &[]);
                            talked = Some(pick);
                        }
                        Some(Input::Speech { pick, tilts }) if talked.is_none() => {
                            let k = self.ctl_team();
                            let margin = self.diff(k);
                            self.room_talk(k, super::talk::Moment::Halftime { margin }, Some(pick), &tilts);
                            talked = Some(pick);
                        }
                        Some(Input::Lineup(c)) => self.your_change(self.ctl_team(), c, false),
                        Some(Input::Halftime(pc)) => {
                            self.apply_plan(self.ctl_team(), pc);
                            stay = true;
                            break;
                        }
                        Some(Input::Talk(_)) | Some(Input::Speech { .. }) => {}
                        _ => break,
                    }
                    again = true;
                }
                if self.probe == Some(Ask::Halftime) {
                    let mut p = self.pending(Ask::Halftime);
                    p.talked = talked;
                    self.hold(p);
                    return;
                }
                for k in 0..2 {
                    let made = !(stay && k == self.ctl_team());
                    self.settle_offers(k, true, made, false);
                    self.settle_offers(k, false, made, false);
                }
                // Every head coach who hasn't talked does now.
                for k in 0..2 {
                    if talked.is_some() && k == self.ctl_team() {
                        continue;
                    }
                    let margin = self.diff(k);
                    self.room_talk(k, super::talk::Moment::Halftime { margin }, None, &[]);
                }
                // Who sat the first half comes back (coach fire, item 4).
                for k in 0..2 {
                    let team: &'a GameTeam = self.sides[k].team;
                    for id in &team.day.first_half {
                        if let Some(i) = team.players.iter().position(|p| p.id == *id) {
                            self.sides[k].out[i] = false;
                        }
                    }
                }
                self.quarter = 3;
                self.clock = self.rules().quarter;
                self.two_min_warned = false;
                self.stats.timeouts_left[0] = [self.sides[0].timeouts, self.sides[1].timeouts];
                // The CFL's timeouts are a game's, not a half's (from 2013).
                let per_game = self.s.rules.code.timeouts_per_game;
                for s in self.sides.iter_mut() {
                    if !per_game {
                        s.timeouts = self.s.rules.timeouts;
                    }
                    for e in s.energy.iter_mut() {
                        *e = (*e + 0.35).min(1.0);
                    }
                }
                self.stats.quarters.push([0, 0]);
                let team = self.receive_first;
                let back = self.half_back.take().map_or(0.0, |(t, y)| if t == team { y } else { -y });
                let from = self.rules().kickoff_from - back;
                self.next = Next::Kickoff { team, from, onside: false };
            }
            4 => {
                self.stats.timeouts_left[1] = [self.sides[0].timeouts, self.sides[1].timeouts];
                if self.diff(0) != 0 {
                    self.over = true;
                } else {
                    self.start_overtime();
                }
            }
            _ => {
                self.quarter += 1;
                self.clock = self.rules().quarter;
                self.recover(0.05);
                self.stats.quarters.push([0, 0]);
            }
        }
    }

    fn start_overtime(&mut self) {
        self.ot = true;
        self.stats.overtime = true;
        self.quarter = 5;
        self.stats.quarters.push([0, 0]);
        self.recover(0.15);
        let drawn = if self.rng.chance(0.5) { 0 } else { 1 };
        let first = self.ot_toss(drawn);
        if self.paused {
            return;
        }
        self.ot_first = first;
        self.ot_poss = [0, 0];
        // Level again: nobody plays a won or a lost game any more. A man sat
        // for the game stays sat.
        for s in self.sides.iter_mut() {
            s.coach.read = garbage::Read::default();
            s.rest.fill(false);
            s.sit();
        }
        match self.rules().overtime {
            Overtime::Shootout { rounds, from } => {
                self.clock = 1.0e9;
                self.shootout(first, rounds, from as f64);
            }
            _ if self.ot_timed() => {
                self.clock = self.ot_period();
                self.ot_timeouts();
                let from = self.rules().kickoff_from;
                self.next = Next::Kickoff { team: 1 - first, from, onside: false };
            }
            _ => {
                self.clock = 1.0e9;
                self.ot_round = 1;
                self.ot_series(first);
            }
        }
    }

    /// Overtime that runs on a clock with kickoffs: the NFL's period, the
    /// old sudden death and arena football's period. The others are
    /// series from a spot, or a shootout.
    fn ot_timed(&self) -> bool {
        matches!(
            self.rules().overtime,
            Overtime::NflPeriod | Overtime::NflModified { .. } | Overtime::SuddenDeath | Overtime::Arena
        )
    }

    /// A timed overtime's timeouts: two a side in its one period in the
    /// regular season, three for each two periods in the playoffs.
    fn ot_timeouts(&mut self) {
        let n = if self.s.playoff { 3 } else { 2 };
        for s in self.sides.iter_mut() {
            s.timeouts = n;
        }
    }

    /// A timed overtime's possessions start with a kickoff.
    fn ot_kickoffs(&self) -> bool {
        self.ot_timed()
    }

    /// The length of a timed overtime period: ten minutes in today's NFL
    /// regular season, fifteen in its playoffs (update 3, F25), under the
    /// old rules and in arena football.
    fn ot_period(&self) -> f64 {
        match self.rules().overtime {
            _ if self.s.playoff => 900.0,
            Overtime::NflPeriod => 600.0,
            Overtime::NflModified { minutes } => minutes as f64 * 60.0,
            _ => 900.0,
        }
    }

    /// Where an overtime series starts: the opponent's 10 in high school
    /// and the AAF, its 25 in college, its 20 in the 2001 XFL, its 35 in
    /// the CFL.
    fn ot_from(&self) -> f64 {
        match self.rules().overtime {
            Overtime::HighSchool | Overtime::Aaf => 10.0,
            Overtime::Xfl2001 => 20.0,
            Overtime::Cfl { .. } => 35.0,
            _ => 25.0,
        }
    }

    /// An overtime series from its spot (`ot_from`).
    fn ot_series(&mut self, team: usize) {
        self.poss = team;
        self.drive_start_poss = team;
        let from = self.ot_from();
        let hs_goal = from <= 10.0;
        let from = from + std::mem::take(&mut self.series_back);
        self.x = goal() - from;
        self.down = 1;
        // Goal to go from the 10, and still from the 25 after a foul (real:
        // Michigan's "1st and goal from the 25").
        self.togo = if hs_goal { from } else { 10.0 };
        self.ball_y = mid();
        self.next = Next::Scrimmage;
        for s in self.sides.iter_mut() {
            s.timeouts = 1;
        }
    }

    /// The other leagues' shootout (the XFL of 2020 and 2023, the USFL of
    /// 2022-23, the UFL): the teams take turns at plays from `from` yards,
    /// two points each; after `rounds` rounds the one with more wins, then
    /// round by round until one leads. The score decides, not the tries made:
    /// in college's the defense's two for a turnover it runs back count as
    /// they do on any try. It ends as soon as one side can't catch up.
    fn shootout(&mut self, first: usize, rounds: u8, from: f64) {
        let order = [first, 1 - first];
        let mut taken = [0u32; 2];
        let rounds = rounds as u32;
        // It goes on until somebody leads (the longest real one: nine
        // overtimes); the end is only there for two sides that never score.
        for round in 1..=1000u32 {
            for &team in &order {
                self.poss = team;
                self.drive_start_poss = team;
                // A flag plays it again from where the foul leaves it, as on
                // any try; there is no kick to pick instead.
                let mut at = from;
                let mut r = loop {
                    self.x = goal() - at;
                    self.down = 1;
                    self.togo = at;
                    self.ball_y = mid();
                    self.trying = true;
                    let mut r = self.snap_play(true);
                    self.trying = false;
                    if self.paused {
                        return;
                    }
                    let Some(f) = self.wiped_try(&mut r) else { break r };
                    at = f.from;
                    r.why = format!("Overtime shootout, round {round}. {}", r.why);
                    self.stats.plays.push(r);
                };
                self.stats.book_flags(&r);
                r.kind = PlayType::TwoPoint;
                let good = r.touchdown && !r.turnover;
                taken[team] += 1;
                if good {
                    self.add_points(team, 2);
                }
                r.why =
                    format!("Overtime shootout, round {round}: {}. {}", if good { "good" } else { "no good" }, r.why);
                self.stats.plays.push(r);
                // Decided once one side can't catch up with the tries it has
                // left: in the first `rounds`, then in this one. A defense
                // that ran the first side's try back has won, as anywhere in
                // overtime.
                let left = |t: usize| (rounds.max(round) - taken[t]) as i32;
                if (0..2).any(|t| self.diff(t) + 2 * left(t) < 0) {
                    self.over = true;
                    return;
                }
            }
        }
        self.over = true;
    }

    /// The possessions each side has had in overtime once this one ends,
    /// with `scorer` the side that scored on it. In a timed overtime a side
    /// that scores on the other's possession has had the ball itself (an
    /// interception or a kick taken back), and the side that kicked off
    /// wins with a safety, so that counts as its chance too.
    fn ot_had(&self, scorer: Option<usize>) -> [u32; 2] {
        let mut had = self.ot_poss;
        had[self.drive_start_poss] += 1;
        if let Some(t) = scorer.filter(|&t| t != self.drive_start_poss && self.ot_timed()) {
            had[t] += 1;
        }
        had
    }

    /// Whether a side that leads after this possession has won, by each
    /// league's rule, with `had` the possessions each side has had
    /// (`ot_had`). The NFL's since 2025 (2022 in the playoffs): once both
    /// have had the ball. The old sudden death: any score. The rule between
    /// them: any score but a field goal on the first possession. Series from
    /// a spot: once both have had theirs in the round, or when the defense
    /// scores.
    fn ot_last_word(&self, had: [u32; 2], scorer: Option<usize>) -> bool {
        let both = had[0] > 0 && had[1] > 0;
        match self.rules().overtime {
            Overtime::NflPeriod | Overtime::Arena => both,
            Overtime::SuddenDeath => true,
            Overtime::NflModified { .. } => both || self.diff(0).abs() != 3,
            Overtime::Shootout { .. } => false,
            _ => had[0] == had[1] || scorer.is_some_and(|t| t != self.drive_start_poss && self.diff(t) > 0),
        }
    }

    /// Whether the game ends with this touchdown and its try unless they
    /// leave it level: the last touchdown of regulation, or of overtime.
    fn last_try(&self, team: usize) -> bool {
        if self.ot {
            let ends = self.ot_timed() && !self.s.playoff && self.clock <= 0.0;
            return ends || self.ot_last_word(self.ot_had(Some(team)), Some(team));
        }
        self.quarter == 4 && self.clock <= 0.0
    }

    /// Whether the try is left out because it can't change who wins: the
    /// scoring side leads, or trails by more than a try is worth. College
    /// and high school have long had it so; the NFL only since 2018 in
    /// regulation (its overtime always ended on the winning touchdown).
    fn try_is_moot(&self, team: usize) -> bool {
        let code = self.rules().code;
        let most = if code.american() || code.try_plays[2].is_none() { 2 } else { 3 };
        let played = self.rules().level == Level::NFL && !self.ot && (1..2018).contains(&self.s.year);
        let lead = self.diff(team);
        self.last_try(team) && !played && (lead > 0 || lead < -most)
    }

    /// A possession ended, with `scorer` the side that scored on it: in
    /// overtime decide what comes next.
    fn possession_over(&mut self, scorer: Option<usize>) {
        if !self.ot {
            return;
        }
        let team = self.drive_start_poss;
        self.ot_poss = self.ot_had(scorer);
        if self.diff(0) != 0 && self.ot_last_word(self.ot_poss, scorer) {
            self.over = true;
            return;
        }
        match self.rules().overtime {
            _ if self.ot_timed() => {}
            Overtime::Shootout { .. } => {}
            _ => {
                // The CFL and the AAF end a regular-season game tied after
                // two rounds (one in the AAF).
                let limit = match self.rules().overtime {
                    Overtime::Cfl { .. } => Some(2),
                    Overtime::Aaf => Some(1),
                    _ => None,
                };
                if self.ot_poss[0] == self.ot_poss[1]
                    && self.diff(0) == 0
                    && !self.s.playoff
                    && limit.is_some_and(|l| self.ot_round >= l)
                {
                    self.over = true;
                    return;
                }
                if self.ot_poss[0] == self.ot_poss[1] {
                    self.ot_round += 1;
                    let first = if self.ot_round % 2 == 1 { self.ot_first } else { 1 - self.ot_first };
                    // College's two-point shootout by the era's rule (update
                    // 3, F26): one try a side a round, from the try's line.
                    if let Some((_, shootout)) = self.rules().college_ot()
                        && self.ot_round >= shootout as u32
                    {
                        let from = self.rules().two_point_from;
                        self.shootout(first, 1, from);
                        return;
                    }
                    self.ot_series(first);
                } else {
                    self.ot_series(1 - team);
                }
            }
        }
    }

    // ------------------------------------------------------------ kickoffs

    fn kick_unit(&self, team: usize, receiving: bool) -> Vec<usize> {
        self.sides[team].kick_unit(receiving, self.rules().code.players as usize)
    }

    fn kickoff(&mut self, team: usize, from: f64, onside: bool) {
        let rec = 1 - team;
        let kick_on = self.kick_unit(team, false);
        let ret_on = self.kick_unit(rec, true);
        // Onside kicks: trailing late, or a surprise from an aggressive coach.
        let late = self.quarter >= 4 && self.game_left() < 180.0;
        let behind = self.diff(team) < 0 && self.diff(team) >= -16;
        let read = self.sides[team].coach.read;
        // Nobody is surprised where it must be declared (the NFL since 2024).
        let declared = self.rules().onside_declared();
        let mut onside = onside
            || (late && behind && !read.concede)
            || (!self.ot
                && read.ease == 0.0
                && self.rng.chance(0.002 * self.sides[team].team.staff.bold().aggressiveness / 10.0)
                && !declared);
        // Your kickoff: an onside kick is yours to call (topic 6), within
        // the rules (`onside_allowed`).
        // A surprise onside kick in your plan (update 2, G18): only when the
        // return team's front line bails early, or called once (declared,
        // where the book asks for it). Spent and logged once the kick really
        // goes onside (your answer first).
        let look = self.return_look(rec, false);
        let planned = !onside && !late && self.surprise_onside(team, look);
        let surprise = planned && !declared;
        if planned {
            onside = true;
        }
        if self.user_is(team) {
            match self.ask(Ask::Onside, false) {
                Some(Input::Onside(b)) => onside = b && self.onside_allowed(team),
                Some(_) => {}
                None if self.probe == Some(Ask::Onside) => {
                    let mut p = self.pending(Ask::Onside);
                    p.staff_onside = onside;
                    if !self.onside_allowed(team) {
                        p.advice.push(if self.sides[team].team.staff.year == 2024 {
                            "Onside kick not allowed now: in 2024 it must be declared, and only by a team that trails in the fourth quarter.".into()
                        } else {
                            "Onside kick not allowed now: in 2025 it must be declared, and only by a team that trails.".into()
                        });
                    }
                    self.hold(p);
                    return;
                }
                None => {}
            }
        }
        if planned && onside {
            self.sides[team].tricks |= 2;
            let how = if declared {
                "An onside kick from the plan, declared to the officials."
            } else {
                "A surprise onside kick: their front line turned and ran early."
            };
            self.log(team, how.to_string());
        }
        // The other leagues' fourth-down play in place of an onside kick
        // (X7): the kicking team keeps the ball if it makes `togo` from its
        // own `from` (a team trailing by `behind` or more, or anyone in the
        // last `minutes`).
        let code = self.rules().code;
        if let Some(alt) = code.onside_alt
            && onside
            && !self.ot
            && (-self.diff(team) >= alt.behind || self.game_left() <= alt.minutes * 60.0)
        {
            self.running = false;
            self.after_turnover = false;
            self.must_go = true;
            self.log(
                team,
                format!("Fourth and {:.0} from its own {:.0} in place of an onside kick.", alt.togo, alt.from),
            );
            self.take_ball(team, alt.from, self.rules().downs(), alt.togo);
            return;
        }
        // No kickoffs (the AAF): the ball at the receiving team's 25.
        if !code.kickoffs {
            self.running = false;
            self.after_turnover = false;
            self.take_ball(rec, code.no_kick_start, 1, 10.0);
            return;
        }
        let mut r = self.new_record(PlayType::Kickoff);
        r.offense = team;
        r.look = look;
        let mut kt = KickTeams {
            kick: &self.sides[team].team.players,
            ret: &self.sides[rec].team.players,
            kick_on: kick_on.clone(),
            ret_on: ret_on.clone(),
            snapper: self.sides[team].depth.snapper,
            holder: self.sides[team].depth.holder,
            energy: [&self.sides[team].energy, &self.sides[rec].energy],
            hurt: [&self.sides[team].hurt, &self.sides[rec].hurt],
            mood: self.return_mood(team, rec, false),
            kick_deep: self.sides[team].mem.plan.vs.kick_deep,
            style: if self.rules().nfl_kickoff { 0 } else { self.sides[team].team.prep.teams.kick },
            surprise,
        };
        // The staff's own kickoff where your plan leaves it to them, and
        // the book leaves it to the kicking team (`kicking::kick_call`).
        let mut rules = self.s.rules;
        rules.kickoff_from = from;
        rules.kickoff_touchback = self.rules().touchback_from(from);
        let along = self.wind_along(team);
        if kt.style == 0 && !onside && !rules.nfl_kickoff {
            let half_end = !self.ot && self.quarter == 2 && self.half_left() < 60.0;
            let lean = self.sides[team].team.staff.kick_lean;
            kt.style = kicking::kick_call(&kt, &rules, &self.cond, along, lean, half_end, &mut self.rng);
        }
        #[cfg(any(test, feature = "engine-reads"))]
        {
            super::reads::begin();
            super::reads::snap();
        }
        #[cfg(any(test, feature = "engine-reads"))]
        let rng0 = self.rng.clone();
        let mut kr =
            kicking::kickoff(&kt, &rules, &self.cond, &self.crew, along, onside, 1.0, self.recording(), &mut self.rng);
        #[cfg(any(test, feature = "engine-reads"))]
        super::reads::probe(
            &mut || {
                let k =
                    kicking::kickoff(&kt, &rules, &self.cond, &self.crew, along, onside, 1.0, false, &mut rng0.clone());
                format!("{k:?}")
            },
            &|id, a| kt.kick.iter().chain(kt.ret.iter()).find(|p| p.id == id).map(|p| p.attrs.get(a)),
        );
        // The return's tracking, for the views (the returning team is side 0).
        if let Some(f) = &kr.frames {
            self.res.frames.push((r.n, f.clone()));
        }
        #[cfg(any(test, feature = "engine-reads"))]
        super::reads::end(r.n);
        r.kicker = Some(kt.kick[kick_on[0]].id);
        r.on_field = [kick_on.iter().map(|&i| kt.kick[i].id).collect(), ret_on.iter().map(|&i| kt.ret[i].id).collect()];
        r.kick_distance = kr.distance;
        r.touchback = kr.touchback;
        r.fair_catch = kr.fair_catch;
        r.returner = kr.returner;
        r.return_yards = kr.return_yards;
        r.duration = kr.duration;
        r.hang = kr.hang as f32;
        r.tacklers = kr.notes.tacklers.clone();
        r.helped = kr.notes.helped;
        r.missed_tackles = kr.notes.missed.clone();
        r.broke_down = kr.notes.broke_down.clone();
        r.chased = kr.notes.chased.clone();
        r.doubled = kr.notes.doubled.clone();
        r.motor = kr.notes.motor.clone();
        r.fought = kr.notes.fought.clone();
        r.beaten = kr.notes.beaten.clone();
        // On a return the returning team is side 0 and the kicking team side 1.
        self.apply_injuries(&mut kr.notes, [rec, team]);
        r.injuries = kr.notes.injuries.clone();
        r.tend = kr.notes.tend;
        r.tend.start = Some(kr.spot);
        r.call = if onside { "onside kick".into() } else { "kickoff".into() };
        // In 2006 the clock started on the kick, not on the touch.
        if self.rules().quick_change {
            r.duration += kr.hang;
        }
        if self.clock > 0.0 && !(self.ot && !self.ot_timed()) {
            self.tick_play(r.duration);
            if kr.returned && !onside {
                self.kick_signal();
            }
        }
        self.running = false;
        self.after_turnover = false;
        let kick_x = if onside { goal() - kr.spot } else { kr.spot };
        let flag = if kr.returned && !onside { self.return_fouls(&kr, &mut r, team, rec) } else { None };
        if let Some(ReturnFlag::Safety(why)) = &flag {
            r.why = why.clone();
            self.poss = rec;
            self.kick_safety(r, team, rec);
            return;
        }
        if let Some(ReturnFlag::Spot(x, why)) = flag {
            self.poss = rec;
            self.x = x.clamp(1.0, goal() - 1.0);
            r.why = format!(
                "Returned {:.0} {} by #{}. {why}",
                kr.return_yards,
                crate::world::folk::noun(kr.return_yards.round_ties_even() as i64, "yard"),
                kr.returner.unwrap_or(0)
            );
        } else if kr.recovered_by_kicking && kick_x >= goal() {
            // Fumbled in the returner's own end zone and recovered there by
            // the kicking team: their touchdown.
            self.poss = team;
            r.touchdown = true;
            r.turnover = true;
            r.why = "Fumbled in the end zone and recovered by the kicking team for a touchdown.".into();
            self.stats.book(&r);
            self.flag_td(&r, team);
            self.stats.plays.push(r);
            self.add_points(team, 6);
            self.next = Next::Pat(team);
            // The other side's chance at the ball, lost on the kick.
            self.drive_start_poss = if self.ot { rec } else { team };
            return;
        } else if kr.recovered_by_kicking {
            self.poss = team;
            self.x = kick_x.clamp(1.0, goal() - 1.0);
            r.turnover = true;
            r.why = if onside {
                "Onside kick recovered by the kicking team.".into()
            } else {
                "Muffed return recovered by the kicking team.".into()
            };
        } else if kr.return_td {
            self.poss = rec;
            r.touchdown = true;
            r.offense = team;
            r.why = format!("Kick returned for a touchdown by #{}.", kr.returner.unwrap_or(0));
            self.stats.book(&r);
            self.flag_td(&r, rec);
            self.stats.plays.push(r);
            self.add_points(rec, 6);
            self.next = Next::Pat(rec);
            self.drive_start_poss = rec;
            return;
        } else {
            self.poss = rec;
            self.x = kr.spot.clamp(1.0, goal() - 1.0);
            // The rouge (CFL): a kickoff not brought out of the end zone is
            // a single for the kicking team, the ball at the 35; under the
            // 2026 rule only one that settles there scores, and one through
            // the end zone comes out to the 40.
            let single = kr.touchback && self.rouge(team, &mut r);
            r.why = if single {
                format!(
                    "Single: the kickoff isn't brought out of the end zone. {} ball at its {:.0}.",
                    "The receiving team's", self.x
                )
            } else if kr.touchback && code.rouge != Rouge::None {
                format!("The kickoff goes through the end zone: no single, the ball at the {:.0}.", self.x)
            } else if kr.touchback {
                "Touchback.".to_string()
            } else if kr.fair_catch {
                // Inside the 25 it comes out to the 25, as a touchback does
                // (college from 2018, the NFL in 2023).
                let caught = goal() - from - kr.distance;
                let by = kr.returner.map_or(String::new(), |id| format!(" by #{id}"));
                if caught < 0.0 {
                    format!("Fair catch{by} in the end zone: the ball goes to the {:.0}.", self.x)
                } else if caught.max(1.0).round() == self.x.round() {
                    format!("Fair catch{by} at the {:.0}.", self.x)
                } else {
                    format!("Fair catch{by} at the {:.0}: the ball goes to the {:.0}.", caught.max(1.0), self.x)
                }
            } else if kr.out_of_bounds || kr.short {
                // Booked as the kicking team's foul (EG5, item 28).
                let kind = if kr.out_of_bounds { FoulKind::KickoffOutOfBounds } else { FoulKind::KickoffShort };
                r.penalties.push((kind, team, r.kicker.unwrap_or(0), 0.0, true));
                format!(
                    "The kickoff {}: the receiving team's ball at its {:.0}.",
                    if kr.out_of_bounds { "goes out of bounds" } else { "lands short of the landing zone" },
                    self.x
                )
            } else if onside {
                "Onside kick recovered by the receiving team.".into()
            } else {
                format!(
                    "Returned {:.0} {} by #{}.",
                    kr.return_yards,
                    crate::world::folk::noun(kr.return_yards.round_ties_even() as i64, "yard"),
                    kr.returner.unwrap_or(0)
                )
            };
        }
        self.down = 1;
        self.togo = 10.0f64.min(goal() - self.x);
        self.ball_y = mid();
        self.next = Next::Scrimmage;
        self.drive_start_poss = self.poss;
        self.stats.team[self.poss].drives += 1;
        self.stats.team[self.poss].start_sum += self.x;
        let caught = r.fair_catch;
        self.stats.book(&r);
        self.stats.plays.push(r);
        if self.poss == team {
            self.ot_lost_kick(rec);
        }
        if caught {
            self.fair_caught();
        }
    }

    /// The receiving side lost a kick to the kicking side in a timed
    /// overtime: a kick is its chance at the ball, so it has had it, and a
    /// kicking side already ahead has won.
    fn ot_lost_kick(&mut self, rec: usize) {
        if !self.ot || !self.ot_timed() {
            return;
        }
        self.ot_poss[rec] += 1;
        if self.diff(0) != 0 && self.ot_last_word(self.ot_poss, None) {
            self.over = true;
        }
    }

    /// The side with the ball has just made a fair catch: where the book
    /// has it (`Rules::fair_catch_kick`) its next snap may be a free kick at
    /// the posts from here, and when the half ran out on the catch it may
    /// still take that kick, untimed. The period goes on for it only when
    /// the staff would kick (`last_call`), nobody trying one from out of
    /// reach.
    fn fair_caught(&mut self) {
        if !self.rules().fair_catch_kick || self.ot {
            return;
        }
        self.free_kick = true;
        if self.clock <= 0.0 && matches!(self.quarter, 2 | 4) {
            self.free_now = true;
            let o = self.poss;
            let dist = goal() - self.x + self.kick_yards();
            self.untimed = self.last_call(o, dist, self.kicker_range(o)) == Some(Last::Kick);
            self.free_now = false;
        }
    }

    /// The yards a field goal goes past the line now: the end zone's ten,
    /// and the hold's seven unless it is a free kick after a fair catch.
    fn kick_yards(&self) -> f64 {
        if self.free_now { kick_add() - kicking::HOLD_DEPTH } else { kick_add() }
    }

    /// A defensive call made legal under the book (X7): no more rushers
    /// than the book allows (the AAF five, arena four of its eight), and
    /// arena football's man coverage (a zone shell becomes the man look
    /// with the same safeties: two deep or one).
    fn legal_defense(&self, mut dc: DefCall) -> DefCall {
        let code = self.rules().code;
        if code.man_only && !dc.coverage.is_man() && dc.coverage != Coverage::Cover0 {
            dc.coverage = if dc.coverage.high() >= 2 { Coverage::Cover2Man } else { Coverage::Cover1 };
            dc.disguise = false;
        }
        let line = if code.players <= 8 { 3 } else { 4 };
        while line + dc.pressure.extra() > code.max_rushers {
            dc.pressure = match dc.pressure {
                Pressure::DoubleA => Pressure::LbBlitz,
                _ => Pressure::Four,
            };
        }
        dc
    }

    /// A team takes the ball without a kick (the AAF's start, the play in
    /// place of an onside kick): its own `x`, on `down` and `togo`.
    fn take_ball(&mut self, team: usize, x: f64, down: u8, togo: f64) {
        self.poss = team;
        self.x = x;
        self.down = down;
        self.togo = togo.min(goal() - x);
        self.ball_y = mid();
        self.next = Next::Scrimmage;
        self.drive_start_poss = team;
        self.stats.team[team].drives += 1;
        self.stats.team[team].start_sum += x;
    }

    /// The rouge (CFL) on a kick the receiving team doesn't bring out of
    /// its end zone: one point to the kicking team and the ball at the
    /// receiving team's 35; from 2026 only a kick that settles in the end
    /// zone scores (about three in five of them: the rest go through or
    /// out of it untouched, and the ball comes out to the 40). Returns
    /// whether a single was scored; sets the spot either way.
    fn rouge(&mut self, kicking: usize, r: &mut PlayRecord) -> bool {
        let code = self.rules().code;
        let single = match code.rouge {
            Rouge::None => return false,
            Rouge::Full => true,
            Rouge::Settled => self.rng.chance(0.6),
        };
        if single {
            self.add_points(kicking, 1);
            r.single = true;
            self.x = code.single_spot;
        } else {
            self.x = code.no_single_spot;
        }
        single
    }

    // ------------------------------------------------------------ PAT

    /// Keeps the scored-on team's foul on a touchdown for the try or the
    /// kickoff after it (`fouls::td_carry`), the biggest when there are more:
    /// the play stands, so it was booked declined, and `pat` says where it
    /// goes. After the ball changed hands only a personal foul can come from
    /// the team that lost it.
    fn flag_td(&mut self, r: &PlayRecord, scorer: usize) {
        let (book, year) = (self.s.rules.foul_book(), self.s.rules.year);
        let yards = |kind| fouls::penalty(book, year, kind, 1, false).yards;
        self.td_foul = r
            .penalties
            .iter()
            .filter(|p| p.1 == 1 - scorer && !p.4 && fouls::td_carry(book, p.0) && (!r.turnover || p.0.personal()))
            .map(|p| (p.0, p.2, yards(p.0)))
            .filter(|f| f.2 > 0.0)
            .max_by(|a, b| a.2.same_cmp(&b.2));
    }

    /// What the foul on a touchdown can be taken on besides the try: the
    /// next kickoff (the second half's after a half's last play), or in an
    /// overtime played in series the other team's series, when it still has
    /// one in the round. None where nothing follows: the game's last play, a
    /// touchdown that ends overtime.
    fn td_foul_later(&self, team: usize) -> Option<live::TdFoulLater> {
        if self.ot {
            let answer = self.drive_start_poss == team && self.ot_poss[team] == self.ot_poss[1 - team];
            let both = !matches!(self.rules().overtime, Overtime::SuddenDeath | Overtime::NflModified { .. });
            return match self.ot_kickoffs() {
                _ if !answer || !both => None,
                true => Some(live::TdFoulLater::Kickoff),
                false => Some(live::TdFoulLater::Series),
            };
        }
        (self.rules().code.kickoffs && (self.quarter < 4 || self.clock > 0.0)).then_some(live::TdFoulLater::Kickoff)
    }

    /// Where the staff takes the foul on its touchdown: later (false) or on
    /// the try (true), and whether it then goes for two. `two` is the call
    /// it would make with no foul; `kick` its kicker's chance from the usual
    /// spot and from the foul's (None: no kick in the book). On a keyed
    /// draw, so a game with no such foul doesn't move.
    fn place_td_foul(
        &self,
        team: usize,
        later: Option<live::TdFoulLater>,
        yards: f64,
        two: bool,
        only: Option<bool>,
        kick: Option<(f64, f64)>,
    ) -> (bool, bool) {
        let level = self.s.rules.level;
        let (p, s) = self.try_state(team, later);
        let back = self.back_worth(later, yards);
        let worth = |pts: f64, make: f64, back: f64| super::win_chance::after_try(&p, &s, pts, make, back);
        let plain = match kick {
            Some((far, _)) if !two => worth(1.0, far, back),
            _ => worth(2.0, calling::two_point_make(level), back),
        };
        let near = calling::two_point_from(level, fouls::try_spot(self.rules().two_point_from, yards, true));
        let w = [
            later.map(|_| plain),
            (only != Some(false)).then(|| worth(2.0, near, 0.0)),
            kick.filter(|_| only != Some(true)).map(|(_, near)| worth(1.0, near, 0.0)),
        ];
        let u = crate::world::season::key_uniform(self.s.seed ^ 0x7D_F0_01, (self.n as u64) << 8 | 11);
        let staff = &self.sides[team].team.staff;
        match calling::td_foul(staff, level, self.rules().nfl_kickoff, two, w, u) {
            Some(calling::TdFoul::Two) => (true, true),
            Some(calling::TdFoul::Kick) => (true, false),
            _ => (false, two),
        }
    }

    /// The win chance model and the game as the scoring side's try finds it,
    /// for weighing a foul's choices (`win_chance::after_try`). `later`:
    /// where a foul not taken on the try goes.
    fn try_state(
        &self,
        team: usize,
        later: Option<live::TdFoulLater>,
    ) -> (super::win_chance::Params, super::win_chance::State) {
        let level = self.s.rules.level;
        let rules = self.rules();
        let mut p = super::win_chance::Params::for_year(level, self.s.rules.year);
        if level == Level::HS {
            // Texas plays the NCAA's overtime, from the 25.
            p.ot_spot = Some(if rules.college_ot().is_some() { 25.0 } else { 10.0 });
        }
        let series = later == Some(live::TdFoulLater::Series);
        let s = super::win_chance::State {
            quarter: self.quarter,
            clock: if series { 0.0 } else { self.clock.max(0.0) },
            lead: self.diff(team) as f64,
            down: 1,
            togo: 10.0,
            yl: p.start,
            timeouts: [self.sides[team].timeouts, self.sides[1 - team].timeouts],
            spread: 0.0,
            answering: self.ot && !self.ot_kickoffs() && later.is_none(),
        };
        (p, s)
    }

    /// The field the other side loses when a foul goes with the score, in
    /// yards back from its usual start: on its overtime series the foul's
    /// yards; on the kickoff what 15 are worth there, by their share. 0
    /// where nothing follows.
    fn back_worth(&self, later: Option<live::TdFoulLater>, yards: f64) -> f64 {
        let rules = self.rules();
        let worth = match later {
            None => return 0.0,
            Some(live::TdFoulLater::Series) => return yards,
            _ if rules.level == Level::HS && rules.kickoff_touchback <= 20.0 => TD_FOUL_KICKOFF_HS,
            _ if rules.touchback_from(rules.kickoff_from + yards) < rules.kickoff_touchback => TD_FOUL_KICKOFF_20,
            _ => TD_FOUL_KICKOFF,
        };
        worth * yards / 15.0
    }

    fn pat(&mut self, team: usize) {
        self.poss = team;
        let foul = self.td_foul.take();
        let code = self.rules().code;
        // XFL 2001 overtime: a touchdown is all a series can score.
        if self.ot && self.rules().overtime == Overtime::Xfl2001 {
            self.possession_over(Some(team));
            return;
        }
        let from = self.rules().kickoff_from;
        if self.try_is_moot(team) {
            self.log(team, "No try: the touchdown settled it.".into());
            self.possession_over(Some(team));
            // Unless that ended it, the clock at 0:00 does.
            self.next = Next::Kickoff { team, from, onside: false };
            return;
        }
        let staff = self.sides[team].team.staff;
        let kicker = &self.sides[team].team.players[self.sides[team].fg_kicker()];
        let xp_make =
            clamp(0.55 + 0.005 * kicker.a(Attr::ShortKickAccuracy) - 0.002 * (self.rules().xp_from - 3.0), 0.2, 0.99);
        let diff = self.diff(team);
        let forced_two = self.ot
            && match self.rules().overtime {
                Overtime::College | Overtime::CollegeEra { .. } => {
                    self.rules().college_ot().is_some_and(|(two, _)| self.ot_round >= two as u32)
                }
                Overtime::Cfl { two_from } => code.year >= two_from,
                Overtime::Aaf => true,
                _ => false,
            };
        // The other leagues' tries (X7): a kick where the book has one, and
        // plays for one, two or three points from their own spots (the
        // XFL's and the UFL's). The American game has the kick and two.
        let kick_allowed = code.american() || code.try_kick.is_some();
        let one_from = if code.american() { None } else { code.try_plays[0] };
        let three_from = if code.american() { None } else { code.try_plays[2] };
        // Without a kick, the safe try is the play for one: about 60% from
        // the 2 in the XFL of 2020 (and the two-point play about 45% from
        // the 5, the three-point play a third from the 10).
        let safe = if kick_allowed { xp_make } else { 0.6 };
        // Up big, nobody goes for two (it reads as running up the score).
        let easing = self.sides[team].coach.read.ease >= 0.5;
        let mut two = forced_two
            || (!easing
                && calling::go_for_two(
                    &staff,
                    diff,
                    self.quarter,
                    self.game_left(),
                    safe,
                    self.rules().level,
                    &mut self.rng,
                ));
        let three = !forced_two
            && !easing
            && three_from.is_some()
            && calling::go_for_three(&staff, diff, self.quarter, self.game_left(), &mut self.rng);
        if three {
            two = false;
        }
        // Your two-point chart, on your touchdowns.
        if !forced_two && let Some(c) = self.ctl.as_ref().filter(|c| c.team == team) {
            match c.prep.two {
                live::TwoChart::Staff => {}
                live::TwoChart::Kick => two = false,
                live::TwoChart::Chart => two = !self.ot && self.quarter >= 4 && live::chart_says_two(diff),
            }
        }
        // The last try, with nothing after it: down two only two points
        // level it, and level one is as good as two, so the surer try.
        let last = self.last_try(team);
        if !forced_two && last {
            match diff {
                -2 => two = true,
                0 => two = calling::two_point_make(self.rules().level) > safe,
                _ => {}
            }
        }
        // Their foul on the touchdown: on the try, half the distance closer,
        // or on the kickoff, as the book lets the scoring team choose. After
        // the last try no kickoff follows, so it goes on the try.
        let later = self.td_foul_later(team).filter(|_| !last);
        let choice = foul.is_some() && fouls::td_choice(self.s.rules.foul_book(), self.s.rules.year);
        let half = |from: f64, y: f64| from - y.min(from / 2.0);
        let yards = foul.map_or(0.0, |f| f.2);
        let kick_half = half(self.rules().xp_from, yards);
        let two_half = half(self.rules().two_point_from, yards);
        let kicks = foul.filter(|_| kick_allowed).map(|_| {
            let make = |from: f64| self.make_from(team, from + kick_add(), 0.0);
            (make(self.rules().xp_from), make(kick_half))
        });
        // A call the rules or your chart make stays, whatever the flags: only
        // where the foul goes is left to the staff.
        let chart = self.ctl.as_ref().filter(|c| c.team == team).map(|c| c.prep.two);
        let only = match chart {
            _ if forced_two || !kick_allowed || (last && diff == -2) => Some(true),
            Some(live::TwoChart::Kick | live::TwoChart::Chart) => Some(two),
            _ if easing => Some(false),
            _ => None,
        };
        let mut on_try = false;
        if choice {
            if three {
                on_try = later.is_none();
            } else {
                (on_try, two) = self.place_td_foul(team, later, yards, two, only, kicks);
            }
        }
        // Your touchdown: kick or go for two (topic 6), and where their foul
        // on it goes.
        self.snap_input = None;
        self.mark = (false, false, false, String::new());
        self.td_offer = match (foul, later) {
            (Some((kind, player, yards)), Some(later)) if choice && self.user_is(team) => Some(live::TdFoulOffer {
                kind,
                player,
                yards,
                later,
                two_from: two_half,
                kick_from: kick_half,
                staff_try: on_try,
            }),
            _ => None,
        };
        if self.user_is(team) {
            match self.ask(Ask::Pat, false) {
                Some(Input::Pat { two: t, offense, on_try: at }) => {
                    two = t || forced_two;
                    if self.td_offer.is_some() {
                        on_try = at.unwrap_or(on_try);
                    }
                    self.snap_input = Some(Input::Pat { two, offense, on_try: at });
                }
                Some(_) => {}
                None if self.probe == Some(Ask::Pat) && !two => {
                    // The staff kicks: the two-point call it would make,
                    // from the same box.
                    let from = if on_try { two_half } else { self.rules().two_point_from };
                    self.x = goal() - from;
                    self.down = 1;
                    self.togo = from;
                    self.trying = true;
                    let mut p = self.pending(Ask::Pat);
                    p.staff_two = false;
                    self.offer_go(&mut p);
                    self.trying = false;
                    self.hold(p);
                    return;
                }
                None => {}
            }
        }
        if let Some((kind, id, yds)) = foul
            && self.probe != Some(Ask::Pat)
        {
            let (moved, why) = if on_try {
                let from =
                    if two || three || !kick_allowed { self.rules().two_point_from } else { self.rules().xp_from };
                let near = half(from, yds);
                (from - near, format!("taken on the try, from the {near}-yard line."))
            } else {
                match later {
                    Some(live::TdFoulLater::Series) => {
                        self.series_back = yds;
                        (yds, format!("the other team's series starts {yds:.0} yards back."))
                    }
                    Some(live::TdFoulLater::Kickoff) => {
                        self.kick_back -= yds;
                        (yds, "marked off on the kickoff.".to_string())
                    }
                    None => (0.0, String::new()),
                }
            };
            if moved > 0.0 {
                let why = format!("Flag on the touchdown: {} on #{id}, {why}", kind.name());
                self.stats.take_td_foul(kind, 1 - team, id, moved, &why);
                self.edge_hit(1 - team, id, -1.0);
            }
        }
        let closer = |from: f64| if on_try { half(from, yards) } else { from };
        // The play for the try: three, two, or one where there is no kick.
        let play = if three {
            three_from.map(|f| (3, f))
        } else if two {
            Some((2, self.rules().two_point_from))
        } else if !kick_allowed {
            one_from.map(|f| (1, f)).or(Some((2, self.rules().two_point_from)))
        } else {
            None
        };
        let mut again = Try {
            team,
            pts: play.map_or(2, |p| p.0),
            scrimmage: play.is_some(),
            from: [closer(play.map_or(self.rules().two_point_from, |p| p.1)), closer(self.rules().xp_from)],
            // The American books let him pick again; the other leagues' play
            // the same try over.
            pick: code.american(),
            only,
            later,
            flags: 0,
        };
        while self.one_try(&mut again) {
            if self.paused {
                return;
            }
        }
        if self.paused {
            return;
        }
        if self.ot {
            self.possession_over(Some(team));
            if self.over || !self.ot_kickoffs() {
                return;
            }
        }
        let back = std::mem::take(&mut self.kick_back);
        if !self.ot && self.quarter == 2 && self.clock <= 0.0 {
            // The half's last play: the second half's kickoff.
            self.half_back = Some((team, back));
        }
        let from = from - back;
        self.next = Next::Kickoff { team, from, onside: false };
    }

    /// One snap of a touchdown's try, and what a flag on it does (real, each
    /// level's book: `fouls::try_ruling`). A flag that stops the try or wipes
    /// it out plays it again from where the foul leaves it, and the scoring
    /// side picks again between two and a kick (`next_try`). Returns whether
    /// there is another try.
    fn one_try(&mut self, t: &mut Try) -> bool {
        if t.scrimmage { self.try_play(t) } else { self.try_kick(t) }
    }

    /// A try from scrimmage: two points, or the other leagues' one or three.
    fn try_play(&mut self, t: &mut Try) -> bool {
        let team = t.team;
        let from = t.from[0];
        self.x = goal() - from;
        self.down = 1;
        self.togo = from;
        self.trying = true;
        let mut r = self.snap_play(true);
        self.trying = false;
        if self.paused {
            return false;
        }
        if let Some(f) = self.wiped_try(&mut r) {
            self.stats.plays.push(r);
            self.next_try(t, &f, false);
            return true;
        }
        r.kind = PlayType::TwoPoint;
        let good = r.touchdown && !r.turnover;
        if good {
            self.add_points(team, t.pts);
            self.carry_try_foul(team, t.later, &mut r);
        }
        let what = match t.pts {
            1 => "One-point try",
            3 => "Three-point try",
            _ => "Two-point try",
        };
        r.why = format!("{what} {}. {}", if good { "good" } else { "failed" }, r.why);
        self.stats.book_flags(&r);
        self.stats.plays.push(r);
        false
    }

    /// The flag that plays the last try from scrimmage again, with its
    /// record made a no-play; one before the snap was booked as it came.
    fn wiped_try(&mut self, r: &mut PlayRecord) -> Option<TryFlag> {
        let f = self.try_flag.take()?;
        if r.kind != PlayType::NoPlay {
            self.stats.book_flags(r);
            r.kind = PlayType::NoPlay;
            r.call = TWO_TRY_FLAG.into();
            r.nullified = true;
            if f.side.is_some() {
                r.why.push_str(" The try is played again.");
            }
        }
        Some(f)
    }

    /// The defense's foul on a try that scored, where the book lets it go
    /// with the points (`fouls::try_carry`): the biggest one, on the kickoff
    /// or the other side's overtime series. With nothing left to play, or
    /// under a book that gives none, it stays declined.
    fn carry_try_foul(&mut self, team: usize, later: Option<live::TdFoulLater>, r: &mut PlayRecord) {
        let Some(later) = later else { return };
        let (book, year) = (self.s.rules.foul_book(), self.s.rules.year);
        let yards = |kind| fouls::penalty(book, year, kind, 1, false).yards;
        let Some(k) = (0..r.penalties.len())
            .filter(|&k| {
                let p = &r.penalties[k];
                p.1 == 1 - team && !p.4 && fouls::try_carry(book, p.0) && yards(p.0) > 0.0
            })
            .max_by(|&a, &b| yards(r.penalties[a].0).same_cmp(&yards(r.penalties[b].0)))
        else {
            return;
        };
        let (kind, _, id, ..) = r.penalties[k];
        let y = yards(kind);
        (r.penalties[k].3, r.penalties[k].4) = (y, true);
        let to = match later {
            live::TdFoulLater::Kickoff => {
                self.kick_back -= y;
                "marked off on the kickoff".to_string()
            }
            live::TdFoulLater::Series => {
                self.series_back += y;
                format!("the other team's series starts {y:.0} yards farther back")
            }
        };
        self.edge_hit(1 - team, id, -1.0);
        r.why = format!("{} {} on #{id}, {to}.", r.why, kind.name());
    }

    /// The extra point. The fouls at its snap (EG5, item 21): before it, the
    /// kicking side's put it 5 yards back, the other side's half the
    /// distance closer; a man offside as the ball is snapped is a foul of
    /// the kick itself, ruled on with the rush's. After a few flags the kick
    /// goes off clean.
    fn try_kick(&mut self, t: &mut Try) -> bool {
        let team = t.team;
        let d = 1 - team;
        let (book, year) = (self.s.rules.foul_book(), self.s.rules.year);
        let dist = t.from[1] + kick_add();
        let (k, _, _, wall, rush) = self.fg_units(team);
        let flagged = t.flags < TRY_FLAGS;
        let flag = if flagged { self.kick_snap_foul(KickSnap::Try, &wall, &rush, k) } else { None };
        let at_snap = match flag {
            Some(SnapFlag::Dead(f)) => {
                let yards = fouls::penalty(book, year, f.kind, f.side, false).yards;
                let next = fouls::try_spot(t.from[1], yards, f.side == 1);
                let y = (next - t.from[1]).abs();
                let mut r = self.new_record(PlayType::NoPlay);
                r.call = KICK_TRY.into();
                r.penalties.push((f.kind, if f.side == 0 { team } else { d }, f.player, y, true));
                r.yards = t.from[1] - next;
                r.why = format!("{} on #{} before the try's snap.", f.kind.name(), f.player);
                self.stats.book(&r);
                self.stats.plays.push(r);
                let f = TryFlag { side: Some(f.side), kind: f.kind, player: f.player, yards, from: next };
                self.next_try(t, &f, false);
                return true;
            }
            Some(SnapFlag::Live(f)) => Some(f),
            None => None,
        };
        let mut r = self.new_record(PlayType::ExtraPoint);
        let (fg, mut live) = self.kick(team, dist, 0.1, &mut r);
        let flags: Vec<Foul> =
            if flagged { at_snap.into_iter().chain(fg.fouls.iter().cloned()).collect() } else { Vec::new() };
        // Only the defense's are drawn on a kick: its biggest is the one
        // that can play the try again.
        let yards = |f: &Foul| fouls::penalty(book, year, f.kind, 1, false).yards;
        let worst = flags.iter().max_by(|a, b| yards(a).same_cmp(&yards(b))).map(|f| TryFlag {
            side: Some(1),
            kind: f.kind,
            player: f.player,
            yards: yards(f),
            from: fouls::try_spot(t.from[1], yards(f), true),
        });
        let ran_in = live.as_ref().is_some_and(|b| matches!(b.end, LooseEnd::Touchdown(0)));
        if let Some(f) = worst.filter(|_| !ran_in) {
            // A good kick stands unless he takes it off to go for two.
            let was = (t.scrimmage, t.from);
            let off = !fg.made || self.next_try(t, &f, true);
            if self.paused {
                return false;
            }
            if off {
                if let Some(b) = live.as_mut() {
                    self.blocked_notes(team, b, &mut r);
                }
                for g in flags.iter().filter(|g| (g.kind, g.player) != (f.kind, f.player)) {
                    r.penalties.push((g.kind, d, g.player, 0.0, false));
                }
                let y = was.1[1] - f.from;
                r.penalties.push((f.kind, d, f.player, y, true));
                self.edge_hit(d, f.player, -1.0);
                r.kind = PlayType::NoPlay;
                r.call = KICK_TRY_FLAG.into();
                r.nullified = true;
                r.kick_distance = 0.0;
                r.kick_good = false;
                r.blocked = false;
                r.recovered = None;
                r.return_yards = 0.0;
                r.tacklers.clear();
                r.missed_tackles.clear();
                r.yards = y;
                let flag = format!("Flag on the try: {} on #{}, {y:.0} yards", f.kind.name(), f.player);
                r.why = match (fg.made, r.why.is_empty()) {
                    (true, _) => format!("{flag}. The good kick comes off to go for two."),
                    (_, true) => format!("{flag}, and the try is played again."),
                    _ => format!("{} {flag}, and the try is played again.", r.why),
                };
                self.stats.book(&r);
                self.stats.plays.push(r);
                if !fg.made {
                    self.next_try(t, &f, false);
                }
                return true;
            }
        }
        if let Some(b) = &mut live {
            self.blocked_try(team, b, &mut r);
        }
        if fg.made {
            self.add_points(team, 1);
        }
        r.penalties.extend(flags.iter().map(|f| (f.kind, d, f.player, 0.0, false)));
        if fg.made || ran_in {
            self.carry_try_foul(team, t.later, &mut r);
        }
        self.stats.book(&r);
        self.stats.plays.push(r);
        false
    }

    /// What the scoring side does after a flag on its try, from where the
    /// foul leaves each kind: go for two or kick, or with a good kick
    /// (`good`) keep the point. The coach's pick reads the spots and the
    /// score (`calling::try_next`) on a keyed draw, so no other play moves;
    /// yours stops the game for you. Returns whether there is another try.
    fn next_try(&mut self, t: &mut Try, f: &TryFlag, good: bool) -> bool {
        let team = t.team;
        let was_two = t.scrimmage;
        let mut from = t.from;
        if let Some(side) = f.side {
            from = from.map(|x| fouls::try_spot(x, f.yards, side == 1));
            from[!was_two as usize] = f.from;
            // One spot for both (college, high school, the NFL to 2014):
            // the ball is where the foul left it, whatever comes next.
            if self.rules().xp_from == self.rules().two_point_from && t.pick {
                from = [f.from; 2];
            }
        }
        t.flags += 1;
        // Fouls by both sides play the same try again; the other leagues
        // always do.
        if !t.pick {
            t.from = from;
            return !good;
        }
        let level = self.s.rules.level;
        let theirs = f.side == Some(1);
        let carry =
            t.later.filter(|_| good && fouls::try_carry(self.s.rules.foul_book(), f.kind)).map(|l| (f.yards, l));
        let mut next = if f.side.is_none() {
            if was_two { calling::TryNext::Two } else { calling::TryNext::Kick }
        } else {
            let (p, s) = self.try_state(team, t.later);
            let worth = |pts: f64, make: f64, back: f64| super::win_chance::after_try(&p, &s, pts, make, back);
            let back = carry.map_or(0.0, |c| self.back_worth(Some(c.1), c.0));
            let kick = self.make_from(team, from[1] + kick_add(), 0.0);
            let w = [
                (good && t.only != Some(true)).then(|| worth(1.0, 1.0, back)),
                (t.only != Some(false)).then(|| worth(2.0, calling::two_point_from(level, from[0]), 0.0)),
                (!good && t.only != Some(true)).then(|| worth(1.0, kick, 0.0)),
            ];
            let u = crate::world::season::key_uniform(self.s.seed ^ 0x7D_F0_02, (self.n as u64) << 8 | t.flags as u64);
            let foul = calling::TryFoul { two: was_two, theirs, good, yards: f.yards };
            calling::try_next(&self.sides[team].team.staff, level, self.rules().nfl_kickoff, foul, w, u)
                .unwrap_or(calling::TryNext::Two)
        };
        self.snap_input = None;
        self.mark = (false, false, false, String::new());
        self.td_offer = None;
        if self.user_is(team) {
            self.try_offer = Some(live::TryFoulOffer {
                kind: f.kind,
                player: f.player,
                theirs,
                two: was_two,
                good,
                carry,
                two_from: from[0],
                kick_from: from[1],
                staff_keep: next == calling::TryNext::Keep,
            });
            match self.ask(Ask::Pat, false) {
                Some(Input::Pat { two, offense, on_try }) => {
                    let two = two || t.only == Some(true) && !good;
                    next = match (two, good) {
                        (true, _) => calling::TryNext::Two,
                        (_, true) => calling::TryNext::Keep,
                        _ => calling::TryNext::Kick,
                    };
                    self.snap_input = Some(Input::Pat { two, offense, on_try });
                }
                Some(_) => {}
                None if self.probe == Some(Ask::Pat) => {
                    // The plays for two from the new spot.
                    self.x = goal() - from[0];
                    self.down = 1;
                    self.togo = from[0];
                    self.trying = true;
                    let mut p = self.pending(Ask::Pat);
                    p.staff_two = next == calling::TryNext::Two;
                    self.offer_go(&mut p);
                    self.trying = false;
                    self.hold(p);
                    return false;
                }
                None => {}
            }
            self.try_offer = None;
        }
        if next == calling::TryNext::Keep {
            return false;
        }
        t.scrimmage = next == calling::TryNext::Two;
        t.from = from;
        true
    }

    /// The field goal and try units: the kicker, the long snapper, the
    /// holder, the wall and the other side's rush. The unit is 11: the
    /// kicker, the holder and a nine-man wall with the long snapper in the
    /// middle (guards, tackles, ends and wings: three interior linemen, two
    /// tackles and three tight ends).
    fn fg_units(&self, team: usize) -> (usize, usize, usize, Vec<usize>, Vec<usize>) {
        let side = &self.sides[team];
        let k = side.fg_kicker();
        let sn = side.snapper();
        let h = side.holder(k, sn);
        let mut used = vec![k, sn, h];
        let protect_on: Vec<usize> = [sn]
            .into_iter()
            .chain(side.pick(Position::IOL, 3, &mut used))
            .chain(side.pick(Position::OT, 2, &mut used))
            .chain(side.pick(Position::TE, 3, &mut used))
            .collect();
        // Your field goal unit (section 6b): your wall around the snapper.
        let protect_on: Vec<usize> = {
            let wall = side.with_package(8, &[sn], protect_on);
            wall.into_iter().filter(|&i| i != k && i != h).take(9).collect()
        };
        let opp = &self.sides[1 - team];
        let mut used2 = Vec::new();
        let rush_on: Vec<usize> = opp
            .pick(Position::DT, 3, &mut used2)
            .into_iter()
            .chain(opp.pick(Position::EDGE, 2, &mut used2))
            .chain(opp.pick(Position::LB, 2, &mut used2))
            .collect();
        (k, sn, h, protect_on, rush_on)
    }

    /// A field goal or extra point try: the kick, and the live ball when
    /// it was blocked (engine gaps item 12).
    fn kick(
        &mut self,
        team: usize,
        dist: f64,
        pressure: f64,
        r: &mut PlayRecord,
    ) -> (kicking::FieldGoal, Option<kicking::LiveBlock>) {
        // The rush's call (engine gaps item 12): all out for the block with
        // a defensive back in an overload off one edge, or a safe rush.
        let xp = r.kind == PlayType::ExtraPoint;
        let all_out = self.rng.chance(if xp { kicking::XP_ALL_OUT } else { kicking::fg_all_out(dist) });
        let (k, sn, h, protect_on, mut rush_on) = self.fg_units(team);
        let side = &self.sides[team];
        let ps = &side.team.players;
        let snapper = &ps[sn];
        let holder = &ps[h];
        // The wall with the snapper first, as the rush reads it.
        let protect: Vec<usize> = std::iter::once(sn).chain(protect_on.iter().copied().filter(|&i| i != sn)).collect();
        let opp = &self.sides[1 - team];
        // The rest: two corners and two safeties for a fake, one of them in
        // the rush on an all-out call.
        let mut used2 = rush_on.clone();
        let mut back: Vec<usize> =
            opp.pick(Position::CB, 2, &mut used2).into_iter().chain(opp.pick(Position::S, 2, &mut used2)).collect();
        if all_out && !back.is_empty() {
            rush_on.push(back.remove(0));
        }
        let along = self.wind_along(team);
        let line = kicking::KickLine {
            kick: ps,
            rush: &opp.team.players,
            protect: &protect,
            rushers: &rush_on,
            all_out,
            crew: self.crew,
            level: self.rules().level,
            los: goal() - (dist - kick_add()),
            snapper_guard: fouls::snapper_guard(self.s.rules.foul_book(), false),
            kick_league: side.team.league.as_deref(),
            rush_league: opp.team.league.as_deref(),
        };
        let fg = kicking::field_goal(
            &ps[k],
            snapper,
            holder,
            &line,
            dist,
            if xp { 0.0 } else { self.ball_y - mid() },
            pressure,
            kicking::season_form(ps[k].id, self.s.year),
            &self.cond,
            along,
            self.rules().level,
            &mut self.rng,
        );
        r.kicker = Some(ps[k].id);
        r.snapper = Some(ps[sn].id);
        r.holder = Some(ps[h].id);
        r.kick_distance = dist;
        r.kick_good = fg.made;
        r.blocked = fg.blocked;
        r.bad_snap = fg.bad_snap;
        r.kick_pressure = pressure;
        r.why = fg.why.clone();
        r.on_field = [
            protect_on.iter().map(|&i| ps[i].id).chain([ps[h].id, ps[k].id]).collect(),
            rush_on.iter().chain(&back).map(|&i| opp.team.players[i].id).collect(),
        ];
        r.duration = kicking::place_time(dist);
        // A blocked kick is a live ball (engine gaps item 12): everyone
        // where the rush left him, in the kicking team's frame.
        let mut live = None;
        if let Some(b) = &fg.block {
            let los = goal() - (dist - kick_add());
            let spot = los - kicking::HOLD_DEPTH;
            let m = mid();
            let mut men0 = vec![(k, v2(spot - 0.5, m - 0.4)), (h, v2(spot, m + 0.5)), (sn, v2(los - 0.3, m))];
            let mut wall: Vec<usize> = protect[1..].to_vec();
            wall.sort_by(|&a, &b| ps[b].weight.same_cmp(&ps[a].weight));
            for (n, &i) in wall.iter().enumerate() {
                let lane = (1 + n / 2) as f64 * if n % 2 == 0 { -1.0 } else { 1.0 };
                men0.push((i, v2(los - 0.4, m + lane)));
            }
            let mut men1: Vec<(usize, V2)> =
                rush_on.iter().enumerate().map(|(j, &i)| (i, v2(los - b.depth[j], m + b.lane[j]))).collect();
            for (n, &i) in back.iter().enumerate() {
                let at = match n {
                    0 => v2(los + 5.0, m - 9.0),
                    1 => v2(los + 5.0, m + 9.0),
                    2 => v2(los + 12.0, m - 3.0),
                    _ => v2(los + 12.0, m + 3.0),
                };
                men1.push((i, at));
            }
            let mood = self.return_mood(team, 1 - team, false);
            let try_ends = self.defense_ends_play(xp);
            let record = self.recording();
            let set = kicking::LiveSetup {
                teams: [ps, &opp.team.players],
                men: [men0, men1],
                blocker: b.by,
                ball: v2(spot + b.at, m + b.across),
                punt: false,
                try_ends,
                energy: [&side.energy, &opp.energy],
                hurt: [&side.hurt, &opp.hurt],
                mood,
                los,
            };
            live = Some(kicking::blocked_live(&set, &self.s.rules, &self.cond, &self.crew, record, &mut self.rng));
        }
        (fg, live)
    }

    /// Whether the defense scores two by taking a try the other way: the
    /// NCAA from 1988 (Texas high schools play its book), the NFL from
    /// 2015, never in other high schools (where the try ends when the
    /// defense has the ball). A game with no year is
    /// played by today's book. In the spring leagues' overtime shootout a
    /// turnover is a dead ball (the UFL's rule).
    fn defense_scores_try(&self) -> bool {
        if self.ot && matches!(self.rules().overtime, Overtime::Shootout { .. }) {
            return false;
        }
        let since = |from: i32| self.s.year == 0 || self.s.year >= from;
        match self.s.rules.level {
            Level::HS if self.rules().foul_book() == fouls::Fouls::Nfhs => false,
            Level::NFL => since(2015),
            _ => since(1988),
        }
    }

    /// Whether the down ends once the defense has the ball: on a try
    /// (`trying`) where the defense can't score, and in high school's
    /// overtime, where a side has only its own series to score on (NFHS
    /// rule 5-1-1).
    fn defense_ends_play(&self, trying: bool) -> bool {
        trying && !self.defense_scores_try() || self.ot && self.rules().overtime == Overtime::HighSchool
    }

    /// A blocked try (engine gaps item 12): the defense's two when it takes
    /// it back (by the book), the kicking team's two when it runs it in, a
    /// one-point safety for the defense when the kicking team is downed in
    /// its own end zone (not in high school). Fills in the play.
    fn blocked_try(&mut self, team: usize, b: &mut kicking::LiveBlock, r: &mut PlayRecord) {
        let d = 1 - team;
        self.blocked_notes(team, b, r);
        match b.end {
            LooseEnd::Touchdown(1) if self.defense_scores_try() => {
                r.turnover = true;
                r.defense_td = true;
                r.why = format!("{} Returned the other way for the defense's two.", r.why);
                self.add_points(d, 2);
            }
            LooseEnd::Touchdown(0) => {
                r.why = format!("{} Picked up and run in for two.", r.why);
                self.add_points(team, 2);
            }
            LooseEnd::Safety(0) if self.s.rules.level != Level::HS => {
                r.safety = true;
                r.why = format!("{} Downed in the end zone: one point for the defense.", r.why);
                self.add_points(d, 1);
            }
            _ => {}
        }
    }

    /// The live play's notes on the record (a blocked kick).
    fn blocked_notes(&mut self, team: usize, b: &mut kicking::LiveBlock, r: &mut PlayRecord) {
        if let Some(f) = &b.frames {
            self.res.frames.push((r.n, f.clone()));
        }
        r.duration = 1.4 + b.duration;
        r.tacklers = b.notes.tacklers.clone();
        r.helped = b.notes.helped;
        r.missed_tackles = b.notes.missed.clone();
        r.broke_down = b.notes.broke_down.clone();
        r.chased = b.notes.chased.clone();
        r.doubled = b.notes.doubled.clone();
        r.motor = b.notes.motor.clone();
        r.fought = b.notes.fought.clone();
        r.beaten = b.notes.beaten.clone();
        r.recovered = b.by;
        if r.kind != PlayType::Punt {
            r.return_yards = b.ran;
        }
        // The kicking team is the live play's side 0. The sideline's calls
        // (engine gaps item 3) go on the record with the injuries.
        self.apply_injuries(&mut b.notes, [team, 1 - team]);
        r.injuries = b.notes.injuries.clone();
    }

    /// A blocked field goal or punt played out (engine gaps item 12; minor
    /// bug 408), in the kicking team's frame, `los` its line. Behind the
    /// line it is like a fumble: the blocking team takes over where it
    /// ended or scores; the kicking team keeps it with the line to gain,
    /// takes the next down on an earlier down, and gives it up on downs on
    /// fourth. Past the line it is a kick again: the receiving team's ball
    /// where it ended, unless a receiver touched it there and the kicking
    /// team fell on it (the kicking team's first down). Books the play.
    fn blocked_kick(&mut self, team: usize, los: f64, mut b: kicking::LiveBlock, mut r: PlayRecord) {
        let d = 1 - team;
        self.blocked_notes(team, &mut b, &mut r);
        self.tick_play(r.duration);
        self.kick_signal();
        self.running = false;
        let below = self.below_nfl();
        let over = |me: &mut Self, mut r: PlayRecord, x_r: f64, why: &str| {
            let x_r = x_r.clamp(1.0, goal() - 1.0);
            r.turnover = true;
            r.why = format!("{} {why}", r.why);
            r.epa = -ep_at(below, 1, 10.0, goal() - x_r) - r.ep_before;
            me.stats.book(&r);
            me.stats.plays.push(r);
            me.ball_y = mid();
            me.change_possession(x_r, false);
        };
        let (side, x) = match b.end {
            LooseEnd::Touchdown(s) => {
                let scorer = if s == 0 { team } else { d };
                r.touchdown = true;
                r.turnover = s == 1;
                r.defense_td = s == 1;
                r.why = format!(
                    "{} {}",
                    r.why,
                    if s == 1 { "Returned for a touchdown." } else { "Picked up and run in for a touchdown." }
                );
                r.epa = if s == 0 { 6.95 } else { -6.95 } - r.ep_before;
                self.stats.book(&r);
                self.flag_td(&r, scorer);
                self.stats.plays.push(r);
                self.add_points(scorer, 6);
                self.poss = scorer;
                self.drive_start_poss = team;
                self.next = Next::Pat(scorer);
                return;
            }
            LooseEnd::Safety(s) => {
                r.why = format!("{} Downed in the end zone for a safety.", r.why);
                if s == 0 {
                    self.kick_safety(r, d, team);
                } else {
                    self.kick_safety(r, team, d);
                }
                return;
            }
            LooseEnd::Touchback(s) => {
                (s, if s == 0 { self.rules().touchback } else { goal() - self.rules().touchback })
            }
            LooseEnd::Ball { side, x } => (side, x),
        };
        if side == 1 {
            return over(self, r, goal() - x, "The blocking team has it.");
        }
        if b.past {
            let at = b.rec_x.unwrap_or(x);
            if b.touched == 1 {
                // A receiver touched it past the line: the kicking team's ball.
                r.why = format!("{} Touched past the line and recovered by the kicking team: a first down.", r.why);
                r.epa = ep_at(below, 1, 10.0, goal() - at) - r.ep_before;
                self.stats.book(&r);
                self.stats.plays.push(r);
                self.x = at.clamp(1.0, goal() - 1.0);
                self.down = 1;
                self.togo = 10.0f64.min(goal() - self.x);
                self.next = Next::Scrimmage;
                return;
            }
            return over(self, r, goal() - at, "Past the line, the receiving team's ball.");
        }
        let gained = x - los;
        // A down left in this league's book (three in the CFL): the next
        // down from where he came up with it, else over on downs.
        if gained >= self.togo || self.down < self.rules().downs() {
            let first = gained >= self.togo;
            r.why = format!(
                "{} Recovered by the kicking team{}.",
                r.why,
                if first { " past the line to gain" } else { "" }
            );
            let (down, togo) = if first { (1, 10.0f64.min(goal() - x)) } else { (self.down + 1, self.togo - gained) };
            r.epa = ep_at(below, down, togo, goal() - x) - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.x = x.clamp(1.0, goal() - 1.0);
            self.down = down;
            self.togo = togo;
            self.next = Next::Scrimmage;
            return;
        }
        over(self, r, goal() - x, "Recovered by the kicking team short of the line to gain: over on downs.");
    }

    /// What a blocked punt or field goal leaves the kicking team, valued
    /// (item 21), as `blocked_kick` plays it out: a score either way, a
    /// safety, its ball with the line to gain or a down left, or the other
    /// side's where it ended. A score counts at 7, a safety at 2 and the
    /// free kick, as on a scrimmage down (`resolve`).
    fn blocked_worth(&self, los: f64, b: &kicking::LiveBlock) -> f64 {
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        let theirs = |x_r: f64| -ep(1, 10.0f64.min(goal() - x_r), x_r);
        let safety = 2.0 + ep(1, 10.0, 40.0);
        let (side, x) = match b.end {
            LooseEnd::Touchdown(s) => return if s == 0 { 7.0 } else { -7.0 },
            LooseEnd::Safety(s) => return if s == 0 { -safety } else { safety },
            LooseEnd::Touchback(s) => {
                (s, if s == 0 { self.rules().touchback } else { goal() - self.rules().touchback })
            }
            LooseEnd::Ball { side, x } => (side, x),
        };
        if side == 1 {
            return theirs(goal() - x);
        }
        if b.past {
            let at = b.rec_x.unwrap_or(x);
            return if b.touched == 1 { ep(1, 10.0f64.min(goal() - at), at) } else { theirs(goal() - at) };
        }
        let gained = x - los;
        if gained >= self.togo {
            ep(1, 10.0f64.min(goal() - x), x)
        } else if self.down < self.rules().downs() {
            ep(self.down + 1, self.togo - gained, x)
        } else {
            theirs(goal() - x)
        }
    }

    /// A foul on a kick marked from the previous spot (item 21), by the
    /// level's book on a play that gained nothing (`fouls::offense`,
    /// `fouls::defense`), and what it leaves the kicking team, valued: the
    /// down again, a first down when the other side's foul carries one or
    /// reaches the line to gain, a safety for a hold in its own end zone;
    /// nothing as a half runs out unless the book plays one more down for
    /// it.
    fn kick_marked(&self, f: &Foul, half_over: bool) -> (fouls::Marked, f64) {
        let los = self.x;
        let play = fouls::Play { los, end: los, goal: goal(), ..Default::default() };
        let rules = self.s.rules;
        let m = if f.side == 1 { fouls::defense(&rules, f, &play) } else { fouls::offense(&rules, f, &play) };
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        let line = los + self.togo;
        let worth = if m.safety {
            -2.0 - ep(1, 10.0, 40.0)
        } else if half_over && !self.rules().period_end().extends(f.kind, f.side == 1, true) {
            0.0
        } else if (f.side == 1 && m.first_down) || m.spot >= line {
            ep(1, 10.0f64.min(goal() - m.spot), m.spot)
        } else {
            ep(self.down.max(1), line - m.spot, m.spot)
        };
        (m, worth)
    }

    /// The flags on a kick from before the ball changed hands, each marked
    /// from the previous spot or declined (item 21): both teams fouled, they
    /// offset and the down is played again; one team fouled, the other
    /// takes the best of the kick (`result`, its worth to the kicking team)
    /// and each foul for itself. Writes the fouls not taken on the play;
    /// returns the replay when the kick comes off (`kick_replay`).
    fn kick_flags(
        &mut self,
        flags: &[Foul],
        result: f64,
        half_over: bool,
        r: &mut PlayRecord,
    ) -> Option<Option<(Foul, fouls::Marked)>> {
        let (o, d) = (self.poss, 1 - self.poss);
        let team_of = |side: usize| if side == 0 { o } else { d };
        let first = flags.first()?;
        if flags.iter().any(|f| f.side != first.side) {
            for f in flags {
                r.penalties.push((f.kind, team_of(f.side), f.player, 0.0, false));
            }
            return Some(None);
        }
        // The other team's pick: the kicking team the most for itself, the
        // receiving team the least.
        let better = |a: f64, b: f64| if first.side == 1 { a > b } else { a < b };
        let (mut best, mut worth) = (None, result);
        for (k, f) in flags.iter().enumerate() {
            let (m, v) = self.kick_marked(f, half_over);
            if better(v, worth) {
                (best, worth) = (Some((k, m)), v);
            }
        }
        for (k, f) in flags.iter().enumerate() {
            if best.is_none_or(|b| b.0 != k) {
                r.penalties.push((f.kind, team_of(f.side), f.player, 0.0, false));
            }
        }
        best.map(|(k, m)| Some((flags[k].clone(), m)))
    }

    /// A kick a flag wiped out (item 21), booked as a no-play under `call`:
    /// with no foul taken (both teams fouled) the down is played again from
    /// the line; else the foul taken is marked from the previous spot, the
    /// down again or a first down, or a safety against the kicking team.
    /// The play's time runs; an accepted foul on a half's last down plays
    /// one more where the book gives it, and a clock that ran at the snap
    /// starts again as on any down a flag wiped out (`no_play`).
    fn kick_replay(&mut self, mut r: PlayRecord, call: &str, take: Option<(Foul, fouls::Marked)>, dur: f64) {
        let (o, d) = (self.poss, 1 - self.poss);
        let what = match call {
            KICK_FG_FLAG => "field goal",
            _ => "punt",
        };
        // The kick as it went, then the flag that wiped it out, as the
        // play-by-play writes it.
        let kick = std::mem::take(&mut r.why);
        let say = |flag: String| if kick.is_empty() { flag } else { format!("{kick} {flag}") };
        r.kind = PlayType::NoPlay;
        r.call = call.into();
        r.nullified = true;
        r.kick_distance = 0.0;
        r.kick_good = false;
        r.blocked = false;
        r.touchback = false;
        r.fair_catch = false;
        r.inside20 = false;
        r.returner = None;
        r.return_yards = 0.0;
        r.fumble = None;
        r.recovered = None;
        r.tacklers.clear();
        r.missed_tackles.clear();
        r.duration = dur;
        let ends = self.ends_period(dur);
        self.tick_play(dur);
        let line = self.x + self.togo;
        match take {
            None => {
                r.why = say(format!("Offsetting fouls on the {what}: the down is played again."));
                self.untimed = ends.is_some();
            }
            Some((f, m)) => {
                let team = if f.side == 0 { o } else { d };
                let yds = (m.spot - m.from).abs();
                r.penalties.push((f.kind, team, f.player, yds, true));
                self.edge_hit(team, f.player, -1.0);
                if m.safety {
                    r.safety = true;
                    r.why = say(format!(
                        "Flag on the {what}: {} on #{} in the end zone, a safety.",
                        f.kind.name(),
                        f.player
                    ));
                    r.epa = -2.0 - r.ep_before;
                    self.kick_safety(r, d, o);
                    return;
                }
                r.yards = m.spot - self.x;
                self.x = m.spot;
                let first = (f.side == 1 && m.first_down) || m.spot >= line;
                if first {
                    self.down = 1;
                    self.togo = 10.0f64.min(goal() - self.x);
                    r.first_down = true;
                } else {
                    self.togo = line - self.x;
                }
                if let Some(half) = ends {
                    self.untimed = self.rules().period_end().extends(f.kind, f.side == 1, half);
                }
                r.why = say(format!(
                    "Flag on the {what}: {} on #{}, {yds:.0} yards{}.",
                    f.kind.name(),
                    f.player,
                    if first { " and a first down" } else { ", and the down is played again" }
                ));
            }
        }
        r.epa = ep_at(self.below_nfl(), self.down, self.togo, goal() - self.x) - r.ep_before;
        self.stats.book(&r);
        self.next = Next::Scrimmage;
        if self.running && self.mercy_running() {
            self.after_snap_clock(&r, None);
        } else if self.running && !self.clock_late() {
            let lost = self.rules().play_clock - ADMIN_PLAY_CLOCK;
            self.after_snap_clock(&r, Some(lost));
        } else {
            self.running = false;
        }
        self.stats.plays.push(r);
    }

    /// The flags on a punt that wasn't blocked, from before the ball changed
    /// hands (item 21: `kicking::KickResult::kick_fouls` with a man offside
    /// at the snap), each team's pick by its worth to it, on every level's
    /// book:
    /// - both teams fouled, or the receiving team before it had the ball and
    ///   the kicking team on the return: the fouls offset and the down is
    ///   played again;
    /// - the kicking team's hold: the receiving team takes the result, the
    ///   down again from the previous spot, or the yards added on where its
    ///   ball ends; against its own foul on the return, after it had the
    ///   ball, it keeps the ball at the spot of that foul and the fouls
    ///   offset (clean hands);
    /// - the receiving team's: the kicking team takes the result, a man into
    ///   the punter or the snapper or offside at the snap from the previous
    ///   spot, or a jammer's hold from where the kick ended (the
    ///   post-scrimmage kick spot), the receiving team keeping the ball and
    ///   a score on the return coming off.
    ///
    /// The return's own flags otherwise as before (`return_fouls`), and
    /// valued as it marks them. Writes the fouls on the play.
    fn punt_flags(&mut self, kr: &kicking::KickResult, r: &mut PlayRecord) -> PuntFlag {
        let pre = &kr.kick_fouls;
        if pre.is_empty() {
            return PuntFlag::Return;
        }
        let (o, d) = (self.poss, 1 - self.poss);
        let team_of = |side: usize| if side == 0 { o } else { d };
        // The return's flags are in the receiving team's frame, its side 0.
        let ret: &[Foul] = if kr.returned { &kr.notes.fouls } else { &[] };
        let ret_team = |side: usize| if side == 0 { d } else { o };
        let theirs_ret = ret.iter().find(|f| f.side == 0);
        let ours_ret = ret.iter().find(|f| f.side == 1);
        let ours_pre = pre.iter().any(|f| f.side == 0);
        let theirs_pre = pre.iter().any(|f| f.side == 1);
        let decline = |r: &mut PlayRecord, skip: Option<usize>, with_return: bool| {
            for (k, f) in pre.iter().enumerate() {
                if skip != Some(k) {
                    r.penalties.push((f.kind, team_of(f.side), f.player, 0.0, false));
                }
            }
            if with_return {
                for f in ret {
                    r.penalties.push((f.kind, ret_team(f.side), f.player, 0.0, false));
                }
            }
        };
        if ours_pre && theirs_pre || theirs_pre && ours_ret.is_some() {
            decline(r, None, true);
            self.return_fire(kr, r, true);
            return PuntFlag::Replay(None);
        }
        let end = if kr.return_td { goal() } else { kr.spot };
        if ours_pre && let Some(a) = theirs_ret {
            let x = a.at.min(end).max(1.0);
            decline(r, None, true);
            self.return_fire(kr, r, true);
            let why = format!("Offsetting fouls: the receiving team keeps the ball at the {x:.0}.");
            return PuntFlag::Ret(Some(ReturnFlag::Spot(x, why)));
        }
        let book = self.s.rules.foul_book();
        let year = self.s.rules.year;
        let half_over = self.ends_period(kr.duration) == Some(true);
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        // The receiving team's ball at x in its own frame, to the kicking
        // team; nothing as a half runs out.
        let theirs = |x: f64| if half_over { 0.0 } else { -ep(1, 10.0f64.min(goal() - x), x) };
        let result = if kr.recovered_by_kicking {
            if kr.spot >= goal() {
                7.0
            } else if half_over {
                0.0
            } else {
                ep(1, 10.0f64.min(goal() - kr.spot), kr.spot)
            }
        } else if kr.return_td {
            -7.0
        } else {
            theirs(kr.spot)
        };
        // Declined, the return's own flag as `return_fouls` marks it.
        let declined = if kr.recovered_by_kicking {
            result
        } else if let Some(f) = theirs_ret {
            let yds = fouls::penalty(book, year, f.kind, 0, false).yards;
            let spot = f.at.min(end);
            if spot <= 0.0 { 2.0 + ep(1, 10.0, 40.0) } else { theirs(spot - yds.min(spot / 2.0)) }
        } else if let Some(f) = ours_ret.filter(|_| !kr.return_td) {
            let yds = fouls::penalty(book, year, f.kind, 1, false).yards;
            theirs((end + yds.min((goal() - end) / 2.0)).min(goal() - 1.0))
        } else {
            result
        };
        let mut best = (declined, Take::Result);
        for (k, f) in pre.iter().enumerate() {
            let hold = matches!(f.kind, FoulKind::OffensiveHolding | FoulKind::IllegalUseOfHands);
            let yds = fouls::penalty(book, year, f.kind, 0, false).yards;
            if f.side == 0 {
                // The kicking team's hold: the down again, or the yards on
                // where the receiving team's ball ends.
                let (m, v) = self.kick_marked(f, half_over);
                if v < best.0 {
                    best = (v, Take::Replay(k, m));
                }
                if !kr.recovered_by_kicking && !kr.return_td {
                    let x = (end + yds.min((goal() - end) / 2.0)).min(goal() - 1.0);
                    if theirs(x) < best.0 {
                        best = (theirs(x), Take::Spot(k, end, x));
                    }
                }
            } else if hold {
                // A jammer's hold: from where the kick ended, the 20 for one
                // that ended in the end zone (the post-scrimmage kick spot).
                if kr.recovered_by_kicking {
                    continue;
                }
                let ended = if kr.returned { goal() - self.x - kr.distance } else { kr.spot };
                let psk = if ended <= 0.0 { self.rules().touchback } else { ended };
                let x = fouls::post_kick_spot(psk, yds);
                if theirs(x) > best.0 {
                    best = (theirs(x), Take::Spot(k, psk, x));
                }
            } else {
                let (m, v) = self.kick_marked(f, half_over);
                if v > best.0 {
                    best = (v, Take::Replay(k, m));
                }
            }
        }
        match best.1 {
            Take::Result => {
                decline(r, None, false);
                PuntFlag::Return
            }
            Take::Replay(k, m) => {
                decline(r, Some(k), true);
                self.return_fire(kr, r, true);
                PuntFlag::Replay(Some((pre[k].clone(), m)))
            }
            Take::Spot(k, from, x) => {
                decline(r, Some(k), true);
                let f = &pre[k];
                let team = team_of(f.side);
                r.penalties.push((f.kind, team, f.player, (x - from).abs(), true));
                self.edge_hit(team, f.player, -1.0);
                self.return_fire(kr, r, true);
                let why = if f.side == 1 {
                    format!(
                        "Flag on the return team: {} on #{} during the punt, marked from where the kick ended: the ball at the {x:.0}.",
                        f.kind.name(),
                        f.player
                    )
                } else {
                    format!(
                        "Flag on the punt team: {} on #{}, {:.0} yards added on: the ball at the {x:.0}.",
                        f.kind.name(),
                        f.player,
                        x - from
                    )
                };
                PuntFlag::Ret(Some(ReturnFlag::Spot(x, why)))
            }
        }
    }

    /// The fire off a returned punt's hits when its flags were ruled on
    /// without `return_fouls` (item 21): the same tags and sparks, a man
    /// thrown out sitting.
    fn return_fire(&mut self, kr: &kicking::KickResult, r: &mut PlayRecord, accepted: bool) {
        if !kr.returned {
            return;
        }
        let (o, d) = (self.poss, 1 - self.poss);
        r.fire = kr.notes.fire.clone();
        self.hot_tags(r, o, d);
        self.fire_after(r, o, d, accepted);
    }

    // ------------------------------------------------------------ scrimmage

    fn scrimmage(&mut self) {
        self.review();
        // The plays since the last snap, read for mistakes that call for a
        // word on the sideline (dialogue D6).
        self.scan_mistakes();
        // And for the men who need the ball: how long each has waited. One
        // man comes to you at a stoppage, and one who needs the ball comes
        // before a word: it is rarer (`TAKEN_UP`), and a word is due after
        // most drives, so he would hardly ever get to you behind it.
        self.read_waits();
        self.ball_pick = self.pick_your_ball();
        self.pick_your_word();
        // Who sits and who plays (`pull`): men whose series on the bench is
        // over go back, and both staffs look at their men on a new drive.
        self.read_day();
        for k in 0..2 {
            self.bring_back(k);
            self.look_over(k, k == self.poss, false);
        }
        // The fourth-down play in place of an onside kick (X7) is this snap only.
        let must_go = std::mem::take(&mut self.must_go);
        // The free kick after a fair catch is this snap only too.
        self.free_now = std::mem::take(&mut self.free_kick);
        self.mark = (false, false, false, String::new());
        // Your offense's snap (game day topics 4-6): a timeout, a word to
        // the coordinator, the tempo, then the call; or the staff's.
        self.snap_input = None;
        if self.user_is(self.poss) {
            let mut again = false;
            loop {
                match self.ask(Ask::Snap, again) {
                    Some(Input::Timeout) => self.user_timeout(self.poss),
                    Some(Input::Plan(pc)) => self.apply_plan(self.poss, pc),
                    Some(Input::Word { id, pick }) => self.your_word(self.poss, id, pick, 1.0),
                    Some(Input::Said { id, pick, share }) => self.your_word(self.poss, id, pick, share),
                    Some(Input::BenchFlag) => self.bench_flag(self.poss),
                    Some(Input::Ball { id, how }) => self.your_ball(self.poss, id, how),
                    Some(Input::Lineup(c)) => self.your_change(self.poss, c, true),
                    Some(Input::Tempo(t)) => {
                        self.tempo = t;
                        let name = match t {
                            Tempo::Normal => "normal tempo",
                            Tempo::Hurry => "the no-huddle",
                            Tempo::Milk => "milking the clock",
                        };
                        self.log(self.poss, format!("Your offense goes to {name}."));
                    }
                    other => {
                        self.snap_input = other;
                        break;
                    }
                }
                again = true;
            }
        }
        let made = !matches!(self.snap_input, Some(Input::Call { .. }));
        self.settle_offers(self.poss, true, made, true);
        // Your own choice on this snap: it replaces the staff's automatic
        // ones (the kick at the end of a half, the kneel, the spike).
        let (yours_fourth, yours_call) = match &self.snap_input {
            Some(Input::Call { fourth, offense, .. }) => (*fourth, *offense),
            _ => (None, None),
        };
        let own = yours_fourth.is_some() || yours_call.is_some();
        let no_punt = self.ot && !self.ot_timed();
        if let Some(f) = yours_fourth.filter(|f| *f != FourthDown::Go && !(no_punt && *f == FourthDown::Punt)) {
            let yl = goal() - self.x;
            if f == FourthDown::Punt {
                self.punt();
            } else {
                self.field_goal(yl + self.kick_yards());
            }
            return;
        }
        // Time ran out on the fair catch: only the free kick can follow it.
        if own && self.free_now && self.clock <= 0.0 {
            self.log(self.poss, "No free kick after the fair catch: the half is over.".to_string());
            return;
        }
        let o = self.poss;
        let sit = self.situation();
        let staff = self.sides[o].team.staff;
        let yl = goal() - self.x;
        // The half's last snap (engine gaps item 15): a kick, a kneel, a
        // throw to the end zone or the laterals, by the score, the spot and
        // the time.
        let fg_dist = yl + self.kick_yards();
        let kicker_range = self.kicker_range(o);
        let last = if own { None } else { self.last_call(o, fg_dist, kicker_range) };
        if last == Some(Last::Kick) {
            if self.holds_kick() {
                let mut p = self.pending(Ask::Snap);
                p.staff_fourth = Some(FourthDown::FieldGoal);
                p.advice.push(
                    if self.free_now {
                        "Time is nearly out: your staff takes the free kick after the fair catch."
                    } else {
                        "Time is nearly out: your staff sends the field goal unit on."
                    }
                    .into(),
                );
                if self.clock > 0.0 {
                    self.offer_go(&mut p);
                }
                self.hold(p);
                return;
            }
            self.field_goal(fg_dist);
            return;
        }
        // Kneel to run out the clock, or to center the ball for the winning
        // kick.
        let center = !own && last.is_none() && self.centers_ball();
        if center || !own && !self.ot && (last == Some(Last::Kneel) || last.is_none() && self.should_kneel()) {
            let call = OffCall::new(
                Formation::plain(Personnel::P12, Backfield::UnderCenter, 1.0),
                PlayKind::Kneel,
                1.0,
                false,
            );
            if self.holds_kick() {
                let mut p = self.pending(Ask::Snap);
                p.staff_off = Some(call);
                p.advice.push(
                    if center {
                        "A field goal wins it from here: your staff kneels to center the ball and keep the clock moving."
                    } else {
                        "Victory formation: the clock can be run out from here."
                    }
                    .into(),
                );
                self.offer_go(&mut p);
                self.hold(p);
                return;
            }
            let r = self.run_scrimmage_call(call, None);
            self.stats.plays.push(r);
            return;
        }
        // A throw to the end zone (fades from close in, a Hail Mary from
        // farther), or the laterals off a short cross from too far out (the
        // men cross close together, so a trailer is near for the pitch).
        if let Some(l @ (Last::Hail | Last::Laterals | Last::Shot | Last::Heave)) = last {
            let concept = match l {
                Last::Hail | Last::Heave => "four verticals",
                Last::Shot => "fades",
                _ => "shallow cross",
            };
            let mut call = OffCall::new(
                Formation::plain(Personnel::P10, Backfield::Shotgun, 1.0),
                PlayKind::Pass(super::playbook::concept(concept)),
                1.0,
                true,
            );
            call.hail = l == Last::Hail;
            call.laterals = l == Last::Laterals;
            call.why = match l {
                Last::Hail => "a Hail Mary: time for one throw to the end zone",
                Last::Shot => "the last play: a throw to the end zone",
                Last::Heave => {
                    "the last down: a deep ball that takes the time left, since a kneel would hand them the ball"
                }
                _ => "the last play: catch and lateral",
            };
            if self.probe == Some(Ask::Snap) {
                let mut p = self.pending(Ask::Snap);
                p.staff_off = Some(call);
                p.advice.push(
                    match l {
                        Last::Hail => "One play left: your staff calls the Hail Mary.",
                        Last::Shot => "One play left: your staff throws for the end zone.",
                        Last::Heave => {
                            "A kneel here gives them the ball: your staff throws it deep to use the time left."
                        }
                        _ => "Too far for a Hail Mary: your staff calls the laterals.",
                    }
                    .into(),
                );
                self.offer_go(&mut p);
                self.hold(p);
                return;
            }
            // The defense knows a Hail Mary is coming: four rush and the
            // rest drop to the goal line (`scrimmage::hail_defense`).
            let mut dcall = call.hail.then(|| DefCall::new(DefPersonnel::Dime, Coverage::Cover4, Pressure::Four));
            // Your defense calls the half's last snap too: the staff's
            // call (that, or the plain one `run_scrimmage_call` takes) is
            // held for you as on any snap.
            if self.user_is(1 - o) {
                let dinput = self.ask_defense();
                let staff = dcall.unwrap_or(DefCall::new(DefPersonnel::Base, Coverage::Cover3, Pressure::Four));
                let qb = self.sides[o].depth.list(Position::QB).iter().copied().find(|&i| !self.sides[o].out[i]);
                let qb_watch = qb.map_or(0.0, |i| qb_spy(&self.sides[o].team.players[i]));
                match self.your_defense(&sit, &call, staff, dinput, qb_watch) {
                    Some(dc) => dcall = Some(dc),
                    None => return,
                }
            }
            let r = self.run_scrimmage_call(call, dcall);
            if self.paused {
                return;
            }
            self.stats.plays.push(r);
            return;
        }
        // Fourth down.
        if self.down == self.rules().downs() {
            let make = self.fg_make_estimate(o, fg_dist);
            let worth = self.fourth_worth(o);
            let mut choice = calling::fourth_down(&staff, &sit, self.rules().level, &worth, &mut self.rng);
            choice = self.garbage_fourth(choice, yl);
            // The field goal line your word set (the promises on usage):
            // inside it the staff kicks where it would have punted.
            let line = self.sides[o].team.prep.keep.fg_line;
            if line > 0 && choice == FourthDown::Punt && yl <= line as f64 {
                choice = FourthDown::FieldGoal;
            }
            if let Some(c) = self.chart_fourth(o, &worth, fg_dist <= kicker_range + 3.0) {
                choice = c;
            }
            let [go, punt, kick] = self.fourth_model(&worth, sit.fourth.ot);
            self.fourth_note = Some([go as f32, punt as f32, kick as f32, worth.conv as f32]);
            if choice != FourthDown::Go && self.holds_kick() {
                let mut p = self.pending(Ask::Snap);
                p.staff_fourth = Some(choice);
                // If you go for it instead: the plays your coordinator
                // would call here.
                self.offer_go(&mut p);
                self.hold(p);
                return;
            }
            if own {
                choice = FourthDown::Go;
            }
            // The book's limits (X7): no punting in arena football; none from
            // the other side of midfield in the UFL from 2026 outside each
            // half's last two minutes; only a touchdown counts in the AAF's
            // and the 2001 XFL's overtime; the play in place of an onside
            // kick is played.
            let code = self.rules().code;
            if choice == FourthDown::Punt
                && (!code.punting || code.no_punt_past_50 && yl < goal() / 2.0 && self.half_left() > 120.0)
            {
                choice =
                    if make > 0.35 && fg_dist <= kicker_range + 3.0 { FourthDown::FieldGoal } else { FourthDown::Go };
            }
            // Arena football goes for it on fourth and short unless the kick
            // through its narrow posts is close to sure.
            if !code.punting && choice == FourthDown::FieldGoal && self.togo <= 4.0 && make < 0.85 && !self.ot {
                choice = FourthDown::Go;
            }
            if must_go || self.ot && matches!(self.rules().overtime, Overtime::Aaf | Overtime::Xfl2001) {
                choice = FourthDown::Go;
            }
            // The hard count on fourth and short (EG5), when kicking from 5
            // yards back costs little: any punt, a field goal still close
            // to sure. Not when the clock is late, when the play clock it
            // takes matters.
            let cheap = match choice {
                FourthDown::Punt => true,
                FourthDown::FieldGoal => self.fg_make_estimate(o, fg_dist + 5.0) >= 0.85,
                FourthDown::Go => false,
            };
            if cheap && !self.kick_delay && self.togo <= GAMBIT_TOGO && !self.clock_late() && self.hard_count_gambit(o)
            {
                return;
            }
            match choice {
                FourthDown::Punt => {
                    // A fake punt in your plan (update 2, G18), when their
                    // return team shows the look.
                    let look = self.return_look(1 - o, true);
                    if self.fake_punt(o, look) {
                        let r = self.fake_punt_play(look);
                        if self.paused {
                            return;
                        }
                        self.stats.plays.push(r);
                        return;
                    }
                    self.kick_look = look;
                    // Room for the punter (EG5): from the other side's 30 to
                    // its 50 a coach may take five yards on a delay of game
                    // first, so the punt stays out of the end zone.
                    let yl = goal() - self.x;
                    let gm = self.sides[o].team.staff.game_management;
                    let norm = super::rules::coach_norm(self.rules().level);
                    let odds = BACK_UP_SLOPE * (yl - BACK_UP_MID)
                        + if self.s.rules.foul_book() == fouls::Fouls::Nfl { 0.0 } else { BACK_UP_COLLEGE };
                    let back = clamp(1.0 + 0.06 * (gm - norm), 0.4, 1.6) / (1.0 + odds.same_exp());
                    if (30.0..=50.0).contains(&yl) && !self.kick_delay && !self.clock_late() && self.rng.chance(back) {
                        let id = self.sides[o].team.players[self.sides[o].punter()].id;
                        let mut r = self.new_record(PlayType::NoPlay);
                        r.call = KICK_BACK_UP.into();
                        let r = self.no_play(r, Foul { kind: FoulKind::DelayOfGame, side: 0, player: id, at: self.x });
                        self.stats.plays.push(r);
                        self.kick_delay = true;
                    }
                    self.punt();
                    return;
                }
                FourthDown::FieldGoal => {
                    if self.fake_field_goal(o) {
                        let r = self.fake_fg_play();
                        if self.paused {
                            return;
                        }
                        self.stats.plays.push(r);
                        return;
                    }
                    self.field_goal(fg_dist);
                    return;
                }
                FourthDown::Go => {}
            }
        }
        // Spike to stop the clock.
        if !own
            && self.running
            && (sit.hurry() && self.half_left() < 30.0 || sit.for_kick && self.half_left() <= LAST_STOPPED)
            && self.sides[o].timeouts == 0
            && self.down < self.rules().downs()
            && self.half_left() > 3.0
        {
            let call =
                OffCall::new(Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0), PlayKind::Spike, 1.0, true);
            if self.probe == Some(Ask::Snap) {
                let mut p = self.pending(Ask::Snap);
                p.staff_off = Some(call);
                p.advice.push("No timeouts left: your staff spikes it to stop the clock.".into());
                self.offer_go(&mut p);
                self.hold(p);
                return;
            }
            let r = self.run_scrimmage_call(call, None);
            self.stats.plays.push(r);
            return;
        }
        let r = self.snap_play(false);
        if self.paused {
            return;
        }
        self.stats.plays.push(r);
    }

    /// The defense's plan keeping your promises on usage on this snap
    /// (`roster::Keep`): a four-man rush becomes a stunt with the man you
    /// promised to free up, or a blitz with the man you promised to send,
    /// and the snap carries who they are. Nothing for a plan without one.
    fn keep_defense(&mut self, dcall: &mut DefCall, def: &[(DSlot, usize)]) -> KeepSnap {
        let d = 1 - self.poss;
        if self.sides[d].team.prep.keep.is_empty() {
            return KeepSnap::default();
        }
        let keep = self.sides[d].team.prep.keep.clone();
        let players = &self.sides[d].team.players;
        let find = |ids: &[u32], ok: fn(DSlot) -> bool| {
            def.iter().find(|&&(sl, i)| ok(sl) && ids.contains(&players[i].id)).copied()
        };
        let free = find(&keep.free_up, |sl| matches!(sl, DSlot::LE | DSlot::RE | DSlot::DTL | DSlot::DTR));
        let send = find(&keep.send, |sl| sl.is_lb() || matches!(sl, DSlot::NCB | DSlot::DCB | DSlot::SS | DSlot::FS));
        let rush = find(&keep.rush, |sl| matches!(sl, DSlot::LE | DSlot::RE));
        let mut k = KeepSnap {
            free_up: free.map(|x| x.1),
            send: send.map(|x| x.1),
            rush: rush.map(|x| x.1),
            ..KeepSnap::default()
        };
        let four = matches!(dcall.pressure, Pressure::Four | Pressure::Simulated);
        if let Some((sl, _)) = free
            && four
            && dcall.stunt == Stunt::None
            && self.rng.chance(FREE_UP)
        {
            dcall.stunt = if matches!(sl, DSlot::LE | DSlot::RE) { Stunt::EndTackle } else { Stunt::TackleEnd };
        }
        if let Some((sl, _)) = send
            && dcall.pressure == Pressure::Four
            && dcall.stunt == Stunt::None
            && self.rng.chance(SEND)
        {
            dcall.pressure = if sl.is_lb() { Pressure::LbBlitz } else { Pressure::DbBlitz };
            *dcall = self.legal_defense(*dcall);
        }
        if dcall.stunt == Stunt::None {
            k.free_up = None;
        }
        k
    }

    /// The offense's plan keeping your promises on usage on this snap: the
    /// men on the field the shots go to, the man featured and the lineman
    /// helped.
    fn keep_offense(&self, k: &mut KeepSnap, off: &[(ORole, usize)]) {
        let o = self.poss;
        let keep = &self.sides[o].team.prep.keep;
        if keep.is_empty() {
            return;
        }
        let players = &self.sides[o].team.players;
        k.help = off.iter().find(|&&(rl, i)| rl.is_line() && keep.help.contains(&players[i].id)).map(|x| x.1);
        let mut rel = off.iter().filter(|&&(rl, i)| !rl.is_line() && keep.release.contains(&players[i].id));
        k.release = [rel.next().map(|x| x.1), rel.next().map(|x| x.1)];
    }

    /// Your word on where a man lines up this snap (the promises on usage,
    /// lane N2): the receiver promised jet sweeps takes the motion spot on
    /// one, the corner promised the boundary or the field side trades sides
    /// with the other outside corner by the hash, the post safety plays free
    /// in single-high and the robber strong in Cover 1 robber. Only men
    /// already on the field move, and only for a plan that holds one.
    fn keep_lineup(&self, call: &OffCall, dcall: &DefCall, off: &mut [(ORole, usize)], def: &mut [(DSlot, usize)]) {
        let o = self.poss;
        let ko = &self.sides[o].team.prep.keep;
        if !ko.gadget.is_empty()
            && call.kind == PlayKind::Run(RunConcept::JetSweep)
            && let Some(m) = call.formation.motion_man()
        {
            let ps = &self.sides[o].team.players;
            let me = off.iter().position(|&(r, i)| {
                ko.gadget.contains(&ps[i].id)
                    && matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3)
            });
            if let (Some(a), Some(b)) = (me, off.iter().position(|&(r, _)| r == m))
                && a != b
            {
                let t = off[a].0;
                off[a].0 = off[b].0;
                off[b].0 = t;
            }
        }
        let kd = &self.sides[1 - o].team.prep.keep;
        if kd.side.is_empty() && kd.post.is_empty() && kd.robber.is_empty() {
            return;
        }
        let ps = &self.sides[1 - o].team.players;
        // Put him at `want` when he is at `from` (the two trade spots).
        let put = |def: &mut [(DSlot, usize)], id: u32, want: DSlot, from: DSlot| {
            let me = def.iter().position(|&(sl, i)| sl == from && ps[i].id == id);
            if let (Some(a), Some(b)) = (me, def.iter().position(|&(sl, _)| sl == want)) {
                def[a].0 = want;
                def[b].0 = from;
            }
        };
        // The boundary is the short side: the left hash puts it on the
        // offense's left (the left corner's side).
        let hash = super::sheet::hash_of(self.ball_y);
        if hash > 0 {
            let boundary = if hash == 1 { DSlot::CBL } else { DSlot::CBR };
            let field = if hash == 1 { DSlot::CBR } else { DSlot::CBL };
            for &(id, side) in &kd.side {
                let (want, from) = if side == 1 { (boundary, field) } else { (field, boundary) };
                put(def, id, want, from);
            }
        }
        if dcall.coverage.high() == 1 {
            for &id in &kd.post {
                put(def, id, DSlot::FS, DSlot::SS);
            }
        }
        if dcall.coverage == Coverage::Cover1Robber {
            for &id in &kd.robber {
                put(def, id, DSlot::SS, DSlot::FS);
            }
        }
    }

    /// Your 4th-down chart on your own snaps (topic 2): from the true win
    /// chance of each choice. None leaves the staff's judgment.
    fn chart_fourth(&self, o: usize, worth: &calling::FourthWorth, in_range: bool) -> Option<FourthDown> {
        let prep = &self.ctl.as_ref().filter(|c| c.team == o)?.prep;
        let chart = prep.fourth;
        // Your own cells on the chart (update 2, G4), outside the last five
        // minutes, where the game's numbers take over.
        let late = self.ot || (self.quarter >= 4 && self.game_left() <= 300.0);
        let yl = goal() - self.x;
        if !late && let Some(c) = live::chart_cell(&prep.cells, self.togo, yl) {
            return Some(match c {
                FourthDown::FieldGoal if !in_range => {
                    if yl < 40.0 {
                        FourthDown::Go
                    } else {
                        FourthDown::Punt
                    }
                }
                c => c,
            });
        }
        let edge = match chart {
            live::FourthChart::Staff => return None,
            live::FourthChart::Numbers => 0.0,
            live::FourthChart::Aggressive => -0.02,
            live::FourthChart::Conservative => 0.04,
        };
        let ot = self.situation().fourth.ot;
        // Overtime, where the possession has to do something: the win
        // chances with what it needs, and no choice that can't win.
        if let Some(ot) = ot {
            let [go, punt, fg] = ot.win;
            let punts = ot.ball == calling::OvertimeBall::AnyScoreWins && !ot.untimed;
            let kick = [(FourthDown::FieldGoal, fg, ot.make > 0.0), (FourthDown::Punt, punt, punts)]
                .into_iter()
                .filter(|k| k.2 && k.1 > 0.0)
                .max_by(|a, b| a.1.same_cmp(&b.1));
            return Some(match kick {
                Some((c, w, _)) if go < w + edge => c,
                _ => FourthDown::Go,
            });
        }
        let kick = match worth.kick {
            Some(k) if k >= worth.punt => (FourthDown::FieldGoal, k),
            _ => (FourthDown::Punt, worth.punt),
        };
        Some(if worth.go() >= kick.1 + edge { FourthDown::Go } else { kick.0 })
    }

    /// Garbage time on 4th down, for a head coach who reads the game
    /// otherwise than the typical one: the real calls by score and clock
    /// (`tables::real_fourth_go`) hold what coaches do in a won or a lost
    /// game, so only his departure from the typical read moves the call
    /// (the same way as `calling::EASE_RUN`; the flat pull stood on top of
    /// a table that already held it). A leader who calls it off sooner
    /// punts in his own half; with the backups in a good sport passes up
    /// the kick for the play and a bad one takes the points; a side that
    /// gives up sooner lets the offense play for the touchdown.
    fn garbage_fourth(&mut self, choice: FourthDown, yl: f64) -> FourthDown {
        let read = self.sides[self.poss].coach.read;
        if read.concede && !read.typical_concede && choice == FourthDown::FieldGoal {
            return if self.mind.chance(garbage::CONCEDED_GO) { FourthDown::Go } else { choice };
        }
        if yl > 50.0 {
            let sooner = (read.ease - read.typical_ease).max(0.0);
            if choice == FourthDown::Go && sooner > 0.0 && self.mind.chance(0.7 * sooner) {
                return FourthDown::Punt;
            }
            return choice;
        }
        if read.ease > 0.0 && read.step >= 1 {
            let lean = 0.04 * (self.sides[self.poss].team.staff.sportsmanship - 10.0);
            let in_range = goal() - self.x + self.kick_yards() <= self.kicker_range(self.poss);
            return match choice {
                FourthDown::FieldGoal if lean > 0.0 && self.mind.chance(lean) => FourthDown::Go,
                FourthDown::Go if lean < 0.0 && in_range && self.mind.chance(-lean) => FourthDown::FieldGoal,
                c => c,
            };
        }
        choice
    }

    /// His staff's range for the kicker today: six yards inside where his
    /// leg carries the ball in this air and this wind, with the wind along
    /// his kick (engine gaps item 14; it read his Kick Power alone).
    fn kicker_range(&self, team: usize) -> f64 {
        let side = &self.sides[team];
        let p = &side.team.players[side.fg_kicker()];
        kicking::fg_reach(p, &self.cond, self.wind_along(team)) - RANGE_CARE
    }

    fn fg_make_estimate(&self, team: usize, dist: f64) -> f64 {
        self.make_from(team, dist, self.ball_y - mid())
    }

    /// The same from `across` yards off the middle (0 on a try, which the
    /// kicker takes from the middle).
    fn make_from(&self, team: usize, dist: f64, across: f64) -> f64 {
        let side = &self.sides[team];
        fg_make_in(&side.team.players[side.fg_kicker()], dist, across, &self.cond, self.wind_along(team))
    }

    fn should_kneel(&self) -> bool {
        let o = self.poss;
        let lead = self.diff(o);
        if self.quarter == 4 && lead > 0 {
            let downs = self.rules().downs().saturating_sub(self.down) + 1;
            return self.kneels_out(self.game_left(), downs, self.stops(), KNEEL_PLAY);
        }
        // The second quarter at any score, and the end of regulation tied
        // (engine gaps item 15): out of the kicker's range with too little
        // time to get there, clock running or not, and only when the kneels
        // run the half out.
        let in_range = goal() - self.x + self.kick_yards() <= self.kicker_range(o);
        (self.quarter == 2 || self.quarter == 4 && lead == 0)
            && !in_range
            && self.half_left() <= self.kneel_time()
            && self.kneels_half(self.stops())
    }

    /// The timeouts the other side has to stop the kneels with (a beaten
    /// team that has given up calls none).
    fn stops(&self) -> u8 {
        let d = &self.sides[1 - self.poss];
        if d.coach.read.concede { 0 } else { d.timeouts }
    }

    /// Whether a side that isn't ahead can kneel out the half from here
    /// against `tos` timeouts: the leader's sum (`kneels_out`), but its last
    /// down is a deep ball that takes the time left (`last_call`), so the
    /// kneels only have to bring the clock down to `LAST_SNAP`. On the last
    /// down itself a kneel must end the half. The call asked neither the
    /// downs nor the timeouts, so a tied side knelt four times and handed
    /// the ball over in one even game in 50, and one in 30 did before
    /// halftime. Real NFL 2021-25 (nflverse, 1,424 games,
    /// `kneel_half.py`): none of 519 kneels late in a half handed the ball
    /// over; on first down in its own half before halftime a side kneels
    /// 68% of the time with 10 s or less left, and 5% with more where the
    /// other side's timeouts would get the ball back.
    fn kneels_half(&self, tos: u8) -> bool {
        let left = self.half_left();
        let downs = self.rules().downs();
        if self.down >= downs {
            return self.kneels_out(left, 1, tos, KNEEL_PLAY);
        }
        self.kneels_out(left, downs - self.down + 1, tos, LAST_SNAP)
    }

    /// Whether a side can kneel out the half from a snap with `left`
    /// seconds to play, `downs` downs and `tos` timeouts against it, its
    /// last down taking `last` seconds, the clock's own way (engine gaps
    /// item 27): each kneel takes its second (`KNEEL_PLAY`), then the clock
    /// runs to the next snap (`RUN_DOWN`) unless the other side stops it
    /// with a timeout or the two-minute warning does, and the game is out when the clock reaches zero. The last
    /// down's kneel runs it out only if no time is left after it: past
    /// that the ball goes over on downs. The sum counted every down's
    /// running clock, the last down's included, and never the warning, so
    /// a leader knelt from 2:36 into the warning and on fourth down with
    /// half a minute left, and real teams almost never kneel before the
    /// warning (1 of 513 first kneels, nflverse 2022-24) or on fourth down
    /// (8 kneels in 854 games). Kneels that would back him into his own
    /// end zone aren't taken.
    fn kneels_out(&self, left: f64, downs: u8, mut tos: u8, last: f64) -> bool {
        let warn_at = self.warning_at();
        let mut warning = self.rules().two_minute_warning && warn_at > 0.0 && !self.two_min_warned;
        let gap = if self.rules().code.american() { RUN_DOWN } else { RUN_DOWN.min(self.rules().play_clock - 1.0) };
        let mut t = left;
        for k in 1..=downs {
            t -= if k == downs { last } else { KNEEL_PLAY };
            if t <= 0.0 {
                return self.x > k as f64 * KNEEL_LOSS;
            }
            if k == downs {
                return false;
            }
            if warning && t > warn_at && t - gap <= warn_at {
                // The warning stops the clock this time.
                t = warn_at;
                warning = false;
                if self.rules().code.timeouts_per_game {
                    tos = tos.min(1);
                }
            } else if tos > 0 {
                tos -= 1;
            } else {
                t -= gap;
            }
            if t <= 0.0 {
                return self.x > k as f64 * KNEEL_LOSS;
            }
        }
        false
    }

    /// The half's last snap (engine gaps item 15), or None when this isn't
    /// it or the call is the usual one (a side ahead at the end of the
    /// game). It is the last when no snap can follow it: 6 seconds or less
    /// (`LAST_SNAP`), or in range with the clock stopped, no timeouts and
    /// 15 seconds or less (`LAST_STOPPED`), where a play that ends in
    /// bounds would end the half. In the second quarter a side in range
    /// kicks, and from a little past it (`LONG_TRY`) kicks when three
    /// points at the make are worth more than seven at the Hail Mary's
    /// (`HAIL_TD`); at the end of the game a side tied or down three or
    /// less kicks in range, and past it when the make beats the throw. A
    /// side the clock says should kneel kneels (`kneel_time`). From inside
    /// `HAIL_FROM` a side throws fades to the end zone, from there to its
    /// passer's reach a Hail Mary; from farther the second quarter and a
    /// tie kneel, or on the last down, where a kneel would hand the ball
    /// over, throw it deep, and a side behind calls the laterals. A side
    /// that may take the free kick after a fair catch takes it with the
    /// same 15 seconds left even with a timeout: a snap first would give it
    /// a rushed kick from seven yards farther back (proposed, not
    /// confirmed).
    fn last_call(&self, o: usize, fg_dist: f64, range: f64) -> Option<Last> {
        if self.ot || !(self.quarter == 2 || self.quarter == 4) {
            return None;
        }
        let left = self.half_left();
        let in_range = fg_dist <= range;
        let stopped = !self.running && (self.sides[o].timeouts == 0 || self.free_now);
        if !(left <= LAST_SNAP || in_range && stopped && left <= LAST_STOPPED) {
            return None;
        }
        let lead = self.diff(o);
        if self.quarter == 4 && lead > 0 {
            return None;
        }
        let close = self.quarter == 4 && (-3..=0).contains(&lead);
        let make = if fg_dist <= range + LONG_TRY { self.fg_make_estimate(o, fg_dist) } else { 0.0 };
        let kick = in_range && (self.quarter == 2 || close)
            || self.quarter == 2 && 3.0 * make >= 7.0 * HAIL_TD
            || close && make >= HAIL_TD;
        // With the clock running and no timeout the kicking unit can't get
        // on in time: the offense at the line (`CLOCK_PLAY`) spikes it first
        // when a snap can still follow (the spike in `scrimmage`), then the
        // unit kicks with the clock stopped (real NFL spikes are 5.2% of
        // the second quarter's snaps with 5 s or less and 3.3% of the
        // fourth's, nflverse 2021-2025).
        if kick && self.running && self.sides[o].timeouts == 0 && left > 3.0 && self.down < self.rules().downs() {
            return None;
        }
        if kick {
            return Some(Last::Kick);
        }
        let kneels = (self.quarter == 2 || lead == 0) && self.kneels_half(self.stops());
        if kneels && !in_range && left <= self.kneel_time() {
            return Some(Last::Kneel);
        }
        let out = goal() - self.x;
        if out < HAIL_FROM {
            return Some(Last::Shot);
        }
        // A side throws the Hail Mary when it can get to the end zone;
        // behind at the end of the game, from a little farther
        // (`HAIL_SHORT`), and the laterals past that. Past it the second
        // quarter and a tied side kneel.
        let reach = self.hail_reach(o) + if self.quarter >= 4 && lead < 0 { HAIL_SHORT } else { 0.0 };
        if out <= reach {
            return Some(Last::Hail);
        }
        if self.quarter == 4 && lead < 0 {
            return Some(Last::Laterals);
        }
        // A kneel that would hand the ball over (the last down with more
        // than its second left) or a safety isn't taken: on the last down
        // the ball goes deep and the time goes with it (real NFL 2021-25,
        // fourth down in the side's own half with 6 s or less, before
        // halftime or tied: 30 dropbacks and a kneel at 0:01, no punt), before it the usual call.
        if kneels {
            Some(Last::Kneel)
        } else if self.down >= self.rules().downs() {
            Some(Last::Heave)
        } else {
            None
        }
    }

    /// How far out a side throws its Hail Mary from (engine gaps item 15):
    /// where its passer's longest throw, from seven yards back, still gets
    /// to the goal line (`scrimmage::longest_throw`; proposed, not
    /// confirmed; real NFL Hail Marys from 60-70 yards out were 6 in five
    /// seasons, from 40-60 yards 52, nflverse 2021-2025).
    fn hail_reach(&self, o: usize) -> f64 {
        let side = &self.sides[o];
        let qb = side.first_up(side.depth.list(Position::QB)).unwrap_or(0);
        let level = self.rules().level;
        super::scrimmage::longest_throw(level, side.team.players[qb].a(Attr::ArmStrength)) - 7.0
    }
    fn field_goal(&mut self, dist: f64) {
        if self.free_now {
            self.fair_catch_kick(dist);
            return;
        }
        let o = self.poss;
        // The fouls at the snap (EG5, item 21): before it a dead ball, and
        // the down is played again from the new spot; a man offside as the
        // ball is snapped is a foul of the kick itself, ruled on with the
        // rush's once it is over.
        let (k, _, _, wall, rush) = self.fg_units(o);
        let mut at_snap = None;
        match self.kick_snap_foul(KickSnap::FieldGoal, &wall, &rush, k) {
            Some(SnapFlag::Dead(f)) => {
                let mut r = self.new_record(PlayType::NoPlay);
                r.call = KICK_FG.into();
                let r = self.no_play(r, f);
                self.stats.plays.push(r);
                return;
            }
            Some(SnapFlag::Live(f)) => at_snap = Some(f),
            None => {}
        }
        self.kick_delay = false;
        let mut r = self.new_record(PlayType::FieldGoal);
        let pressure = self.kick_pressure(o);
        let (fg, live) = self.kick(o, dist, pressure, &mut r);
        // The flags on the kick (item 21): the other side's offside at the
        // snap and the rush's into the kicker, holder or snapper, the
        // kicking team's pick against what the kick did.
        let flags: Vec<Foul> = at_snap.into_iter().chain(fg.fouls.iter().cloned()).collect();
        let code = self.rules().code;
        if let Some(mut b) = live {
            let los = self.x;
            if !flags.is_empty() {
                let half_over = self.ends_period(1.4 + b.duration) == Some(true);
                let worth = if half_over { 0.0 } else { self.blocked_worth(los, &b) };
                if let Some(take) = self.kick_flags(&flags, worth, half_over, &mut r) {
                    self.blocked_notes(o, &mut b, &mut r);
                    let dur = r.duration;
                    self.kick_replay(r, KICK_FG_FLAG, take, dur);
                    return;
                }
            }
            self.blocked_kick(o, los, b, r);
            return;
        }
        if !flags.is_empty() {
            // What the kick is worth to the kicking team: its points (a
            // score's worth, as a scrimmage down reads one), nothing for a
            // miss as a half runs out, else the other side's ball where a
            // miss leaves it.
            let half_over = self.ends_period(r.duration) == Some(true);
            let worth = if fg.made {
                code.long_field_goal.filter(|&(min, _)| dist >= min).map_or(3, |x| x.1) as f64
            } else if half_over {
                0.0
            } else {
                let kick_x = self.x - 7.0;
                let landed = (fg.carry < dist).then_some(kick_x + fg.carry);
                let spot = fouls::missed_fg_spot(&self.s.rules, self.x, kick_x, landed, goal());
                -ep_at(self.below_nfl(), 1, 10.0f64.min(goal() - spot), goal() - spot.clamp(1.0, goal() - 1.0))
            };
            if let Some(take) = self.kick_flags(&flags, worth, half_over, &mut r) {
                let dur = r.duration;
                self.kick_replay(r, KICK_FG_FLAG, take, dur);
                return;
            }
        }
        let good = fg.made;
        self.tick_play(r.duration);
        self.kick_signal();
        self.running = false;
        if good {
            // Four points from long range (NFL Europe from 50 yards, the UFL
            // from 60 in 2026).
            let pts = code.long_field_goal.filter(|&(min, _)| dist >= min).map_or(3, |x| x.1);
            self.add_points(o, pts);
            if pts != 3 {
                r.why = format!("{} A {pts}-point field goal from {dist:.0} yards.", r.why);
            }
            r.epa = pts as f64 - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.end_drive_score();
        } else if code.rouge != Rouge::None && !r.blocked {
            // A missed field goal in the CFL is a live kick: run out of the
            // end zone, or a single.
            r.turnover = true;
            let spot = if self.rng.chance(0.45) {
                let out = self.rng.range(3.0, 22.0);
                r.why = format!("{} Run out of the end zone to the {out:.0}.", r.why);
                out
            } else if self.rouge(o, &mut r) {
                r.why = format!("{} A single.", r.why);
                self.x
            } else {
                r.why = format!("{} Through the end zone: no single.", r.why);
                self.x
            };
            r.epa = -ep_at(self.below_nfl(), 1, 10.0, goal() - spot) - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.change_possession(spot, false);
        } else if code.field.nets && !r.blocked && self.rng.chance(0.5) {
            // Arena football: a miss off the rebound nets stays live and is
            // returned, usually not far.
            r.turnover = true;
            let spot = self.rng.range(3.0, 20.0);
            r.why = format!("{} Off the net and returned to the {spot:.0}.", r.why);
            r.epa = -ep_at(self.below_nfl(), 1, 10.0, goal() - spot) - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.change_possession(spot, false);
        } else {
            // A miss nobody fields: the other team's ball where its level's
            // rule puts it (EG5, item 25): the NFL's spot of the kick or
            // the 20, college's line of scrimmage or the 20, and in high
            // school a scrimmage kick, a touchback at the 20 from the end
            // zone or the ball where a short one came down. A blocked kick
            // still goes over at the spot of the kick (a live ball in EG3).
            let kick_x = self.x - 7.0;
            let spot = if r.blocked {
                (goal() - kick_x).max(20.0f64.min(goal() / 5.0))
            } else {
                let landed = (fg.carry < dist).then_some(kick_x + fg.carry);
                fouls::missed_fg_spot(&self.s.rules, self.x, kick_x, landed, goal())
            };
            r.turnover = true;
            r.epa = -ep_at(self.below_nfl(), 1, 10.0, goal() - spot) - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.change_possession(spot, false);
        }
    }

    /// A field goal's moment, 0 to 1: the game on the line, the playoffs,
    /// and the timeout that ices him.
    fn kick_pressure(&mut self, o: usize) -> f64 {
        let late = self.quarter >= 4 && self.game_left() < 150.0;
        let d = self.diff(o);
        let decides = late && (-3..=0).contains(&d) || self.ot;
        let mut pressure: f64 = if decides {
            0.8
        } else if late && d.abs() <= 8 {
            0.4
        } else {
            0.1
        };
        if self.s.playoff {
            pressure += 0.15;
        }
        // Icing: the defense calls time before a big kick.
        if decides && self.sides[1 - o].timeouts > 0 && self.rng.chance(0.5) {
            self.sides[1 - o].timeouts -= 1;
            pressure += 0.1;
            let left = self.sides[1 - o].timeouts;
            self.log(1 - o, format!("Timeout to ice the kicker ({left} left)."));
        }
        pressure.min(1.0)
    }

    /// The fair catch kick: a free kick at the posts from the spot of the
    /// catch, `dist` yards, the other side ten yards off the ball. Three
    /// points like any field goal; a miss is the other side's ball where its
    /// book puts a missed one, from the spot of the kick.
    fn fair_catch_kick(&mut self, dist: f64) {
        let o = self.poss;
        let mut r = self.new_record(PlayType::FieldGoal);
        r.call = FAIR_CATCH_KICK.into();
        let pressure = self.kick_pressure(o);
        let (k, _, h, wall, rush) = self.fg_units(o);
        let along = self.wind_along(o);
        let ps = &self.sides[o].team.players;
        let fg = kicking::fair_catch_kick(
            &ps[k],
            &ps[h],
            dist,
            self.ball_y - mid(),
            pressure,
            kicking::season_form(ps[k].id, self.s.year),
            &self.cond,
            along,
            self.rules().level,
            &mut self.rng,
        );
        r.kicker = Some(ps[k].id);
        r.on_field = [
            wall.iter().map(|&i| ps[i].id).chain([ps[h].id, ps[k].id]).collect(),
            rush.iter().map(|&i| self.sides[1 - o].team.players[i].id).collect(),
        ];
        r.kick_distance = dist;
        r.kick_good = fg.made;
        r.kick_pressure = pressure;
        r.why = fg.why;
        r.duration = kicking::place_time(dist);
        self.tick_play(r.duration);
        self.kick_signal();
        self.running = false;
        if fg.made {
            self.add_points(o, 3);
            r.epa = 3.0 - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.end_drive_score();
            return;
        }
        let landed = (fg.carry < dist).then_some(self.x + fg.carry);
        let spot = fouls::missed_fg_spot(&self.s.rules, self.x, self.x, landed, goal());
        r.turnover = true;
        r.epa = -ep_at(self.below_nfl(), 1, 10.0, goal() - spot) - r.ep_before;
        self.stats.book(&r);
        self.stats.plays.push(r);
        self.change_possession(spot, false);
    }

    fn end_drive_score(&mut self) {
        let o = self.poss;
        if self.ot {
            self.possession_over(Some(o));
            if self.over || !self.ot_kickoffs() {
                return;
            }
        }
        let from = self.rules().kickoff_from;
        self.next = Next::Kickoff { team: o, from, onside: false };
    }

    /// The rules of 2006 (`Rules::quick_change`): the clock runs from the
    /// ready signal before the first snap after the ball changed hands.
    /// Whether it took the period with it.
    fn quick_change(&mut self) -> bool {
        let drives = self.stats.team[0].drives + self.stats.team[1].drives;
        if !self.rules().quick_change || self.ot || self.trying || drives == self.drives_seen {
            return false;
        }
        self.drives_seen = drives;
        self.tick(CHANGE_READY);
        self.clock <= 0.0
    }

    fn change_possession(&mut self, x_new: f64, turnover: bool) {
        let old = self.poss;
        self.poss = 1 - old;
        self.x = x_new.clamp(1.0, goal() - 1.0);
        self.down = 1;
        self.togo = 10.0f64.min(goal() - self.x);
        self.running = false;
        self.after_turnover = turnover;
        self.next = Next::Scrimmage;
        if self.ot {
            self.drive_start_poss = old;
            self.possession_over(None);
            if self.over || !self.ot_kickoffs() {
                return;
            }
        }
        self.drive_start_poss = self.poss;
        self.stats.team[self.poss].drives += 1;
        self.stats.team[self.poss].start_sum += self.x;
    }

    /// The fake punt itself (G18, R25): the punt team stays in its punt
    /// formation against the punt return team on the field, and the snap
    /// goes straight to the up-back, who runs behind the pulling guard
    /// (`scrimmage::return_jobs`). The men on the two units take the jobs
    /// they fit: the punt team's two fastest are the gunners, its four
    /// heaviest the guards and tackles, its best runner of the rest the
    /// up-back; on the return team the returner waits deep, its two fastest
    /// jam the gunners, its four heaviest line up on the guards and
    /// tackles, the next two over the wings and the last two hold five
    /// yards off the ball (proposed, not confirmed).
    fn fake_punt_play(&mut self, look: bool) -> PlayRecord {
        let o = self.poss;
        let d = 1 - o;
        // Thrown or run (engine gaps item 21): of the NFL's fake punts in
        // 2021-25, 30% on fourth and four or less were passes and 55%
        // beyond, both converting 58%; the punter threw five in six of the
        // passes (numbers under 20), so a pass is his, the up-back staying
        // in to protect.
        let pass = crate::world::season::key_uniform(self.s.seed ^ 0xFA4E_9008, self.n as u64)
            < if self.togo <= 4.0 { 0.3 } else { 0.55 };
        let (kick_on, ret_on, sn) = self.punt_units();
        let (ps, qs) = (&self.sides[o].team.players, &self.sides[d].team.players);
        let take = |pool: &mut Vec<usize>, n: usize, key: &dyn Fn(usize) -> f64| -> Vec<usize> {
            pool.sort_by(|&a, &b| key(b).same_cmp(&key(a)));
            pool.drain(..n.min(pool.len())).collect()
        };
        let punter = kick_on[0];
        let mut pool: Vec<usize> = kick_on.iter().copied().filter(|&i| i != punter && i != sn).collect();
        let gun = take(&mut pool, 2, &|i| ps[i].a(Attr::Speed));
        let line = take(&mut pool, 4, &|i| ps[i].weight);
        let runner = |i: usize| {
            let p = &ps[i];
            0.4 * p.a(Attr::BallCarrierVision) + 0.3 * p.a(Attr::BallSecurity) + 0.3 * p.a(Attr::Speed)
        };
        let up = take(&mut pool, 1, &runner);
        let (snap_to, back) = if pass { (ORole::QB, ORole::RB) } else { (ORole::RB, ORole::QB) };
        let mut off: Vec<(ORole, usize)> = vec![(ORole::C, sn), (snap_to, punter)];
        off.extend(line.iter().zip([ORole::LG, ORole::RG, ORole::LT, ORole::RT]).map(|(&i, r)| (r, i)));
        off.extend(gun.iter().zip([ORole::X, ORole::Z]).map(|(&i, r)| (r, i)));
        off.extend(up.iter().map(|&i| (back, i)));
        off.extend(pool.iter().zip([ORole::TE, ORole::TE2, ORole::Slot]).map(|(&i, r)| (r, i)));
        let returner = ret_on[0];
        let mut pool: Vec<usize> = ret_on.iter().copied().skip(1).collect();
        let jam = take(&mut pool, 2, &|i| qs[i].a(Attr::Speed));
        let big = take(&mut pool, 4, &|i| qs[i].weight);
        let wings = take(&mut pool, 2, &|i| qs[i].weight);
        let mut def: Vec<(DSlot, usize)> = vec![(DSlot::FS, returner)];
        def.extend(jam.iter().zip([DSlot::CBL, DSlot::CBR]).map(|(&i, s)| (s, i)));
        def.extend(big.iter().zip([DSlot::DTL, DSlot::DTR, DSlot::LE, DSlot::RE]).map(|(&i, s)| (s, i)));
        def.extend(wings.iter().zip([DSlot::Sam, DSlot::Will]).map(|(&i, s)| (s, i)));
        def.extend(pool.iter().zip([DSlot::Mike, DSlot::SS, DSlot::NCB]).map(|(&i, s)| (s, i)));
        self.fake = Some((off, def, look));
        let kind = if pass {
            PlayKind::Pass(super::playbook::concept("slant-flat"))
        } else {
            PlayKind::Run(RunConcept::QbPower)
        };
        let call = OffCall::new(
            Formation::plain(Personnel::P12, Backfield::Shotgun, 1.0),
            kind,
            if self.rng.chance(0.5) { 1.0 } else { -1.0 },
            false,
        );
        let dcall = DefCall::new(DefPersonnel::Base, Coverage::Cover1, Pressure::Four);
        let mut r = self.run_scrimmage_call(call, Some(dcall));
        r.call =
            if pass { "punt formation, the punter throws" } else { "punt formation, the snap straight to the up-back" }
                .into();
        r.personnel = "punt".into();
        r.call_why = if look { "a fake punt: the look was there" } else { "a fake punt, called" };
        r.look = look;
        r
    }

    /// A fake field goal (engine gaps item 21): the field goal unit stays
    /// on against the block unit, the snap goes to the holder, who keeps
    /// it behind the wall or throws to a tight end leaking out (half and
    /// half, proposed, not confirmed). The unit is the kick's: the holder,
    /// the kicker beside him, the long snapper with two guards and two
    /// tackles, three tight ends and a back as the wings; against three
    /// tackles, two ends and two linebackers on the line with two corners
    /// and two safeties outside, who read it late (`Snap::fake_kick`).
    fn fake_fg_play(&mut self) -> PlayRecord {
        let o = self.poss;
        let d = 1 - o;
        let pass = crate::world::season::key_uniform(self.s.seed ^ 0xFA4E_900A, self.n as u64) < 0.5;
        let side = &self.sides[o];
        let k = side.fg_kicker();
        let sn = side.snapper();
        let h = side.holder(k, sn);
        let mut used = vec![k, sn, h];
        let mut off: Vec<(ORole, usize)> = vec![(ORole::QB, h), (ORole::RB, k), (ORole::C, sn)];
        // The guards and tackles at the spots your order names them, as on
        // any snap (`pick_line`, playtest bug 12): the long snapper plays
        // center, so a man you named at center sits and a named guard keeps
        // his side. By the depth chart alone the second interior man went to
        // right guard, a center named by hand among them.
        let lefty = side.team.players[h].left_handed;
        for (pos, rs) in [(Position::IOL, [ORole::LG, ORole::RG]), (Position::OT, [ORole::LT, ORole::RT])] {
            for (r, i) in rs.into_iter().zip(side.pick_line(pos, &rs, &mut used, None, lefty)) {
                if let Some(i) = i {
                    off.push((r, i));
                }
            }
        }
        let wall: Vec<usize> =
            side.pick(Position::TE, 3, &mut used).into_iter().chain(side.pick(Position::RB, 1, &mut used)).collect();
        off.extend(wall.iter().zip([ORole::TE, ORole::TE2, ORole::TE3, ORole::FB]).map(|(&i, r)| (r, i)));
        let opp = &self.sides[d];
        let mut used2 = Vec::new();
        let slots = [
            DSlot::DTL,
            DSlot::NT,
            DSlot::DTR,
            DSlot::LE,
            DSlot::RE,
            DSlot::Mike,
            DSlot::Will,
            DSlot::CBL,
            DSlot::CBR,
            DSlot::FS,
            DSlot::SS,
        ];
        let block: Vec<usize> = opp
            .pick(Position::DT, 3, &mut used2)
            .into_iter()
            .chain(opp.pick(Position::EDGE, 2, &mut used2))
            .chain(opp.pick(Position::LB, 2, &mut used2))
            .chain(opp.pick(Position::CB, 2, &mut used2))
            .chain(opp.pick(Position::S, 2, &mut used2))
            .collect();
        let def: Vec<(DSlot, usize)> = block.iter().zip(slots).map(|(&i, s)| (s, i)).collect();
        self.fake = Some((off, def, false));
        self.fake_kick = true;
        let kind =
            if pass { PlayKind::Pass(super::playbook::concept("stick")) } else { PlayKind::Run(RunConcept::QbPower) };
        let call = OffCall::new(
            Formation::plain(Personnel::P13, Backfield::Shotgun, 1.0),
            kind,
            if self.rng.chance(0.5) { 1.0 } else { -1.0 },
            false,
        );
        let dcall = DefCall::new(DefPersonnel::GoalLine, Coverage::Cover1, Pressure::Four);
        let mut r = self.run_scrimmage_call(call, Some(dcall));
        r.call =
            if pass { "field goal formation, the holder throws" } else { "field goal formation, the holder keeps it" }
                .into();
        r.personnel = "field goal".into();
        r.call_why = "a fake field goal, called";
        r
    }

    /// The punt team (the punter first, the long snapper in the middle)
    /// and the punt return team (the returner first) on this punt, and the
    /// long snapper.
    fn punt_units(&self) -> (Vec<usize>, Vec<usize>, usize) {
        let o = self.poss;
        let d = 1 - o;
        let side = &self.sides[o];
        let p = side.punter();
        let sn = side.snapper();
        let mut kick_on = vec![p];
        let mut used = vec![p, sn];
        kick_on.extend(side.gunners(&mut used));
        // The shield and the coverage behind the gunners, as real punt
        // teams are made up (realism audit item 3, who makes the tackle):
        // three linebackers and a tight end, a safety as the personal
        // protector, a back, and one more of a tight end, an edge or a
        // safety, whoever covers best (`KICK_COVER`). Real NFL 2023-24 punt
        // teams: 3.3 linebackers, 1.3 tight ends, 1.5 safeties, 0.9 backs,
        // 0.3 ends and no offensive linemen; the unit used to carry two
        // guards and no safety behind the gunners.
        kick_on.extend(side.cover_pick(Position::LB, 3, &mut used));
        kick_on.extend(side.cover_pick(Position::TE, 1, &mut used));
        kick_on.extend(side.cover_pick(Position::S, 1, &mut used));
        kick_on.extend(side.cover_pick(Position::RB, 1, &mut used));
        kick_on.extend(side.cover_best(&[Position::TE, Position::EDGE, Position::S], 1, &mut used));
        // Your punt team (section 6b): your men around the punter.
        let mut kick_on: Vec<usize> = side.with_package(7, &[p], kick_on).into_iter().filter(|&i| i != sn).collect();
        kick_on.truncate(10);
        // The long snapper is the unit's center and covers down the middle lane.
        kick_on.insert(5.min(kick_on.len()), sn);
        let opp = &self.sides[d];
        let pr = opp.punt_returner();
        let mut ret_on = vec![pr];
        let mut used2 = vec![pr];
        ret_on.extend(opp.cover_pick(Position::CB, 2, &mut used2));
        ret_on.extend(opp.cover_pick(Position::LB, 3, &mut used2));
        ret_on.extend(opp.cover_pick(Position::S, 1, &mut used2));
        ret_on.extend(opp.cover_pick(Position::DT, 2, &mut used2));
        ret_on.extend(opp.cover_pick(Position::EDGE, 2, &mut used2));
        // Twelve a side in the CFL: a safety more on each unit.
        if self.rules().code.players > 11 {
            kick_on.extend(side.cover_pick(Position::S, 1, &mut used));
            ret_on.extend(opp.cover_pick(Position::S, 1, &mut used2));
        }
        // Your punt return team, your returner first.
        let ret_on = match opp.package(6).first() {
            Some(&r) => opp.with_package(6, &[r], ret_on),
            None => ret_on,
        };
        (kick_on, ret_on, sn)
    }

    /// The flags on a kick's return (bug 403, engine gaps lane EG3): the
    /// return runs on the same blocks and tackles as a scrimmage play, so it
    /// draws the same fouls (`kicking::run_return`), and every level's book
    /// marks them off the same way, as fouls after the change of
    /// possession. One a team. The receiving team's (a hold or a block in
    /// the back on the return) from the spot of the foul, or from where the
    /// return ended if that is short of it, half the distance to its goal
    /// at most, and a safety from its own end zone; it keeps the ball, and
    /// a score on the return comes off. The kicking team's (a face mask or
    /// a late hit on the tackle) from where the return ended, and a score
    /// stands. Both: they offset, and the receiving team keeps the ball at
    /// the spot of its foul or where the return ended. A man thrown out
    /// sits whether the flag is taken or not, the league office reads the
    /// personal fouls for its fines, and a big hit sparks his side as on
    /// any snap (`fire_after`). `kick` and `ret` are the teams; the spot is
    /// in the receiving team's frame.
    fn return_fouls(
        &mut self,
        kr: &kicking::KickResult,
        r: &mut PlayRecord,
        kick: usize,
        ret: usize,
    ) -> Option<ReturnFlag> {
        let mut fouls = kr.notes.fouls.clone();
        fouls.dedup_by_key(|f| f.side);
        let theirs = fouls.iter().find(|f| f.side == 0).cloned();
        let ours = fouls.iter().find(|f| f.side == 1).cloned();
        let end = if kr.return_td { goal() } else { kr.spot };
        let mut out = None;
        if kr.recovered_by_kicking {
            // The kicking team came up with the ball: it declines them.
            for f in &fouls {
                r.penalties.push((f.kind, if f.side == 0 { ret } else { kick }, f.player, 0.0, false));
            }
        } else if let (Some(a), Some(b)) = (&theirs, &ours) {
            let x = a.at.min(end).max(1.0);
            r.penalties.push((a.kind, ret, a.player, 0.0, true));
            r.penalties.push((b.kind, kick, b.player, 0.0, true));
            out = Some(ReturnFlag::Spot(x, format!("Offsetting fouls on the return: the ball at the {:.0}.", x)));
        } else if let Some(f) = theirs {
            // The receiving team blocks like an offense, the coverage
            // tackles like a defense (the level's book, `fouls::penalty`).
            let yds = fouls::penalty(self.s.rules.foul_book(), self.s.rules.year, f.kind, 0, false).yards;
            let spot = f.at.min(end);
            if spot <= 0.0 {
                r.penalties.push((f.kind, ret, f.player, 0.0, true));
                out = Some(ReturnFlag::Safety(format!(
                    "Flag on the return: {} in the end zone, a safety.",
                    f.kind.name()
                )));
            } else {
                let x = spot - yds.min(spot / 2.0);
                r.penalties.push((f.kind, ret, f.player, spot - x, true));
                out = Some(ReturnFlag::Spot(
                    x,
                    format!(
                        "Flag on the return: {} on the receiving team, the ball back to the {:.0}.",
                        f.kind.name(),
                        x
                    ),
                ));
            }
            self.edge_hit(ret, f.player, -1.0);
        } else if let Some(f) = ours {
            let yds = fouls::penalty(self.s.rules.foul_book(), self.s.rules.year, f.kind, 1, false).yards;
            if kr.return_td {
                r.penalties.push((f.kind, kick, f.player, 0.0, false));
            } else {
                let x = (end + yds.min((goal() - end) / 2.0)).min(goal() - 1.0);
                r.penalties.push((f.kind, kick, f.player, x - end, true));
                out = Some(ReturnFlag::Spot(
                    x,
                    format!("Flag on the coverage: {}, 15 yards added on to the {:.0}.", f.kind.name(), x),
                ));
                self.edge_hit(kick, f.player, -1.0);
            }
        }
        let accepted = r.penalties.iter().any(|p| p.4);
        r.fire = kr.notes.fire.clone();
        self.hot_tags(r, kick, ret);
        self.fire_after(r, kick, ret, accepted);
        out
    }

    /// A safety against the receiving team on a kick (a hold in its own end
    /// zone on the return): two points for the kicking team, and the
    /// receiving team kicks off from its own 20.
    fn kick_safety(&mut self, r: PlayRecord, kick: usize, ret: usize) {
        let mut r = r;
        r.safety = true;
        self.add_points(kick, 2);
        self.stats.book(&r);
        self.stats.plays.push(r);
        self.running = false;
        if self.ot {
            // Where series start from a spot, the series is still the
            // side's that had it.
            if self.ot_timed() {
                self.drive_start_poss = ret;
            }
            self.possession_over(Some(kick));
            if self.over || !self.ot_kickoffs() {
                return;
            }
        }
        self.next = Next::Kickoff { team: ret, from: 20.0, onside: false };
    }

    fn punt(&mut self) {
        let o = self.poss;
        let d = 1 - o;
        let (kick_on, ret_on, sn) = self.punt_units();
        let p = kick_on[0];
        // The fouls at the snap (EG5, item 21): before it a dead ball, and
        // the down is played again from the new spot; a man offside as the
        // ball is snapped is a foul of the punt itself, ruled on with the
        // rest once it is over (`punt_flags`).
        let unit: Vec<usize> = kick_on.iter().copied().filter(|&i| i != p).collect();
        let mut at_snap = None;
        match self.kick_snap_foul(KickSnap::Punt, &unit, &ret_on[1..], p) {
            Some(SnapFlag::Dead(f)) => {
                let mut r = self.new_record(PlayType::NoPlay);
                r.call = KICK_PUNT.into();
                let r = self.no_play(r, f);
                self.stats.plays.push(r);
                return;
            }
            Some(SnapFlag::Live(f)) => at_snap = Some(f),
            None => {}
        }
        self.kick_delay = false;
        let mut r = self.new_record(PlayType::Punt);
        r.look = std::mem::take(&mut self.kick_look);
        let side = &self.sides[o];
        let opp = &self.sides[d];
        let kt = KickTeams {
            kick: &side.team.players,
            ret: &opp.team.players,
            kick_on: kick_on.clone(),
            ret_on: ret_on.clone(),
            snapper: sn,
            holder: side.depth.holder,
            energy: [&side.energy, &opp.energy],
            hurt: [&side.hurt, &opp.hurt],
            mood: self.return_mood(o, d, true),
            kick_deep: 0.0,
            style: side.team.prep.teams.punt,
            surprise: false,
        };
        let along = self.wind_along(o);
        // The moment's weight on the snap (`kicking::snap_nerve`): a late
        // punt in a one-score game, more in the playoffs, as a field goal's.
        let late = self.quarter >= 4 && self.game_left() < 150.0;
        let pressure: f64 = (if late && self.diff(o).abs() <= 8 { 0.4_f64 } else { 0.1 }
            + if self.s.playoff { 0.15 } else { 0.0 })
        .min(1.0);
        #[cfg(any(test, feature = "engine-reads"))]
        {
            super::reads::begin();
            super::reads::snap();
        }
        #[cfg(any(test, feature = "engine-reads"))]
        let rng0 = self.rng.clone();
        let mut kr = kicking::punt(
            &kt,
            self.x,
            &self.s.rules,
            &self.cond,
            &self.crew,
            along,
            1.0,
            pressure,
            self.recording(),
            &mut self.rng,
        );
        #[cfg(any(test, feature = "engine-reads"))]
        super::reads::probe(
            &mut || {
                let k = kicking::punt(
                    &kt,
                    self.x,
                    &self.s.rules,
                    &self.cond,
                    &self.crew,
                    along,
                    1.0,
                    pressure,
                    false,
                    &mut rng0.clone(),
                );
                format!("{k:?}")
            },
            &|id, a| kt.kick.iter().chain(kt.ret.iter()).find(|p| p.id == id).map(|p| p.attrs.get(a)),
        );
        if let Some(f) = &kr.frames {
            self.res.frames.push((r.n, f.clone()));
        }
        #[cfg(any(test, feature = "engine-reads"))]
        super::reads::end(r.n);
        r.kicker = Some(kt.kick[p].id);
        r.snapper = Some(kt.kick[sn].id);
        r.snap_time = kr.snap_time as f32;
        r.on_field = [kick_on.iter().map(|&i| kt.kick[i].id).collect(), ret_on.iter().map(|&i| kt.ret[i].id).collect()];
        if let Some(f) = at_snap {
            kr.kick_fouls.insert(0, f);
        }
        // A blocked punt is a live ball (engine gaps item 12; minor bug 408).
        if let Some(mut b) = kr.live.clone() {
            r.blocked = true;
            r.bad_snap = kr.bad_snap;
            r.why = "Punt blocked.".into();
            let los = self.x;
            if !kr.kick_fouls.is_empty() {
                let half_over = self.ends_period(1.4 + b.duration) == Some(true);
                let worth = if half_over { 0.0 } else { self.blocked_worth(los, &b) };
                if let Some(take) = self.kick_flags(&kr.kick_fouls, worth, half_over, &mut r) {
                    self.blocked_notes(o, &mut b, &mut r);
                    let dur = r.duration;
                    self.kick_replay(r, KICK_PUNT_FLAG, take, dur);
                    return;
                }
            }
            self.blocked_kick(o, los, b, r);
            return;
        }
        r.kick_distance = kr.distance;
        r.touchback = kr.touchback;
        r.fair_catch = kr.fair_catch;
        r.inside20 = kr.inside20;
        r.returner = kr.returner;
        r.return_yards = if kr.returned { kr.return_yards } else { 0.0 };
        r.blocked = kr.blocked;
        r.bad_snap = kr.bad_snap;
        r.duration = kr.duration;
        r.hang = kr.hang as f32;
        r.tacklers = kr.notes.tacklers.clone();
        r.helped = kr.notes.helped;
        r.missed_tackles = kr.notes.missed.clone();
        r.broke_down = kr.notes.broke_down.clone();
        r.chased = kr.notes.chased.clone();
        r.doubled = kr.notes.doubled.clone();
        r.motor = kr.notes.motor.clone();
        r.fought = kr.notes.fought.clone();
        r.beaten = kr.notes.beaten.clone();
        self.apply_injuries(&mut kr.notes, [d, o]);
        r.injuries = kr.notes.injuries.clone();
        r.tend = kr.notes.tend;
        r.tend.muffed = kr.muffed;
        r.tend.start = Some(kr.spot);
        // A muff keeps its note and who came up with it; it is no fumble in
        // the box score (`fumbled` stays empty).
        if kr.muffed {
            r.fumble = kr.notes.fumble;
            r.recovered = kr.notes.recovered.map(|x| x.1);
        }
        r.why = if kr.muffed {
            let at = |x: f64| {
                let x = x.clamp(0.0, goal());
                format!("the {:.0}", if x > 50.0 { goal() - x } else { x })
            };
            let out = kr.notes.fumble.is_some_and(|f| f.out);
            let his = kr.notes.recovered.is_some_and(|x| Some(x.1) == kr.returner);
            let how = if kr.recovered_by_kicking && kr.spot >= goal() {
                "the punting team falls on it in the end zone for a touchdown".to_string()
            } else if kr.recovered_by_kicking {
                format!("the punting team falls on it at {}", at(kr.spot))
            } else if kr.touchback {
                "it goes into the end zone for a touchback".into()
            } else if out {
                format!("it goes out of bounds at {}", at(kr.spot))
            } else if kr.return_td {
                "picked up and taken all the way back".into()
            } else if kr.return_yards != 0.0 {
                format!("picked up and returned {:.0}", kr.return_yards)
            } else if his {
                "he falls on it".into()
            } else {
                "the return team falls on it".into()
            };
            format!("Punt of {:.0} yards, muffed: {how}.", kr.distance)
        } else if kr.blocked {
            "Punt blocked.".into()
        } else if kr.touchback {
            format!("Punt of {:.0} yards into the end zone for a touchback.", kr.distance)
        } else if kr.fair_catch {
            format!("Punt of {:.0} yards, fair caught.", kr.distance)
        } else if kr.returned {
            format!("Punt of {:.0} yards, returned {:.0}.", kr.distance, kr.return_yards)
        } else if kr.out_of_bounds {
            format!("Punt of {:.0} yards, out of bounds.", kr.distance)
        } else {
            format!("Punt of {:.0} yards, downed.", kr.distance)
        };
        // The flags before the ball changed hands (item 21).
        let pre = self.punt_flags(&kr, &mut r);
        if let PuntFlag::Replay(take) = pre {
            self.kick_replay(r, KICK_PUNT_FLAG, take, kr.duration);
            return;
        }
        self.tick_play(kr.duration);
        self.kick_signal();
        self.running = false;
        let flag = match pre {
            PuntFlag::Ret(flag) => flag,
            _ if kr.returned => self.return_fouls(&kr, &mut r, o, d),
            _ => None,
        };
        match flag {
            Some(ReturnFlag::Safety(why)) => {
                r.why = format!("{} {why}", r.why);
                self.kick_safety(r, o, d);
                return;
            }
            Some(ReturnFlag::Spot(x, why)) => {
                r.why = format!("{} {why}", r.why);
                r.epa = -ep_at(self.below_nfl(), 1, 10.0, goal() - x.clamp(1.0, goal() - 1.0)) - r.ep_before;
                self.stats.book(&r);
                self.stats.plays.push(r);
                self.ball_y = mid();
                self.change_possession(x, false);
                if kr.fair_catch {
                    self.fair_caught();
                }
                return;
            }
            None => {}
        }
        if kr.return_td {
            r.touchdown = true;
            r.epa = -6.95 - r.ep_before;
            self.stats.book(&r);
            self.flag_td(&r, d);
            self.stats.plays.push(r);
            self.add_points(d, 6);
            self.poss = d;
            self.drive_start_poss = o;
            self.next = Next::Pat(d);
            return;
        }
        if kr.recovered_by_kicking && kr.spot >= goal() {
            // Muffed in the returner's end zone and recovered there by the
            // punting team: their touchdown.
            r.touchdown = true;
            r.turnover = true;
            r.epa = 6.95 - r.ep_before;
            self.stats.book(&r);
            self.flag_td(&r, o);
            self.stats.plays.push(r);
            self.add_points(o, 6);
            self.poss = o;
            self.drive_start_poss = o;
            self.ot_lost_kick(d);
            self.next = Next::Pat(o);
            return;
        }
        if kr.recovered_by_kicking {
            r.epa = ep_at(self.below_nfl(), 1, 10.0, goal() - kr.spot) - r.ep_before;
            self.stats.book(&r);
            self.stats.plays.push(r);
            self.x = kr.spot.clamp(1.0, goal() - 1.0);
            self.down = 1;
            self.togo = 10.0f64.min(goal() - self.x);
            self.next = Next::Scrimmage;
            self.ot_lost_kick(d);
            return;
        }
        let code = self.rules().code;
        let mut spot = kr.spot;
        // The rouge (CFL): a punt into the end zone must be run out or it
        // is a single; a returner brings a bit under half of them out.
        if kr.touchback && code.rouge != Rouge::None {
            if !kr.out_of_bounds && self.rng.chance(0.45) {
                spot = self.rng.range(2.0, 14.0);
                r.touchback = false;
                r.why = format!("Punt of {:.0} yards into the end zone, run out to the {:.0}.", kr.distance, spot);
            } else if self.rouge(o, &mut r) {
                spot = self.x;
                r.why = format!("Punt of {:.0} yards into the end zone: a single.", kr.distance);
            } else {
                spot = self.x;
                r.why = format!(
                    "Punt of {:.0} yards through the end zone: no single, the ball at the {:.0}.",
                    kr.distance, spot
                );
            }
        }
        // The XFL's and the UFL's punts: into the end zone, or out of bounds
        // inside the 35, the ball comes out to the 35.
        if code.punt_touchback_35 && (kr.touchback || kr.out_of_bounds && spot < 35.0) {
            spot = 35.0;
        }
        r.epa = -ep_at(self.below_nfl(), 1, 10.0, goal() - spot.clamp(1.0, goal() - 1.0)) - r.ep_before;
        self.stats.book(&r);
        self.stats.plays.push(r);
        self.ball_y = mid();
        self.change_possession(spot, false);
        if kr.fair_catch {
            self.fair_caught();
        }
    }

    /// Players on the field for a call.
    #[allow(clippy::type_complexity)]
    /// The burner's snaps (speed update S10): on a jet sweep he is the man
    /// in motion, and on a deep shot he comes in for the Z (else the X),
    /// more often the more the team leans on his speed, and runs the
    /// call's deepest route (`deep_man`): the shot is what he came in for,
    /// so he is returned when he comes in on a throw. A keyed draw, so the
    /// game's own stream is untouched.
    fn speed_package(&self, call: &OffCall, off: &mut [(ORole, usize)]) -> Option<usize> {
        let side = &self.sides[self.poss];
        let b = side.depth.burner?;
        if side.out[b] || side.benched[b] || side.held(b) || off.iter().any(|x| x.1 == b) {
            return None;
        }
        let lean = side.depth.burner_lean;
        let (role, p) = match call.kind {
            PlayKind::Run(RunConcept::JetSweep) => (call.formation.motion_man(), 0.5 + 0.4 * lean),
            PlayKind::Pass(i) if pass_concept(i).depth == PassDepth::Deep => {
                let r = [ORole::Z, ORole::X].into_iter().find(|r| off.iter().any(|x| x.0 == *r));
                (r, 0.25 + 0.5 * lean)
            }
            _ => return None,
        };
        let role = role?;
        if crate::world::season::key_uniform(self.s.seed ^ 0x5BEE_D000, self.n as u64) >= p {
            return None;
        }
        let x = off.iter_mut().find(|x| x.0 == role)?;
        x.1 = b;
        call.kind.is_pass().then_some(b)
    }

    /// The fastest receiver on the deep route (fast receivers' deep
    /// targets, 2026-12-11): on a dropback whose receivers' deepest route
    /// can take a ball 20 yards downfield or more (`DEEP_REACH`), with room
    /// past the line for it (`DEEP_ROOM`), the staff lines up its fastest
    /// receiver on the field where that route runs, as real staffs move
    /// their burner to the go route. The concepts hand out their routes by
    /// spot (X, Z, slot) and the depth chart fills the spots in order, so
    /// the deep route went to whoever stood there and a receiver's speed
    /// reached the deep ball only through the caller's lean, jet motion,
    /// the passer's trust and the defense's respect. The man your word
    /// promised shots takes it first (the promises on usage), then the
    /// burner the shot brought in (`speed_package`); otherwise the fastest
    /// man by the forty moves there, the likelier the bigger his edge over
    /// the man there and the more creative the play caller
    /// (`DEEP_MAN_FULL`). A tie in depth goes to the route read first; a man
    /// already on a route as deep stays. A keyed draw, so the game's own
    /// stream is untouched.
    fn deep_man(&self, call: &OffCall, off: &mut [(ORole, usize)], burner: Option<usize>) {
        let PlayKind::Pass(ci) = call.kind else { return };
        let c = drawn(ci, call.inside);
        if call.hail || call.laterals || c.depth == PassDepth::Screen || goal() - self.x <= DEEP_ROOM {
            return;
        }
        let wide = |r: ORole| matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3);
        let reads = reads_in(c, &call.formation);
        let read = |r: ORole| reads.iter().position(|x| *x == r).unwrap_or(usize::MAX);
        let reach = |r: ORole| route_in(c, &call.formation, r).reach();
        let mut deep: Option<(usize, f64)> = None;
        for (k, x) in off.iter().enumerate().filter(|(_, x)| wide(x.0)) {
            let d = reach(x.0);
            if deep.is_none_or(|(j, dj)| d > dj || d == dj && read(x.0) < read(off[j].0)) {
                deep = Some((k, d));
            }
        }
        let Some((at, depth)) = deep.filter(|d| d.1 >= DEEP_REACH) else { return };
        let side = &self.sides[self.poss];
        let ps = &side.team.players;
        let shots = &side.team.prep.keep.shots;
        let first = off
            .iter()
            .position(|&(r, i)| wide(r) && shots.contains(&ps[i].id))
            .or_else(|| off.iter().position(|&(r, i)| wide(r) && Some(i) == burner));
        let who = match first {
            Some(k) => k,
            None => {
                let Some(k) = (0..off.len())
                    .filter(|&k| wide(off[k].0))
                    .min_by(|&a, &b| ps[off[a].1].forty().same_cmp(&ps[off[b].1].forty()))
                else {
                    return;
                };
                let gap = ps[off[at].1].forty() - ps[off[k].1].forty();
                let p =
                    clamp(side.team.staff.offense.creativity / 20.0, 0.0, 1.0) * clamp(gap / DEEP_MAN_FULL, 0.0, 1.0);
                if crate::world::season::key_uniform(self.s.seed ^ 0xDEE9_0A1E, self.n as u64) >= p {
                    return;
                }
                k
            }
        };
        if who != at && reach(off[who].0) < depth {
            let r = off[who].0;
            off[who].0 = off[at].0;
            off[at].0 = r;
        }
    }

    /// Who sits by the week's plan this snap (G14, G15).
    fn ready_sides(&mut self, sit: &Situation) {
        let (o, d) = (self.poss, 1 - self.poss);
        let passing = passing_down(sit);
        let gone = if self.ot { 1.0 } else { 1.0 - self.game_left() / (4.0 * self.rules().quarter) };
        for k in 0..2 {
            self.sides[k].passing = passing;
            self.sides[k].series = self.stats.team[1 - k].drives as u16;
            self.sides[k].scrimmage = true;
            self.sides[k].defending = k == d;
            if !self.sides[k].counts.is_empty() {
                self.sides[k].pace(&self.stats.players[k], gone, self.stats.team[o].drives);
            }
        }
    }

    /// The cards of the calls offered to you, your staff's first, each as the
    /// snap would settle it (`settle_look`): the name your staff would put on
    /// its own call goes on that call, and a corner your plan attacks is named
    /// on every other pass until you take it off. Only for a game that stops
    /// here: it readies the sides as the snap does.
    fn look_cards(&mut self, p: &mut Pending) {
        let sit = self.situation();
        self.ready_sides(&sit);
        let mine = &self.sides[self.poss].mem.plan;
        let corner = mine.target_cb.filter(|_| mine.cb_yours);
        let plan =
            corner.map(|k| Look { man: self.sides[1 - self.poss].team.players[k].id, theirs: true, tag: Tag::You });
        if let Some(c) = p.staff_off.as_mut()
            && c.look.is_none()
        {
            c.look = self.seated(*c).0.look;
        }
        for c in p.off_options.iter_mut().filter(|c| c.look.is_none() && first_look::can_name(c)) {
            c.look = plan;
        }
        self.mark.0 = true;
        p.cards = p.staff_off.iter().chain(&p.off_options).map(|c| self.look_card(*c)).collect();
        if let Some(c) = self.ctl.as_ref().and_then(|c| c.card) {
            p.card = Some(self.look_card(c));
        }
        self.mark.0 = false;
        for side in self.sides.iter_mut() {
            side.scrimmage = false;
        }
    }

    /// The offense as the snap would send it out for `call`, with the call as
    /// it would be settled.
    fn seated(&self, mut call: OffCall) -> (OffCall, Lineup) {
        call.formation.personnel = call.formation.personnel.for_players(self.rules().code.players);
        calling::option_look(&mut call);
        let dcall = DefCall::new(DefPersonnel::Nickel, Coverage::Cover3, Pressure::Four);
        let (mut off, mut def) = self.lineup(&call, &dcall);
        self.settle_look(&mut call, &dcall, &mut off, &mut def);
        (call, (off, def))
    }

    /// One call's card (`live::LookCard`).
    fn look_card(&self, call: OffCall) -> live::LookCard {
        let mut card = live::LookCard::default();
        let (settled, (off, def)) = self.seated(call);
        let Some(c) = settled.pass() else { return card };
        let ps = &self.sides[self.poss].team.players;
        let order = |call: &OffCall, off: &[(ORole, usize)]| -> Vec<live::LookMan> {
            let Some(c) = call.pass() else { return Vec::new() };
            let mut v: Vec<live::LookMan> = reads_in(c, &call.formation)
                .iter()
                .filter_map(|&r| off.iter().find(|x| x.0 == r))
                .map(|&(r, k)| live::LookMan { id: ps[k].id, role: r, route: route_in(c, &call.formation, r) })
                .collect();
            if let Some(l) = call.look.filter(|l| !l.theirs) {
                match v.iter().position(|m| m.id == l.man) {
                    Some(k) => v[..=k].rotate_right(1),
                    None => {
                        if let Some(&(r, _)) = off.iter().find(|x| ps[x.1].id == l.man) {
                            let route = route_in(c, &call.formation, r);
                            v.insert(0, live::LookMan { id: l.man, role: r, route });
                        }
                    }
                }
            }
            v
        };
        card.look = settled.look;
        card.order = order(&settled, &off);
        card.reads = first_look::can_name(&settled);
        if !card.reads {
            // A screen and a throw off a run call go to one man.
            if !c.reads.is_empty() {
                card.order.truncate(1);
            }
            return card;
        }
        let side = &self.sides[self.poss];
        let on_field = |i: usize| off.iter().any(|x| x.1 == i);
        let mut men: Vec<usize> = off
            .iter()
            .filter(|x| wide_role(x.0) || tight_role(x.0) || matches!(x.0, ORole::RB | ORole::FB))
            .map(|x| x.1)
            .collect();
        for pos in [Position::WR, Position::TE, Position::RB] {
            men.extend(side.depth.list(pos).iter().copied().filter(|&i| !on_field(i)));
        }
        let was: Vec<(ORole, usize)> = off.clone();
        for i in men {
            let id = ps[i].id;
            if card.men.iter().any(|m| m.id == id) {
                continue;
            }
            if !on_field(i) && !side.can_go(i) {
                card.men.push(live::LookName { id, how: live::LookHow::Out, order: Vec::new() });
                continue;
            }
            let (named, (on, _)) = self.seated(OffCall { look: Some(Look::at(id, Tag::You)), ..call });
            let Some(_) = named.look else {
                if on_field(i) {
                    card.men.push(live::LookName { id, how: live::LookHow::NoRoute, order: Vec::new() });
                }
                continue;
            };
            let first = reads_in(named.pass().unwrap_or(c), &named.formation)
                .into_iter()
                .find(|r| on.iter().any(|x| x.0 == *r));
            let at = on.iter().find(|x| x.1 == i).map(|x| x.0);
            let how = if !was.iter().any(|x| x.1 == i) {
                live::LookHow::ComesIn
            } else if at == first {
                live::LookHow::Seat
            } else {
                live::LookHow::Alert
            };
            card.men.push(live::LookName { id, how, order: order(&named, &on) });
        }
        let ds = &self.sides[1 - self.poss].team.players;
        card.corners = def
            .iter()
            .filter(|x| matches!(x.0, DSlot::CBL | DSlot::CBR | DSlot::NCB))
            .map(|&(_, k)| ds[k].id)
            .collect();
        // Your word: a man you owe a first look on this play.
        let keep = &side.team.prep.keep;
        let owed = |ids: &[u32]| ids.iter().copied().find(|id| card.order.iter().any(|m| m.id == *id));
        card.owed = owed(&keep.shots)
            .or_else(|| owed(&keep.feature))
            .filter(|id| card.order.first().is_none_or(|m| m.id != *id));
        card
    }

    /// Settles before the snap who the passer looks at first (lane D06,
    /// `first_look`) and who stands where for it: the slot man or the tight
    /// end on the inside route, the best receiver's place, the burner and the
    /// deep man, your word on where men line up, and the man the call names.
    /// The snap and the card's preview (`preview_look`) both go through here
    /// with keyed draws, so the card says what the passer does.
    fn settle_look(&self, call: &mut OffCall, dcall: &DefCall, off: &mut [(ORole, usize)], def: &mut [(DSlot, usize)]) {
        call.inside = self.inside_man(call, off);
        self.best_seat(call, off);
        let burner = self.speed_package(call, off);
        self.deep_man(call, off, burner);
        self.keep_lineup(call, dcall, off, def);
        if !first_look::can_name(call) {
            call.look = None;
            return;
        }
        let mut alert_ok = true;
        if call.look.is_none() && !self.mark.0 {
            call.look = self.staff_look(call, off, def);
            // An alert on third or fourth and short wins yards and loses
            // first downs: a staff goes at its matchup there only from the
            // place the play looks first.
            let sit = self.situation();
            alert_ok = !(call.look.is_some_and(|l| l.tag == Tag::Matchup) && sit.down >= 3 && sit.togo <= NO_ALERT);
        }
        self.name_look(call, off, alert_ok);
    }

    /// How good a receiver player `i` of the offense is for his kind, in
    /// points over his league's typical starter (`scrimmage::receiving_read`).
    fn hands_of(&self, i: usize) -> f64 {
        let side = &self.sides[self.poss];
        scrimmage::receiving_read(self.rules().level, &side.team.players[i], side.feed_refs)
    }

    /// This play is drawn its other way (`first_look::turn_chance`).
    fn inside_man(&self, call: &OffCall, off: &[(ORole, usize)]) -> bool {
        let PlayKind::Pass(i) = call.kind else { return false };
        let at = |r: ORole| off.iter().find(|x| x.0 == r).map(|x| x.1);
        let (slot, Some(te)) = (at(ORole::Slot), at(ORole::TE)) else { return false };
        if !super::playbook::can_turn(i, slot.is_some(), true) {
            return false;
        }
        let flex = call.formation.personnel == Personnel::Flex;
        let wides = off.iter().filter(|x| wide_role(x.0) && !back_in(flex, x.0));
        let best = wides.map(|x| self.hands_of(x.1)).fold(f64::MIN, f64::max);
        crate::world::season::key_uniform(self.s.seed ^ 0x1D51_DE00, self.n as u64)
            < first_look::turn_chance(
                i,
                slot.map(|k| self.hands_of(k)),
                self.hands_of(te),
                best,
                first_look::ends_share(self.rules().level),
            )
    }

    /// The best receiver on the field stands where the play looks first, when
    /// that is a receiver's place (`first_look::seat_chance`), the way the
    /// tight ends already trade places (`lineup`). On a run he stands in the
    /// slot as often as he does on passes (`RUN_SLOT`), so his place gives
    /// nothing away.
    fn best_seat(&self, call: &OffCall, off: &mut [(ORole, usize)]) {
        let flex = call.formation.personnel == Personnel::Flex;
        let (to, share, key) = match call.kind {
            PlayKind::Pass(i) if first_look::can_name(call) => {
                let reads = reads_in(drawn(i, call.inside), &call.formation);
                let Some(&r) = reads.iter().find(|&&r| off.iter().any(|x| x.0 == r)) else { return };
                (r, 1.0, 0x5EA7_0001)
            }
            PlayKind::Run(rc) if rc != RunConcept::JetSweep => (ORole::Slot, RUN_SLOT, 0x5EA7_0002),
            _ => return,
        };
        let place = |r: ORole| wide_role(r) && !back_in(flex, r);
        if !place(to) {
            return;
        }
        let Some(at) = off.iter().position(|x| x.0 == to) else { return };
        let mut best = at;
        // The depth chart's order (X, Z, slot) breaks a tie.
        for k in (0..off.len()).filter(|&k| place(off[k].0)) {
            if self.hands_of(off[k].1) > self.hands_of(off[best].1) {
                best = k;
            }
        }
        if best == at {
            return;
        }
        let gap = self.hands_of(off[best].1) - self.hands_of(off[at].1);
        if crate::world::season::key_uniform(self.s.seed ^ key, self.n as u64) < share * first_look::seat_chance(gap) {
            let r = off[best].0;
            off[best].0 = off[at].0;
            off[at].0 = r;
        }
    }

    /// The receiver defense `d` keeps two men on this snap: the one its plan
    /// brackets, as often as the plan and the down say
    /// (`Plan::bracket_rate`, `calling::bracket_down`), or the one the passer
    /// keeps looking at first today (`repeat::fed`), a keyed draw. A bracket
    /// you ordered yourself is there as often as you said (`BracketWhen`); on a defense you call
    /// yourself only your plan's bracket is.
    fn second_man(&self, d: usize, yours: bool) -> Option<usize> {
        let side = &self.sides[d];
        let plan = side.mem.plan.bracket;
        let rate = side.mem.plan.bracket_rate;
        let long = self.down >= 3 && self.togo >= 4.0;
        if if side.mem.plan.bracket_long { long } else { rate >= 1.0 } {
            return plan;
        }
        let draw = |k: u64| crate::world::season::key_uniform(self.s.seed ^ (0x2ED0_0000 + k), self.n as u64);
        if !yours
            && let Some((man, p)) = super::repeat::fed(&side.mem, &side.team.staff.defense)
            && draw(1) < p
        {
            return Some(man);
        }
        if side.mem.plan.bracket_long {
            return None;
        }
        let rate = rate * super::calling::bracket_down(self.down, self.togo, goal() - self.x);
        plan.filter(|_| draw(3) < rate)
    }

    /// Who the staff names as the first look on a call of its own: the man
    /// your word promised shots, on his deep route, and the man it promised to
    /// feature (`SHOTS_FIRST`, `FEATURE_FIRST`), the men the week's plan
    /// throws to first at the same rates, then the matchup it likes.
    fn staff_look(&self, call: &OffCall, off: &[(ORole, usize)], def: &[(DSlot, usize)]) -> Option<Look> {
        let PlayKind::Pass(i) = call.kind else { return None };
        let o = self.poss;
        let c = drawn(i, call.inside);
        let ps = &self.sides[o].team.players;
        let prep = &self.sides[o].team.prep;
        let role = |id: u32| off.iter().find(|&&(r, k)| !r.is_line() && r != ORole::QB && ps[k].id == id).map(|x| x.0);
        let deep = |r: ORole| route_in(c, &call.formation, r).reach() >= scrimmage::DEEP_ROUTE;
        let draw = |k: u64| crate::world::season::key_uniform(self.s.seed ^ (0x7A60_0000 + k), self.n as u64);
        let runs = |r: ORole| first_look::sent_out(route_in(c, &call.formation, r));
        let shot = prep.keep.shots.iter().find(|&&id| role(id).is_some_and(|r| runs(r) && deep(r)));
        if let Some(&id) = shot
            && draw(1) < scrimmage::SHOTS_FIRST
        {
            return Some(Look::at(id, Tag::Word));
        }
        if let Some(id) = self.feed_look(o, off, &runs) {
            return Some(Look::at(id, Tag::Feed));
        }
        let feature = prep.keep.feature.iter().find(|&&id| role(id).is_some_and(runs));
        if let Some(&id) = feature
            && draw(2) < scrimmage::FEATURE_FIRST
        {
            return Some(Look::at(id, Tag::Word));
        }
        for (k, &id) in prep.first.iter().enumerate() {
            let Some(r) = role(id).filter(|&r| runs(r)) else { continue };
            let rate = if deep(r) { scrimmage::SHOTS_FIRST } else { scrimmage::FEATURE_FIRST };
            if draw(3 + k as u64) < rate {
                return Some(Look::at(id, Tag::Plan));
            }
        }
        self.matchup_look(call, off, def, draw(9))
    }

    /// The matchup a play caller goes at himself, on about one call in thirty
    /// (`MATCHUP`): the man with the biggest edge over the man across from
    /// him, more often the bigger it is and the more creative the caller, and
    /// seldom at a man they keep two on. A plan that attacks a corner names
    /// whoever he covers.
    fn matchup_look(&self, call: &OffCall, off: &[(ORole, usize)], def: &[(DSlot, usize)], draw: f64) -> Option<Look> {
        let PlayKind::Pass(i) = call.kind else { return None };
        let c = drawn(i, call.inside);
        let (o, d) = (self.poss, 1 - self.poss);
        let (ps, ds) = (&self.sides[o].team.players, &self.sides[d].team.players);
        let level = self.rules().level;
        let cover = |slots: &[DSlot]| {
            let v: Vec<f64> = def
                .iter()
                .filter(|x| slots.contains(&x.0))
                .map(|&(_, k)| {
                    ds[k].a(Attr::ManCoverage)
                        - super::synthetic::typical_starter(level, ds[k].position, Attr::ManCoverage)
                })
                .collect();
            if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
        };
        let (outside, inside) = (cover(&[DSlot::CBL, DSlot::CBR]), cover(&[DSlot::NCB, DSlot::DCB, DSlot::SS]));
        let best = off
            .iter()
            .filter(|&&(r, _)| (wide_role(r) || tight_role(r)) && first_look::sent_out(route_in(c, &call.formation, r)))
            .map(|&(r, k)| {
                let on = match r {
                    ORole::X | ORole::Z => outside,
                    _ => inside,
                };
                (k, self.hands_of(k) - on)
            })
            .fold(None, |b: Option<(usize, f64)>, x| if b.is_none_or(|b| x.1 > b.1) { Some(x) } else { b })?;
        let creative = clamp(self.sides[o].team.staff.offense.creativity / 12.0, 0.0, 1.6);
        let two_on = self.sides[d].mem.plan.bracket == Some(best.0);
        let p = first_look::MATCHUP
            * creative
            * (first_look::MATCHUP_EDGE * best.1).same_exp().clamp(0.4, 2.5)
            * if two_on { first_look::MATCHUP_TWO_ON } else { 1.0 };
        if draw >= p {
            return None;
        }
        let weak = self.sides[o].mem.plan.target_cb.filter(|&t| def.iter().any(|x| x.1 == t));
        Some(match weak {
            Some(t) => Look { man: ds[t].id, theirs: true, tag: Tag::Matchup },
            None => Look::at(ps[best.0].id, Tag::Matchup),
        })
    }

    /// The man the call names, seated: he comes in from the bench when he can
    /// play, and stands where the play looks first when he can (a receiver in
    /// a receiver's place, a tight end in a tight end's); any other man keeps
    /// his own route, an alert the passer looks at before the play. A deep
    /// route your word promised him stays his. The name is dropped when the
    /// man can't play, has no route in this play, or (`alert_ok` false) would
    /// only be an alert.
    fn name_look(&self, call: &mut OffCall, off: &mut [(ORole, usize)], alert_ok: bool) {
        let PlayKind::Pass(i) = call.kind else { return };
        let Some(look) = call.look.filter(|l| !l.theirs) else { return };
        let side = &self.sides[self.poss];
        let ps = &side.team.players;
        let f = call.formation;
        let flex = f.personnel == Personnel::Flex;
        let place = |r: ORole| wide_role(r) && !back_in(flex, r);
        call.look = None;
        let Some(man) = ps.iter().position(|p| p.id == look.man) else { return };
        let mut at = off.iter().position(|x| x.1 == man);
        if at.is_none() && side.can_go(man) && !side.held(man) {
            // In for the man of his position the play needs least: a
            // receiver, a tight end or a back, the last on the depth chart.
            let pos = ps[man].position;
            at = (0..off.len())
                .filter(|&k| {
                    let r = off[k].0;
                    match pos {
                        Position::WR => place(r),
                        Position::TE => tight_role(r),
                        Position::RB => r == ORole::RB,
                        _ => false,
                    }
                })
                .min_by(|&a, &b| self.hands_of(off[a].1).same_cmp(&self.hands_of(off[b].1)));
            if let Some(k) = at {
                off[k].1 = man;
            }
        }
        let Some(at) = at else { return };
        let role = off[at].0;
        let kind = |r: ORole| {
            if place(r) {
                1
            } else if tight_role(r) {
                2
            } else {
                0
            }
        };
        let first = |inside: bool, off: &[(ORole, usize)]| {
            reads_in(drawn(i, inside), &f).iter().copied().find(|&r| off.iter().any(|x| x.0 == r))
        };
        let stays = matches!(look.tag, Tag::Word | Tag::Plan)
            && place(role)
            && route_in(drawn(i, call.inside), &f, role).reach() >= scrimmage::DEEP_ROUTE;
        let has = |r: ORole| off.iter().any(|x| x.0 == r);
        let both = super::playbook::can_turn(i, has(ORole::Slot), has(ORole::TE));
        let turns = [call.inside, !call.inside];
        let turns = &turns[..if both { 2 } else { 1 }];
        let seat = turns.iter().find_map(|&t| {
            let to = first(t, off)?;
            (to == role || kind(to) != 0 && kind(to) == kind(role)).then_some((t, to))
        });
        match seat {
            _ if stays => call.look = Some(look),
            Some((t, to)) => {
                call.inside = t;
                if to != role
                    && let Some(k) = off.iter().position(|x| x.0 == to)
                {
                    off[k].0 = role;
                    off[at].0 = to;
                }
                call.look = Some(look);
            }
            None if alert_ok && first_look::sent_out(route_in(drawn(i, call.inside), &f, role)) => {
                call.look = Some(look);
            }
            None => {}
        }
    }

    /// After a check at the line the men stand where they stand: the new
    /// play's order is read from them, and the named man stays the first look
    /// when the new play has a route for him. Gives the name it lost.
    fn look_after_check(&self, call: &mut OffCall, off: &[(ORole, usize)]) -> Option<Tag> {
        let look = call.look.take();
        call.inside = self.inside_man(call, off);
        let look = look?;
        let PlayKind::Pass(i) = call.kind else { return None };
        if !first_look::can_name(call) {
            return None;
        }
        let ps = &self.sides[self.poss].team.players;
        let c = drawn(i, call.inside);
        let runs =
            off.iter().any(|&(r, k)| ps[k].id == look.man && first_look::sent_out(route_in(c, &call.formation, r)));
        if look.theirs || runs {
            call.look = Some(look);
            return None;
        }
        Some(look.tag)
    }

    /// The spare edge a staff puts inside for its second tackle (the
    /// passing-down front, `EDGE_INSIDE`): the best inside rusher of the
    /// edges left on the bench who are fresh, as often as real staffs do it
    /// with these backs on this down, more when he rushes better than the
    /// tackle and less when he doesn't. Never over your own package, your
    /// own rotation of the line or a defensive call you made yourself.
    fn edge_inside(&self, d: &Side, pers: DefPersonnel, used: &[usize]) -> Option<usize> {
        let (row, board) = match pers {
            DefPersonnel::Nickel => (0, 0),
            DefPersonnel::Dime => (1, 1),
            _ => return None,
        };
        if !self.subs || self.mark.1 || self.rules().code.players != 11 {
            return None;
        }
        let room = |pos: Position, tackle: bool| -> Vec<usize> {
            d.depth.list(pos).iter().copied().filter(|&i| d.tackle[i] == tackle).collect()
        };
        let (tackles, edges) = (room(Position::DT, true), room(Position::EDGE, false));
        // Against a no-huddle nobody can change: the third edge stays on.
        if d.frozen {
            let on = edges.iter().filter(|&&i| d.last_on[i]).count();
            return edges.into_iter().find(|&i| on >= 3 && d.last_on[i] && !used.contains(&i) && d.can_go(i));
        }
        if d.team.prep.package(board).is_some() || tackles.iter().chain(&edges).any(|&i| d.rot[i] != 0) {
            return None;
        }
        // Tired men count for less, by what a coach gives up to spell one
        // (`Side::pick`); a spent edge isn't brought on.
        let th = d.threshold(Position::DT);
        let worth = |i: usize| d.inside[i] - 60.0 * (th - d.energy[i]).max(0.0);
        let best = |list: &[usize]| {
            let mut v: Vec<(usize, f64)> = list
                .iter()
                .copied()
                .filter(|&i| d.can_go(i) && !d.held(i) && !used.contains(&i))
                .map(|i| (i, worth(i)))
                .collect();
            v.sort_by(|a, b| b.1.same_cmp(&a.1));
            v
        };
        let &(i, edge) = best(&edges).iter().find(|x| d.energy[x.0] >= th)?;
        // The tackle he takes the snap from: the room's second rusher.
        let tackle = best(&tackles).get(1).map_or(0.0, |x| x.1);
        let share = EDGE_INSIDE[row][calling::package_down(&self.situation())];
        let p = calling::lean_odds(share, EDGE_INSIDE_LEAN * (edge - tackle));
        (crate::world::season::key_uniform(self.s.seed ^ 0xED6E_1D5E, self.n as u64) < p).then_some(i)
    }

    fn lineup(&self, call: &OffCall, dcall: &DefCall) -> Lineup {
        let o = &self.sides[self.poss];
        let d = &self.sides[1 - self.poss];
        let mut used = Vec::new();
        let mut off = Vec::new();
        let roles = call.formation.personnel.roles();
        let add = |list: Vec<usize>, rs: &[ORole], off: &mut Vec<(ORole, usize)>| {
            for (k, r) in rs.iter().enumerate() {
                if let Some(&i) = list.get(k) {
                    off.push((*r, i));
                }
            }
        };
        // The line: the men your order or your package names at the slots
        // you gave them; everyone else to the spot he plays best together
        // with the others, a fill-in paying for a spot he doesn't know
        // (3.3; `pick_line`).
        let line = |pos: Position, rs: &[ORole], used: &mut Vec<usize>, off: &mut Vec<(ORole, usize)>, gl| {
            let lefty = off.iter().any(|&(r, i)| r == ORole::QB && o.team.players[i].left_handed);
            for (k, i) in o.pick_line(pos, rs, used, gl, lefty).into_iter().enumerate() {
                if let Some(i) = i {
                    off.push((rs[k], i));
                }
            }
        };
        // Your goal line offense (section 6b) inside the 3 with heavy personnel.
        let gl = if call.formation.personnel.wide_receivers() > 1 {
            None
        } else if self.situation().yardline_100 <= 3.0 {
            Some(3u8)
        } else {
            // Your jumbo package outside the goal line (G15).
            self.sides[self.poss].team.prep.package(9).map(|_| 9u8)
        };
        add(o.pick_pref(Position::QB, 1, &mut used, gl), &[ORole::QB], &mut off);
        // Arena football's line is a center and two guards (8 a side).
        if self.rules().code.players > 8 {
            line(Position::OT, &[ORole::LT, ORole::RT], &mut used, &mut off, gl);
        }
        line(Position::IOL, &[ORole::LG, ORole::C, ORole::RG], &mut used, &mut off, gl);
        // The flexbone (option offense OP1): the fullback and both
        // slotbacks are backs.
        let flex = call.formation.personnel == Personnel::Flex;
        let backs: Vec<ORole> = roles.iter().copied().filter(|&r| r != ORole::FB && back_in(flex, r)).collect();
        // The staff's back for this down (item 11), when no package of
        // yours names the backs and the call is the staff's, not yours.
        let staff_back = if self.mark.0 { None } else { self.situational_back(self.poss, &self.situation()) };
        let mut rbs = match staff_back {
            Some(b) if gl.is_none() && !backs.is_empty() && !used.contains(&b) => {
                used.push(b);
                let mut v = vec![b];
                v.extend(o.pick(Position::RB, backs.len() - 1, &mut used));
                v
            }
            _ => o.pick_pref(Position::RB, backs.len(), &mut used, gl),
        };
        if flex {
            // Short of backs, a receiver plays slotback; of the men it has,
            // the one built for the dive is the fullback.
            if rbs.len() < backs.len() {
                rbs.extend(o.pick(Position::WR, backs.len() - rbs.len(), &mut used));
            }
            if let Some(k) = (0..rbs.len()).max_by(|&a, &b| {
                dive_back(&o.team.players[rbs[a]]).same_cmp(&dive_back(&o.team.players[rbs[b]])).then(b.cmp(&a))
            }) {
                let fb = rbs.remove(k);
                rbs.insert(0, fb);
            }
        }
        add(rbs, &backs, &mut off);
        let wrs: Vec<ORole> = roles
            .iter()
            .copied()
            .filter(|r| matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3))
            .filter(|&r| !back_in(flex, r))
            .collect();
        add(o.pick(Position::WR, wrs.len(), &mut used), &wrs, &mut off);
        let tes: Vec<ORole> =
            roles.iter().copied().filter(|r| matches!(r, ORole::TE | ORole::TE2 | ORole::TE3)).collect();
        let mut te_men = o.pick_pref(Position::TE, tes.len(), &mut used, gl);
        // A throw drawn up for the best receiving tight end (scheme-fit item
        // 25): when the group's extra tight ends take receivers' places in
        // the reads (lane SF2), the staff puts its best receiving tight end
        // (`scrimmage::receiving_edge`) in the tight ends' place the play
        // reads first as it feeds its best receiver (`feed_chance`, by his
        // edge over the man the depth chart puts there; a keyed draw, so the
        // game's own stream is untouched). By the depth chart alone the
        // second tight end took the flanker's place, which many concepts
        // read first, so in 13 personnel he drew 47% of the tight ends'
        // targets and the first 32% (real 29% and 47%); always putting the
        // best one there gave the first 60%, and this gives the first 40%
        // and the second 41% (the test league set firmly to 13, main
        // b4c6206; proposed, not confirmed). A run keeps the depth chart's
        // places, and so does a throw that reads no tight end past the first.
        if let PlayKind::Pass(i) = call.kind
            && tes.len() > 1
            && te_men.len() == tes.len()
        {
            let reads = reads_in(drawn(i, call.inside), &call.formation);
            let first = (0..tes.len()).filter_map(|k| reads.iter().position(|x| *x == tes[k]).map(|at| (at, k))).min();
            if reads.iter().any(|r| matches!(r, ORole::TE2 | ORole::TE3))
                && let Some((_, first)) = first
            {
                let level = self.rules().level;
                let edge = |k: usize| scrimmage::receiving_edge(level, &o.team.players[te_men[k]]);
                let best = (0..te_men.len()).fold(first, |b, k| if edge(k) > edge(b) { k } else { b });
                if best != first
                    && crate::world::season::key_uniform(self.s.seed ^ 0x7E5F_EED0, self.n as u64)
                        < scrimmage::feed_chance(edge(best) - edge(first))
                {
                    te_men.swap(best, first);
                }
            }
        }
        add(te_men, &tes, &mut off);
        if roles.contains(&ORole::FB) {
            match o.pick_fb(&mut used) {
                Some(i) => off.push((ORole::FB, i)),
                None => add(o.pick(Position::RB, 1, &mut used), &[ORole::FB], &mut off),
            }
        }
        let three_four = d.team.staff.front == Front::ThreeFour;
        let slots: Vec<(DSlot, Position)> = match dcall.personnel {
            DefPersonnel::Base if three_four => vec![
                (DSlot::LE, Position::EDGE),
                (DSlot::RE, Position::EDGE),
                (DSlot::DTL, Position::DT),
                (DSlot::NT, Position::DT),
                (DSlot::DTR, Position::DT),
                (DSlot::Mike, Position::LB),
                (DSlot::Will, Position::LB),
                (DSlot::CBL, Position::CB),
                (DSlot::CBR, Position::CB),
                (DSlot::FS, Position::S),
                (DSlot::SS, Position::S),
            ],
            DefPersonnel::Base => vec![
                (DSlot::LE, Position::EDGE),
                (DSlot::RE, Position::EDGE),
                (DSlot::DTL, Position::DT),
                (DSlot::DTR, Position::DT),
                (DSlot::Sam, Position::LB),
                (DSlot::Mike, Position::LB),
                (DSlot::Will, Position::LB),
                (DSlot::CBL, Position::CB),
                (DSlot::CBR, Position::CB),
                (DSlot::FS, Position::S),
                (DSlot::SS, Position::S),
            ],
            DefPersonnel::Nickel => vec![
                (DSlot::LE, Position::EDGE),
                (DSlot::RE, Position::EDGE),
                (DSlot::DTL, Position::DT),
                (DSlot::DTR, Position::DT),
                (DSlot::Mike, Position::LB),
                (DSlot::Will, Position::LB),
                (DSlot::CBL, Position::CB),
                (DSlot::CBR, Position::CB),
                (DSlot::NCB, Position::CB),
                (DSlot::FS, Position::S),
                (DSlot::SS, Position::S),
            ],
            DefPersonnel::Dime => vec![
                (DSlot::LE, Position::EDGE),
                (DSlot::RE, Position::EDGE),
                (DSlot::DTL, Position::DT),
                (DSlot::DTR, Position::DT),
                (DSlot::Mike, Position::LB),
                (DSlot::CBL, Position::CB),
                (DSlot::CBR, Position::CB),
                (DSlot::NCB, Position::CB),
                (DSlot::DCB, Position::CB),
                (DSlot::FS, Position::S),
                (DSlot::SS, Position::S),
            ],
            DefPersonnel::GoalLine => vec![
                (DSlot::LE, Position::EDGE),
                (DSlot::RE, Position::EDGE),
                (DSlot::DTL, Position::DT),
                (DSlot::NT, Position::DT),
                (DSlot::DTR, Position::DT),
                (DSlot::Sam, Position::LB),
                (DSlot::Mike, Position::LB),
                (DSlot::Will, Position::LB),
                (DSlot::CBL, Position::CB),
                (DSlot::CBR, Position::CB),
                (DSlot::SS, Position::S),
            ],
        };
        // The other leagues (X7): arena football's eight are three linemen,
        // the Mac and Jack linebackers and three backs; the CFL's twelfth
        // is a fifth defensive back (a halfback), or the man the set lacks.
        let slots = match self.rules().code.players {
            8 => vec![
                (DSlot::LE, Position::EDGE),
                (DSlot::NT, Position::DT),
                (DSlot::RE, Position::EDGE),
                (DSlot::Mike, Position::LB),
                (DSlot::Will, Position::LB),
                (DSlot::CBL, Position::CB),
                (DSlot::CBR, Position::CB),
                (DSlot::FS, Position::S),
            ],
            12 => {
                let mut v = slots;
                let has = |v: &Vec<(DSlot, Position)>, x: DSlot| v.iter().any(|s| s.0 == x);
                let extra = [
                    (DSlot::NCB, Position::CB),
                    (DSlot::DCB, Position::CB),
                    (DSlot::Will, Position::LB),
                    (DSlot::Sam, Position::LB),
                    (DSlot::FS, Position::S),
                ]
                .into_iter()
                .find(|e| !has(&v, e.0));
                v.extend(extra);
                v
            }
            _ => slots,
        };
        let mut dused = Vec::new();
        let mut def = Vec::new();
        for pos in [Position::EDGE, Position::DT, Position::LB, Position::CB, Position::S] {
            let mut want: Vec<DSlot> = slots.iter().filter(|s| s.1 == pos).map(|s| s.0).collect();
            let board = match dcall.personnel {
                DefPersonnel::Nickel => Some(0),
                DefPersonnel::Dime => Some(1),
                DefPersonnel::GoalLine => Some(2),
                _ => None,
            };
            if spots::named_jobs(pos) {
                for (k, i) in d.pick_jobs(pos, &want, &mut dused, board).into_iter().enumerate() {
                    if let Some(i) = i {
                        def.push((want[k], i));
                    }
                }
                continue;
            }
            // The passing-down front: a third edge inside for a tackle. He
            // is the three-technique, over a guard's outside shoulder: the
            // strong side's tackle, the weak side's in an under front
            // (`align_defense`).
            if pos == Position::DT {
                let left = (call.formation.strength > 0.0) != (dcall.front == super::playbook::FrontLook::Under);
                let slot = if left { DSlot::DTL } else { DSlot::DTR };
                if want.contains(&slot)
                    && let Some(i) = self.edge_inside(d, dcall.personnel, &dused)
                {
                    want.retain(|&s| s != slot);
                    dused.push(i);
                    def.push((slot, i));
                }
            }
            let got = d.pick_pref(pos, want.len(), &mut dused, board);
            let spots: Vec<Spot> = want.iter().map(|&s| dslot_spot(s)).collect();
            let order = best_order(&got, &spots, &|i, sp| d.at_spot(i, sp));
            for (k, i) in order.into_iter().enumerate() {
                if let Some(i) = i {
                    def.push((want[k], i));
                }
            }
        }
        // The fifth and sixth backs (realism audit item 3, who makes the
        // tackle): a corner or the next safety his staff has taught the
        // nickel (`spots::sub_safeties`), whoever plays the job better
        // against these receivers (`flex_cover`): a slot corner's against
        // three or four, more of a strong safety's against two or fewer
        // (the big nickel), and the dime's underneath in the Will's place.
        // A man the package takes the job from is the dime ahead of the
        // man behind him. A safety the corners' list names here can lose
        // it to the next corner the same way (men out of position: he
        // played it against every offense). Your package or your order at
        // corner or safety decides it for you. They were always corners: a
        // club's third safety played 9% of the NFL clubs' snaps (real 29%).
        let ordered = d.team.order.iter().any(|(p, _)| matches!(p, Position::CB | Position::S));
        let board = match dcall.personnel {
            DefPersonnel::Nickel => Some(0),
            DefPersonnel::Dime => Some(1),
            _ => None,
        };
        if let Some(b) = board
            && !ordered
            && d.team.prep.package(b).is_none()
        {
            let wr = call.formation.personnel.wide_receivers();
            let [nb, ss, _] = d.team.league.as_deref().map_or([0.0; 3], |l| l.thirds.map(f64::from));
            let mut spare: Option<usize> = None;
            for slot in [DSlot::NCB, DSlot::DCB] {
                let Some(k) = def.iter().position(|x| x.0 == slot) else { continue };
                let w = flex_cover(slot, wr);
                let value = |i: usize| {
                    let p = &d.team.players[i];
                    let ahead = if p.position == Position::S { w * nb + (1.0 - w) * ss } else { 0.0 };
                    w * d.at_spot(i, Spot::NB) + (1.0 - w) * p.spot_r[Spot::SS.index()] + p.held - ahead
                };
                if let Some(c) = spare.take()
                    && value(c) > value(def[k].1)
                    && !d.owed[def[k].1]
                {
                    def[k].1 = c;
                }
                let mut on: Vec<usize> = def.iter().map(|x| x.1).collect();
                let other = if d.team.players[def[k].1].position == Position::S { Position::CB } else { Position::S };
                let Some(&s) = d.pick(other, 1, &mut on).first() else { continue };
                if d.new_to_job(s, Spot::NB) == 0.0 && value(s) > value(def[k].1) && !d.owed[def[k].1] {
                    spare = Some(def[k].1);
                    def[k].1 = s;
                }
            }
        }
        (off, def)
    }

    /// Pre-snap fouls (topic 4): jumping early, delay, formation, the
    /// defense's twelfth man. Discipline, crowd noise, fatigue, knowing the
    /// playbook and the snap count decide them. Live-ball ones (the
    /// defense's offside at the snap, its twelve men when the snap comes,
    /// the offense's formation) let the play run (`fouls::live_at_snap`).
    /// One man's chance to false start before a snap, before the count's
    /// share: his discipline and concentration with the talks' focus, a
    /// road crowd's noise, the crew, his tiredness and how well he knows the
    /// calls. Road teams jump 21% more often in real FBS conference games
    /// (1.28 a game against 1.06, cfbfastR 2023-24). Concentration joins
    /// discipline, and decides how much the noise gets to him (proposed, not
    /// confirmed).
    fn false_start_chance(&self, o: usize, i: usize, crowd: f64, crew: f64) -> f64 {
        let p = &self.sides[o].team.players[i];
        let tired = 1.0 - self.sides[o].energy[i];
        let level = self.s.rules.level;
        let talk = self.sides[o].pulse[i].focus20();
        let conc = (p.trait20(Attr::Concentration, level) + talk).clamp(1.0, 20.0);
        let focus = 0.6 * (self.crew.discipline(p, level) + talk).clamp(1.0, 20.0) + 0.4 * conc;
        FALSE_START
            * (1.6 - focus / 15.0).max(0.3)
            * (1.0 + 0.32 * crowd * clamp(1.5 - 0.05 * conc, 0.5, 1.5))
            * crew
            * (1.0 + tired)
            * (1.25 - 0.25 * p.knowledge)
    }

    /// How much the snap count on third and fourth down lifts the line's
    /// false starts at home (`CADENCE`, `CADENCE_COLLEGE`).
    fn cadence_share(&self) -> f64 {
        if self.s.rules.foul_book() == fouls::Fouls::Nfl { CADENCE } else { CADENCE_COLLEGE }
    }

    /// How much more the defense jumps on the quarterback's hard count: 1 to
    /// 2.5 on his football IQ and his hard-count tool (individual practice:
    /// the tool's points on his football IQ, a quarter of a step each), more
    /// when the plan targets snap guessers; a road crowd takes the silent
    /// share of it.
    fn hard_count(&self, o: usize, qb: usize, silent: f64) -> f64 {
        let qp = &self.sides[o].team.players[qb];
        let vs = self.sides[o].mem.plan.vs.hard_count;
        let count = 0.25 * qp.craft_vs(crate::craft::Craft::HardCount, self.rules().level, 0.0);
        let h = clamp(1.5 + 0.05 * (qp.trait20(Attr::FootballIq, self.s.rules.level) + count - 10.0), 1.0, 2.5)
            * (1.0 + 0.5 * vs);
        1.0 + (h - 1.0) * (1.0 - silent)
    }

    /// One defensive lineman's chance to jump before a snap: his discipline
    /// with the talks' focus, his anticipation, how he times the snap and
    /// the hard count (`hard`, 1 for none).
    fn jump_chance(&mut self, d: usize, i: usize, hard: f64, def_crew: f64) -> f64 {
        let level = self.s.rules.level;
        let p = &self.sides[d].team.players[i];
        // The best snap anticipators get off early, and now and then too
        // early (read against his level; proposed, not confirmed).
        let jump = clamp(1.0 + 0.04 * (p.trait20(Attr::Anticipation, level) - 10.0), 0.6, 1.5);
        // Times the snap (tendencies): a guesser jumps more, and a hard
        // count gets him most. A "no snap guessing" order he follows sets
        // him to 1.
        let guess = match p.orders.sets(crate::tendencies::Tend::SnapTiming) {
            Some(v)
                if self.rng.chance(crate::tendencies::obey_chance(
                    p.trait20(Attr::Discipline, level),
                    p.personality.coachability,
                    p.obey_trust(),
                    self.sides[d].team.staff.strictness,
                )) =>
            {
                v
            }
            // Fire (coach fire, item 3): past his own pitch he guesses the
            // count more.
            _ => (p.tend.get(crate::tendencies::Tend::SnapTiming) + self.sides[d].pulse[i].habits).clamp(1.0, 20.0),
        };
        let lean = (guess - crate::tendencies::MID) / 9.5;
        let guess = (1.0 + 1.1 * lean).max(0.1) * hard.same_powf(1.0 + 0.8 * lean.max(0.0)) / hard.max(1.0);
        // (0.0019 before tendencies: guessers are the less disciplined men
        // and a hard count now targets them, so 0.00172 kept the league's
        // offside where it was; 0.00172 before EG5, when jumps ran 12% short
        // of real on the first three downs; proposed, not confirmed.)
        let disc = (self.crew.discipline(p, level) + self.sides[d].pulse[i].focus20()).clamp(1.0, 20.0);
        0.00182 * (1.6 - disc / 15.0).max(0.3) * jump * hard * guess * def_crew
    }

    /// The fouls at a kick's snap (EG5, item 21): the kicking unit's false
    /// start, a jump by the other side and the play clock running out on the
    /// kicking unit (`KICK_FALSE_PUNT` and the rest). A false start, a delay
    /// and a jump into the neutral zone before the snap (encroachment under
    /// NFHS rules) are a dead ball with the down played again; a man
    /// offside at the snap is a live-ball foul and the kick plays on with
    /// the flag down. `unit` is the kicking side's men but the kicker,
    /// `front` the other side's, `kicker` the man a delay is booked on.
    fn kick_snap_foul(&mut self, kick: KickSnap, unit: &[usize], front: &[usize], kicker: usize) -> Option<SnapFlag> {
        let o = self.poss;
        let d = 1 - o;
        let crowd = self.home_crowd(o);
        let crew = self.crew.pre_snap * self.sides[o].team.prep.rules * self.sides[o].team.staff.flags;
        let def_crew = self.crew.pre_snap * self.sides[d].team.prep.rules * self.sides[d].team.staff.flags;
        let (share, jumps, delay) = match kick {
            KickSnap::Punt => (KICK_FALSE_PUNT, KICK_JUMP_PUNT, KICK_DELAY_PUNT),
            KickSnap::FieldGoal => (KICK_FALSE_FG, KICK_JUMP_FG, KICK_DELAY_FG),
            KickSnap::Try => (KICK_FALSE_FG, KICK_JUMP_TRY, KICK_DELAY_TRY),
        };
        for &i in unit {
            let chance = self.false_start_chance(o, i, crowd, crew) * share;
            if self.rng.chance(chance) {
                let id = self.sides[o].team.players[i].id;
                return Some(SnapFlag::Dead(Foul { kind: FoulKind::FalseStart, side: 0, player: id, at: self.x }));
            }
        }
        for &i in front {
            let chance = self.jump_chance(d, i, 1.0, def_crew) * jumps;
            if self.rng.chance(chance) {
                let id = self.sides[d].team.players[i].id;
                // Where he is when it is called, as on a scrimmage down
                // (`JUMP_EARLY`): in the neutral zone before the snap, a dead
                // ball; still there as the ball is snapped, offside and the
                // kick plays on. In high school any of it is encroachment.
                if self.s.rules.foul_book() == fouls::Fouls::Nfhs {
                    return Some(SnapFlag::Dead(Foul { kind: FoulKind::Offside, side: 1, player: id, at: self.x }));
                }
                if self.rng.chance(JUMP_EARLY) {
                    return Some(SnapFlag::Dead(Foul { kind: FoulKind::NeutralZone, side: 1, player: id, at: self.x }));
                }
                return Some(SnapFlag::Live(Foul { kind: FoulKind::Offside, side: 1, player: id, at: self.x }));
            }
        }
        let gm = self.sides[o].team.staff.game_management;
        let run = clamp(1.0 - 0.04 * (gm - super::rules::coach_norm(self.rules().level)), 0.6, 1.4);
        if self.rng.chance(delay * (1.0 + 0.52 * crowd) * crew * run) {
            // Your timeout rule (update 2, G4), as on a scrimmage down.
            if self.timeout_saves_delay(o) {
                self.sides[o].timeouts -= 1;
                self.running = false;
                let left = self.sides[o].timeouts;
                self.log(o, format!("Timeout to beat the play clock on the kick ({left} left)."));
                return None;
            }
            let id = self.sides[o].team.players[kicker].id;
            return Some(SnapFlag::Dead(Foul { kind: FoulKind::DelayOfGame, side: 0, player: id, at: self.x }));
        }
        None
    }

    /// The hard count on fourth and short (EG5, `GAMBIT`): a coach set to
    /// kick leaves his offense out first, its quarterback barking a hard
    /// count to draw the defense. A man who jumps gives the first down (a
    /// dead ball: no snap comes); a lineman of his own may flinch on it;
    /// otherwise the play clock runs out and he kicks from 5 yards back.
    /// Returns whether the down is played again.
    fn hard_count_gambit(&mut self, o: usize) -> bool {
        let gm = self.sides[o].team.staff.game_management;
        let norm = super::rules::coach_norm(self.rules().level);
        if !self.rng.chance(GAMBIT * clamp(1.0 + 0.06 * (gm - norm), 0.4, 1.6)) {
            return false;
        }
        let d = 1 - o;
        let crowd = self.home_crowd(o);
        let silent = 0.5 * crowd.min(1.0);
        let crew = self.crew.pre_snap * self.sides[o].team.prep.rules * self.sides[o].team.staff.flags;
        let def_crew = self.crew.pre_snap * self.sides[d].team.prep.rules * self.sides[d].team.staff.flags;
        let mut used = Vec::new();
        let line: Vec<usize> = self.sides[o]
            .pick(Position::OT, 2, &mut used)
            .into_iter()
            .chain(self.sides[o].pick(Position::IOL, 3, &mut used))
            .collect();
        let mut used = Vec::new();
        let front: Vec<usize> = self.sides[d]
            .pick(Position::EDGE, 2, &mut used)
            .into_iter()
            .chain(self.sides[d].pick(Position::DT, 2, &mut used))
            .collect();
        let qb = self.sides[o].depth.list(Position::QB).iter().copied().find(|&i| !self.sides[o].out[i]).unwrap_or(0);
        let hard = self.hard_count(o, qb, silent);
        let cadence = 1.0 + self.cadence_share() * (1.0 - silent);
        let mut foul = None;
        for &i in &line {
            let chance = self.false_start_chance(o, i, crowd, crew) * cadence;
            if self.rng.chance(chance) {
                let id = self.sides[o].team.players[i].id;
                foul = Some(Foul { kind: FoulKind::FalseStart, side: 0, player: id, at: self.x });
                break;
            }
        }
        if foul.is_none() {
            for &i in &front {
                let chance = self.jump_chance(d, i, hard, def_crew);
                if self.rng.chance(chance) {
                    let id = self.sides[d].team.players[i].id;
                    let kind = if self.s.rules.foul_book() == fouls::Fouls::Nfhs {
                        FoulKind::Offside
                    } else {
                        FoulKind::NeutralZone
                    };
                    foul = Some(Foul { kind, side: 1, player: id, at: self.x });
                    break;
                }
            }
        }
        let togo = self.togo;
        let qid = self.sides[o].team.players[qb].id;
        let foul = foul.unwrap_or(Foul { kind: FoulKind::DelayOfGame, side: 0, player: qid, at: self.x });
        let (kind, side, who) = (foul.kind, foul.side, foul.player);
        let mut r = self.new_record(PlayType::NoPlay);
        r.call = "hard count on fourth down".into();
        let mut r = self.no_play(r, foul);
        r.why = match (kind, side) {
            (FoulKind::DelayOfGame, _) => format!(
                "On fourth and {togo:.0} the offense stays out with a hard count to draw the defense; nobody jumps: \
                 delay of game, and the kick from 5 yards back."
            ),
            (_, 0) => format!(
                "On fourth and {togo:.0} the offense stays out with a hard count, and its own man jumps: {} on #{who}.",
                kind.name()
            ),
            _ => format!(
                "On fourth and {togo:.0} the hard count draws the defense: {} on #{who}{}.",
                kind.name(),
                if r.first_down { ", a first down" } else { "" }
            ),
        };
        self.stats.plays.push(r);
        // Five yards given up (his own man's flinch or the delay): no second
        // delay to back up the punt.
        self.kick_delay = side == 0;
        true
    }

    fn pre_snap_foul(&mut self, off: &[(ORole, usize)], def: &[(DSlot, usize)]) -> Option<Foul> {
        let o = self.poss;
        let crowd = self.home_crowd(o);
        let book = self.s.rules.foul_book();
        // The week's rules clinic (TR29) on each side.
        let crew = self.crew.pre_snap * self.sides[o].team.prep.rules * self.sides[o].team.staff.flags;
        let def_crew = self.crew.pre_snap * self.sides[1 - o].team.prep.rules * self.sides[1 - o].team.staff.flags;
        // The snap count on third and fourth down (EG5): the quarterback
        // varies it to draw the defense, and his own line jumps with it.
        // Real NFL 2021-25 false starts a snap: 0.013 on first and second
        // down, on third 0.0255 at home and 0.021 on the road, the same at
        // every distance: a road crowd puts the line on a silent count, so
        // half of it goes (proposed, not confirmed).
        let silent = 0.5 * crowd.min(1.0);
        let cadence = if self.down >= 3 { 1.0 + self.cadence_share() * (1.0 - silent) } else { 1.0 };
        for &(r, i) in off {
            if !(r.is_line() || r.is_receiver()) {
                continue;
            }
            let chance = self.false_start_chance(o, i, crowd, crew) * cadence;
            if self.rng.chance(chance) {
                let id = self.sides[o].team.players[i].id;
                return Some(Foul { kind: FoulKind::FalseStart, side: 0, player: id, at: self.x });
            }
        }
        let qb = off.iter().find(|x| x.0 == ORole::QB).map(|x| x.1).unwrap_or(0);
        // The hard count on third and fourth down: a smart quarterback
        // draws the defense offside (proposed, not confirmed); a road crowd
        // takes half of it, as for his own line. (It was only on third and
        // fourth and short: real NFL jumps a snap run 0.007 on first and
        // second down and 0.013 on third at every distance, EG5.)
        // Against a front of snap guessers the plan uses it on more downs
        // (tendencies topic 4.4).
        let vs = self.sides[o].mem.plan.vs.hard_count;
        let hard = if self.down >= 3 || vs > 0.0 && self.togo <= 3.0 { self.hard_count(o, qb, silent) } else { 1.0 };
        for &(s, i) in def {
            if !s.is_line() {
                continue;
            }
            let chance = self.jump_chance(1 - o, i, hard, def_crew);
            if self.rng.chance(chance) {
                let p = &self.sides[1 - o].team.players[i];
                // Where he is when it is called (EG5): still in the neutral
                // zone as the snap comes, offside and a live ball (the NFL
                // and college); in it before the snap, drawing a flinch or
                // a touch, a neutral zone infraction or encroachment and a
                // dead ball, more often on a hard count he jumped (real NFL
                // 2021-25: 0.38 of 0.61 flagged jumps a team game were
                // offside). In high school any of it is encroachment, dead.
                let early = if hard > 1.0 { JUMP_EARLY_HARD } else { JUMP_EARLY };
                let kind = if book != super::fouls::Fouls::Nfhs && self.rng.chance(early) {
                    FoulKind::NeutralZone
                } else {
                    FoulKind::Offside
                };
                return Some(Foul { kind, side: 1, player: p.id, at: self.x });
            }
        }
        // The defense's twelfth man (EG5, item 28; real NFL 0.083 flagged a
        // team game): a substitution gone wrong, more often against a
        // no-huddle offense and from a defense that knows its calls less.
        // Half are caught before the snap, a dead ball; half are on the
        // field when it comes (real 51%), a live ball.
        let dknow =
            def.iter().map(|x| self.sides[1 - o].team.players[x.1].knowledge).sum::<f64>() / def.len().max(1) as f64;
        let twelve = TWELVE_MEN * def_crew * (1.3 - 0.3 * dknow) * if self.no_huddle { 1.8 } else { 1.0 };
        if self.rng.chance(twelve) {
            let id = def.first().map(|x| self.sides[1 - o].team.players[x.1].id).unwrap_or(0);
            return Some(Foul { kind: FoulKind::TooManyMen, side: 1, player: id, at: self.x });
        }
        // Delay of game: the play clock runs out on the pre-snap work, the
        // most of it on third down, when the defense disguises late and the
        // quarterback checks (real NFL 2021-25 a snap: 0.0014 on first down,
        // 0.0022 on second, 0.0053 on third; it ran 0.003 on each). Road
        // delays: 34% more (0.34 a game against 0.26).
        let by_down = match self.down {
            1 => 0.7,
            2 => 1.1,
            _ => 2.6,
        };
        // His Football IQ is read about his league's typical starter, on the
        // NFL's scale (EG5: on the raw rating college quarterbacks took 50%
        // more delays a snap than real, FBS 2023-24 against the NFL).
        let qp = &self.sides[o].team.players[qb];
        let ts = |lv: Level, l| roster_fit::typical_passer(lv, l, Attr::FootballIq);
        let league = self.sides[o].team.league.as_deref();
        let fiq = qp.a(Attr::FootballIq) - ts(self.rules().level, league) + ts(Level::NFL, None);
        if self.rng.chance(DELAY * by_down * (1.3 - fiq / 120.0) * (1.0 + 0.52 * crowd) * crew) {
            // Your timeout rule (update 2, G4): a timeout instead of five
            // yards when the rule leaves one to spend.
            if self.timeout_saves_delay(o) {
                self.sides[o].timeouts -= 1;
                self.running = false;
                let left = self.sides[o].timeouts;
                self.log(o, format!("Timeout to beat the play clock ({left} left)."));
                return None;
            }
            return Some(Foul { kind: FoulKind::DelayOfGame, side: 0, player: qp.id, at: self.x });
        }
        // Illegal formation stands for every 5-yard offensive alignment foul
        // at the snap (formation, shifts, motion, the offense's offside and
        // its twelfth man): real NFL 0.353 flagged a team game together on
        // scrimmage plays, 0.224 accepted (2021-25, EG5), a live ball. False
        // starts ran a fifth high, delay a quarter low. Lining up right is
        // the quarterback's and the line's football IQ (proposed, not
        // confirmed).
        let callers: Vec<f64> = off
            .iter()
            .filter(|x| x.0.is_line() || x.0 == ORole::QB)
            .map(|x| self.sides[o].team.players[x.1].a(Attr::FootballIq))
            .collect();
        let line_iq = callers.iter().sum::<f64>() / callers.len().max(1) as f64;
        let align = clamp(1.0 - 0.008 * (line_iq - 60.0), 0.6, 1.4);
        if self.rng.chance(FORMATION * crew * (1.3 - qp.knowledge * 0.3) * align) {
            let id =
                off.iter().find(|x| x.0.is_receiver()).map(|x| self.sides[o].team.players[x.1].id).unwrap_or(qp.id);
            return Some(Foul { kind: FoulKind::IllegalFormation, side: 0, player: id, at: self.x });
        }
        None
    }

    fn snap_play(&mut self, two_point: bool) -> PlayRecord {
        self.snap_play_as(two_point, None)
    }

    /// A snap with the call held to a run or a pass (`run`), as a practice
    /// period asks for: inside run is all runs, seven on seven all passes.
    fn snap_play_as(&mut self, two_point: bool, run: Option<bool>) -> PlayRecord {
        let o = self.poss;
        self.kick_delay = false;
        let sit = self.situation();
        let staff_o = self.sides[o].team.staff;
        let staff_d = self.sides[1 - o].team.staff;
        let has_fb = self.sides[o].depth.list(Position::RB).len() >= 2;
        let te_count = self.sides[o].depth.list(Position::TE).iter().filter(|&&i| !self.sides[o].out[i]).count();
        let qb = self.sides[o].depth.list(Position::QB).iter().copied().find(|&i| !self.sides[o].out[i]);
        let qb_threat = qb.map_or(0.0, |i| qb_run(&self.sides[o].team.players[i]));
        let level = self.s.rules.level;
        let league = self.sides[o].team.league.as_deref();
        let legs = qb.map_or(0.0, |i| qb_legs(&self.sides[o].team.players[i], level, league));
        let ctx = calling::OffCtx {
            has_fb,
            te_count,
            qb_run: qb_threat,
            qb_legs: legs,
            level: self.rules().level,
            plan: self.sides[o].team.plan().0,
            designs: calling::sheet_designs(&self.sides[o].team.prep),
            burner: self.sides[o].burner_lean(),
            shots: self.sides[o].shots_lean(),
            lean: self.sides[o].lean(),
            players: self.rules().code.players,
            fit: self.off_fit(&sit),
            kill: qb.map_or(0.0, |i| {
                let side = &self.sides[o];
                kill_share(side.team, &side.team.players[i], side.checks, side.mem.two_high(), self.home_crowd(o))
            }),
            shaken: self.shaken(o, qb),
        };
        let mut call = calling::call_offense(&staff_o, &self.sides[o].mem, &sit, &ctx, &mut self.rng);
        // Your four-minute plan (update 2, G4): run it out, or keep
        // attacking.
        let run = run.or_else(|| {
            let four = self.ctl.as_ref().filter(|c| c.team == o)?.prep.four;
            if !super::sheet::four_minute(&sit) || sit.hurry() || two_point {
                return None;
            }
            match four {
                live::FourMinute::RunItOut if !call.kind.is_run() && self.rng.chance(0.6) => Some(true),
                live::FourMinute::KeepAttacking if call.kind.is_run() && self.rng.chance(0.35) => Some(false),
                _ => None,
            }
        });
        if let Some(want) = run {
            for _ in 0..8 {
                if call.kind.is_run() == want {
                    break;
                }
                call = calling::call_offense(&staff_o, &self.sides[o].mem, &sit, &ctx, &mut self.rng);
            }
        }
        // Your call sheet (section 6b; update 2, G7-G13): the coordinator
        // calls the week's plays for the situation, run or pass as he read
        // it, the opening script in order, by the hash, the bad-weather
        // version in bad weather.
        if !self.sides[o].card.sheet.is_empty() {
            let sctx = super::sheet::Ctx {
                scripted: self.sides[o].scripted[0],
                hash: super::sheet::hash_of(self.ball_y),
                wet: self.bad_weather(),
                two_point,
                hurry: sit.hurry(),
                forced: run.is_some(),
                no_qb_runs: self.sides[o].team.prep.keep.qb_runs < 0,
            };
            let side = &self.sides[o];
            let again = |rng: &mut Rng| calling::call_offense(&staff_o, &side.mem, &sit, &ctx, rng);
            let fake = |f: &Formation, i: usize| calling::sheet_fake_chance(&staff_o, &side.mem, &sit, &ctx, f, i);
            if let Some((c, _)) = super::sheet::off_call(&side.card, &sit, &call, fake, sctx, &mut self.rng, again) {
                call = c;
            }
        }
        if two_point && matches!(call.kind, PlayKind::Pass(_)) && self.rng.chance(0.3) {
            call.kind = PlayKind::Pass(0);
        }
        // Your offense (topic 4): the play caller's call stands, or yours.
        if self.user_is(o) {
            if matches!(self.probe, Some(Ask::Snap) | Some(Ask::Pat)) {
                let ask = self.probe.unwrap_or(Ask::Snap);
                let mut p = self.pending(ask);
                p.staff_off = Some(call);
                p.staff_two = two_point;
                p.off_options = self.off_options(&sit, &ctx, &call);
                self.look_cards(&mut p);
                self.hold(p);
                return PlayRecord::new(0, self.quarter, self.clock, o, PlayType::NoPlay);
            }
            let yours = match &self.snap_input {
                Some(Input::Call { offense: Some(c), .. }) | Some(Input::Pat { offense: Some(c), .. }) => Some(*c),
                _ => None,
            };
            if let Some(mut c) = yours {
                let sheet = self.off_options(&sit, &ctx, &call);
                let on_sheet = (call.kind == c.kind && call.formation.personnel == c.formation.personnel)
                    || sheet.iter().any(|x| x.kind == c.kind && x.formation.personnel == c.formation.personnel)
                    || self.sides[o].card.practised(c.kind, c.formation.personnel);
                self.mark.0 = true;
                self.mark.2 = !on_sheet;
                self.mark.3 = call.describe();
                c.why = if on_sheet { "your call" } else { "your call, off this week's sheet" };
                call = c;
            }
        }
        // The other leagues' sets (X7): the CFL's twelfth man is a fifth
        // receiver, arena football plays a back and three receivers.
        call.formation.personnel = call.formation.personnel.for_players(self.rules().code.players);
        // Your defense: what they sent on is all you see before you call.
        let dinput = if self.user_is(1 - o) { self.ask_defense() } else { None };
        self.settle_offers(1 - o, false, !matches!(dinput, Some(Input::Call { .. })), true);
        let qb_watch = qb.map_or(0.0, |i| qb_spy(&self.sides[o].team.players[i]));
        let hitter = self.sides[1 - o].safety_hitter(self.rules().level);
        let heavy = self.sides[1 - o].blitz_lean(self.rules().level);
        let mut dctx = calling::DefCtx {
            qb_run: qb_watch,
            hitter,
            heavy,
            fit: self.def_fit(),
            shaken: ctx.shaken,
            ..Default::default()
        };
        // Our call words in their hands (update 2, G5): someone who left
        // with them reads the call like a tell.
        let leak = self.sides[o].team.prep.leak[0];
        if leak > 0.0 && self.rng.chance(leak) {
            dctx.tip = if call.kind.is_run() { -1.0 } else { 1.0 };
        }
        self.sides[1 - o].mem.opp_series = self.stats.team[o].drives as u16;
        let mut dcall =
            calling::call_defense(&staff_d, &self.sides[1 - o].mem, &sit, &call.formation, &dctx, &mut self.rng);
        // Your defensive call sheet (update 2, G8), inside the
        // coordinator's own read of the snap.
        self.def_script = false;
        if !self.sides[1 - o].card.dsheet.is_empty() {
            let dctx_sheet = super::sheet::DefCtx {
                wet: self.bad_weather(),
                two_point,
                scripted: self.sides[1 - o].scripted[1],
                tipped: dctx.tip != 0.0,
                stand: Standing::on(&self.sides[1 - o].mem.plan, call.formation.personnel, &sit),
            };
            let side = &self.sides[1 - o];
            let formation = call.formation;
            let again = |rng: &mut Rng| calling::call_defense(&staff_d, &side.mem, &sit, &formation, &dctx, rng);
            if let Some((c, scripted)) =
                super::sheet::def_call(&side.card, &sit, &dcall, dctx_sheet, &mut self.rng, again)
            {
                dcall = c;
                self.def_script = scripted;
            }
        }
        let leak = self.sides[1 - o].team.prep.leak[1];
        if leak > 0.0 && self.rng.chance(leak) {
            dcall.disguise = false;
        }
        if self.user_is(1 - o) {
            match self.your_defense(&sit, &call, dcall, dinput, qb_watch) {
                Some(dc) => dcall = dc,
                None => return PlayRecord::new(0, self.quarter, self.clock, o, PlayType::NoPlay),
            }
        }
        self.run_scrimmage_call(call, Some(dcall))
    }

    /// Your defense's turn on a snap (game day topic 4): a timeout, a plan
    /// change or a word first; then your call, the staff's, or None when
    /// the game stops here for you.
    fn ask_defense(&mut self) -> Option<Input> {
        let d = 1 - self.poss;
        let mut again = false;
        loop {
            match self.ask(Ask::Defense, again) {
                Some(Input::Timeout) => self.user_timeout(d),
                Some(Input::Plan(pc)) => self.apply_plan(d, pc),
                Some(Input::Word { id, pick }) => self.your_word(d, id, pick, 1.0),
                Some(Input::Said { id, pick, share }) => self.your_word(d, id, pick, share),
                Some(Input::BenchFlag) => self.bench_flag(d),
                Some(Input::Ball { id, how }) => self.your_ball(d, id, how),
                Some(Input::Lineup(c)) => self.your_change(d, c, true),
                Some(Input::Tempo(_)) => {}
                other => return other,
            }
            again = true;
        }
    }

    /// The defense's call on a snap of your defense, from what
    /// [`ask_defense`](Self::ask_defense) brought: the staff's `dcall`
    /// held for you when the game stops here (None), or your own call,
    /// marked yours (off this week's sheet when it is), or the staff's.
    fn your_defense(
        &mut self,
        sit: &Situation,
        call: &OffCall,
        dcall: DefCall,
        dinput: Option<Input>,
        qb_watch: f64,
    ) -> Option<DefCall> {
        let d = 1 - self.poss;
        if self.probe == Some(Ask::Defense) {
            let mut p = self.pending(Ask::Defense);
            p.staff_def = Some(dcall);
            p.their_personnel = Some(call.formation.personnel);
            p.def_options = self.def_options(sit, call, &dcall, qb_watch);
            self.hold(p);
            return None;
        }
        if let Some(Input::Call { defense: Some(mut dc), .. }) = dinput {
            let sheet = self.def_options(sit, call, &dcall, qb_watch);
            let on_sheet = (dcall.coverage == dc.coverage && dcall.pressure == dc.pressure)
                || sheet.iter().any(|x| x.coverage == dc.coverage && x.pressure == dc.pressure)
                || self.sides[d].card.dpractised(dc.coverage, dc.pressure);
            self.mark.1 = true;
            self.mark.2 |= !on_sheet;
            self.mark.3 = dcall.describe();
            self.def_script = false;
            // Where the strong safety plays in your call is your staff's
            // word, as its own call has it or on its own keyed draw.
            dc.down = if dc.coverage == dcall.coverage {
                dcall.down
            } else {
                let side = &self.sides[d];
                let dctx = calling::DefCtx { hitter: side.safety_hitter(self.rules().level), ..Default::default() };
                let p = calling::safety_down(&side.team.staff, &side.mem, sit, &call.formation, &dctx);
                Rng::new((self.s.seed as u32) ^ self.n.wrapping_mul(0x9E37_79B1) ^ 0x05AF_E7D0).chance(p)
            };
            return Some(dc);
        }
        Some(dcall)
    }

    /// Who works a drill's rep (practice drills), from the men the call put
    /// on the field. A 7-on-7 is everyone but the two lines. A pass-rush
    /// one-on-one is one of the line against one of the front, a tackle
    /// against an edge and the guards and center against the tackles, each
    /// blocker in turn and each facing the next rusher every time round; a
    /// receiver's is a wide receiver against a corner (a slot against the
    /// nickel or a safety) two reps in three, a tight end or a back against
    /// a linebacker or the strong safety the third.
    fn drill_lineup(&self, off: &mut Vec<(ORole, usize)>, def: &mut Vec<(DSlot, usize)>) {
        let k = self.drill_rep as usize;
        let qb = off.iter().find(|x| x.0 == ORole::QB).copied();
        // One man of `a` against one of `b`, each in turn.
        let pair = |a: &[(ORole, usize)], b: &[(DSlot, usize)], k: usize| {
            let (i, round) = (k % a.len(), k / a.len());
            (a[i], b[(i + round) % b.len()])
        };
        match self.drill {
            Drill::Team => {}
            Drill::Seven => {
                off.retain(|x| !x.0.is_line());
                def.retain(|x| !x.0.is_line());
            }
            Drill::PassRush => {
                let line: Vec<(ORole, usize)> = off.iter().filter(|x| x.0.is_line()).copied().collect();
                let front: Vec<(DSlot, usize)> = def.iter().filter(|x| x.0.is_line()).copied().collect();
                let (Some(qb), false, false) = (qb, line.is_empty(), front.is_empty()) else { return };
                let b = line[k % line.len()];
                let tackle = matches!(b.0, ORole::LT | ORole::RT);
                let mut pool: Vec<(DSlot, usize)> =
                    front.iter().filter(|x| matches!(x.0, DSlot::LE | DSlot::RE) == tackle).copied().collect();
                if pool.is_empty() {
                    pool = front;
                }
                let d = pool[(k % line.len() + k / line.len()) % pool.len()];
                *off = vec![qb, b];
                *def = vec![d];
            }
            Drill::Routes => {
                let Some(qb) = qb else { return };
                let wide = |r: ORole| matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3);
                let slot = |r: ORole| matches!(r, ORole::Slot | ORole::Slot2 | ORole::Slot3);
                let wrs: Vec<(ORole, usize)> = off.iter().filter(|x| wide(x.0)).copied().collect();
                let backs: Vec<(ORole, usize)> = off
                    .iter()
                    .filter(|x| x.0.is_back() || matches!(x.0, ORole::TE | ORole::TE2 | ORole::TE3))
                    .copied()
                    .collect();
                let dbs: Vec<(DSlot, usize)> = def.iter().filter(|x| x.0.is_db()).copied().collect();
                let corners: Vec<(DSlot, usize)> =
                    dbs.iter().filter(|x| matches!(x.0, DSlot::CBL | DSlot::CBR)).copied().collect();
                let inside: Vec<(DSlot, usize)> =
                    dbs.iter().filter(|x| !matches!(x.0, DSlot::CBL | DSlot::CBR)).copied().collect();
                let lbs: Vec<(DSlot, usize)> =
                    def.iter().filter(|x| x.0.is_lb() || x.0 == DSlot::SS).copied().collect();
                let backs_turn = k % 3 == 2 && !backs.is_empty() && !lbs.is_empty();
                let (r, d) = if backs_turn {
                    pair(&backs, &lbs, k / 3)
                } else if !wrs.is_empty() && !dbs.is_empty() {
                    let (r, _) = pair(&wrs, &dbs, k - k / 3);
                    let pool = if slot(r.0) && !inside.is_empty() {
                        &inside
                    } else if !corners.is_empty() {
                        &corners
                    } else {
                        &dbs
                    };
                    let (_, d) = pair(&wrs, pool, k - k / 3);
                    (r, d)
                } else {
                    return;
                };
                *off = vec![qb, r];
                *def = vec![d];
            }
        }
    }

    fn run_scrimmage_call(&mut self, mut call: OffCall, dcall: Option<DefCall>) -> PlayRecord {
        let o = self.poss;
        let d = 1 - o;
        let sit = self.situation();
        // The scripts move on only when their call is run (an audible
        // still used it; a foul before the snap did not).
        let from_script = call.why == "the opening script";
        let def_script = std::mem::take(&mut self.def_script);
        // A fake punt brings its own two units (`fake_punt_play`).
        let fake = self.fake.take();
        let fake_kick = std::mem::take(&mut self.fake_kick) && fake.is_some();
        call.formation.personnel = call.formation.personnel.for_players(self.rules().code.players);
        // The half's last snap (engine gaps items 15 and 16): no snap can
        // follow, so there is no clock to save (no routes bent to the
        // sideline, no carrier heading out of bounds) and no check at the
        // line out of the call.
        let last =
            !self.trying && !self.ot && (self.quarter == 2 || self.quarter == 4) && self.half_left() <= LAST_SNAP;
        let mut dcall =
            self.legal_defense(dcall.unwrap_or(DefCall::new(DefPersonnel::Base, Coverage::Cover3, Pressure::Four)));
        // A drill (practice drills) is a throw from the shotgun with nobody
        // rushing: no run, no screen with nobody to block for it.
        if self.drill != Drill::Team {
            dcall.pressure = Pressure::Four;
            if !matches!(call.kind, PlayKind::Pass(c) if pass_concept(c).drop != Drop::Screen) {
                call.kind = PlayKind::Pass(calling::quick_check(sit.togo));
                call.alt = None;
            }
            call.formation.backfield = Backfield::Shotgun;
        }
        self.sides[d].frozen = self.no_huddle;
        self.ready_sides(&sit);
        let (off, def) = match &fake {
            Some((off, def, _)) => (off.clone(), def.clone()),
            None => {
                // Whoever made the call, the option and the rocket toss go
                // off in their own look (`option_look`).
                calling::option_look(&mut call);
                let (mut off, mut def) = self.lineup(&call, &dcall);
                self.settle_look(&mut call, &dcall, &mut off, &mut def);
                self.drill_lineup(&mut off, &mut def);
                (off, def)
            }
        };
        for side in self.sides.iter_mut() {
            side.scrimmage = false;
        }
        self.sides[d].frozen = false;
        // The defense's plan keeps your word (the promises on usage): a
        // stunt with the man you promised to free up, a blitz with the man
        // you promised to send. Never on a call you made yourself, and only
        // for a team whose plan holds one (no AI team's does).
        let keep_d =
            if fake.is_none() && !self.mark.1 { self.keep_defense(&mut dcall, &def) } else { KeepSnap::default() };
        for &(_, i) in &off {
            self.sides[o].snaps[i] = self.sides[o].snaps[i].saturating_add(1);
        }
        self.sides[d].last_on.iter_mut().for_each(|x| *x = false);
        for &(_, i) in &def {
            self.sides[d].snaps[i] = self.sides[d].snaps[i].saturating_add(1);
            self.sides[d].last_on[i] = true;
        }
        // Before the snap (plays and tactics topic 3): the quarterback reads
        // the numbers in the box and the shell, as far as his coach lets him
        // act on it (3.3): no freedom, a two-play "kill" call, or full
        // audibles. Trust grows with experience; a strict coach gives less.
        let qb = off.iter().find(|x| x.0 == ORole::QB).map(|x| x.1).unwrap_or(0);
        let qp = &self.sides[o].team.players[qb];
        let (freedom, sees) = at_the_line(self.sides[o].team, qp, self.home_crowd(o));
        let freedom_level = if freedom >= FULL_FREEDOM {
            3
        } else if freedom >= KILL_FREEDOM {
            2
        } else {
            1
        };
        let iq = 0.5 * qp.a(Attr::PlayRecognition) + 0.5 * qp.a(Attr::FootballIq);
        // His read of the shell: a disguise fools him unless he out-thinks
        // the secondary (3.5).
        let db_iq = def
            .iter()
            .filter(|(s, _)| s.is_db())
            // Late rotation (individual practice): a safety who turns his
            // disguise late shows the true shell the flaw sooner.
            .map(|&(s, i)| {
                let p = &self.sides[d].team.players[i];
                let late = if matches!(s, DSlot::FS | DSlot::SS) {
                    p.craft_vs(crate::craft::Craft::LateRotation, self.rules().level, 0.0)
                } else {
                    0.0
                };
                p.a(Attr::Disguise) + late
            })
            .sum::<f64>()
            / def.iter().filter(|(s, _)| s.is_db()).count().max(1) as f64;
        let fooled =
            dcall.disguise && dcall.coverage.high() < 2 && !self.rng.chance(clamp(0.5 + 0.02 * (iq - db_iq), 0.1, 0.9));
        // What he takes the shell for: a disguise that fools him looks like
        // two deep, with the strong safety out of the box he counts.
        let sees_two = dcall.coverage.high() == 2 || fooled;
        let box_n = def.iter().filter(|(s, _)| s.is_line() || s.is_lb() || *s == DSlot::SS && !sees_two).count() as i32;
        let blockers =
            5 + off.iter().filter(|x| matches!(x.0, ORole::TE | ORole::TE2 | ORole::TE3 | ORole::FB)).count() as i32;
        let numbers = box_n - blockers;
        let noise = line_noise(self.home_crowd(o));
        let mut audible = false;
        let mut checked_out = None;
        // A drill is the call it was set up as: no check to a run.
        if !sit.hurry() && !last && call.kind != PlayKind::Kneel && fake.is_none() && self.drill == Drill::Team {
            let run_called = matches!(call.kind, PlayKind::Run(_));
            let pass_called = matches!(call.kind, PlayKind::Pass(c) if pass_concept(c).depth != PassDepth::Screen);
            // Run into a loaded box, or throw against a light one with two deep.
            // A defense is meant to be one up against the run (an extra
            // man the back must beat); two up is a loaded box.
            // The quarterback's checks this week (update 2, G19): the first
            // two are on unless switched off, the last two off unless on.
            let checks = self.sides[o].checks;
            let on = |b: u8| (checks >> b) & 1 == 1;
            // Protecting a lead late, or with the game won, he stays with
            // the run whatever the box (the clock is the point; minor bug
            // 142: checks to a pass took NFL teams up 28+ to 33% passes in
            // the fourth quarter, real 28%; proposed, not confirmed).
            let keep_run = sit.quarter >= 4 && sit.score_diff > 0 && (sit.half_left <= 300.0 || sit.ease >= 0.5);
            let want = if !on(0) && run_called && numbers >= 2 && sit.togo > 2.0 && !keep_run {
                Some(true)
            } else if !on(1) && pass_called && numbers <= -1 && sees_two && sit.togo <= 6.0 {
                Some(false)
            } else if on(2)
                && run_called
                && dcall.coverage == Coverage::Cover0
                && !fooled
                && sit.togo > 2.0
                && !keep_run
            {
                Some(true)
            } else if on(3) && pass_called && calling::kill_down(&sit) && sees_two && numbers <= 0 {
                Some(false)
            } else {
                None
            };
            if let Some(to_pass) = want
                && self.rng.chance(sees)
            {
                let alt = call.alt.filter(|a| matches!(a, PlayKind::Pass(_)) == to_pass);
                let new = if freedom >= KILL_FREEDOM && alt.is_some() {
                    alt
                } else if freedom >= FULL_FREEDOM {
                    Some(if to_pass {
                        PlayKind::Pass(calling::quick_check(sit.togo))
                    } else {
                        PlayKind::Run(RunConcept::InsideZone)
                    })
                } else {
                    None
                };
                if let Some(k) = new {
                    call.kind = k;
                    audible = true;
                    checked_out = self.look_after_check(&mut call, &off);
                }
            }
        }
        let fam = call.family();
        // Run or pass, as his defense guesses it from the look (`guess`).
        self.guessed = super::guess::Guess::common(self.sides[d].mem.opp_scheme, &sit, &call.formation);
        let belief_run = self.guessed.against(&self.sides[d].mem, &call.formation).belief();
        let mut r = self.new_record(match call.kind {
            PlayKind::Run(_) | PlayKind::Rpo(..) => PlayType::Run,
            PlayKind::Pass(_) => PlayType::Pass,
            PlayKind::Kneel => PlayType::Kneel,
            PlayKind::Spike => PlayType::Spike,
        });
        r.call = format!(
            "{} {} {} {}{}",
            call.formation.personnel.name(),
            match call.formation.backfield {
                Backfield::Shotgun => "gun",
                Backfield::Pistol => "pistol",
                Backfield::UnderCenter => "under center",
            },
            call.formation.set.name(),
            call.describe(),
            if audible { " (audible)" } else { "" }
        );
        r.call_why = if audible {
            if call.kind.is_pass() {
                "the quarterback saw a loaded box and checked to a throw"
            } else {
                "the quarterback saw a light box and checked to a run"
            }
        } else {
            call.why
        };
        r.defense_call = dcall.describe();
        r.families = [1 + fam as u8, 1 + dcall.coverage.family() as u8];
        r.dpers = 1 + dcall.personnel as u8;
        if fake.is_none() && call.kind != PlayKind::Kneel {
            r.freedom = freedom_level;
            r.excuse = Excuse::of(&sit);
        }
        let mark = std::mem::take(&mut self.mark);
        r.yours = mark.0 as u8 | (mark.1 as u8) << 1;
        r.off_sheet = mark.2;
        r.staff_call = mark.3;
        r.personnel = call.formation.personnel.name().into();
        r.under_center = call.formation.backfield == Backfield::UnderCenter;
        r.blitz = dcall.pressure.extra() > 0;
        r.coverage_man = dcall.coverage.is_man();
        // A foul before the snap kills the play; one at the snap is a
        // live-ball foul and the play runs with the flag down (EG5: the
        // defense's offside in the NFL and college, its twelfth man, the
        // offense's formation), the offended team taking the better.
        let mut at_snap = None;
        if !matches!(call.kind, PlayKind::Kneel)
            && let Some(f) = self.pre_snap_foul(&off, &def)
        {
            let live = fouls::live_at_snap(self.s.rules.foul_book(), f.kind)
                && !(f.kind == FoulKind::TooManyMen && self.rng.chance(TWELVE_DEAD));
            if !live {
                return self.no_play(r, f);
            }
            at_snap = Some(f);
        }
        if from_script {
            self.sides[o].scripted[0] += 1;
        }
        if def_script {
            self.sides[d].scripted[1] += 1;
        }
        // The labels are fixed text, so they are borrowed, not copied; the
        // fallback is written only when no label matches (the same text).
        let labels: Vec<(u32, &'static str)> = off
            .iter()
            .map(|&(rl, i)| (self.sides[o].team.players[i].id, scrimmage::orole_label(rl)))
            .chain(def.iter().map(|&(s, i)| (self.sides[d].team.players[i].id, s.label())))
            .collect();
        let label = |id: u32| {
            labels.iter().find(|l| l.0 == id).map(|l| format!("{} #{}", l.1, id)).unwrap_or_else(|| format!("#{id}"))
        };
        // A man playing hurt loses what his injury limits (update 3, F7:
        // `sim::hampered`, read in `run_snap`), not a flat cut.
        // The words the staff gives before this snap (yours were given at
        // the call). The talks no longer ride on the momentum edge: their
        // fire works by the kind of work, read in `run_snap` (coach fire,
        // `sim::Agent::fire_up`).
        self.settle_words();
        self.settle_balls();
        for side in self.sides.iter_mut() {
            for x in &side.waits {
                side.pulse[x.man].sour = if super::wants_ball::forced() == 4 { 0.0 } else { x.sour() };
            }
        }
        let mut hurt_edge_o: Vec<f64> =
            self.sides[o].edge.iter().zip(&self.sides[o].form).map(|(e, f)| e + f).collect();
        let mut hurt_edge_d: Vec<f64> =
            self.sides[d].edge.iter().zip(&self.sides[d].form).map(|(e, f)| e + f).collect();
        // A man at a spot he doesn't know plays below his rating there (3.3);
        // the punt units' jobs are their own. A man new to his job reads
        // later and busts more until he is listed there (L1).
        let mut new_job = vec![0f32; self.sides[d].team.players.len()];
        let flex = call.formation.personnel == Personnel::Flex;
        if fake.is_none() {
            for &(rl, i) in &off {
                hurt_edge_o[i] -= self.sides[o].unfamiliar(i, spot_in(flex, rl));
            }
            for &(sl, i) in &def {
                hurt_edge_d[i] -= self.sides[d].unfamiliar(i, dslot_spot(sl));
                new_job[i] = self.sides[d].new_to_job(i, dslot_spot(sl)) as f32;
            }
        }
        // An emergency (3.6): a man from another position group, when his
        // own group is out of bodies. Tight ends at fullback and corners at
        // receiver (or the other way) are no emergency (3.4, 3.5), nor is a
        // high school two-way player his coach listed there (3.10).
        let stranger = |side: &Side, i: usize, sp: Spot| {
            !same_group(side.team.players[i].position, sp) && !side.depth.list(sp.position()).contains(&i)
        };
        r.emergency = fake.is_none()
            && (off.iter().any(|&(rl, i)| stranger(&self.sides[o], i, spot_in(flex, rl)))
                || def.iter().any(|&(sl, i)| stranger(&self.sides[d], i, dslot_spot(sl))));
        let crowd = self.home_crowd(o);
        // What he knows of the coverage before the snap (topic 3): his own
        // read, a disguise that fooled him, and motion against man (the
        // defender follows his man across unless the coordinator bumps).
        let mut pre_read = if fooled { 0.0 } else { clamp((iq - 45.0) / 50.0, 0.0, 1.0) * noise };
        if call.formation.motion == Motion::Across
            && dcall.coverage.is_man()
            && !self.rng.chance(0.15 + 0.02 * self.sides[d].team.staff.defense.reading)
        {
            // What motion shows him: his recognition against the
            // secondary's disguise (proposed, not confirmed).
            let shows = clamp(1.0 + 0.01 * (self.sides[o].team.players[qb].a(Attr::PlayRecognition) - db_iq), 0.5, 1.5);
            pre_read = (pre_read + 0.35 * shows).min(1.0);
        }
        let book = sit.book();
        let pass_rate = tables::real_pass_rate(sit.down, sit.togo, sit.score_diff, sit.quarter, sit.half_left, book);
        let tac = scrimmage::Tactics {
            belief_run,
            sure: 1.0,
            study: self.sides[d].team.staff.film_study,
            pre_read,
            fooled,
            bracket: self.second_man(d, r.yours & 2 != 0),
            expects: super::repeat::expected(&self.sides[d].mem, &self.sides[d].team.staff.defense),
            burner: self.sides[d].mem.plan.burner,
            fear: self.sides[d].mem.plan.fear,
            help_on: self.sides[o].mem.plan.help_on,
            chem: self.sides[o].team.line_chem,
            novelty: self.sides[o].team.novelty[fam as usize],
            family: fam,
            // Linemen downfield on a pass: NFL one yard, NCAA three (Texas
            // and Massachusetts high schools on its book), NFHS two.
            downfield: super::fouls::downfield(self.s.rules.foul_book()),
            // A call off the week's sheet was barely practiced: more
            // mental errors on it (game day topic 4; proposed, not
            // confirmed: as much as a third more of a plan to learn).
            load: [
                self.sides[o].team.plan().1 + if r.off_sheet && r.yours & 1 != 0 { 0.35 } else { 0.0 },
                self.sides[d].team.plan().1 + if r.off_sheet && r.yours & 2 != 0 { 0.35 } else { 0.0 },
            ],
            double_moves: self.sides[o].mem.plan.vs.double_moves,
            learn: [self.sides[o].team.prep.learn[0], self.sides[d].team.prep.learn[1]],
            keep: {
                let mut k = keep_d;
                if fake.is_none() && r.yours & 1 == 0 {
                    self.keep_offense(&mut k, &off);
                }
                k
            },
            qb_legs: qb_legs(&self.sides[o].team.players[qb], self.rules().level, self.sides[o].team.league.as_deref()),
            cut: self.sides[o].team.staff.off_scheme == OffScheme::Option,
            pass_down: scrimmage::passing_down(pass_rate, book),
            pass_sure: scrimmage::pass_sure(pass_rate),
            watch: self.watching(d, call.formation.look()),
            ahead: self.reads_ahead(o, d, call.kind),
        };
        let snap = Snap {
            teams: [&self.sides[o].team.players, &self.sides[d].team.players],
            offense: &off,
            defense: &def,
            energy: [&self.sides[o].energy, &self.sides[d].energy],
            edge: [&hurt_edge_o, &hurt_edge_d],
            pulse: [&self.sides[o].pulse, &self.sides[d].pulse],
            hurt: [&self.sides[o].hurt, &self.sides[d].hurt],
            new_job: &new_job,
            trust: [&self.sides[o].trust, &self.sides[d].trust],
            call,
            dcall,
            los: self.x,
            ball_y: self.ball_y,
            down: self.down,
            togo: self.togo,
            rules: &self.s.rules,
            cond: Conditions {
                crowd,
                cold_unused: self.s.cold_unused[o],
                stiff: self.warm_by.saturating_sub(self.n) as f64 / STIFF_SNAPS as f64,
                ..self.cond
            },
            crew: self.crew,
            league: self.sides[o].team.league.as_deref(),
            strictness: [self.sides[o].team.staff.strictness, self.sides[d].team.staff.strictness],
            injury_scale: 1.0,
            record: self.recording(),
            // Your games keep the line chart (lane 9); no other game does.
            chart: self.s.keep || self.ctl.is_some(),
            routes: self.s.routes,
            hurry: sit.hurry() && !last,
            clock_run: self.clock_run(),
            drill: self.drill,
            two_gap: self.sides[d].team.staff.front == Front::ThreeFour,
            tac,
            mood: self.mood(o),
            fake_punt: fake.as_ref().filter(|_| !fake_kick).map(|f| f.2),
            fake_kick,
            // Who may advance a fumble (engine gaps item 4): the NFL keeps
            // a fumbling team's recovery to the fumbler on fourth down, on a
            // try and after the two-minute warning of either half, college
            // on fourth down and a try; a high school try ends when the
            // defense has the ball.
            fumble: {
                let book = self.rules().fumble_rule();
                let late = (self.quarter == 2 || self.quarter >= 4) && self.half_left() <= 120.0;
                super::sim::FumbleSnap {
                    book,
                    fumbler_only: book.fourth_down && (self.down >= 4 || self.trying) || book.late && late,
                    defense_ends: self.defense_ends_play(self.trying),
                    signaled: false,
                }
            },
        };
        #[cfg(any(test, feature = "engine-reads"))]
        super::reads::begin();
        #[cfg(any(test, feature = "engine-reads"))]
        let rng0 = self.rng.clone();
        let res = scrimmage::run_snap(&snap, &mut self.rng);
        // Which of each man's ratings changed the snap (`reads::probe`).
        #[cfg(any(test, feature = "engine-reads"))]
        if super::reads::probing() {
            let mut quiet = snap.clone();
            quiet.record = false;
            let teams = snap.teams;
            super::reads::probe(&mut || format!("{:?}", scrimmage::run_snap(&quiet, &mut rng0.clone())), &|id, a| {
                teams.iter().find_map(|t| t.iter().find(|p| p.id == id)).map(|p| p.attrs.get(a))
            });
        }
        // The officials' ruling, and a review (topic 6).
        let mut res =
            if matches!(call.kind, PlayKind::Kneel | PlayKind::Spike) { res } else { self.officiate(res, &mut r) };
        if let Some(f) = at_snap {
            res.notes.fouls.insert(0, f);
        }
        if self.paused {
            return r;
        }
        r.on_field = [
            off.iter().map(|&(_, i)| self.sides[o].team.players[i].id).collect(),
            def.iter().map(|&(_, i)| self.sides[d].team.players[i].id).collect(),
        ];
        // The name on the call that the check at the line cost (lane D06).
        if let (Some(tag), Some(l)) = (checked_out, res.first_look.as_mut())
            && l.why == LookWhy::Card
        {
            l.why = LookWhy::Checked(tag);
        }
        // Where each lined up, for the Data section (lane NB4).
        r.roles = [off.iter().map(|&(rl, _)| rl as u8).collect(), def.iter().map(|&(s, _)| s as u8).collect()];
        // Who rushed the passer (scheme-fit lane SF8), on the same order.
        r.rushed = def
            .iter()
            .take(16)
            .enumerate()
            .fold(0, |m, (k, &(_, i))| if res.rushed.contains(&i) { m | 1 << k } else { m });
        // Who kept contain in the rush, on the same order (the tape).
        r.contain = def
            .iter()
            .take(16)
            .enumerate()
            .fold(0, |m, (k, &(_, i))| if res.contain.contains(&i) { m | 1 << k } else { m });
        // Who had a man in man coverage at the snap, on the same order.
        r.in_man = def
            .iter()
            .take(16)
            .enumerate()
            .fold(0, |m, (k, &(_, i))| if res.in_man.contains(&i) { m | 1 << k } else { m });
        // Who drew a double team on the rush and who a back or tight end
        // chipped, on a dropback (developer's loop DL12), on the same order.
        if r.rushed != 0 {
            let bits = |ids: &[u32]| {
                r.on_field[1]
                    .iter()
                    .take(16)
                    .enumerate()
                    .fold(0u16, |m, (k, id)| if ids.contains(id) { m | 1 << k } else { m })
            };
            r.doubles = bits(&res.notes.rush_doubles);
            r.chips = bits(&res.notes.chips);
        }
        r.box_count = res.box_count;
        r.play_action = res.play_action;
        // Fatigue (topic 6).
        for &(side, p, work) in &res.work {
            let team = if side == 0 { o } else { d };
            self.played_hurt(team, p);
            // Lungs (Dynamic Links): five stamina points of wind (`wind`,
            // read once a game).
            let st = self.sides[team].wind[p];
            let wear = 1.0 + self.s.wear[team];
            self.sides[team].energy[p] = (self.sides[team].energy[p] - 0.041 * drain(st, work) * wear).max(0.25);
        }
        let pace = self.pace;
        for t in [o, d] {
            let side = &mut self.sides[t];
            // Who is on the field, marked by index: the same answer as
            // searching the lineup for each man.
            let mut on = vec![false; side.energy.len()];
            if t == o {
                for x in &off {
                    on[x.1] = true;
                }
            } else {
                for x in &def {
                    on[x.1] = true;
                }
            }
            for i in 0..side.energy.len() {
                // Lungs: he gets his wind back sooner (a full link a tenth
                // faster; `lungs`, read once a game).
                let rec = pace * side.lungs[i] * if on[i] { RECOVER_ON_FIELD } else { RECOVER_ON_BENCH };
                side.energy[i] = (side.energy[i] + rec).min(1.0);
            }
        }
        self.apply_injuries(&mut res.notes, [o, d]);
        if let Some(f) = res.frames.clone() {
            self.res.frames.push((r.n, f));
        }
        let r = self.resolve(r, res, &label, call, dcall);
        #[cfg(any(test, feature = "engine-reads"))]
        super::reads::end(r.n);
        r
    }

    fn no_play(&mut self, mut r: PlayRecord, f: Foul) -> PlayRecord {
        let o = self.poss;
        let yds = fouls::penalty(self.s.rules.foul_book(), self.s.rules.year, f.kind, f.side, false).yards;
        r.kind = PlayType::NoPlay;
        let team = if f.side == 0 { o } else { 1 - o };
        if self.trying {
            // Before a try's snap: the try is still to come, from where the
            // foul leaves it (`pat`).
            let from = goal() - self.x;
            let next = fouls::try_spot(from, yds, f.side == 1);
            self.try_flag =
                Some(TryFlag { side: Some(f.side), kind: f.kind, player: f.player, yards: yds, from: next });
            r.call = TWO_TRY.into();
            r.yards = from - next;
            r.penalties.push((f.kind, team, f.player, r.yards.abs(), true));
        } else if f.side == 0 {
            let y = yds.min(self.x / 2.0);
            self.x -= y;
            self.togo += y;
            r.penalties.push((f.kind, team, f.player, y, true));
            r.yards = -y;
        } else {
            let y = yds.min((goal() - self.x) / 2.0);
            self.x += y;
            self.togo -= y;
            r.penalties.push((f.kind, team, f.player, y, true));
            r.yards = y;
            if self.togo <= 0.0 {
                self.down = 1;
                self.togo = 10.0f64.min(goal() - self.x);
                r.first_down = true;
            }
        }
        r.why = format!("{} on #{} before the snap.", f.kind.name(), f.player);
        if self.running && !self.trying {
            self.runoff(team);
        }
        r.epa = if self.trying {
            0.0
        } else {
            ep_at(self.below_nfl(), self.down, self.togo, goal() - self.x) - r.ep_before
        };
        // Jumped the count hot (coach fire, item 8).
        if matches!(f.kind, FoulKind::Offside | FoulKind::NeutralZone)
            && let Some(i) = self.sides[team].team.players.iter().position(|p| p.id == f.player)
            && self.sides[team].pulse[i].habits >= super::talk::HOT
        {
            r.fire.hot.push((f.player, crate::tendencies::Tend::SnapTiming));
        }
        self.edge_hit(team, f.player, -1.0);
        self.stats.book(&r);
        // A running clock starts again on the ready signal once the penalty
        // is marked off, except late in a half (a mercy-rule clock just runs).
        if self.running && self.mercy_running() {
            self.after_snap_clock(&r, None);
        } else if self.running && !self.clock_late() {
            let lost = self.rules().play_clock - ADMIN_PLAY_CLOCK;
            self.after_snap_clock(&r, Some(lost));
        } else {
            self.running = false;
        }
        r
    }

    /// The sideline's call on each man hurt on the play (topic 6; engine
    /// gaps item 3), written on the play's own list (`Notes::injuries`) and
    /// the game's. A concussion follows the level's protocol by era
    /// (`Concussion`): caught at its rate, a caught one is out for the day
    /// once the rule is in, and before it about half went back in the same
    /// game, a third of those straight back; one nobody caught plays on
    /// hurt. A torn ACL, a torn Achilles or a broken bone is out. Anything
    /// else: he plays on hurt, never leaving the field (his toughness
    /// against how bad it is, more in a big game, less past a sharp staff's
    /// eye), or goes off to be looked at; the staff reads how bad it is, as
    /// well as its trainers and doctors can on a sideline, and sends him
    /// back in when its read allows, a few plays to a series or two later
    /// (a tough man pushes to go back, and a playoff game or a close one
    /// late raises what the staff accepts), or he is out for the game; a
    /// cleared man stays out while the game is decided (`sideline_returns`).
    /// The staff's own call for every team until game day's injuries are
    /// yours (`docs/design/game-day.md`, topic 7; the call's sizes in
    /// `sideline`). Then the men pulled for a concussion check: cleared and
    /// back after the exam, or out for the day where the law sits any man
    /// removed (high school).
    fn apply_injuries(&mut self, notes: &mut Notes, teams: [usize; 2]) {
        let c = self.s.rules.concussion;
        let level = self.s.rules.level;
        let n = self.n;
        // What the day asks of each team's call: its stakes and the moment.
        let stakes = [self.call_stakes(0), self.call_stakes(1)];
        for inj in notes.injuries.iter_mut() {
            let team = teams[inj.side];
            // The injury he was playing on, or came back in on, made worse
            // (engine gaps item 17): one injury on the game's list, as long
            // as what it had left and the new damage, and the sideline
            // calls it again as it is now.
            let worse = if inj.again.is_some() {
                self.res.injuries.iter().rposition(|(t, x)| *t == team && x.id == inj.id && x.kind == inj.kind)
            } else {
                None
            };
            if let Some(e) = worse {
                let before = self.res.injuries[e].1.weeks;
                inj.weeks += before;
                inj.again = Some(before);
            }
            let tough = self.sides[team].team.players[inj.p].trait20(Attr::Toughness, level);
            // His word to his coach to play hurt.
            let word = self.sides[team].team.players[inj.p].grit as f64;
            let staff = self.sides[team].team.medical as f64;
            let day = stakes[team];
            let w = inj.weeks;
            // The plays he sits before he goes back in; None out for the game.
            let mut off: Option<f64> = None;
            match inj.kind {
                InjuryKind::Concussion => {
                    if !self.rng.chance(sideline::caught(c.caught, staff)) {
                        inj.plays_on = true;
                    } else if !c.no_same_day
                        && self.rng.chance(sideline::back_before_rule(super::rules::Concussion::BACK_BEFORE.0, day))
                    {
                        off = Some(if self.rng.chance(super::rules::Concussion::BACK_BEFORE.1) {
                            1.0 + self.exp(2.0)
                        } else {
                            6.0 + self.exp(12.0)
                        });
                    }
                }
                InjuryKind::Acl | InjuryKind::Achilles | InjuryKind::Fracture => {}
                _ => {
                    if self.rng.chance((sideline::play_on(w, tough, day, staff) + word).min(0.95)) {
                        inj.plays_on = true;
                    } else {
                        // The staff's read of how long it will keep him out:
                        // as likely too long as too short, closer the better
                        // its trainers and doctors (no MRI on a sideline).
                        let read = w * self.rng.log_normal(sideline::read_spread(level, staff));
                        if self
                            .rng
                            .chance(sideline::logistic(sideline::back_logit(read, tough, day) + GRIT_BACK * word))
                        {
                            off = Some(1.0 + self.exp(OFF_BASE + OFF_WEEKS * read));
                        }
                    }
                }
            }
            // Where the head coach's hold on him, once he is cleared, keeps
            // him out (`sideline_returns`).
            let bar = if off.is_some() { self.rng.next() } else { 1.0 };
            let side = &mut self.sides[team];
            if inj.plays_on {
                side.hurt[inj.p] = Some(inj.kind);
            } else {
                side.out[inj.p] = true;
                if let Some(off) = off {
                    let at = n + off.min(9999.0) as u32;
                    let entry = Some(worse.unwrap_or(self.res.injuries.len()));
                    side.sideline[inj.p] = Some(Sideline { at, from: n, injury: entry, check: None, bar });
                }
            }
            match worse {
                Some(e) => {
                    let g = &mut self.res.injuries[e].1;
                    if g.again.is_none() {
                        g.again = inj.again;
                    }
                    g.weeks = inj.weeks;
                    g.plays_on = inj.plays_on;
                    g.back = None;
                }
                None => self.res.injuries.push((team, inj.clone())),
            }
        }
        for &(sd, p, id) in &notes.checks {
            let team = teams[sd];
            if notes.injuries.iter().any(|x| x.id == id) || self.sides[team].out[p] {
                continue;
            }
            let entry = self.res.checks.len();
            self.res.checks.push((team, id, None));
            self.sides[team].out[p] = true;
            if !c.removal_sits {
                let at = n + (CHECK_OFF + self.exp(5.0)) as u32;
                let bar = f64::INFINITY;
                self.sides[team].sideline[p] = Some(Sideline { at, from: n, injury: None, check: Some(entry), bar });
            }
        }
    }

    /// A snap he played on an injury, playing on hurt or back in from the
    /// sideline (engine gaps item 17): counted on its entry, and a
    /// concussion he plays on heals slower the longer he plays on it
    /// (`sim::concussion_dose`). The snap he was hurt on isn't counted: the
    /// sideline calls it after this.
    fn played_hurt(&mut self, team: usize, p: usize) {
        let Some(kind) = self.sides[team].hurt[p] else { return };
        let id = self.sides[team].team.players[p].id;
        let entry = self.res.injuries.iter_mut().rev().find(|(t, x)| *t == team && x.id == id && x.kind == kind);
        if let Some((_, inj)) = entry {
            if kind == InjuryKind::Concussion {
                inj.weeks *=
                    super::sim::concussion_dose(inj.played.saturating_add(1)) / super::sim::concussion_dose(inj.played);
            }
            inj.played = inj.played.saturating_add(1);
        }
    }

    /// An exponential draw with mean `mean`, from the game's stream.
    fn exp(&mut self, mean: f64) -> f64 {
        -mean * (1.0 - self.rng.next()).max(1e-12).same_ln()
    }

    /// The men whose time on the sideline is up go back in (engine gaps
    /// item 3), before the next snap: hurt, he plays on what he has
    /// (`InjuryKind::hampers`); cleared after a concussion check, whole. A
    /// hurt man his staff cleared stays out while the head coach reads the
    /// game as decided (`sideline::hold`, on the score and the clock), and
    /// goes back in if it comes alive again.
    fn sideline_returns(&mut self) {
        let n = self.n;
        let level = self.s.rules.level;
        let (left, len) = (self.game_left(), 4.0 * self.rules().quarter);
        for k in 0..2 {
            let hold = sideline::hold(level, garbage::comeback_z(self.diff(k), left, len));
            for i in 0..self.sides[k].sideline.len() {
                let Some(s) = self.sides[k].sideline[i] else { continue };
                if n < s.at {
                    continue;
                }
                if let Some(e) = s.injury {
                    // Held out: no need to risk him.
                    let held = hold > s.bar;
                    self.res.injuries[e].1.held = held;
                    if held {
                        continue;
                    }
                }
                self.sides[k].sideline[i] = None;
                self.sides[k].out[i] = false;
                let plays = Some((n - s.from).min(u16::MAX as u32) as u16);
                if let Some(e) = s.injury {
                    let inj = &mut self.res.injuries[e].1;
                    inj.back = plays;
                    self.sides[k].hurt[i] = Some(inj.kind);
                }
                if let Some(e) = s.check {
                    self.res.checks[e].2 = plays;
                }
            }
        }
    }

    /// The plays fire carried (coach fire, item 8), read on the snap's own
    /// fire: the big hit (the level's top 3%, `talk::big_hit`), and a man
    /// past his own pitch, his fire habits up by `talk::HOT` tendency points
    /// or more, who made the play his habit goes for (the big hit, the
    /// strip, the jumped route, the stop at the line coming downhill) or drew
    /// the personal foul it costs.
    fn hot_tags(&self, r: &mut PlayRecord, o: usize, d: usize) {
        use crate::tendencies::Tend;
        let level = self.s.rules.level;
        if let Some((h, m, f)) = r.fire.hardest
            && f >= super::talk::big_hit(level)
        {
            r.fire.big_hit = Some((h, m));
        }
        let at = |id: u32| -> Option<(usize, usize)> {
            let k = if r.on_field[1].contains(&id) {
                d
            } else if r.on_field[0].contains(&id) {
                o
            } else {
                return None;
            };
            self.sides[k].team.players.iter().position(|p| p.id == id).map(|i| (k, i))
        };
        let hot = |id: u32| at(id).is_some_and(|(k, i)| self.sides[k].pulse[i].habits >= super::talk::HOT);
        let mut tags: Vec<(u32, Tend)> = Vec::new();
        let mut tag = |id: u32, t: Tend| {
            if !tags.iter().any(|x| x.0 == id) {
                tags.push((id, t));
            }
        };
        if let Some((h, _)) = r.fire.big_hit
            && hot(h)
        {
            tag(h, Tend::BigHit);
        }
        if let Some(f) = r.forced_fumble
            && hot(f)
        {
            tag(f, Tend::Strip);
        }
        if let Some((j, _)) = r.tend.jump
            && hot(j)
        {
            tag(j, Tend::JumpRoutes);
        }
        for &(kind, _, id, _, _) in &r.penalties {
            if kind.personal() && hot(id) {
                tag(id, Tend::BigHit);
            }
            // Jumped the count hot, the play run with the flag down (EG5).
            if kind == FoulKind::Offside && hot(id) {
                tag(id, Tend::SnapTiming);
            }
        }
        // Came downhill: a linebacker or safety who stopped a run at the
        // line or behind it.
        if r.kind == PlayType::Run
            && !r.nullified
            && r.yards <= 0.0
            && let Some(&t) = r.tacklers.first()
            && let Some((k, i)) = at(t)
            && k == d
            && matches!(self.sides[k].team.players[i].position, Position::LB | Position::S)
            && hot(t)
        {
            tag(t, Tend::Downhill);
        }
        r.fire.hot = tags;
    }

    /// After a play (coach fire, items 4 and 5): who was thrown out sits
    /// the rest of the game, whether the penalty is taken or not; the man a
    /// big hit landed on hears footsteps, his Contact lean down by up to
    /// `talk::FLINCH` points by his Toughness and Composure, fading; and a
    /// big hit, a forced fumble or a 4th down stop sparks the man who made
    /// it (+1 on the momentum scale) and his teammates on the field, up to
    /// `talk::SPARK` points each by his own fire. One spark a play, none on
    /// a play a penalty wiped out.
    fn fire_after(&mut self, r: &mut PlayRecord, o: usize, d: usize, accepted_pen: bool) {
        let level = self.s.rules.level;
        let at = |s: &Self, id: u32| -> Option<(usize, usize)> {
            let k = if r.on_field[1].contains(&id) {
                d
            } else if r.on_field[0].contains(&id) {
                o
            } else {
                return None;
            };
            s.sides[k].team.players.iter().position(|p| p.id == id).map(|i| (k, i))
        };
        for &id in &r.fire.ejected {
            if let Some((k, i)) = at(self, id) {
                self.sides[k].out[i] = true;
                self.sides[k].sideline[i] = None;
            }
        }
        if let Some((_, m)) = r.fire.big_hit
            && let Some((k, i)) = at(self, m)
        {
            let p = &self.sides[k].team.players[i];
            let steady = 0.5 * (p.trait20(Attr::Toughness, level) + p.composure(level));
            let soft = ((15.0 - steady) / 10.0).clamp(0.0, 1.0);
            let pulse = &mut self.sides[k].pulse[i];
            pulse.flinch = (pulse.flinch + super::talk::FLINCH * soft).min(super::talk::FIRE_CAP);
        }
        if accepted_pen {
            return;
        }
        let stop = r.down == 4
            && matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble)
            && !r.first_down
            && !r.touchdown
            && !r.turnover
            && !r.safety;
        let stopper = || r.sackers.first().or(r.tacklers.first()).copied().or(r.pbu).or(r.defender);
        let spark = r.forced_fumble.or(r.fire.big_hit.map(|b| b.0)).or(if stop { stopper() } else { None });
        let Some(id) = spark else {
            return;
        };
        let Some((k, _)) = at(self, id) else { return };
        r.fire.spark = Some(id);
        self.edge_hit(k, id, 1.0);
        let field = if k == o { 0 } else { 1 };
        for &mate in &r.on_field[field] {
            if mate == id {
                continue;
            }
            if let Some(i) = self.sides[k].team.players.iter().position(|p| p.id == mate) {
                let lift = super::talk::SPARK * self.sides[k].pulse[i].catches();
                let e = &mut self.sides[k].edge[i];
                *e = (*e + lift).min(2.0);
            }
        }
    }

    /// After a dropback (a battered passer, Gen 2 D07): a sack or a hit as
    /// he threw stays in the passer's head and his caller's for the next
    /// one, and what was there fades. Only his habit of holding the ball
    /// and the call move; no rating does (an interception has `edge_hit`).
    /// A tackle at the end of a scramble or a called run is no hit on a
    /// passer, a play a flag wiped out never happened, a Hail Mary tells
    /// him nothing, a try only its sack, and a man who isn't a quarterback
    /// carries nothing.
    fn passer_hit(&mut self, r: &PlayRecord, o: usize, hail: bool) {
        use super::talk::rattles;
        let sack = r.kind == PlayType::Sack;
        let threw = matches!(r.kind, PlayType::Pass | PlayType::Scramble);
        if r.nullified || hail || !(sack || threw && !self.trying) {
            return;
        }
        let Some(id) = r.passer else { return };
        let level = self.s.rules.level;
        let side = &mut self.sides[o];
        let Some(i) = side.team.players.iter().position(|p| p.id == id) else { return };
        let p = &side.team.players[i];
        if p.position != Position::QB {
            return;
        }
        let hit = r.kind == PlayType::Pass && !r.hits.is_empty();
        let felt = if sack {
            1.0
        } else if hit {
            super::talk::HIT_FELT
        } else {
            0.0
        };
        side.pulse[i].dropped_back(felt, rattles(p.composure(level)));
        let by = if sack { r.sackers.first() } else { r.hits.first() }.copied();
        side.shaken = (felt > 0.0).then_some(live::Rattled { id, by, sack });
    }

    /// How much of a sack sits in this side's caller's head on this snap:
    /// his passer's last dropback, if the same man is in, and what last
    /// week's hits left.
    fn shaken(&self, o: usize, qb: Option<usize>) -> f64 {
        let side = &self.sides[o];
        let Some(p) = qb.map(|i| &side.team.players[i]) else { return 0.0 };
        let now = match side.shaken {
            Some(x) if x.id == p.id && x.sack => 1.0,
            Some(x) if x.id == p.id => super::talk::HIT_FELT,
            _ => 0.0,
        };
        now + p.battered as f64
    }

    fn edge_hit(&mut self, team: usize, id: u32, amount: f64) {
        // Momentum (topic 4.1): small, and composure decides how much it bites.
        if let Some(i) = self.sides[team].team.players.iter().position(|p| p.id == id) {
            let c = (self.sides[team].team.players[i].composure(self.s.rules.level) + self.sides[team].pulse[i].poise)
                .clamp(1.0, 20.0);
            let delta = if amount < 0.0 { amount * 1.5 * (1.25 - c / 20.0) } else { amount * 0.8 };
            let e = &mut self.sides[team].edge[i];
            *e = clamp(*e + delta, -3.0, 2.0);
        }
    }

    fn decay_edges(&mut self) {
        let level = self.s.rules.level;
        for s in self.sides.iter_mut() {
            for (i, e) in s.edge.iter_mut().enumerate() {
                let c = (s.team.players[i].composure(level) + s.pulse[i].poise).clamp(1.0, 20.0);
                let k = if *e < 0.0 { (0.8 - 0.03 * c).max(0.2) } else { 0.7 };
                *e *= k;
            }
            for p in s.pulse.iter_mut() {
                p.fade();
            }
        }
    }

    /// Enforce what happened: fouls, spot, downs, score, clock.
    /// Unsportsmanlike conduct after the play (engine gaps lane EG5, item
    /// 28): the man who made the play's big moment (a gain of 15 or more
    /// short of a score, a sack, a run stopped for a loss, a big hit) loses
    /// his head now and then: taunting, a ball spiked at a man, a word too
    /// many. His ego and hidden temperament and the day's heat, against
    /// each book: the NFL loosened its celebration rule in 2017 and fines
    /// its men, and its taunting sits with unnecessary roughness in the
    /// engine's count; college and high school flag taunting and any act
    /// that draws attention. Real on scrimmage plays a team game: NFL
    /// 0.025 with celebrations (nflverse 2021-25), FBS 0.143 (cfbfastR
    /// 2023-24, FBS against FBS); high school is read as college (no
    /// count). On its own keyed draw, so no other play changes. The side
    /// that fouled (0 the offense) and the man. Proposed, not confirmed.
    fn after_play_conduct(&self, r: &PlayRecord, o: usize, d: usize, gain: f64) -> Option<(usize, u32)> {
        let year = if self.s.year == 0 { 2025 } else { self.s.year };
        let base = match self.s.rules.foul_book() {
            fouls::Fouls::Nfl if year < 2017 => 3.0 * CONDUCT_NFL,
            fouls::Fouls::Nfl => CONDUCT_NFL,
            _ => CONDUCT_COLLEGE,
        };
        let on = |team: usize, id: u32| self.sides[team].team.players.iter().position(|p| p.id == id);
        let (side, id) = match r.kind {
            PlayType::Run | PlayType::Scramble if gain >= 15.0 => (0, r.carrier?),
            PlayType::Pass if r.complete && gain >= 15.0 => (0, r.target?),
            PlayType::Sack => (1, *r.sackers.first()?),
            _ => match r.fire.big_hit {
                Some((h, _)) if on(d, h).is_some() => (1, h),
                Some((h, _)) if on(o, h).is_some() => (0, h),
                _ if r.kind == PlayType::Run && gain <= -1.0 => (1, *r.tacklers.first()?),
                _ => return None,
            },
        };
        let team = if side == 0 { o } else { d };
        let i = on(team, id)?;
        let p = &self.sides[team].team.players[i];
        let showman = ((p.personality.traits.ego as f64 - 8.0).max(0.0) / 6.0).same_powi(2);
        let temper =
            (1.0 + 0.04 * (10.0 - p.traits.temperament)).max(0.4) * (1.0 + self.sides[team].pulse[i].heat).max(0.3);
        let u = crate::world::season::key_uniform(self.s.seed ^ 0x5A7E_C0D3, (self.n as u64) << 8 | 9);
        (u < base * (CONDUCT_ANY + showman) * temper).then_some((side, id))
    }

    fn resolve(
        &mut self,
        mut r: PlayRecord,
        res: SnapResult,
        label: &dyn Fn(u32) -> String,
        call: OffCall,
        dcall: DefCall,
    ) -> PlayRecord {
        use scrimmage::Result as R;
        let o = self.poss;
        let d = 1 - o;
        let los = self.x;
        r.duration = res.duration;
        r.passer = res.passer;
        r.target = res.target;
        r.carrier = res.carrier;
        r.air_yards = res.air_yards;
        r.ball_air = res.ball_air as f32;
        r.throw_y = res.throw_y;
        r.route = res.route;
        r.yac = res.yac;
        r.before_contact = res.before_contact;
        r.time_to_throw = res.time_to_throw;
        r.separation = res.separation;
        r.throw_away = res.throw_away;
        r.drop = res.drop;
        r.pressured = res.pressured;
        r.moving = res.moving;
        r.out_of_pocket = res.out_of_pocket;
        r.first_look = res.first_look.map(Box::new);
        r.out_of_bounds = res.out_of_bounds;
        r.laterals = res.notes.laterals;
        r.pbu = res.pbu;
        r.tacklers = res.notes.tacklers.clone();
        r.helped = res.notes.helped;
        r.missed_tackles = res.notes.missed.clone();
        r.broke_down = res.notes.broke_down.clone();
        r.reached = res.notes.reached;
        r.contested = res.notes.contested;
        r.felt_rush = res.notes.felt_rush;
        r.chased = res.notes.chased.clone();
        r.doubled = res.notes.doubled.clone();
        r.motor = res.notes.motor.clone();
        r.fought = res.notes.fought.clone();
        r.beaten = res.notes.beaten.clone();
        r.man_routes = res.notes.man_routes.clone();
        r.pass_jobs = res.notes.pass_jobs.clone();
        // A sack with no rusher on the quarterback (he went down in the
        // pocket to a tackle) goes to the man who tackled him.
        r.sackers = if res.notes.sackers.is_empty() && res.result == R::Sack {
            res.notes.tacklers.iter().take(1).copied().collect()
        } else {
            res.notes.sackers.clone()
        };
        r.hits = res.notes.hits.clone();
        r.pressures = res.notes.pressures.iter().map(|p| p.0).collect();
        r.pressure_at = res.notes.pressures.first().map_or(0.0, |p| p.1 as f32);
        r.contact = res.notes.contact.iter().map(|&(id, t)| (id, t as f32)).collect();
        r.forced_fumble = res.notes.forced_fumble;
        r.fumbled = res.notes.fumbled;
        r.fumble = res.notes.fumble;
        r.recovered = res.notes.recovered.map(|x| x.1);
        // The blocks, with what a lost one cost: its man got to the passer.
        r.blocks = res.notes.blocks.clone();
        for k in 0..r.blocks.len() {
            r.blocks[k].5 = r.gave_up(&r.blocks[k]);
        }
        r.help = res.notes.help.clone();
        r.rush_wins = res.notes.rush_wins.clone();
        r.rush_moves = res.notes.rush_moves.clone();
        r.eyes_on_blitz = res.notes.eyes_on_blitz.clone();
        r.manned = res.notes.manned.clone();
        r.tracked = res.notes.tracked.clone();
        r.weighed = res.notes.weighed.clone();
        r.craft = res.notes.craft.clone();
        r.line = res.notes.chart.clone();
        r.tend = res.notes.tend;
        r.fire = res.notes.fire.clone();
        r.busts = res.notes.busts.clone();
        r.caller = res.notes.caller.unwrap_or(0);
        r.option = res.notes.option.clone();
        r.injuries = res.notes.injuries.clone();
        r.top_speed = res
            .notes
            .top_speed
            .iter()
            .copied()
            .max_by(|a, b| a.1.same_cmp(&b.1))
            .map(|(id, v)| (id, v * 2.045))
            .unwrap_or((0, 0.0));
        r.kind = match res.result {
            R::Run => PlayType::Run,
            R::Complete | R::Incomplete | R::Interception => PlayType::Pass,
            R::Sack => PlayType::Sack,
            R::Scramble => PlayType::Scramble,
            R::Kneel => PlayType::Kneel,
            R::Spike => PlayType::Spike,
        };
        r.complete = res.result == R::Complete;
        r.interception = res.result == R::Interception;
        r.scramble = res.result == R::Scramble;
        if r.interception {
            r.interceptor = res.returner;
        }
        // The nearest defender to the target is the man in coverage.
        if r.kind == PlayType::Pass && !r.throw_away {
            r.defender = res.pbu.or(res.defender);
        }
        // Freelancing results: a jump that made the play, or one that got burned.
        for &(id, _) in &res.notes.freelance {
            let won = r.interceptor == Some(id) || r.pbu == Some(id);
            r.freelance.push((id, won));
            if let Some(i) = self.sides[d].team.players.iter().position(|p| p.id == id) {
                let burned = r.complete && res.spot - los >= 15.0;
                let t = &mut self.sides[d].trust[i];
                if won {
                    *t = (*t + 0.05).min(1.0);
                } else if burned {
                    *t = (*t - 0.08).max(0.0);
                }
            }
        }
        let gain = res.spot - los;
        let mut new_x = res.spot;
        // A block by the defense is a block on its own return, so its foul
        // came after it had the ball: the offense can't take the ball back
        // with it. It is marked off the return, below (engine gaps item 4).
        let post_foul = |f: &Foul| f.side == 1 && matches!(f.kind, FoulKind::OffensiveHolding | FoulKind::IllegalBlock);
        let post = if res.turnover { res.notes.fouls.iter().find(|f| post_foul(f)).cloned() } else { None };
        let mut replay = false;
        // The play stands with the penalty added: a defensive foul during a
        // run that ended beyond the line is marked off from where it ended,
        // and intentional grounding is an incomplete pass and a lost down.
        let mut stands = false;
        let mut auto_first = false;
        let mut scored_td = res.touchdown;
        let mut turnover = res.turnover;
        let mut safety = res.safety;
        let mut defense_td = res.defense_td;
        // The offense's foul in its own end zone (EG5, item 24).
        let mut foul_safety = false;
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        // The rules at 0:00 (engine gaps item 22): when the clock runs out
        // on this play and that ends a half, the play is worth only its
        // points, and a foul's yards are worth something only with the
        // untimed down the book gives for it.
        // The ball is live until the man with it is down: a play the whistle
        // stops the clock on runs until then (`TACKLE_DOWN`). A play that
        // leaves the clock running has the time in the seconds to the next
        // snap already.
        let held = !matches!(res.result, R::Incomplete | R::Spike | R::Kneel)
            && !res.out_of_bounds
            && !res.touchdown
            && !res.defense_td;
        let down_s = if held { TACKLE_DOWN } else { 0.0 };
        let whistle = res.turnover || res.safety || !res.notes.fouls.is_empty();
        let ends = self.ends_period(res.duration + if whistle { down_s } else { 0.0 });
        let half_over = ends == Some(true);
        let book = self.rules().period_end();
        // Each level's book marks the fouls off (engine gaps lane EG5,
        // `fouls.rs`): its yards, spots and first downs, half the distance,
        // and a foul in the offense's own end zone a safety. The offended
        // team takes the better of the play and the best of the fouls.
        let rules = self.s.rules;
        let play = fouls::Play {
            los,
            // The NFL marks every foul on a try from the previous spot.
            end: if self.trying && rules.foul_book() == fouls::Fouls::Nfl { los } else { res.spot },
            goal: goal(),
            run: matches!(res.result, R::Run | R::Scramble),
            complete: res.result == R::Complete,
            turnover,
            // Whether the ball crossed the line is the ball's, not its man's.
            crossed: matches!(res.result, R::Complete | R::Incomplete | R::Interception) && res.ball_air > 0.0,
            trying: self.trying,
        };
        let (down, downs, line_to_gain) = (self.down, self.rules().downs(), los + self.togo);
        // A safety to the offense: two points, then the other team's ball
        // after the free kick from the 20, about its own 40.
        let safety_val = -2.0 - ep(1, 10.0, 40.0);
        let play_val = if defense_td || scored_td && turnover {
            -7.0
        } else if scored_td {
            7.0
        } else if safety {
            safety_val
        } else if half_over {
            0.0
        } else if turnover {
            -ep(1, 10.0, goal() - new_x)
        } else {
            self.value_after(gain, new_x)
        };
        // What a marked foul leaves the offense, valued, and whether it is
        // a first down: the down again, the next one after a loss of down
        // (on the last down the ball goes over), a first down when the
        // defense's foul carries one or the ball ends past the line to gain.
        let after = |m: &fouls::Marked, by_defense: bool| -> (f64, bool) {
            if m.safety {
                return (safety_val, false);
            }
            if (by_defense && m.first_down) || m.spot >= line_to_gain {
                return (ep(1, 10.0f64.min(goal() - m.spot), m.spot), true);
            }
            let next = down + m.loss_of_down as u8;
            if next > downs {
                (-ep(1, 10.0, goal() - m.spot), false)
            } else {
                (ep(next, (line_to_gain - m.spot).max(0.5), m.spot), false)
            }
        };
        let marked: Vec<(Foul, fouls::Marked, f64, bool)> = res
            .notes
            .fouls
            .iter()
            .filter(|f| post.is_none() || !post_foul(f))
            .cloned()
            .map(|f| {
                let m = if f.side == 1 { fouls::defense(&rules, &f, &play) } else { fouls::offense(&rules, &f, &play) };
                // At a half's end a foul the book gives no untimed down for
                // is worth nothing to either side (engine gaps item 22).
                let (v, first) = if half_over && !book.extends(f.kind, f.side == 1, true) {
                    (0.0, false)
                } else {
                    after(&m, f.side == 1)
                };
                (f, m, v, first)
            })
            .collect();
        let team_of = |side: usize| if side == 0 { o } else { d };
        // A try has no down to value: the book says what its fouls do.
        let on_try = self.trying.then(|| {
            let fouled: Vec<(usize, fouls::Marked)> = marked.iter().map(|x| (x.0.side, x.1)).collect();
            fouls::try_ruling(&fouled, scored_td && !turnover)
        });
        let offsetting = marked.iter().any(|x| x.0.side == 0) && marked.iter().any(|x| x.0.side == 1);
        if offsetting {
            // Both teams fouled: the down is played again from the line.
            replay = true;
            new_x = los;
            scored_td = false;
            turnover = false;
            safety = false;
            defense_td = false;
            for (f, ..) in &marked {
                r.penalties.push((f.kind, team_of(f.side), f.player, 0.0, false));
            }
            if on_try.is_some()
                && let Some((f, ..)) = marked.first()
            {
                let from = goal() - los;
                self.try_flag = Some(TryFlag { side: None, kind: f.kind, player: f.player, yards: 0.0, from });
            }
        } else if let Some(ruling) = on_try.filter(|_| !marked.is_empty()) {
            let (taken, again) = match ruling {
                fouls::TryRuling::Stands => (None, false),
                fouls::TryRuling::Off(k) => (Some(k), false),
                fouls::TryRuling::Again(k) => (k, true),
            };
            for (k, (f, m, ..)) in marked.iter().enumerate() {
                let take = taken == Some(k);
                let yds = if take { (m.spot - m.from).abs() } else { 0.0 };
                r.penalties.push((f.kind, team_of(f.side), f.player, yds, take));
                if !take {
                    continue;
                }
                scored_td = false;
                turnover = false;
                defense_td = false;
                safety = false;
                new_x = m.spot;
                replay = true;
                if again {
                    let yards = fouls::penalty(rules.foul_book(), rules.year, f.kind, f.side, play.crossed).yards;
                    let from = goal() - m.spot;
                    self.try_flag = Some(TryFlag { side: Some(f.side), kind: f.kind, player: f.player, yards, from });
                }
                self.edge_hit(team_of(f.side), f.player, -1.0);
            }
        } else if !marked.is_empty() {
            // One team fouled: the other takes the better of the play and the
            // best of its fouls for itself, and declines the rest.
            let by_defense = marked[0].0.side == 1;
            let better = |a: f64, b: f64| if by_defense { a > b } else { a < b };
            let mut best = 0;
            for (k, x) in marked.iter().enumerate() {
                if better(x.2, marked[best].2) {
                    best = k;
                }
            }
            let accept = better(marked[best].2, play_val);
            for (k, (f, m, _, first)) in marked.iter().enumerate() {
                let take = accept && k == best;
                let yds = if !take {
                    0.0
                } else if by_defense {
                    m.spot - m.from
                } else {
                    m.from - m.spot
                };
                r.penalties.push((f.kind, team_of(f.side), f.player, yds, take));
                if !take {
                    continue;
                }
                scored_td = false;
                turnover = false;
                defense_td = false;
                safety = m.safety;
                foul_safety = m.safety;
                new_x = if m.safety { 0.0 } else { m.spot };
                stands = m.stands;
                auto_first = *first;
                replay = !m.safety && !*first && !m.loss_of_down;
                self.edge_hit(team_of(f.side), f.player, -1.0);
            }
        }
        let accepted_pen = offsetting || r.penalties.iter().any(|p| p.4);
        r.nullified = accepted_pen && !stands;
        // The defense's foul on its own return, when the ball stays its own:
        // marked off against it from the spot of the foul (from where the
        // return ended, if that is short of it), half the distance to its
        // own goal at most, and a score on the return comes off the board
        // (every level's book: a foul by the team with the ball after the
        // change of possession is its own). Before, the offense could take
        // it and with it the ball back, and a score on the return still
        // counted.
        if turnover && let Some(f) = post {
            let yds = fouls::penalty(rules.foul_book(), rules.year, f.kind, 0, false).yards;
            let end = if defense_td { 0.0 } else { new_x };
            let spot = f.at.max(end).min(goal() - 1.0);
            // On a try its two points come off and nothing is marked: the
            // try is over.
            let pen_x = if self.trying { spot } else { spot + yds.min((goal() - spot) / 2.0) };
            r.penalties.push((f.kind, d, f.player, pen_x - spot, !self.trying));
            new_x = pen_x;
            defense_td = false;
            self.edge_hit(d, f.player, -1.0);
        }
        // A lost fumble's yards are run to where it came out (engine gaps
        // item 4): the return is the defense's.
        r.yards = if r.nullified {
            0.0
        } else if turnover && !r.interception {
            res.fumble_at.map_or(gain, |x| x - los)
        } else {
            gain
        };
        if !r.nullified {
            match r.kind {
                PlayType::Pass if !r.complete => r.yards = 0.0,
                PlayType::Pass if r.interception => r.yards = 0.0,
                _ => {}
            }
        }
        if r.interception && !accepted_pen {
            r.yards = 0.0;
        }
        // The block that sprang a long designed run (developer's loop DL12).
        r.sprung = res
            .notes
            .spring
            .filter(|_| r.kind == PlayType::Run && !r.nullified && r.yards >= super::stats::SPRUNG_RUN)
            .map(|s| s.0);
        // Momentum and coordinator memory. The plays fire carried are read
        // on the snap's own fire, before it fades (coach fire, item 8).
        self.hot_tags(&mut r, o, d);
        self.decay_edges();
        if !accepted_pen {
            if r.interception {
                if let Some(p) = r.passer {
                    self.edge_hit(o, p, -1.0);
                }
                if let Some(i) = r.interceptor {
                    self.edge_hit(d, i, 1.0);
                }
            }
            if r.drop
                && let Some(t) = r.target
            {
                self.edge_hit(o, t, -1.0);
            }
            for &s in &r.sackers.clone() {
                self.edge_hit(d, s, 1.0);
            }
            // A missed tackle or a fumble can fall to either team (on an
            // interception return the offense tackles and the defense
            // carries), so the hit goes to the team he plays for.
            for &(tk, _) in &r.missed_tackles {
                self.edge_hit(r.side_of(tk).unwrap_or(d), tk, -0.6);
            }
            // A ball stripped on a sack is a sack to the passer
            // (`passer_hit`), not a second blow.
            let stripped = r.kind == PlayType::Sack && r.fumbled == r.passer;
            if let Some(f) = r.fumbled.filter(|_| !stripped) {
                self.edge_hit(r.side_of(f).unwrap_or(o), f, -1.0);
            }
            if scored_td && let Some(c) = r.carrier {
                self.edge_hit(o, c, 1.0);
            }
        }
        // Clock: the play, then whether it keeps running.
        let clock_running_at_snap = self.running;
        let _ = clock_running_at_snap;
        // The whistle stops it on a turnover, a safety, a flag taken and a
        // last down that comes up short.
        let settled = accepted_pen || turnover || safety;
        let failed = !settled && !scored_td && self.down >= self.rules().downs() && new_x - los < self.togo;
        if settled || failed {
            r.duration += down_s;
        }
        self.tick_play(r.duration);
        // An untimed down (engine gaps item 22): an accepted foul on the
        // period's last timed down that the book extends it for, or a
        // double foul, when the down goes on (no score, no change of the
        // ball).
        if let Some(half) = ends {
            self.untimed = !scored_td
                && !defense_td
                && !turnover
                && !safety
                && (offsetting
                    || r.penalties.iter().any(|&(kind, team, _, _, acc)| acc && book.extends(kind, team == d, half)));
        }
        let mut stop =
            matches!(res.result, R::Incomplete | R::Spike) || accepted_pen || turnover || scored_td || safety;
        // Seconds of the usual time between plays that pass before the clock
        // starts again on the referee's ready signal, when it does (trial 8
        // finding 6: the clock waited for the snap after every stoppage, so
        // a stopped play was followed by the next snap 5.6 s of game time on,
        // real 15.2, and NFL teams ran 70 plays a game, real 62).
        let mut ready: Option<f64> = None;
        let late = self.clock_late();
        let nfl = self.rules().level == Level::NFL;
        // Out of bounds in the NFL and in college since 2008: the clock
        // starts again once the ball is spotted, except late in a half;
        // elsewhere it waits for the snap.
        let oob_ready = self.rules().oob_ready;
        if res.out_of_bounds && !turnover {
            stop = true;
            if oob_ready && !late {
                ready = Some(BALL_SPOTTED);
            }
        }
        // A penalty on a play that would have left the clock running: it
        // starts on the ready signal once the penalty is marked off, with
        // the shorter play clock, except late in a half.
        // The clock stops on the official's signal, a beat after the ball
        // is dead (minor bug 254). It never takes a quarter's last second:
        // in the final minutes the replay official puts back time the
        // clock ran after a dead ball.
        if stop || failed {
            self.signal(if nfl {
                NFL_WHISTLE
            } else if self.college() && !scored_td {
                COLLEGE_WHISTLE
            } else {
                0.0
            });
        }
        let play_stops = matches!(res.result, R::Incomplete | R::Spike) || (res.out_of_bounds && !oob_ready);
        if accepted_pen && !late && !play_stops {
            ready = Some(self.rules().play_clock - ADMIN_PLAY_CLOCK);
        }
        // The 10-second runoff (engine gaps item 22): one team's accepted
        // foul stopped a clock that would have run on.
        let fouled: Vec<usize> = r.penalties.iter().filter(|p| p.4).map(|p| p.1).collect();
        if ends.is_none()
            && !self.trying
            && !play_stops
            && !res.out_of_bounds
            && !turnover
            && !scored_td
            && !safety
            && fouled.len() == 1
            && self.runoff(fouled[0])
        {
            ready = Some(self.rules().play_clock - ADMIN_PLAY_CLOCK);
        }
        // A celebration (lane 8, C17), on its own keyed draw so no other
        // play changes: from 2011 a college player who taunts or high-steps
        // before the goal line has the touchdown taken off the board, the
        // foul marked from that spot; any level flags an excessive
        // celebration after the score, 15 yards on the kickoff (the NFL
        // loosened its rule in 2017).
        let mut celebration = "";
        if scored_td && !turnover {
            let scorer = r.carrier.or(if r.complete { r.target } else { None });
            if let Some((ego, id)) = scorer
                .and_then(|id| self.sides[o].team.players.iter().find(|p| p.id == id))
                .map(|p| (p.personality.traits.ego as f64, p.id))
            {
                let showman = ((ego - 8.0).max(0.0) / 6.0).same_powi(2);
                let u = |k: u64| crate::world::season::key_uniform(self.s.seed ^ 0xCE1E_B8A7, (self.n as u64) << 8 | k);
                let year = if self.s.year == 0 { 2025 } else { self.s.year };
                // The rule is the book's (Texas high schools play the
                // NCAA's, EG5); how often men do it is the level's.
                let college = self.s.rules.foul_book() == fouls::Fouls::Ncaa;
                let foul_at = 100.0 - (2.0 + 5.0 * u(1)).round();
                if college && year >= 2011 && gain >= 15.0 && u(2) < 0.0012 * showman {
                    scored_td = false;
                    new_x = foul_at - 15.0;
                    auto_first = true;
                    r.penalties.push((FoulKind::UnsportsmanlikeConduct, o, id, -15.0, true));
                    celebration = " Taunting before the goal line: the touchdown comes off the board.";
                } else {
                    let base = match self.rules().level {
                        Level::NFL if year < 2017 => 0.012,
                        Level::NFL => 0.004,
                        Level::HS => 0.006,
                        _ => 0.008,
                    };
                    if u(3) < base * showman {
                        self.kick_back += 15.0;
                        if !self.ot {
                            celebration = " The celebration is marked off on the kickoff.";
                        }
                        r.penalties.push((FoulKind::UnsportsmanlikeConduct, o, id, 15.0, true));
                    }
                }
            }
        }
        // The ball back after the defense had it (a fumbled interception
        // return): a new series.
        if res.new_series && !r.nullified {
            auto_first = true;
            // In a timed overtime the other side has had its chance.
            if self.ot && self.ot_timed() {
                self.ot_poss[d] += 1;
            }
        }
        // Unsportsmanlike conduct after the play (EG5, item 28), on its own
        // keyed draw: marked once the down is settled, below.
        let conduct = if !accepted_pen && !scored_td && !turnover && !safety && !self.trying {
            self.after_play_conduct(&r, o, d, gain)
        } else {
            None
        };
        // Down and distance.
        let mut first_down = false;
        let fumble_lost = turnover && !r.interception;
        r.fumble_lost = fumble_lost;
        if !turnover && !scored_td && !safety && (auto_first || (!replay && new_x - los >= self.togo)) {
            first_down = true;
        }
        r.first_down = first_down && !accepted_pen || (accepted_pen && auto_first);
        r.touchdown = scored_td;
        r.turnover = turnover;
        r.safety = safety;
        r.defense_td = defense_td;
        // The spark, footsteps and ejections (coach fire, items 4 and 5).
        self.fire_after(&mut r, o, d, accepted_pen);
        self.passer_hit(&r, o, call.hail);
        // Spot near the hash.
        let h = self.rules().hash;
        self.ball_y = clamp(res.spot_y, mid() - h, mid() + h);
        if accepted_pen {
            self.ball_y = mid();
        }
        // Why (topic 1): the chain that decided it.
        r.why = self.why(&r, &res, label, &call, &dcall, accepted_pen || r.penalties.iter().any(|p| p.4));
        r.why.push_str(celebration);
        if offsetting {
            let what = if self.trying { "try" } else { "down" };
            r.why.push_str(&format!(" Offsetting fouls: the {what} is played again."));
        } else if foul_safety {
            r.why.push_str(" The foul was in his own end zone: a safety.");
        }
        // The tape (topic 5.1): every real snap goes on both teams' film.
        if matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) {
            self.res.film[o].offense(&call, r.down);
            if let Some(l) = &r.first_look {
                self.res.film[o].looked(l.man, 1.0);
            }
            self.res.film[d].defense(&dcall);
        }
        // Coordinator memory.
        if matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) && !accepted_pen {
            let epa_est = self.estimate_epa(&r, new_x, first_down, turnover, scored_td);
            let m = &mut self.sides[o].mem;
            m.saw_defense(&dcall);
            if r.kind == PlayType::Run {
                m.runs += 1.0;
                m.run_epa += epa_est;
            } else {
                m.passes += 1.0;
                m.pass_epa += epa_est;
                if r.air_yards >= 15.0 {
                    m.deeps += 1.0;
                    m.deep_epa += epa_est;
                }
            }
            // Tendencies (topic 7): the look and what came out of it, for
            // this offense's self-scout and the defense's keys; run
            // concepts by result.
            let look = call.formation.look();
            let pass_look = !matches!(call.kind, PlayKind::Run(_) | PlayKind::Rpo(..)) as usize;
            m.own_look[look][pass_look] += 1.0;
            let ran = match call.kind {
                PlayKind::Run(rc) => Some(rc),
                PlayKind::Rpo(rc, _) if r.kind == PlayType::Run => Some(rc),
                _ => None,
            };
            if let Some(rc) = ran {
                m.run_res[rc as usize][0] += epa_est;
                m.run_res[rc as usize][1] += 1.0;
            }
            // The pass they saw (`repeat`), and what the offense's booth
            // saw them sit on.
            let threw = match call.kind {
                PlayKind::Pass(i) => Some(i),
                PlayKind::Rpo(_, i) if r.kind != PlayType::Run => Some(i),
                _ => None,
            };
            let on = self.watching(d, look);
            if let Some(i) = threw {
                super::repeat::notice(&mut self.sides[o].mem, &on);
                self.sat_notes(o, &on);
                let men = &self.sides[o].team.players;
                let at = |id: Option<u32>| id.and_then(|id| men.iter().position(|p| p.id == id)).map(|k| k as u16);
                let target = at(r.target);
                self.sides[d].mem.opp_pass_log.push(super::repeat::Seen {
                    concept: super::playbook::film_concept(i) as u8,
                    look: look as u16,
                    series: self.stats.team[o].drives as u16,
                    epa: epa_est as f32,
                    target,
                    first: at(r.first_look.as_ref().map(|l| l.man)),
                });
            }
            let md = &mut self.sides[d].mem;
            if let Some(x) = md.opp_tell.get_mut(look) {
                let [v, more] = super::guess::lesson(&self.guessed, pass_look == 0);
                x[0] += v;
                x[1] += more;
            }
            if let Some(rc) = ran {
                md.opp_run_res[rc as usize][0] += epa_est;
                md.opp_run_res[rc as usize][1] += 1.0;
            }
            md.opp_plays += 1.0;
            md.opp_game_plays += 1.0;
            if let PlayKind::Pass(i) = call.kind
                && let Some(x) = md.opp_concepts.get_mut(super::playbook::film_concept(i))
            {
                *x += 1.0;
            }
            if r.kind != PlayType::Run {
                md.opp_pass += 1.0;
                md.opp_pass_epa += epa_est;
                if r.air_yards >= 15.0 {
                    md.opp_deep_epa += epa_est;
                }
                if r.time_to_throw < 2.4 {
                    md.opp_quick += 1.0;
                }
            } else {
                md.opp_runs += 1.0;
                if md.opp_run_log.len() >= super::answers::RECENT {
                    md.opp_run_log.remove(0);
                }
                md.opp_run_log.push(r.yards as f32);
            }
        }
        // A try scores only as a try (its points are added by `pat`): the
        // defense scores two by taking it the other way where its era's book
        // lets it (the NFL from 2015, college from 1988); in high school and
        // before those years the try ends when the defense has the ball
        // (`defense_scores_try`).
        if self.trying {
            r.epa = 0.0;
            if turnover && (scored_td || defense_td) || defense_td {
                r.turnover = true;
                r.touchdown = false;
                r.defense_td = self.defense_scores_try();
                if r.defense_td {
                    self.add_points(d, 2);
                }
            }
            self.running = false;
            return r;
        }
        // Score and possession.
        if scored_td {
            r.epa = 6.95 - r.ep_before;
            if turnover {
                // Defensive score.
                r.epa = -6.95 - r.ep_before;
                self.add_points(d, 6);
                self.stats.book(&r);
                self.flag_td(&r, d);
                self.poss = d;
                self.drive_start_poss = o;
                self.next = Next::Pat(d);
                self.running = false;
                return r;
            }
            self.add_points(o, 6);
            self.stats.book(&r);
            self.flag_td(&r, o);
            self.next = Next::Pat(o);
            self.running = false;
            return r;
        }
        if defense_td {
            r.defense_td = true;
            r.epa = -6.95 - r.ep_before;
            self.add_points(d, 6);
            self.stats.book(&r);
            self.flag_td(&r, d);
            self.poss = d;
            self.next = Next::Pat(d);
            self.running = false;
            return r;
        }
        if safety {
            r.epa = -2.0 - r.ep_before;
            self.add_points(d, 2);
            self.stats.book(&r);
            self.running = false;
            if self.ot {
                self.drive_start_poss = o;
                self.possession_over(Some(d));
                if self.over || !self.ot_kickoffs() {
                    return r;
                }
            }
            self.next = Next::Kickoff { team: o, from: 20.0, onside: false };
            return r;
        }
        if turnover {
            // The other team's ball where it ended (in its own frame).
            let their_x = goal() - new_x;
            let their_x = if their_x <= 0.0 { 20.0 } else { their_x };
            r.epa = -ep(1, 10.0, their_x) - r.ep_before;
            self.stats.book(&r);
            self.change_possession(their_x, true);
            return r;
        }
        if replay {
            self.x = new_x.clamp(1.0, goal() - 1.0);
            self.togo = (self.togo + (los - self.x)).max(0.5);
            if self.togo > goal() - self.x {
                self.togo = goal() - self.x;
            }
            r.epa = ep(self.down, self.togo, self.x) - r.ep_before;
            self.stats.book(&r);
            self.running = ready.is_some() && !self.warned_in_play;
            self.after_snap_clock(&r, ready);
            return r;
        }
        self.x = new_x.clamp(0.5, goal() - 0.5);
        // The defense's dead-ball foul after the play: 15 yards from the
        // succeeding spot, half the distance at most, and a first down in
        // the NFL and college; under NFHS rules a first down only past the
        // line to gain. The down counts.
        let mut moved = 0.0;
        if let Some((1, id)) = conduct {
            let pen =
                fouls::penalty(self.s.rules.foul_book(), self.s.rules.year, FoulKind::UnsportsmanlikeConduct, 1, false);
            let to = self.x + pen.yards.min((goal() - self.x) / 2.0);
            moved = to - self.x;
            self.x = to;
            r.penalties.push((FoulKind::UnsportsmanlikeConduct, d, id, moved, true));
            if pen.first_down || self.x >= los + self.togo {
                first_down = true;
            }
        }
        if first_down {
            self.down = 1;
            self.togo = 10.0f64.min(goal() - self.x);
            // The clock stops to set the chains, once he is down, and starts
            // again on the ready signal (a mercy clock runs on, below).
            let chains = match self.rules().first_down_stop {
                FirstDownStop::Always => true,
                FirstDownStop::LastTwoMinutes => self.half_left() <= 120.0,
                FirstDownStop::Never => false,
            };
            if chains && !stop {
                if !self.mercy_running() {
                    r.duration += down_s;
                    self.tick(down_s);
                }
                stop = true;
                ready = Some(BALL_SPOTTED);
            }
        } else {
            // A loss of down (grounding) is this: the down counts.
            self.down += 1;
            self.togo -= new_x - los + moved;
            if self.down > self.rules().downs() {
                // Turnover on downs.
                r.epa = -ep(1, 10.0, goal() - self.x) - r.ep_before;
                self.stats.book(&r);
                self.ball_y = mid();
                self.change_possession(goal() - self.x, false);
                return r;
            }
        }
        // The offense's: 15 yards back from the succeeding spot (half the
        // distance at most), the down already counted (1st and 25 after a
        // gain that made the line to gain).
        if let Some((0, id)) = conduct {
            let back = 15.0f64.min(self.x / 2.0);
            self.x -= back;
            self.togo += back;
            r.penalties.push((FoulKind::UnsportsmanlikeConduct, o, id, back, true));
        }
        r.epa = ep(self.down, self.togo, self.x) - r.ep_before;
        self.stats.book(&r);
        if self.mercy_running() {
            stop = false;
            ready = None;
        }
        // The other leagues' clocks (X7): arena football's runs through
        // incompletions and out of bounds except in each half's last
        // minute; after the CFL's three-minute warning it stops after
        // every play and starts on the snap.
        let code = self.rules().code;
        if code.running_clock > 0.0
            && self.half_left() > code.running_clock
            && !turnover
            && !scored_td
            && !safety
            && !accepted_pen
        {
            stop = false;
            ready = None;
        }
        // The CFL: before the three-minute warning a stopped clock starts
        // again on the referee's whistle (after an incomplete pass or a
        // play out of bounds too); after it the clock stops after every
        // play, starting on the whistle after a play in bounds and on the
        // snap after one that would have stopped it anyway.
        if code.late_every_play && !turnover && !scored_td && !safety && !accepted_pen {
            let late = (self.quarter == 2 || self.quarter >= 4) && self.half_left() <= code.warning;
            if !late && stop && ready.is_none() {
                ready = Some(BALL_SPOTTED);
            } else if late && !stop {
                stop = true;
                ready = Some(BALL_SPOTTED);
            }
        }
        // A warning that came during the play stops the clock until the
        // snap.
        self.running = (!stop || ready.is_some()) && !self.warned_in_play;
        self.after_snap_clock(&r, ready);
        r
    }

    /// Time from the end of one play to the next snap, and timeouts. `ready`:
    /// the seconds of it before the clock starts again on the ready signal.
    fn after_snap_clock(&mut self, r: &PlayRecord, ready: Option<f64>) {
        let o = self.poss;
        let sit = self.situation();
        // The defense stops the clock (the clock between snaps, GAPS.md):
        // after a play that leaves it running, a defense that hasn't given
        // up and has a timeout calls one as real NFL defenses do, by the
        // time left in the half, in the fourth quarter by how far it trails
        // and whether the offense has a new set of downs, before halftime
        // by the next down and whether the play was a run (an offense
        // running late in the half is playing it out). Real defenses wait
        // for the two-minute warning and spend their timeouts after it:
        // the engine's called them from 3:00 whatever the score, the
        // fourth quarter's at 70-85% of plays, the second's at about a
        // third, so a run at 2:36 before halftime was followed by a snap
        // 4 s later. A sharper staff stops it more readily (`TIMEOUT_GM`).
        if self.running && !self.ot && (self.quarter == 4 || self.quarter == 2) {
            let d = 1 - o;
            let run = matches!(r.kind, PlayType::Run | PlayType::Scramble);
            let warning = self.rules().two_minute_warning;
            // A one-score game's last three minutes read where the ball is: a
            // defense stops the clock on a side in range of the kick that
            // ties or beats it, ahead or not. The table of quarters and
            // margins had no row for a defense in front, so it watched the
            // time to answer run out.
            let base = if self.quarter == 4 && (-3..=0).contains(&self.diff(o)) && self.half_left() <= 180.0 {
                tables::last_drive_timeout(self.diff(o), self.half_left(), goal() - self.x - self.kick_reach(o))
            } else {
                tables::real_defense_timeout(self.quarter, self.half_left(), self.diff(o), self.down, run, warning)
            };
            // A half being knelt out at any other score than a lead: a
            // timeout is called only if it gets the ball back. Real NFL
            // defenses stopped the clock after 2 of 264 second-quarter
            // kneels with 4 to 45 s left and a timeout in hand (nflverse
            // 2021-25); the table's rates are every play's.
            let futile = r.kind == PlayType::Kneel
                && (self.quarter == 2 || self.diff(o) <= 0)
                && self.kneels_half(self.sides[d].timeouts.saturating_sub(1));
            if base > 0.0 && self.sides[d].timeouts > 0 && !self.sides[d].coach.read.concede && !futile {
                let gm = self.sides[d].team.staff.game_management - super::rules::coach_norm(self.rules().level);
                if self.rng.chance(calling::lean_odds(base, TIMEOUT_GM * gm)) {
                    self.sides[d].timeouts -= 1;
                    self.running = false;
                    self.recover(0.02);
                    let left = self.sides[d].timeouts;
                    let why = if self.quarter == 2 { "save time for the half" } else { "stop the clock" };
                    self.log(d, format!("Timeout to {why} ({left} left)."));
                    return;
                }
            }
        }
        self.pace = 1.0;
        self.no_huddle = false;
        self.ran_off = 0.0;
        if !self.running {
            // Clock restarts on the snap (or on the ready signal for some stops).
            return;
        }
        // Playing for the winning kick (`plays_for_kick`), the offense lets
        // the clock go: to the end of the play clock, or to the last seconds,
        // where a timeout sets up the kick (`last_call`). Without one it
        // leaves time to spike the ball first, unless it is fourth down.
        if sit.for_kick && !(self.user_is(o) && self.tempo == Tempo::Hurry) {
            let spike = self.sides[o].timeouts == 0 && self.down < self.rules().downs();
            let stop = if spike { LAST_SNAP } else { KICK_STOP };
            let gap = if self.rules().code.american() { RUN_DOWN } else { RUN_DOWN.min(self.rules().play_clock - 1.0) };
            let before = self.clock;
            self.pace = gap / 37.5;
            self.tick((gap - ready.unwrap_or(0.0)).max(0.0).min(self.clock - stop).max(0.0));
            self.ran_off = (before - self.clock).max(0.0);
            if self.sides[o].timeouts > 0 && self.clock <= LAST_SNAP {
                self.sides[o].timeouts -= 1;
                self.running = false;
                let left = self.sides[o].timeouts;
                self.log(o, format!("Timeout with {:.0} s left, to kick for the win ({left} left).", self.clock));
            }
            return;
        }
        let gap = if sit.hurry() {
            // The offense in the hurry-up stops the clock after a play in
            // bounds as real NFL offenses do: rarely before 1:00, then
            // more and more (`tables::real_offense_timeout`; it called one
            // after 75% of such plays from 1:40, real 8-13% to 1:00, and
            // so spent them with time to spare). Not when the chains have
            // stopped it (college and high school first downs): it starts
            // again on the ready signal, and the offense is at the line by
            // then (proposed, not confirmed).
            let warning = self.rules().two_minute_warning;
            let p = tables::real_offense_timeout(self.quarter, self.half_left(), warning);
            if ready.is_none() && self.sides[o].timeouts > 0 && p > 0.0 && self.rng.chance(p) {
                self.sides[o].timeouts -= 1;
                self.running = false;
                let left = self.sides[o].timeouts;
                self.log(o, format!("Timeout to stop the clock ({left} left)."));
                return;
            }
            self.no_huddle = true;
            // The hurry-up's snap to snap with the clock running (minor bug
            // 142: 13 s made 64.6 NFL plays a team game, real 61.9, and
            // 11.6 s between snaps in the last two minutes, real 18.1).
            // College and high school keep 13 s: their plays a team game
            // were already under real (FBS 64.8, real 66.6) and the chains
            // stop their clock on first downs (proposed, not confirmed).
            let gap = if self.rules().level == Level::NFL { 19.0 } else { 13.0 };
            // The clock play (engine gaps item 15): with too little time for
            // the hurry-up's snap, the offense gets to the line at once to
            // spike it or run its last play (`CLOCK_PLAY`).
            if (self.quarter == 2 || self.quarter >= 4) && self.half_left() < gap + LAST_SNAP {
                CLOCK_PLAY
            } else {
                gap
            }
        } else if self.four_minute_rule(o) == Some(live::FourMinute::RunItOut) && super::sheet::four_minute(&sit) {
            39.5
        } else if self.runs_down(o, r, &sit) {
            RUN_DOWN
        } else if self.user_is(o) && self.tempo != Tempo::Normal {
            // Your tempo (topic 5).
            if self.tempo == Tempo::Hurry {
                self.no_huddle = true;
                24.0
            } else {
                39.0
            }
        } else {
            // Tempo (S10): up-tempo systems go to the line without a huddle
            // on about a third of their snaps, everyone else now and then
            // (real NFL about 7% outside the two-minute drill); the averages
            // stay 33 and 37.5 seconds (proposed, not confirmed). In college
            // the coordinator's own tempo decides, and every snap comes
            // sooner (`COLLEGE_SNAP`).
            let college = self.college();
            let staff = &self.sides[o].team.staff;
            let huddle = match staff.off_scheme {
                OffScheme::AirRaid | OffScheme::SpreadOption => 38.0,
                _ => 38.2,
            };
            let share = super::guide::habit_pace(college, staff.off_scheme, staff.tempo, self.rules().year);
            // The head coach's tempo (update 2, G2), by its firmness.
            let share = staff.guide.pace.pull().map_or(share, |(p, k)| share + k * (p.share(college) - share));
            if college {
                let push = if self.down == 1 { HURRY_FIRST } else { HURRY_OTHER }
                    + if self.quarter == 4 && self.diff(o) <= -9 { HURRY_BEHIND } else { 0.0 };
                self.no_huddle = self.rng.chance(calling::lean_odds(share, push));
                let (at, sd) = if self.no_huddle { COLLEGE_HURRY } else { COLLEGE_SNAP };
                clamp(self.rng.normal(at, sd), at - 2.0 * sd, (at + 2.0 * sd).min(self.rules().play_clock + 1.0))
            } else if self.rng.chance(share) {
                self.no_huddle = true;
                24.0 + self.rng.range(-2.0, 2.0)
            } else {
                huddle + self.rng.range(-3.0, 3.0)
            }
        };
        // The other leagues' play clocks (X7): the CFL's 20 seconds from
        // the whistle, the spring leagues' 25 from the ready signal.
        let gap = if self.rules().code.american() { gap } else { gap.min(self.rules().play_clock - 1.0) };
        self.pace = gap / 37.5;
        let run = (gap - ready.unwrap_or(0.0)).max(0.0);
        let before = self.clock;
        self.tick(run);
        if self.running {
            self.ran_off = (before - self.clock).max(0.0);
        }
    }

    /// Whether the offense lets the play clock run down before this snap:
    /// ahead in the fourth quarter, eased with the game decided, or playing
    /// out the half. A college offense ahead does it on some snaps from the
    /// start of the quarter and on every one at its end, sooner two scores
    /// up: real leaders take 1.6 to 3 more seconds a snap at 12:30 and 4 to 5
    /// at 5:00 (`college_clock.json`), and none with a big lead before the
    /// fourth quarter.
    fn runs_down(&mut self, o: usize, r: &PlayRecord, sit: &calling::Situation) -> bool {
        let half_out = self.quarter == 2 && self.half_left() < 120.0 && !sit.half_go;
        let ahead = self.quarter == 4
            && self.diff(o) > 0
            && !(self.four_minute_rule(o) == Some(live::FourMinute::KeepAttacking) && super::sheet::four_minute(sit));
        if !self.college() {
            return ahead || self.sides[o].coach.read.ease > 0.0 || half_out;
        }
        if half_out || r.kind == PlayType::Kneel {
            return true;
        }
        ahead && {
            let gone = self.rules().quarter - self.clock;
            let share = if self.clock < 180.0 { 1.0 } else { 0.27 + 0.0008 * gone };
            self.rng.chance(share + if self.diff(o) >= 9 { 0.25 } else { 0.0 })
        }
    }

    fn value_after(&self, gain: f64, new_x: f64) -> f64 {
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        if gain >= self.togo {
            ep(1, 10.0f64.min(goal() - new_x), new_x)
        } else if self.down >= self.rules().downs() {
            -ep(1, 10.0, goal() - new_x)
        } else {
            ep(self.down + 1, self.togo - gain, new_x)
        }
    }

    fn estimate_epa(&self, r: &PlayRecord, new_x: f64, first: bool, turnover: bool, td: bool) -> f64 {
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        let after = if td {
            6.95
        } else if turnover {
            -ep(1, 10.0, goal() - new_x)
        } else if first {
            ep(1, 10.0, new_x)
        } else if self.down >= self.rules().downs() {
            -ep(1, 10.0, goal() - new_x)
        } else {
            ep(self.down + 1, (self.togo - (new_x - self.x)).max(1.0), new_x)
        };
        after - r.ep_before
    }

    #[allow(clippy::too_many_arguments)]
    fn why(
        &self,
        r: &PlayRecord,
        res: &SnapResult,
        label: &dyn Fn(u32) -> String,
        call: &OffCall,
        dcall: &DefCall,
        pen: bool,
    ) -> String {
        use scrimmage::Result as R;
        let mut w;
        let yd = |y: f64| format!("{:.0}", y);
        match res.result {
            R::Sack => {
                let s = r.sackers.first().copied();
                if let Some(s) = s {
                    let beat = res.notes.blocks.iter().find(|b| b.1 == s && !b.3);
                    let mv = res.notes.rush_wins.iter().find(|x| x.0 == s);
                    w = match (beat, mv) {
                        (Some(b), Some(m)) => format!(
                            "Sack by {}: he beat {} with a {} in {:.1}s, and the quarterback held it {:.1}s.",
                            label(s),
                            label(b.0),
                            m.1.name(),
                            m.2,
                            res.time_to_throw
                        ),
                        (Some(b), None) => format!(
                            "Sack by {}: he got off {}'s block after {:.1}s while nobody came open.",
                            label(s),
                            label(b.0),
                            b.4
                        ),
                        _ => format!(
                            "Sack by {}: he came free ({}), and the quarterback held it {:.1}s.",
                            label(s),
                            dcall.pressure.name(),
                            res.time_to_throw
                        ),
                    };
                } else {
                    w = format!("Sacked after {:.1}s.", res.time_to_throw);
                }
            }
            R::Interception => {
                let i = res.returner.map(label).unwrap_or_default();
                w = format!(
                    "Intercepted by {} on {} against {}: thrown into {:.1} yd of separation{}.",
                    i,
                    call.describe(),
                    dcall.coverage.name(),
                    res.separation,
                    if res.pressured { " under pressure" } else { "" }
                );
                if r.freelance.iter().any(|f| f.1) {
                    w.push_str(" He jumped the route.");
                }
            }
            R::Complete => {
                let t = res.target.map(label).unwrap_or_default();
                w = format!(
                    "Complete to {} for {} on {} against {} ({:.1} yd of separation, {} after the catch).",
                    t,
                    yd(r.yards),
                    call.describe(),
                    dcall.coverage.name(),
                    res.separation,
                    yd(res.yac)
                );
                if let Some(&(tk, _)) = res.notes.missed.first() {
                    w.push_str(&format!(" {} missed a tackle.", label(tk)));
                }
            }
            R::Incomplete => {
                let t = res.target.map(label).unwrap_or_default();
                w = if res.throw_away {
                    "Thrown away: nobody open and the pocket closing.".to_string()
                } else if res.drop {
                    format!("Dropped by {}.", t)
                } else if let Some(p) = res.pbu {
                    format!("Broken up by {} on a throw to {}.", label(p), t)
                } else {
                    format!("Incomplete to {}: off target.", t)
                };
            }
            R::Run | R::Scramble => {
                let c = res.carrier.map(label).unwrap_or_default();
                let what = if res.result == R::Scramble { "Scramble".to_string() } else { call.describe() };
                let pitched = if res.notes.pitched { " on the pitch" } else { "" };
                w = format!("{} by {}{} for {}", what, c, pitched, yd(r.yards));
                if r.yards <= 0.0 {
                    if let Some(t) = r.tacklers.first() {
                        let on = |lost: bool| res.notes.blocks.iter().find(|b| b.1 == *t && b.3 != lost);
                        match (on(true), on(false)) {
                            (Some(b), _) => {
                                w.push_str(&format!(": {} shed {} and made the stop.", label(*t), label(b.0)))
                            }
                            (_, Some(b)) => {
                                w.push_str(&format!(": {} made the stop out of {}'s block.", label(*t), label(b.0)))
                            }
                            _ => w.push_str(&format!(": {} came free and made the stop.", label(*t))),
                        }
                    } else {
                        w.push('.');
                    }
                } else {
                    w.push_str(&format!(" ({} before contact", yd(res.before_contact.max(0.0))));
                    let broken = res.notes.missed.len();
                    if broken > 0 {
                        w.push_str(&format!(", {} broken tackle{}", broken, if broken > 1 { "s" } else { "" }));
                    }
                    w.push_str(").");
                }
            }
            R::Kneel => w = "Kneel.".into(),
            R::Spike => w = "Spiked to stop the clock.".into(),
        }
        if let Some(f) = res.notes.fumbled {
            // How the ball came out, who came up with it and how far he
            // took it (engine gaps item 4).
            use super::sim::FumbleHow as H;
            let note = res.notes.fumble.unwrap_or_default();
            let how = match note.how {
                H::Snap => " on the snap",
                H::Sack => " on the sack",
                H::Throw => " as he threw",
                H::Exchange => " on the handoff",
                H::Pitch => " on the pitch",
                H::Reach => " reaching for the line",
                H::Muff => " muffing the kick",
                H::Hit => "",
            };
            let after = if note.out {
                ", out of bounds".to_string()
            } else {
                match res.notes.recovered {
                    Some((s, id)) => {
                        let n = note.ran.round() as i64;
                        let ran = if n >= 1 {
                            format!(
                                " and {} {n} {}",
                                if s == 0 { "advanced" } else { "run back" },
                                crate::world::folk::noun(n, "yard")
                            )
                        } else {
                            String::new()
                        };
                        format!(", recovered by {} ({}){ran}", label(id), if s == 0 { "offense" } else { "defense" })
                    }
                    None => String::new(),
                }
            };
            w.push_str(&format!(" Fumble by {}{how}{after}.", label(f)));
            if res.defense_td && res.result != R::Interception {
                w.push_str(if r.defense_td {
                    " Taken all the way back for a touchdown."
                } else {
                    " Taken all the way back, but a flag takes the score off the board."
                });
            }
        }
        // The extra man in the box, and what brought him there (`answers`).
        if r.kind == PlayType::Run && dcall.loaded() && r.box_count > 0 {
            let log = &self.sides[1 - r.offense].mem.opp_run_log;
            let a_carry = log.iter().map(|&y| y as f64).sum::<f64>() / log.len().max(1) as f64;
            if log.len() >= super::answers::RECENT && a_carry >= 6.0 {
                w.push_str(&format!(
                    " The safety had walked down, {} in the box: their last {} runs had gained {a_carry:.1} a carry.",
                    r.box_count,
                    log.len(),
                ));
            } else {
                w.push_str(&format!(" The safety had walked down, {} in the box.", r.box_count));
            }
        }
        if let Some(more) = self.sat_words(r, res, call) {
            w.push_str(&more);
        }
        if !res.notes.busts.is_empty() {
            w.push_str(&format!(" Busted assignment: {}.", label(res.notes.busts[0])));
        }
        if pen {
            for p in &r.penalties {
                if p.4 {
                    w.push_str(&format!(
                        " Penalty: {} on {}, {:.0} {}.",
                        p.0.name(),
                        label(p.2),
                        p.3,
                        crate::world::folk::noun(p.3.round_ties_even() as i64, "yard")
                    ));
                }
            }
        }
        w
    }
}

/// Tests only: the field goal kicker, the punter and the long snapper a
/// team sends out with the players at `out` (indexes) hurt.
#[cfg(test)]
pub(crate) fn kick_unit_men(team: &GameTeam, out: &[usize]) -> [usize; 3] {
    let mut side = Side::new(team, 99.0, 3);
    for &i in out {
        side.out[i] = true;
    }
    [side.fg_kicker(), side.punter(), side.snapper()]
}

/// Tests only: who holds a team's kicks with the players at `out` hurt and
/// each man in `sat` benched for the game, for the man beside him.
#[cfg(test)]
pub(crate) fn kick_holder(team: &GameTeam, out: &[usize], sat: &[(usize, usize)]) -> usize {
    let mut side = Side::new(team, 99.0, 3);
    for &i in out {
        side.out[i] = true;
    }
    side.subs.extend(sat.iter().map(|&(out, inn)| Sub { out, inn: Some(inn), until: None, note: 0 }));
    side.reseat();
    side.holder(side.fg_kicker(), side.snapper())
}

/// Tests only: the men who start at their own position on a healthy team.
#[cfg(test)]
pub(crate) fn starters_of(team: &GameTeam) -> Vec<usize> {
    let side = Side::new(team, 99.0, 3);
    (0..team.players.len()).filter(|&i| side.starts(i)).collect()
}

/// A kick unit of `n` with some men hurt and some pulled in a decided game.
#[cfg(test)]
pub(crate) fn kick_unit_with(
    team: &GameTeam,
    out: &[usize],
    benched: &[usize],
    receiving: bool,
    n: usize,
) -> Vec<usize> {
    let mut side = Side::new(team, 99.0, 3);
    for &i in out {
        side.out[i] = true;
    }
    for &i in benched {
        side.benched[i] = true;
    }
    side.kick_unit(receiving, n)
}

// ------------------------------------------------------------ game day control

impl<'a> Game<'a> {
    /// Your team in this game (9 when nobody plays it live).
    fn ctl_team(&self) -> usize {
        self.ctl.as_ref().map_or(9, |c| c.team)
    }

    fn user_is(&self, team: usize) -> bool {
        self.ctl.as_ref().is_some_and(|c| c.team == team)
    }

    /// Keep this play's tracking: your games, and in a live game the snaps
    /// since you last decided (the 2D view of the play you just called).
    fn recording(&self) -> bool {
        self.s.record || self.ctl.as_ref().is_some_and(|c| c.record_from > 0 && self.n >= c.record_from)
    }

    /// The passes `team`'s coordinator has told his men to expect from this
    /// look (`repeat`).
    fn watching(&self, team: usize, look: usize) -> [Option<super::repeat::Watch>; 2] {
        let side = &self.sides[team];
        super::repeat::watch(&super::repeat::expect(&side.mem, &side.team.staff.defense, look))
    }

    /// Seconds sooner the defense reads this play from what the two staffs
    /// bring past their level's usual one (`world::ten`): it is one of the
    /// opponent's 20 favorites that only the better prepared staff knows, or
    /// one of the two has its answers and the usual staff doesn't yet.
    fn reads_ahead(&self, o: usize, d: usize, kind: PlayKind) -> f64 {
        use crate::world::ten::sizes::{ANSWER_SOONER, KNOWN_SOONER, tried};
        let (off, def) = (&self.sides[o].team.staff, &self.sides[d].team.staff);
        // Between the two, for the better one or against the worse.
        let between = |[own, usual]: [f64; 2], at: f64| {
            (at >= usual && at < own) as i8 as f64 - (at >= own && at < usual) as i8 as f64
        };
        let mut sooner = 0.0;
        if def.knows[0] != def.knows[1] {
            // Which of the 20 he knows is luck of the week, the same all game.
            let play = match kind {
                PlayKind::Run(r) | PlayKind::Rpo(r, _) => r as u32,
                PlayKind::Pass(c) => 100 + super::playbook::film_concept(c) as u32,
                _ => return 0.0,
            };
            let key =
                (self.s.seed as u32) ^ (self.s.seed >> 32) as u32 ^ (play * 2 + o as u32).wrapping_mul(0x9E37_79B9);
            sooner += tried("KNOWN_SOONER", KNOWN_SOONER) * between(def.knows, 20.0 * Rng::new(key).next());
        }
        // The minute of the game, on an hour's clock at every level.
        let quarter = self.rules().quarter;
        let minute = 60.0 * (1.0 - self.game_left() / (4.0 * quarter)).max(0.0);
        let minute = if self.ot { 60.0 } else { minute };
        // `between` counts more plays known as better, an early minute too.
        sooner - tried("ANSWER_SOONER", ANSWER_SOONER) * (between(def.answers, minute) - between(off.answers, minute))
    }

    /// What the defense sitting on a pass did to this one, for the play's
    /// why (`repeat`): it had seen the play and stopped it, or it sat on
    /// another and the man broke the other way.
    fn sat_words(&self, r: &PlayRecord, res: &SnapResult, call: &OffCall) -> Option<String> {
        use super::playbook::film_concept;
        use super::repeat::{SAT_WORDS, sooner};
        let (PlayKind::Pass(i) | PlayKind::Rpo(_, i)) = call.kind else { return None };
        if r.kind == PlayType::Run {
            return None;
        }
        let d = 1 - r.offense;
        let on = self.watching(d, call.formation.look());
        let w = on.iter().flatten().find(|w| w.sure >= SAT_WORDS)?;
        let name = |k: usize| PASS_CONCEPTS[k].name;
        if w.concept as usize == film_concept(i) {
            let n = self.sides[d].mem.opp_pass_log.iter().filter(|s| s.concept == w.concept).count();
            (r.yards < 4.0 || r.turnover)
                .then(|| format!(" They had seen the {} {n} times today and sat on it.", name(i)))
        } else {
            // The man thrown to ran another route than the one they sat on.
            let id = res.target?;
            let at = r.on_field[0].iter().position(|&x| x == id).and_then(|k| r.roles[0].get(k))?;
            let role = call.formation.personnel.roles().iter().copied().find(|x| *x as u8 == *at)?;
            let ran = super::playbook::route_in(drawn(i, call.inside), &call.formation, role);
            let fooled = sooner(&[Some(*w), None], &call.formation, role, ran, call.inside) < 0.0;
            (fooled && r.yards >= 10.0)
                .then(|| format!(" They were sitting on the {}, and he broke another way.", name(w.concept as usize)))
        }
    }

    /// Your staff's word when a pass has been seen enough to matter: your
    /// defense told to expect it, or theirs sitting on yours. Once a play.
    fn sat_notes(&mut self, o: usize, on: &[Option<super::repeat::Watch>; 2]) {
        use super::repeat::{SAT_WORDS, counter};
        let Some(w) = on.iter().flatten().find(|w| w.sure >= SAT_WORDS).copied() else { return };
        let (k, d) = (w.concept as usize, 1 - o);
        let name = PASS_CONCEPTS[k].name;
        let team = if self.user_is(d) { d } else { o };
        if !self.user_is(team) || self.sides[team].mem.sat_told.contains(&w.concept) {
            return;
        }
        if team == d {
            let n = self.sides[d].mem.opp_pass_log.iter().filter(|s| s.concept == w.concept).count();
            self.log(d, format!("Your coordinator has told the defense to expect the {name}: they have called it {n} times. A route that starts like it and breaks another way will hurt more."));
        } else {
            let c = &self.sides[o].team.staff.offense;
            if self.sides[o].mem.sat_on[k] as f64 * (c.reading + c.adaptation) / 40.0 < SAT_WORDS / 3.0 {
                return;
            }
            self.log(
                o,
                format!(
                    "Your coordinator sees them sitting on the {name}. The {} starts like it and breaks another way.",
                    PASS_CONCEPTS[counter(k)].name
                ),
            );
        }
        self.sides[team].mem.sat_told.push(w.concept);
    }

    fn log(&mut self, team: usize, what: String) {
        self.res.log.push((self.n, team, what));
    }

    fn stop_ctx(&self) -> StopCtx {
        let yl = goal() - self.x;
        StopCtx {
            down: self.down,
            yardline_100: yl,
            half_left: self.half_left(),
            quarter: self.quarter,
            goal_to_go: yl <= 10.0 && self.togo >= yl - 0.01,
            trailing: self.ctl_team() < 2 && self.diff(self.ctl_team()) < 0,
            word: self.your_word_due().is_some() || self.your_ball_due().is_some(),
            td_foul: self.td_offer.is_some() || self.try_offer.is_some_and(|f| f.theirs || f.two),
            pull: false,
        }
    }

    /// A point where you may decide: your answer if you gave one here, or
    /// None (the staff decides; if the point stops for you, `probe` is set
    /// and the game stops once the staff's choice is known). `again`: the
    /// same snap asks again after a timeout or a word to a coach.
    fn ask(&mut self, ask: Ask, again: bool) -> Option<Input> {
        if self.paused {
            return None;
        }
        let mut sc = self.stop_ctx();
        sc.pull = !self.offers_at(ask).is_empty();
        let ctl = self.ctl.as_mut()?;
        let a = ctl.asked;
        ctl.asked += 1;
        if let Some(i) = ctl.input_at(a) {
            return Some(i.clone());
        }
        // The night's stop holds even when your staff has the snaps up to it
        // (`LiveGame::to_the_night`).
        if a < ctl.frontier && ask != Ask::Overnight || !(again || ctl.stops(ask, &sc)) {
            return None;
        }
        ctl.pause_at = Some(a);
        self.probe = Some(ask);
        None
    }

    /// Whether this snap stops for you when the staff kicks or kneels: that
    /// is the head coach's call, so a coordinator's game plays on. With a
    /// change to his lineup still open it is played again from kickoff past
    /// this point (`Control::past`), so the staff makes it before the snap
    /// as in any game.
    fn holds_kick(&mut self) -> bool {
        if self.probe != Some(Ask::Snap) {
            return false;
        }
        let open = !self.offers_at(Ask::Snap).is_empty();
        match self.ctl.as_mut() {
            Some(c) if c.job.is_some() => {
                if open {
                    c.past = c.pause_at.map(|a| a + 1);
                    return true;
                }
                c.pause_at = None;
                self.probe = None;
                false
            }
            _ => true,
        }
    }

    /// Stop the game here for you.
    fn hold(&mut self, p: Pending) {
        if let Some(c) = self.ctl.as_mut() {
            c.pending = Some(p);
        }
        self.paused = true;
        self.probe = None;
    }

    /// Where the game stands, for the screen.
    pub(crate) fn view(&self) -> View {
        let len = 4.0 * self.rules().quarter;
        let o = self.poss;
        let ep = ep_at(self.below_nfl(), self.down.max(1), self.togo, goal() - self.x);
        let lead = self.diff(0) as f64;
        let left = if self.ot { 300.0f64.min(self.clock) } else { self.game_left() };
        let wp_home = if self.over {
            match self.diff(0) {
                d if d > 0 => 1.0,
                d if d < 0 => 0.0,
                _ => 0.5,
            }
        } else {
            live::win_prob(lead, if o == 0 { ep } else { -ep }, left, len)
        };
        View {
            quarter: self.quarter,
            clock: if self.ot && !self.ot_timed() { 0.0 } else { self.clock.max(0.0) },
            overtime: self.ot,
            poss: o,
            x: self.x,
            down: self.down,
            togo: self.togo,
            ball_y: self.ball_y,
            score: [self.stats.team[0].points, self.stats.team[1].points],
            timeouts: [self.sides[0].timeouts, self.sides[1].timeouts],
            challenges: self.challenges,
            running: self.running,
            wp_home,
            plays: self.n,
            tempo: self.tempo,
            wind_home: self.wind_along(0),
        }
    }

    /// A decision for you, with the numbers your staff would give.
    fn pending(&self, ask: Ask) -> Pending {
        let mut p = Pending {
            ask,
            view: self.view(),
            staff_fourth: None,
            staff_off: None,
            staff_def: None,
            staff_two: false,
            td_foul: self.td_offer.filter(|_| ask == Ask::Pat),
            try_foul: self.try_offer.filter(|_| ask == Ask::Pat),
            staff_onside: false,
            staff_end: false,
            staff_toss: None,
            staff_challenge: false,
            free_kick: false,
            off_options: Vec::new(),
            def_options: Vec::new(),
            cards: Vec::new(),
            card: None,
            their_personnel: None,
            advice: Vec::new(),
            ruling: None,
            fourth_wp: None,
            no_punt: self.ot && !self.ot_timed(),
            fg_make: None,
            words: Vec::new(),
            talked: None,
            offers: self.offers_at(ask),
            men: Vec::new(),
            rattled: self.sides[self.poss].shaken.filter(|x| {
                let s = &self.sides[self.poss];
                let first = s.depth.list(Position::QB).iter().find(|&&i| !s.out[i]);
                first.is_some_and(|&i| s.team.players[i].id == x.id)
            }),
            ball: None,
        };
        let k = self.ctl_team();
        if matches!(ask, Ask::Snap | Ask::Defense | Ask::Halftime) {
            p.men = self.men(k);
            p.men.retain(|m| self.ctl.as_ref().is_none_or(|c| c.coaches(m.pos)));
        }
        // One word comes to you at a stoppage, the costliest (lane J24);
        // the others' position coaches have theirs before the snap.
        if matches!(ask, Ask::Snap | Ask::Defense)
            && let Some(w) = self.your_word_due()
            && let Some(i) = self.sides[k].team.players.iter().position(|p| p.id == w.id)
        {
            let staff = self.staff_word(k, i, w.mistake, w.play);
            let slips =
                if w.mistake == super::talk::Mistake::Pattern { self.sides[k].slips[i].clone() } else { Vec::new() };
            let others = self.words_ready(k).filter(|o| o.id != w.id).map(|o| o.id).collect();
            p.words.push(live::WordOffer { id: w.id, mistake: w.mistake, play: w.play, staff, slips, others });
        }
        if matches!(ask, Ask::Snap | Ask::Defense)
            && let Some(w) = self.your_ball_due()
        {
            let x = &self.sides[k].waits[w];
            let others = self.balls_ready().filter(|&(t, o)| t == k && o != w);
            p.ball = Some(live::BallOffer {
                id: self.sides[k].team.players[x.man].id,
                chances: x.chances,
                balls: x.balls,
                staff: self.staff_ball(k, w),
                feed: self.ctl.as_ref().is_none_or(|c| c.job.as_ref().is_none_or(|j| j.offense)),
                others: others.map(|(t, o)| self.sides[t].team.players[self.sides[t].waits[o].man].id).collect(),
            });
        }
        let o = self.poss;
        if ask == Ask::Snap {
            let yl = goal() - self.x;
            let dist = yl + self.kick_yards();
            if dist <= self.kicker_range(o) + 6.0 {
                p.fg_make = Some(self.fg_make_estimate(o, dist));
                p.free_kick = self.free_now;
            }
            if self.down == 4 {
                let worth = self.fourth_worth(o);
                let conv = worth.conv;
                let ot = self.situation().fourth.ot;
                if ot.is_some_and(|o| o.ball == calling::OvertimeBall::MustScore) {
                    let down = -self.diff(o);
                    p.advice.push(match down {
                        1..=2 => {
                            format!("Your last possession, down {down}: a field goal wins it, a stop ends the game.")
                        }
                        3 => "Your last possession, down 3: a field goal only ties it, a stop ends the game.".into(),
                        _ => format!("Your last possession, down {down}: without a touchdown the game is over."),
                    });
                }
                let togo =
                    if self.togo >= yl - 0.01 { "goal".to_string() } else { format!("{:.0}", self.togo.max(1.0)) };
                if self.rules().level == Level::HS {
                    p.advice.push(format!(
                        "No analyst on a high school staff: the book says 4th and {togo} converts about {:.0}% of the time.",
                        100.0 * conv
                    ));
                    let w = self.advised(o, self.fourth_model(&worth, ot));
                    let say = ["Go for it", "Punt it", "Kick it"];
                    if let Some(k) =
                        (0..3).filter(|&k| w[k] > 0.0).max_by(|&a, &b| w[a].same_cmp(&w[b]).then(b.cmp(&a)))
                    {
                        p.advice.push(format!("Your staff on the sideline: \"{}.\"", say[k]));
                    }
                } else {
                    // The analytics staff's numbers (Q37), as good as the head
                    // coach's Game Management (`advised`).
                    let w = self.advised(o, self.fourth_model(&worth, ot));
                    p.fourth_wp = Some(w);
                    let punt = if p.no_punt { String::new() } else { format!(", punt {:.0}%", 100.0 * w[1]) };
                    let kicks = ot.map_or(worth.kick.is_some(), |o| o.make > 0.05);
                    let kick = if kicks { format!(", kick {:.0}%", 100.0 * w[2]) } else { String::new() };
                    p.advice.push(format!(
                        "Analytics, win chance: go {:.0}%{punt}{kick}. Teams convert 4th and {togo} about {:.0}% of the time.",
                        100.0 * w[0],
                        100.0 * conv
                    ));
                }
            }
        }
        p
    }

    /// The pieces of the offense's call context on this snap.
    fn off_ctx(&self) -> (calling::OffCtx, f64) {
        let o = self.poss;
        let has_fb = self.sides[o].depth.list(Position::RB).len() >= 2;
        let te_count = self.sides[o].depth.list(Position::TE).iter().filter(|&&i| !self.sides[o].out[i]).count();
        let qb = self.sides[o].depth.list(Position::QB).iter().copied().find(|&i| !self.sides[o].out[i]);
        let qb_threat = qb.map_or(0.0, |i| qb_run(&self.sides[o].team.players[i]));
        let level = self.s.rules.level;
        let legs =
            qb.map_or(0.0, |i| qb_legs(&self.sides[o].team.players[i], level, self.sides[o].team.league.as_deref()));
        let ctx = calling::OffCtx {
            has_fb,
            te_count,
            qb_run: qb_threat,
            qb_legs: legs,
            level: self.rules().level,
            plan: self.sides[o].team.plan().0,
            designs: calling::sheet_designs(&self.sides[o].team.prep),
            burner: self.sides[o].burner_lean(),
            shots: self.sides[o].shots_lean(),
            lean: self.sides[o].lean(),
            players: self.rules().code.players,
            fit: self.off_fit(&self.situation()),
            kill: 0.0,
            shaken: self.shaken(o, qb),
        };
        (ctx, qb_threat)
    }

    /// What each call gains from the offense's men on this snap (lane SF10,
    /// `roster_fit`), with the back its staff puts on for the down.
    fn off_fit(&self, sit: &Situation) -> roster_fit::OffFit {
        let o = self.poss;
        let side = &self.sides[o];
        let men = side.off_men(self.situational_back(o, sit));
        if let Some((m, f)) = side.off_memo.get()
            && m == men
        {
            return f;
        }
        let f = roster_fit::OffFit::of(&side.team.players, &men, self.rules().level, side.team.league.as_deref());
        side.off_memo.set(Some((men, f)));
        f
    }

    /// What each look gives up with the defense's men on this snap.
    fn def_fit(&self) -> roster_fit::DefFit {
        let side = &self.sides[1 - self.poss];
        let men = side.def_men();
        if let Some((m, f)) = side.def_memo.get()
            && m == men
        {
            return f;
        }
        let f = roster_fit::DefFit::of(&side.team.players, &men, self.rules().level, side.team.league.as_deref());
        side.def_memo.set(Some((men, f)));
        f
    }

    /// The back a staff puts on for this down (scheme-fit item 11): on
    /// short yardage the back with whom the snap converts most often, on a
    /// passing down the one with whom those convert (`roster_fit::
    /// back_value`, as the engine pays them: on third and short a heavier
    /// back who drives his legs; on third and long the engine pays no
    /// back's hands or protection in conversions yet, so none comes on),
    /// among the backs fresh enough to go in, when he converts more often
    /// by `roster_fit::SIT_EDGE`. None when nobody beats the back the
    /// depth chart plays by that much, and on other downs. Your own staff
    /// reads it too: on a snap it calls for you it puts him on as any
    /// staff does, so a game you hand to your staff plays as the one-loop
    /// game; on a snap you call yourself your depth chart and packages
    /// play (`lineup`).
    fn situational_back(&self, o: usize, sit: &Situation) -> Option<usize> {
        // A back who has waited too long for a ball gets the next snaps
        // (`wants_ball`).
        if let Some(x) = self.sides[o].waits.iter().find(|x| x.calls > 0) {
            let (side, i) = (&self.sides[o], x.man);
            if side.team.players[i].position == Position::RB && side.can_go(i) && !side.held(i) {
                return Some(i);
            }
        }
        if !self.subs {
            return None;
        }
        let short = calling::short_call(sit);
        if !short && !passing_down(sit) {
            return None;
        }
        let side = &self.sides[o];
        // A back behind the number you gave him has the snap.
        if !side.owed_at(Position::RB, &[]).is_empty() {
            return None;
        }
        let level = self.rules().level;
        let th = if side.frozen { 0.0 } else { side.threshold(Position::RB) };
        let list = side.depth.list(Position::RB);
        let first = list.iter().copied().find(|&i| side.can_go(i))?;
        let league = side.team.league.as_deref();
        let value = |i: usize| roster_fit::back_value(&side.team.players[i], level, league, short);
        let best = list
            .iter()
            .copied()
            .filter(|&i| side.can_go(i) && !side.held(i) && side.energy[i] >= th)
            .map(|i| (i, value(i)))
            .max_by(|a, b| a.1.same_cmp(&b.1))?;
        (best.0 != first && best.1 > value(first) + roster_fit::SIT_EDGE).then_some(best.0)
    }

    /// The play caller's other calls from this box, in his order of
    /// preference (sending a call back gives the next one). Drawn on a
    /// stream of their own, so asking never moves the game.
    fn off_options(&self, sit: &Situation, ctx: &calling::OffCtx, staff_call: &OffCall) -> Vec<OffCall> {
        let o = self.poss;
        let staff = self.sides[o].team.staff;
        let base = (self.s.seed as u32) ^ self.n.wrapping_mul(0x9E37_79B9) ^ 0x0FF5_EA11;
        let mut out: Vec<OffCall> = Vec::new();
        let mut seen: Vec<(PlayKind, Personnel, usize)> = vec![(staff_call.kind, staff_call.formation.personnel, 1)];
        for j in 0..40u32 {
            let mut r = Rng::new(base.wrapping_add(j.wrapping_mul(0x85EB_CA6B)));
            let c = calling::call_offense(&staff, &self.sides[o].mem, sit, ctx, &mut r);
            if let Some(x) = seen.iter_mut().find(|x| x.0 == c.kind && x.1 == c.formation.personnel) {
                x.2 += 1;
                if let Some(k) =
                    out.iter().position(|y| y.kind == c.kind && y.formation.personnel == c.formation.personnel)
                {
                    let _ = k;
                }
                continue;
            }
            seen.push((c.kind, c.formation.personnel, 1));
            out.push(c);
        }
        // Most often drawn first: his preference.
        out.sort_by_key(|c| {
            std::cmp::Reverse(seen.iter().find(|x| x.0 == c.kind && x.1 == c.formation.personnel).map_or(0, |x| x.2))
        });
        out.truncate(8);
        out
    }

    fn def_options(&self, sit: &Situation, call: &OffCall, staff_call: &DefCall, qb_run: f64) -> Vec<DefCall> {
        let d = 1 - self.poss;
        let staff = self.sides[d].team.staff;
        let level = self.rules().level;
        let dctx = calling::DefCtx {
            qb_run,
            tip: 0.0,
            hitter: self.sides[d].safety_hitter(level),
            heavy: self.sides[d].blitz_lean(level),
            fit: self.def_fit(),
            shaken: {
                let o = self.poss;
                let qb = self.sides[o].depth.list(Position::QB).iter().copied().find(|&i| !self.sides[o].out[i]);
                self.shaken(o, qb)
            },
        };
        let base = (self.s.seed as u32) ^ self.n.wrapping_mul(0x7FEB_352D) ^ 0x0DEF_0BEE;
        let mut seen: Vec<(DefCall, usize)> = vec![(*staff_call, 1)];
        for j in 0..40u32 {
            let mut r = Rng::new(base.wrapping_add(j.wrapping_mul(0x846C_A68B)));
            let c = calling::call_defense(&staff, &self.sides[d].mem, sit, &call.formation, &dctx, &mut r);
            match seen.iter_mut().find(|x| x.0.coverage == c.coverage && x.0.pressure == c.pressure) {
                Some(x) => x.1 += 1,
                None => seen.push((c, 1)),
            }
        }
        let mut out: Vec<(DefCall, usize)> = seen.into_iter().skip(1).collect();
        out.sort_by_key(|x| std::cmp::Reverse(x.1));
        out.into_iter().take(8).map(|x| x.0).collect()
    }

    /// The plays your coordinator would call from here when his own choice
    /// is not a play (a try, a kick, a kneel or a spike), each with its card.
    fn offer_go(&mut self, p: &mut Pending) {
        p.off_options = self.go_options();
        self.look_cards(p);
    }

    fn go_options(&self) -> Vec<OffCall> {
        let sit = self.situation();
        let (ctx, _) = self.off_ctx();
        let none = OffCall::new(Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0), PlayKind::Kneel, 1.0, false);
        self.off_options(&sit, &ctx, &none)
    }

    /// Whether the advice on your screen is right in a hard decision: by the
    /// head coach's Game Management (`ten::sizes::advice_right`), one draw a
    /// play.
    fn advice_right(&self, team: usize) -> bool {
        let mut nr = Rng::new((self.s.seed as u32) ^ self.n.wrapping_mul(0x2C1B_3C6D) ^ 0xA5A5);
        nr.chance(self.sides[team].team.staff.advice)
    }

    /// The win chances your staff hands you: the best choice first when its
    /// advice is right, the two best the wrong way round when it isn't. A
    /// decision that isn't close it always gets right, and a choice that
    /// can't win (0) needs no analyst.
    fn advised(&self, team: usize, w: [f64; 3]) -> [f64; 3] {
        let mut by = [0usize, 1, 2];
        by.sort_by(|&a, &b| w[b].same_cmp(&w[a]).then(a.cmp(&b)));
        let (first, second) = (by[0], by[1]);
        let hard = w[second] > 0.0 && w[first] - w[second] < crate::world::ten::sizes::HARD;
        let mut said = w;
        if hard && !self.advice_right(team) {
            said.swap(first, second);
        }
        said.map(|x| if x <= 0.0 { 0.0 } else { clamp(x, 0.001, 0.999) })
    }

    /// The model's win chance of going, punting and kicking on this 4th
    /// down (no analyst's error): in overtime with what the possession has
    /// to do, otherwise `fourth_worth`. 0 for a kick nobody would try.
    fn fourth_model(&self, worth: &calling::FourthWorth, ot: Option<calling::Overtime4th>) -> [f64; 3] {
        ot.map_or([worth.go(), worth.punt, worth.kick.unwrap_or(0.0)], |o| o.win)
    }

    /// Your timeout.
    fn user_timeout(&mut self, team: usize) {
        if self.sides[team].timeouts == 0 {
            self.log(team, "No timeouts left.".into());
            return;
        }
        self.sides[team].timeouts -= 1;
        // The seconds the clock ran since the play ended come back, less
        // the moment the sideline takes to call it (minor bug 407:
        // `CALL_LAG`; the between-plays time is run off as the play ends,
        // before the game asks you).
        if self.running && self.ran_off > 0.0 {
            self.clock += (self.ran_off - CALL_LAG).max(0.0);
        }
        self.ran_off = 0.0;
        self.running = false;
        self.recover(0.02);
        let left = self.sides[team].timeouts;
        self.log(team, format!("Your timeout ({left} left)."));
    }

    /// A word to a coordinator: the matchup plan changes.
    fn apply_plan(&mut self, team: usize, pc: live::PlanChange) {
        if team > 1 {
            return;
        }
        let ids: Vec<u32> = self.sides[1 - team].team.players.iter().map(|p| p.id).collect();
        let id = |i: usize| ids.get(i).copied().unwrap_or(0);
        let mut said = Vec::new();
        let plan = &mut self.sides[team].mem.plan;
        if let Some(t) = pc.target_cb {
            plan.target_cb = t;
            plan.cb_yours = t.is_some();
            said.push(t.map_or("stop picking on one corner".to_string(), |i| format!("attack #{}", id(i))));
        }
        if let Some(b) = pc.bracket {
            plan.bracket = b;
            let staff = if plan.bracket_rate < 1.0 { plan.bracket_rate } else { 0.0 };
            plan.bracket_long = pc.bracket_when == live::BracketWhen::Long;
            plan.bracket_rate = match pc.bracket_when {
                live::BracketWhen::Staff => staff.max(super::calling::BRACKET_EVEN),
                _ => 1.0,
            };
            let when = match pc.bracket_when {
                live::BracketWhen::Every => "",
                live::BracketWhen::Long => " on third and long",
                live::BracketWhen::Staff => " now and then",
            };
            said.push(b.map_or("no more bracket".to_string(), |i| format!("bracket #{}{when}", id(i))));
        }
        if let Some(sp) = pc.spy {
            plan.spy = sp;
            said.push(if sp { "spy the quarterback".into() } else { "no spy".into() });
        }
        if let Some(k) = pc.kick_away {
            plan.vs.kick_deep = if k { 1.0 } else { 0.0 };
            said.push(if k { "kick away from their returner".into() } else { "kick it deep".into() });
        }
        if let Some(d) = pc.draws {
            plan.vs.draws = if d { plan.vs.draws.max(0.7) } else { 0.0 };
            said.push(if d { "draws and screens against their upfield rush".into() } else { "no extra draws".into() });
        }
        if !said.is_empty() {
            self.log(team, format!("Plan: {}.", said.join(", ")));
        }
    }

    /// May this team kick onside now? The NFL's kickoff from 2024 on asks
    /// for it to be declared: in 2024 only by a team that trails in the
    /// fourth quarter, in 2025 by one that trails, from 2026 by any team at
    /// any time (rule 6-1-1).
    fn onside_allowed(&self, team: usize) -> bool {
        if self.rules().level != Level::NFL || !self.rules().nfl_kickoff {
            return true;
        }
        let year = self.sides[team].team.staff.year;
        let trailing = self.diff(team) < 0;
        match year {
            2025 => trailing,
            2024 => trailing && self.quarter >= 4,
            _ => true,
        }
    }

    /// The coin toss (topic 3): the winner chooses. AI coaches choose by
    /// habit; you choose when you win it. `drawn` is the team the old flip
    /// sent the ball to: the winner is drawn so that, when the coaches'
    /// habits allow, the same team receives (so a seed's games mostly play
    /// as before). Returns the team that receives first.
    fn coin_toss(&mut self, drawn: usize) -> usize {
        let level = self.rules().level;
        let year = self.s.home.staff.year;
        let gm = [self.sides[0].team.staff.game_management, self.sides[1].team.staff.game_management];
        let ch = [
            live::ai_toss(level, year, gm[0], &mut self.toss_rng),
            live::ai_toss(level, year, gm[1], &mut self.toss_rng),
        ];
        let a = ch[drawn] == TossChoice::Receive;
        let b = ch[1 - drawn] == TossChoice::Defer;
        let coin = self.toss_rng.chance(0.5);
        let winner = match (a, b) {
            (true, false) => drawn,
            (false, true) => 1 - drawn,
            _ if coin => drawn,
            _ => 1 - drawn,
        };
        let mut choice = ch[winner];
        if self.user_is(winner) {
            match self.ask(Ask::Toss, false) {
                Some(Input::Toss(c)) if !matches!(c, TossChoice::DefenseFirst | TossChoice::OffenseFirst) => {
                    choice = c;
                    if choice == TossChoice::Defer && level == Level::NFL && year < 2008 {
                        choice = TossChoice::Receive;
                    }
                }
                Some(_) => {}
                None if self.probe == Some(Ask::Toss) => {
                    let mut p = self.pending(Ask::Toss);
                    p.staff_toss = Some(choice);
                    p.advice.push(self.toss_advice());
                    if level == Level::NFL && year < 2008 {
                        p.advice.push("Deferring is not allowed in the NFL before 2008.".into());
                    }
                    self.hold(p);
                    return drawn;
                }
                None => {}
            }
        }
        self.res.toss = Some((winner, choice));
        let name = self.sides[winner].team.name.clone();
        let receiver = match choice {
            TossChoice::Receive | TossChoice::OffenseFirst => winner,
            TossChoice::Goal => {
                self.flipped = self.cond.wind_along * if winner == 0 { 1.0 } else { -1.0 } < 0.0;
                1 - winner
            }
            _ => 1 - winner,
        };
        let what = match choice {
            TossChoice::Receive => "will receive",
            TossChoice::Defer => "defers to the second half",
            TossChoice::Kick => "will kick",
            TossChoice::Goal => "takes the wind",
            _ => "chooses",
        };
        self.res.log.push((0, winner, format!("{name} won the toss and {what}.")));
        receiver
    }

    fn toss_advice(&self) -> String {
        let w = self.cond.wind_along.abs() * self.cond.wind;
        if w >= 10.0 {
            format!(
                "A {:.0} mph wind blows along the field. Taking it gives you the wind at your back in the first and third quarters; deferring lets you choose again in the second half.",
                self.cond.wind
            )
        } else if self.rules().level == Level::NFL && self.s.home.staff.year < 2008 {
            "Little wind today. Most winners take the ball.".into()
        } else {
            "Little wind today. Most winners defer, to get the ball to start the second half.".into()
        }
    }

    /// The overtime toss: NFL winners mostly receive, college and high
    /// school winners take defense first. Returns the team with the first
    /// possession (NFL: the team that receives).
    fn ot_toss(&mut self, drawn: usize) -> usize {
        let level = self.rules().level;
        let ch = [live::ai_ot_toss(level, &mut self.toss_rng), live::ai_ot_toss(level, &mut self.toss_rng)];
        let gives = |t: usize, c: TossChoice| -> usize {
            match c {
                TossChoice::Receive | TossChoice::OffenseFirst => t,
                _ => 1 - t,
            }
        };
        let a = gives(drawn, ch[drawn]) == drawn;
        let b = gives(1 - drawn, ch[1 - drawn]) == drawn;
        let coin = self.toss_rng.chance(0.5);
        let winner = match (a, b) {
            (true, false) => drawn,
            (false, true) => 1 - drawn,
            _ if coin => drawn,
            _ => 1 - drawn,
        };
        let mut choice = ch[winner];
        if self.user_is(winner) {
            match self.ask(Ask::Toss, false) {
                Some(Input::Toss(c)) => choice = c,
                Some(_) => {}
                None if self.probe == Some(Ask::Toss) => {
                    let mut p = self.pending(Ask::Toss);
                    p.staff_toss = Some(choice);
                    p.advice.push(if level == Level::NFL {
                        "Overtime: both teams get the ball (since 2025 in the regular season too), then the next score wins.".into()
                    } else {
                        "Overtime from the 25: going second, you know what you need.".into()
                    });
                    self.hold(p);
                    return drawn;
                }
                None => {}
            }
        }
        let name = self.sides[winner].team.name.clone();
        self.log(winner, format!("{name} won the overtime toss."));
        gives(winner, choice)
    }

    /// What a ruling is worth to the offense, in expected points.
    fn ruling_value(&self, r: &SnapResult) -> f64 {
        // The tables are in yards to the goal on any field.
        let college = self.below_nfl();
        let ep = |down: u8, togo: f64, x: f64| ep_at(college, down, togo, goal() - x.clamp(1.0, goal() - 1.0));
        if r.touchdown && !r.turnover {
            return 6.95;
        }
        if r.defense_td {
            return -6.95;
        }
        if r.turnover {
            return -ep_at(self.below_nfl(), 1, 10.0, r.spot.clamp(1.0, goal() - 1.0));
        }
        let spot = if r.result == scrimmage::Result::Incomplete { self.x } else { r.spot };
        let line = self.x + self.togo;
        if spot >= line {
            ep(1, 10.0f64.min(goal() - spot), spot)
        } else if self.down >= 4 {
            -ep_at(self.below_nfl(), 1, 10.0, spot.clamp(1.0, goal() - 1.0))
        } else {
            ep(self.down + 1, line - spot, spot)
        }
    }

    /// The officials' ruling on a snap (topic 6): on a close call the crew
    /// can rule it wrong, at real rates by its eye; the booth, replay assist
    /// or a coach's challenge may set it right, by each level's rules and
    /// era. Every draw is on the officials' own stream.
    fn officiate(&mut self, truth: SnapResult, r: &mut PlayRecord) -> SnapResult {
        use scrimmage::Result as R;
        let o = self.poss;
        let d = 1 - o;
        let los = self.x;
        let line = los + self.togo;
        let mut alt = truth.clone();
        let carrier_or_target = truth.carrier.or(truth.target);
        // (what, chance it is close, truth favours the offense)
        // A ruling with no fumble leaves no loose ball behind it.
        let no_fumble = |alt: &mut SnapResult| {
            alt.notes.fumbled = None;
            alt.notes.fumble = None;
            alt.notes.recovered = None;
            alt.notes.forced_fumble = None;
            alt.fumble_at = None;
            alt.new_series = false;
        };
        let cand: Option<(CloseCall, f64, bool)> = if truth.result == R::Interception {
            alt.result = R::Incomplete;
            alt.turnover = false;
            alt.defense_td = false;
            alt.returner = None;
            alt.spot = los;
            no_fumble(&mut alt);
            Some((CloseCall::Interception, 0.15, false))
        } else if truth.turnover && truth.notes.fumbled.is_some() {
            alt.turnover = false;
            alt.defense_td = false;
            alt.safety = false;
            alt.returner = None;
            no_fumble(&mut alt);
            let ahead =
                if truth.result == R::Complete { truth.air_yards + 1.0 } else { truth.before_hit.max(0.0) + 1.5 };
            alt.spot = (los + ahead).clamp(los - 10.0, (goal() - 0.6).max(los - 10.0));
            Some((CloseCall::Fumble, 0.5, false))
        } else if truth.touchdown && !truth.turnover && !truth.defense_td {
            alt.touchdown = false;
            alt.spot = goal() - 0.6;
            Some((CloseCall::GoalLine, if los >= goal() - 5.0 { 0.2 } else { 0.05 }, true))
        } else if truth.result == R::Complete {
            alt.result = R::Incomplete;
            alt.spot = los;
            alt.out_of_bounds = false;
            alt.carrier = None;
            alt.yac = 0.0;
            alt.turnover = false;
            alt.notes.fumbled = None;
            let p = if truth.out_of_bounds {
                0.16
            } else if truth.air_yards >= 15.0 && truth.separation < 1.0 {
                0.10
            } else {
                0.02
            };
            Some((CloseCall::Catch, p, true))
        } else if truth.result == R::Incomplete && !truth.throw_away && truth.target.is_some() {
            alt.result = R::Complete;
            alt.carrier = truth.target;
            alt.spot = (los + truth.air_yards).min(goal());
            alt.touchdown = alt.spot >= goal();
            alt.yac = 0.0;
            Some((CloseCall::Catch, 0.05, false))
        } else if !truth.touchdown && !truth.turnover && (goal() - 1.5..goal()).contains(&truth.spot) {
            alt.touchdown = true;
            alt.spot = goal();
            Some((CloseCall::GoalLine, 0.25, false))
        } else if matches!(truth.result, R::Run | R::Complete | R::Scramble)
            && !truth.turnover
            && (truth.spot - line).abs() < 0.5
            && line < goal()
        {
            // A spot against the line to gain matters most on 3rd and 4th
            // down, but a first down is a first down on any.
            let over = truth.spot >= line;
            alt.spot = if over { line - 0.4 } else { line + 0.1 };
            Some((CloseCall::Spot, if self.down >= 3 { 0.5 } else { 0.3 }, over))
        } else if matches!(truth.result, R::Run | R::Complete | R::Scramble)
            && !truth.turnover
            && !truth.touchdown
            && !truth.out_of_bounds
            && !truth.notes.tacklers.is_empty()
        {
            alt.turnover = true;
            alt.returner = truth.notes.tacklers.first().copied();
            alt.notes.fumbled = carrier_or_target;
            alt.notes.fumble = Some(Default::default());
            alt.notes.recovered = alt.returner.map(|id| (1, id));
            alt.fumble_at = Some(truth.spot);
            Some((CloseCall::Fumble, 0.003, true))
        } else {
            None
        };
        let Some((call, p_close, fav_off)) = cand else { return truth };
        if !self.refs.chance(p_close) {
            return truth;
        }
        let wrong = self.refs.chance(live::WRONG_SHARE * self.eye.miss);
        let against = if wrong == fav_off { o } else { d };
        let (ruled, counter) = if wrong { (alt, truth) } else { (truth, alt) };
        let rp = self.replay;
        let nfl = self.rules().level == Level::NFL;
        let late = self.ot || ((self.quarter == 2 || self.quarter >= 4) && self.half_left() <= 120.0);
        let scoring = ruled.touchdown || counter.touchdown || ruled.defense_td || counter.defense_td;
        let turnover = ruled.turnover || counter.turnover;
        let booth_rule = (rp.booth_late && late && rp.challenges > 0)
            || (scoring && rp.booth_scores)
            || (turnover && rp.booth_turnovers);
        // The booth looks at every play it covers, but stops the game only
        // when the replay raises a doubt: a wrong ruling it nearly always
        // sees, a right one sometimes needs a look to confirm (proposed,
        // not confirmed: one in eight). The college booth sees most close
        // plays, not all.
        let covered = booth_rule || (rp.booth_all && self.refs.chance(0.85));
        let booth = covered && (wrong || self.refs.chance(0.12));
        let assist = !covered && rp.assist && wrong && self.refs.chance(0.35);
        let can_challenge = !covered
            && !assist
            && rp.challenges > 0
            && self.challenges[against] > 0
            && self.sides[against].timeouts > 0
            && !(nfl && late);
        // The replay assistant upstairs (stand-in for his eye: the head
        // coach's game management, read against the level's own coaches,
        // since the real rates are theirs; minor bug 140: read against 10,
        // NFL staffs hit the cap, threw only on sure things and won 54%):
        // "throw it" or "don't".
        let gm = self.sides[against].team.staff.game_management;
        let acc = clamp(0.80 + 0.025 * (gm - super::rules::coach_norm(self.rules().level)), 0.55, 0.92);
        let says = if wrong { self.refs.chance(acc) } else { self.refs.chance((1.0 - acc) * 0.6) };
        let swing = (self.ruling_value(&counter) - self.ruling_value(&ruled)).abs();
        let worth = swing >= 0.8 || self.refs.chance(swing / 0.8);
        let staff_throw = can_challenge && says && worth;
        let mut throw = staff_throw;
        let ruled_text = self.ruling_text(call, &ruled);
        if can_challenge && self.user_is(against) {
            // His word on your screen is the one your staff plays on, so a
            // game you hand to it goes as one you never watched.
            match self.ask(Ask::Challenge, false) {
                Some(Input::Challenge(b)) => throw = b,
                Some(_) => {}
                None if self.probe == Some(Ask::Challenge) => {
                    let mut p = self.pending(Ask::Challenge);
                    p.staff_challenge = staff_throw;
                    p.ruling = Some(ruled_text.clone());
                    p.advice.push(if says {
                        "Your replay assistant upstairs: \"Throw it. I think they missed it.\"".into()
                    } else {
                        "Your replay assistant upstairs: \"Don't. It looks right from here.\"".into()
                    });
                    let cost = "a lost challenge costs a timeout";
                    p.advice.push(format!(
                        "{} challenge{} and {} timeout{} left; {cost}.",
                        self.challenges[against],
                        if self.challenges[against] == 1 { "" } else { "s" },
                        self.sides[against].timeouts,
                        if self.sides[against].timeouts == 1 { "" } else { "s" },
                    ));
                    self.hold(p);
                    return ruled;
                }
                None => {}
            }
        }
        let reviewer = if booth {
            Reviewer::Booth
        } else if assist {
            Reviewer::Assist
        } else if throw {
            Reviewer::Challenge(against)
        } else {
            Reviewer::None
        };
        let overturned = match reviewer {
            Reviewer::Assist => true,
            Reviewer::None => false,
            _ => wrong && self.refs.chance(live::EVIDENCE),
        };
        if let Reviewer::Challenge(t) = reviewer {
            self.challenges[t] = self.challenges[t].saturating_sub(1);
            let name = self.sides[t].team.name.clone();
            if overturned {
                self.challenge_wins[t] += 1;
                if rp.third_after > 0 && self.challenge_wins[t] == rp.third_after {
                    self.challenges[t] += 1;
                }
                self.log(t, format!("{name} challenge won: the ruling is reversed."));
            } else {
                self.sides[t].timeouts = self.sides[t].timeouts.saturating_sub(1);
                let left = self.sides[t].timeouts;
                self.log(
                    t,
                    format!("{name} challenge lost: the ruling stands, and the timeout is charged ({left} left)."),
                );
            }
        }
        if reviewer == Reviewer::None && !wrong {
            return ruled;
        }
        let truth_text = self.ruling_text(call, if wrong { &counter } else { &ruled });
        let note = match (reviewer, overturned, wrong) {
            (Reviewer::Assist, _, _) => format!("Ruled {ruled_text}; fixed by replay assist: {truth_text}."),
            (Reviewer::Booth, true, _) => {
                format!("Ruled {ruled_text}; the booth reversed it after review: {truth_text}.")
            }
            (Reviewer::Booth, false, true) => format!(
                "Ruled {ruled_text}; reviewed by the booth, the ruling stands. The replays suggest {truth_text}."
            ),
            (Reviewer::Booth, false, false) => format!("Ruled {ruled_text}; confirmed by the booth."),
            (Reviewer::Challenge(_), true, _) => format!("Ruled {ruled_text}; reversed on a challenge: {truth_text}."),
            (Reviewer::Challenge(_), false, true) => format!(
                "Ruled {ruled_text}; challenged, the ruling stands (not enough to overturn). The replays suggest {truth_text}."
            ),
            (Reviewer::Challenge(_), false, false) => {
                format!("Ruled {ruled_text}; challenged, and the ruling is confirmed.")
            }
            (Reviewer::None, _, _) => format!("Ruled {ruled_text}; not reviewed. The replays show {truth_text}."),
        };
        r.officiating = Some(Officiating { call, wrong, reviewer, overturned, against, note });
        if overturned { counter } else { ruled }
    }

    fn ruling_text(&self, call: CloseCall, x: &SnapResult) -> String {
        use scrimmage::Result as R;
        let who = |id: Option<u32>| id.map_or(String::new(), |i| format!(" by #{i}"));
        match call {
            CloseCall::Interception => {
                if x.result == R::Interception {
                    format!("an interception{}", who(x.returner))
                } else {
                    "incomplete, no interception".into()
                }
            }
            CloseCall::Fumble => {
                if x.turnover {
                    format!("a fumble{}, recovered by the defense", who(x.notes.fumbled))
                } else {
                    "down by contact before the ball came out".into()
                }
            }
            CloseCall::GoalLine => {
                if x.touchdown {
                    "a touchdown, the ball across the goal line".into()
                } else {
                    "down short of the goal line".into()
                }
            }
            CloseCall::Catch => {
                if x.result == R::Complete {
                    format!("a catch{}", who(x.carrier.or(x.target)))
                } else {
                    format!("incomplete, the pass to{} not caught", who(x.target).replacen(" by", "", 1))
                }
            }
            CloseCall::Spot => {
                if x.spot >= self.x + self.togo {
                    "a first down".into()
                } else {
                    "short of the line to gain".into()
                }
            }
        }
    }
}

/// Expected points from the real NFL table for a down, distance and the
/// yards to the goal on this game's field: three-down football reads its
/// first down as the NFL's second (two plays left to make ten), and another
/// field's yards as their share of a 100-yard one. The American field
/// passes straight through.
pub(crate) fn ep_at(college: bool, down: u8, togo: f64, yards_to_goal: f64) -> f64 {
    tables::expected_points_in(college, nfl_down(down), togo, super::geom::to_100(yards_to_goal))
}

/// Win probability from the real NFL table, on this game's field.
pub(crate) fn wp_at(diff: i32, left: f64, yards_to_goal: f64) -> f64 {
    tables::win_probability(diff, left, super::geom::to_100(yards_to_goal))
}

/// The NFL down a down reads as: the same in four-down football; in the
/// CFL's three downs the first is the NFL's second, the third its fourth.
pub(crate) fn nfl_down(down: u8) -> u8 {
    let f = super::geom::field();
    if f.downs >= 4 || down == 0 { down } else { (down + 4 - f.downs).min(4) }
}

/// Yards a kick travels past the line of scrimmage to the goalposts: the
/// seven-yard hold and the posts behind the goal line (17 on the American
/// field, 7 in the CFL to 2026).
pub(crate) fn kick_add() -> f64 {
    7.0 + super::geom::field().post_depth
}

/// Standard normal CDF.
fn phi(x: f64) -> f64 {
    crate::athlete::phi(x)
}

/// A team's men at the roster lean's slots as its play caller reads them at
/// kickoff with everyone dressed: the offense's by the depth chart
/// (`Side::off_men`), the defense's by the jobs its staff names
/// (`Side::def_men`).
pub fn kickoff_men(team: &GameTeam, level: Level) -> roster_fit::Men {
    let side = Side::new(team, two_way_margin(level), 3);
    let mut m = side.off_men(None);
    let d = side.def_men();
    for s in roster_fit::Slot::ALL {
        if !s.offense() {
            m[s as usize] = d[s as usize];
        }
    }
    m
}

/// A defense's two body reads at kickoff with everyone dressed: its
/// safeties' hitter read and the blitz lean from its linebackers' and
/// corners' weight (tests).
#[cfg(test)]
pub(crate) fn body_leans(team: &GameTeam, level: Level) -> (f64, f64) {
    let side = Side::new(team, two_way_margin(level), 3);
    (side.safety_hitter(level), side.blitz_lean(level))
}

/// A league's own typical men (realism audit, the run lean): each team's
/// men at the roster lean's slots as its play caller reads them at kickoff
/// with everyone dressed (`Side::off_men`, `Side::def_men`), averaged over
/// the league's teams (`roster_fit::LeagueSum`). A team that can't
/// dress a side counts for nothing.
pub fn league_men(teams: &[&GameTeam], level: Level) -> roster_fit::LeagueMen {
    let mut sum = roster_fit::LeagueSum::default();
    league_add(&mut sum, teams, level);
    sum.finish(level)
}

/// How far a league's third safeties are ahead of its third corners as their
/// staffs see them, at the nickel's job, at the strong safety's and on the
/// corners' own list, where a safety pays for a spot he never played: the
/// mean over the teams that dress both.
pub fn third_backs(teams: &[&GameTeam]) -> [f64; 3] {
    use rayon::prelude::*;
    let of = |t: &&GameTeam| -> Option<[f64; 3]> {
        let third = |pos: Position| {
            let mut men: Vec<&GamePlayer> = t.players.iter().filter(|p| p.position == pos).collect();
            men.sort_by(|a, b| seen_at(b, pos).same_cmp(&seen_at(a, pos)));
            men.get(2).copied()
        };
        let (s, c) = (third(Position::S)?, third(Position::CB)?);
        let [nb, ss] = [Spot::NB, Spot::SS].map(|x| s.spot_r[x.index()] + s.held - c.spot_r[x.index()] - c.held);
        Some([nb, ss, seen_at(s, Position::CB) - s.cross_cost(Position::CB) - seen_at(c, Position::CB)])
    };
    let all: Vec<[f64; 3]> = teams.par_iter().filter_map(of).collect();
    let n = all.len().max(1) as f64;
    [0, 1, 2].map(|k| all.iter().map(|x| x[k]).sum::<f64>() / n)
}

/// How far the third safeties were ahead of the third corners when an open
/// career starts (`third_backs`): the league `FLEX_COVER` keeps at the real
/// number of safeties and corners on the field (2.15 and 2.70 a club, real
/// 2.14 and 2.69). The mean of four full worlds. Proposed, not confirmed.
const THIRDS_SIZED: [f64; 3] = [-1.7, 2.5, -6.1];

/// What a league's third safeties have gained on its third corners since the
/// packages were sized (`LeagueMen::thirds`). The bare ratings put a third
/// safety on the field for a third corner a little more often each year, and
/// in an open career a man grows by what he plays: the safeties learned the
/// corner's work and the corners stopped, from 0.7 points between them to 5.4
/// in twelve seasons.
pub fn thirds_ahead(teams: &[&GameTeam]) -> [f32; 3] {
    let now = third_backs(teams);
    [0, 1, 2].map(|k| (now[k] - THIRDS_SIZED[k]) as f32)
}

/// Adds a batch of a league's teams to its sum, in order: each read on all
/// cores, then summed one by one.
pub fn league_add(sum: &mut roster_fit::LeagueSum, teams: &[&GameTeam], level: Level) {
    use rayon::prelude::*;
    let dressed: Vec<&GameTeam> = teams.iter().copied().filter(|t| t.players.len() >= 22).collect();
    let men: Vec<roster_fit::Men> = dressed.par_iter().map(|t| kickoff_men(t, level)).collect();
    for (t, m) in dressed.iter().zip(&men) {
        sum.add(&t.players, m, level);
    }
}

/// Play a game on a fixed neutral field, mostly for tools and tests.
pub fn quick_game(home: &GameTeam, away: &GameTeam, level: Level, seed: u64) -> GameResult {
    quick_game_with(home, away, level, seed, [garbage::Context::default(); 2])
}

/// `quick_game` with what the season does to each head coach's read of a
/// decided game.
pub fn quick_game_with(
    home: &GameTeam,
    away: &GameTeam,
    level: Level,
    seed: u64,
    context: [garbage::Context; 2],
) -> GameResult {
    if let Some((h, a)) = experiment::adjust(home, away) {
        let mut s = GameSetup::new(&h, &a, level, seed);
        s.cond = Conditions { crowd: 0.5, ..Conditions::default() };
        s.context = context;
        return play_game(&s);
    }
    let mut s = GameSetup::new(home, away, level, seed);
    s.cond = Conditions { crowd: 0.5, ..Conditions::default() };
    s.context = context;
    play_game(&s)
}

/// Where a game is played and what it asks of each team (section 4 and
/// trial 4 topic 3): the weather, the crowd and altitude in `cond`, a
/// neutral site, each team's road wear and how unused it is to the cold.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Venue {
    pub cond: Conditions,
    /// How the weather turns during the game.
    #[serde(default)]
    pub sky: Sky,
    /// No home crowd.
    pub neutral: bool,
    pub wear: [f64; 2],
    pub cold_unused: [f64; 2],
    /// The season (0 for today's rules).
    #[serde(default)]
    pub year: i32,
    /// For the views only: the local kickoff hour and a roof over the field.
    #[serde(default)]
    pub kickoff: f32,
    #[serde(default)]
    pub indoor: bool,
    /// Keep the setup for replays (your games).
    #[serde(default)]
    pub keep: bool,
    /// A playoff game: overtime is played out (update 3, F25).
    #[serde(default)]
    pub playoff: bool,
    /// `GameSetup::routes`.
    #[serde(default)]
    pub routes: bool,
}

/// A quick game at a venue.
pub fn quick_game_in(
    home: &GameTeam,
    away: &GameTeam,
    level: Level,
    seed: u64,
    context: [garbage::Context; 2],
    venue: Venue,
) -> GameResult {
    let adjusted = experiment::adjust(home, away);
    let (home, away) = match &adjusted {
        Some((h, a)) => (h, a),
        None => (home, away),
    };
    let mut s = GameSetup::new(home, away, level, seed);
    // The season's own rule book (update 3, F25).
    s.rules = Rules::for_year(level, venue.year, venue.playoff);
    s.playoff = venue.playoff;
    s.cond = venue.cond;
    s.sky = venue.sky;
    s.neutral = venue.neutral;
    s.wear = venue.wear;
    s.cold_unused = venue.cold_unused;
    s.year = venue.year;
    s.context = context;
    s.keep = venue.keep;
    s.routes = venue.routes;
    s.kickoff = venue.kickoff;
    s.indoor = venue.indoor;
    play_game(&s)
}

/// A quick game under another league's rule book (X7): pro players, the
/// book's field, rules and clock.
pub fn quick_game_book(
    home: &GameTeam,
    away: &GameTeam,
    book: super::books::Book,
    year: i32,
    seed: u64,
    venue: Venue,
    playoff: bool,
) -> GameResult {
    let mut s = GameSetup::new(home, away, Level::NFL, seed);
    s.rules = Rules::for_book(book, year);
    s.year = year;
    // A playoff game plays its overtime out: no ties.
    s.playoff = playoff;
    s.cond = venue.cond;
    s.sky = venue.sky;
    s.neutral = venue.neutral;
    s.wear = venue.wear;
    s.cold_unused = venue.cold_unused;
    play_game(&s)
}

#[allow(dead_code)]
fn unused() -> crate::game::geom::V2 {
    v2(0.0, 0.0)
}

/// Tests only: the home side's fair catch at `x` with `clock` left in a
/// quarter and the score `points`, and what follows it: the plays, and
/// whether that half (or the game) is over after the next snap.
#[cfg(test)]
pub(crate) fn after_fair_catch(
    setup: &GameSetup,
    x: f64,
    quarter: u8,
    clock: f64,
    points: [i32; 2],
) -> (Vec<PlayRecord>, bool) {
    let mut g = bare_game(setup, setup.home, setup.away, x, setup.seed);
    g.quarter = quarter;
    g.clock = clock;
    g.running = false;
    for (t, &p) in points.iter().enumerate() {
        g.stats.team[t].points = p;
    }
    while g.stats.quarters.len() < quarter as usize {
        g.stats.quarters.push([0, 0]);
    }
    let before = g.stats.plays.len();
    g.fair_caught();
    g.end_of_period();
    if !g.over && g.quarter == quarter {
        g.scrimmage();
        g.end_of_period();
    }
    (g.stats.plays[before..].to_vec(), g.over || g.quarter != quarter)
}

/// Tests only: how far from the end zone a tied game's first overtime
/// series starts.
#[cfg(test)]
pub(crate) fn overtime_spot(setup: &GameSetup) -> f64 {
    let mut g = bare_game(setup, setup.home, setup.away, 50.0, setup.seed);
    g.quarter = 4;
    while g.stats.quarters.len() < 4 {
        g.stats.quarters.push([0, 0]);
    }
    g.start_overtime();
    goal() - g.x
}

/// Tests only: a kickoff by the home side from its own `from`.
#[cfg(test)]
pub(crate) fn one_kickoff(setup: &GameSetup, from: f64) -> PlayRecord {
    let mut g = bare_game(setup, setup.home, setup.away, 50.0, setup.seed);
    g.kickoff(0, from, false);
    g.stats.plays.pop().expect("a kickoff")
}

/// Tests only: the home side's try after a touchdown in the second quarter,
/// for two or a kick, under a crew that throws `flags` times the usual
/// fouls at the snap and in the blocks: the plays, the points it was worth
/// and the yards marked off on the kickoff.
#[cfg(test)]
pub(crate) fn touchdown_try(setup: &GameSetup, two: bool, flags: f64) -> (Vec<PlayRecord>, [i32; 2], f64) {
    let mut g = bare_game(setup, setup.home, setup.away, 98.0, setup.seed);
    g.crew = Crew { holding: flags, pass_interference: flags, pre_snap: flags, personal: flags, standard: 0.0 };
    g.quarter = 2;
    g.clock = 600.0;
    g.stats.quarters = vec![[0, 0]; 2];
    g.stats.team[0].points = 6;
    let mut t = Try {
        team: 0,
        pts: 2,
        scrimmage: two,
        from: [g.rules().two_point_from, g.rules().xp_from],
        pick: true,
        only: None,
        later: g.td_foul_later(0),
        flags: 0,
    };
    while g.one_try(&mut t) {}
    (g.stats.plays.clone(), [g.stats.team[0].points - 6, g.stats.team[1].points], -g.kick_back)
}

/// A bare game at one spot, for the trace tools.
fn bare_game<'a>(setup: &'a GameSetup, off: &'a GameTeam, def: &'a GameTeam, los: f64, seed: u64) -> Game<'a> {
    let mut g = Game {
        s: setup,
        cond: setup.cond,
        turned: 0,
        warm_by: 0,
        damp: (0.0, 0),
        sides: [Side::new(off, 99.0, 3), Side::new(def, 99.0, 3)],
        rng: Rng::new(seed as u32),
        crew: Crew { holding: 1.0, pass_interference: 1.0, pre_snap: 0.0, personal: 1.0, standard: 0.0 },
        stats: GameStats { level: Some(setup.rules.level), ..Default::default() },
        res: GameResult::default(),
        quarter: 1,
        clock: 900.0,
        running: false,
        poss: 0,
        x: los,
        down: 1,
        togo: 10.0,
        ball_y: mid(),
        next: Next::Scrimmage,
        over: false,
        receive_first: 0,
        n: 0,
        after_turnover: false,
        two_min_warned: false,
        warned_in_play: false,
        ran_off: 0.0,
        untimed: false,
        free_kick: false,
        free_now: false,
        pace: 1.0,
        no_huddle: false,
        drives_seen: 0,
        kick_back: 0.0,
        half_back: None,
        td_foul: None,
        td_offer: None,
        try_flag: None,
        try_offer: None,
        series_back: 0.0,
        ot: false,
        ot_round: 0,
        ot_poss: [0, 0],
        ot_first: 0,
        drive_start_poss: 0,
        mind: Rng::new(seed as u32 ^ 0x6A09_E667),
        reviewed: None,
        ctl: None,
        paused: false,
        probe: None,
        subs: false,
        snap_input: None,
        fourth_note: None,
        mark: (false, false, false, String::new()),
        // A trace shows the play as it happened: no officials' mistakes.
        eye: live::Eye { miss: 0.0 },
        refs: Rng::new(live::ref_seed(seed)),
        replay: Replay::of(Level::HS, 0),
        challenges: [0; 2],
        challenge_wins: [0; 2],
        flipped: false,
        tempo: Tempo::Normal,
        toss_rng: Rng::new(live::toss_seed(seed)),
        trying: false,
        must_go: false,
        def_script: false,
        guessed: Default::default(),
        kick_look: false,
        kick_delay: false,
        fake: None,
        fake_kick: false,
        due: Vec::new(),
        scanned: 0,
        drive_fouls: Vec::new(),
        word_pick: None,
        ball_due: Vec::new(),
        ball_pick: None,
        waited: None,
        seen: 0,
        looks: [[0; 2]; 2],
        offers: [Vec::new(), Vec::new()],
        qb_changes: [0; 2],
        drill: Drill::Team,
        drill_rep: 0,
    };
    g.stats.quarters.push([0, 0]);
    g
}

/// Debug tooling: run one snap with a given call from a spot, printing the
/// tracked play as it goes.
pub fn trace_snap(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    call: OffCall,
    dcall: DefCall,
    los: f64,
    seed: u64,
) -> PlayRecord {
    trace_snap_opt(off, def, level, call, dcall, los, seed, true)
}

/// Run one snap with or without the agent trace.
#[allow(clippy::too_many_arguments)]
pub fn trace_snap_opt(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    call: OffCall,
    dcall: DefCall,
    los: f64,
    seed: u64,
    trace: bool,
) -> PlayRecord {
    let setup = GameSetup::new(off, def, level, seed);
    let mut g = bare_game(&setup, off, def, los, seed);
    super::sim::TRACE.store(trace, std::sync::atomic::Ordering::Relaxed);
    let r = g.run_scrimmage_call(call, Some(dcall));
    super::sim::TRACE.store(false, std::sync::atomic::Ordering::Relaxed);
    r
}

/// One snap of `call` against `dcall` on a down and distance, for the
/// tools that measure what a call gains with a team's men
/// (`call_values roster`): `trace_snap_opt` from any down.
#[allow(clippy::too_many_arguments)]
pub fn trace_snap_at(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    call: OffCall,
    dcall: DefCall,
    los: f64,
    down: u8,
    togo: f64,
    seed: u64,
) -> PlayRecord {
    let setup = GameSetup::new(off, def, level, seed);
    let mut g = bare_game(&setup, off, def, los, seed);
    g.down = down;
    g.togo = togo;
    g.run_scrimmage_call(call, Some(dcall))
}

/// Tests only: `trace_snap_opt` against a defense that has seen these passes
/// today (`repeat`).
#[cfg(test)]
pub(crate) fn snap_having_seen(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    call: OffCall,
    dcall: DefCall,
    seen: Vec<super::repeat::Seen>,
    seed: u64,
) -> PlayRecord {
    let setup = GameSetup::new(off, def, level, seed);
    let mut g = bare_game(&setup, off, def, 35.0, seed);
    g.sides[1].mem.opp_series = seen.iter().map(|s| s.series).max().unwrap_or(0) + 1;
    g.sides[1].mem.opp_pass_log = seen;
    g.run_scrimmage_call(call, Some(dcall))
}

/// Tests only: `trace_snap_opt` against a defense that keeps a second man on
/// this receiver.
#[cfg(test)]
pub(crate) fn snap_with_two_on(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    call: OffCall,
    dcall: DefCall,
    man: u32,
    seed: u64,
) -> PlayRecord {
    let setup = GameSetup::new(off, def, level, seed);
    let mut g = bare_game(&setup, off, def, 35.0, seed);
    g.sides[1].mem.plan.bracket = off.players.iter().position(|p| p.id == man);
    g.sides[1].mem.plan.bracket_rate = 1.0;
    g.run_scrimmage_call(call, Some(dcall))
}

/// Tests only: `trace_snap_opt` with `rattle` points off the passer's habit
/// of holding the ball going in: the play, and the passer's edge, his
/// rattle and what his caller thinks of it after the play.
#[cfg(test)]
pub(crate) fn snap_rattled(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    call: OffCall,
    dcall: DefCall,
    rattle: f64,
    seed: u64,
) -> (PlayRecord, f64, f64, f64) {
    let setup = GameSetup::new(off, def, level, seed);
    let mut g = bare_game(&setup, off, def, 35.0, seed);
    let qb = g.sides[0].depth.list(Position::QB)[0];
    g.sides[0].pulse[qb].rattle = rattle;
    let r = g.run_scrimmage_call(call, Some(dcall));
    (r, g.sides[0].edge[qb], g.sides[0].pulse[qb].rattle, g.shaken(0, Some(qb)))
}

/// Tests only: whether the staff calls a kneel on this snap, and whether
/// the half's last snap is thrown deep instead (`Last::Heave`). `off` has
/// the ball `los` yards from its own goal line, the score tied.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn kneel_call(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    quarter: u8,
    clock: f64,
    down: u8,
    los: f64,
    tos: u8,
) -> (bool, bool) {
    let setup = GameSetup::new(off, def, level, 5);
    let mut g = bare_game(&setup, off, def, los, 5);
    (g.quarter, g.clock, g.down, g.two_min_warned) = (quarter, clock, down, true);
    g.sides[1].timeouts = tos;
    let last = g.last_call(0, goal() - los + kick_add(), g.kicker_range(0));
    (last == Some(Last::Kneel) || last.is_none() && g.should_kneel(), last == Some(Last::Heave))
}

/// Tests only: the setup's home side with first and ten at `x`, `clock`
/// left in the fourth quarter, the score `points` and the timeouts
/// `timeouts`: the plays until the ball changes hands, a side scores or
/// regulation ends, and the timeouts left.
#[cfg(test)]
pub(crate) fn last_drive(
    setup: &GameSetup,
    x: f64,
    clock: f64,
    points: [i32; 2],
    timeouts: [u8; 2],
) -> (Vec<PlayRecord>, [u8; 2]) {
    let mut g = bare_game(setup, setup.home, setup.away, x, setup.seed);
    (g.quarter, g.clock, g.running) = (4, clock, false);
    g.two_min_warned = clock <= 120.0;
    for t in 0..2 {
        g.stats.team[t].points = points[t];
        g.sides[t].timeouts = timeouts[t];
    }
    while g.stats.quarters.len() < 4 {
        g.stats.quarters.push([0, 0]);
    }
    let still = |g: &Game| {
        !g.over
            && g.quarter == 4
            && g.poss == 0
            && matches!(g.next, Next::Scrimmage)
            && (0..2).all(|t| g.stats.team[t].points == points[t])
    };
    let mut guard = 0;
    while still(&g) && guard < 60 {
        guard += 1;
        g.scrimmage();
        g.end_of_period();
    }
    (std::mem::take(&mut g.stats.plays), [g.sides[0].timeouts, g.sides[1].timeouts])
}

/// One kickoff by `off` to `def` with the level's rules, for the trace
/// tools: the play record and where the receiving team takes over.
pub fn trace_kickoff(off: &GameTeam, def: &GameTeam, level: Level, seed: u64, trace: bool) -> (PlayRecord, f64) {
    let setup = GameSetup::new(off, def, level, seed);
    let mut g = bare_game(&setup, off, def, 35.0, seed);
    super::sim::TRACE.store(trace, std::sync::atomic::Ordering::Relaxed);
    let from = g.rules().kickoff_from;
    g.kickoff(0, from, false);
    super::sim::TRACE.store(false, std::sync::atomic::Ordering::Relaxed);
    (g.stats.plays.pop().expect("a kickoff record"), g.x)
}

/// A practice snap's situation (training topic 8): the down, distance and
/// spot the period sets, the time left in the half for two-minute work,
/// and whether the period is all runs or all passes.
#[derive(Clone, Copy, Debug)]
pub struct PracticeSnap {
    pub down: u8,
    pub togo: f64,
    pub yardline_100: f64,
    pub half_left: f64,
    pub run: Option<bool>,
    /// A team snap, or a drill that is not eleven on eleven (a 7-on-7, a
    /// one-on-one at either station).
    pub drill: Drill,
}

/// Practice snaps on the engine (training topic 8, choice 3): `off`'s
/// offense against `def`'s defense, each snap called by the two staffs for
/// its situation as on game day (the week's call sheet included). Every
/// snap starts fresh: practice has its own fatigue and injuries (the
/// training model), so the engine's are cleared between snaps. The plays
/// come back booked, with their grades, in a game's stats.
pub fn practice_snaps(off: &GameTeam, def: &GameTeam, level: Level, snaps: &[PracticeSnap], seed: u64) -> GameStats {
    practice_film(off, def, level, snaps, seed, false).0
}

/// The practice snaps with each one's frames beside it when `record` is on
/// (none for a play the engine never tracks): watching a period plays the
/// same snaps again. The frames are output only (`pose.rs`), so the plays
/// are the same either way.
pub fn practice_film(
    off: &GameTeam,
    def: &GameTeam,
    level: Level,
    snaps: &[PracticeSnap],
    seed: u64,
    record: bool,
) -> (GameStats, Vec<Option<Vec<Frame>>>) {
    // A fix shows on the practice field first (individual practice topic
    // 6.2): practice reads each man's flaws and tools as they are there.
    let practice = |t: &GameTeam| {
        let mut t = t.clone();
        t.players.iter_mut().for_each(|p| p.craft.to_practice());
        t
    };
    let (off, def) = (&practice(off), &practice(def));
    let mut setup = GameSetup::new(off, def, level, seed);
    setup.record = record;
    let mut g = bare_game(&setup, off, def, 35.0, seed);
    let fresh: [Vec<f64>; 2] = [g.sides[0].energy.clone(), g.sides[1].energy.clone()];
    let mut stats = GameStats { level: Some(level), ..Default::default() };
    let mut film = Vec::new();
    // Each drill's reps so far: who works the next one turns on it.
    let mut reps = [0u32; 4];
    for (k, s) in snaps.iter().enumerate() {
        for (side, e) in g.sides.iter_mut().zip(fresh.iter()) {
            side.energy.clone_from(e);
            side.out.iter_mut().for_each(|o| *o = false);
            side.hurt.iter_mut().for_each(|h| *h = None);
            side.sideline.iter_mut().for_each(|x| *x = None);
        }
        g.rng = Rng::new((seed as u32) ^ (k as u32).wrapping_mul(0x9E37_79B9));
        g.poss = 0;
        g.x = clamp(100.0 - s.yardline_100, 1.0, 99.0);
        g.down = s.down.clamp(1, 4);
        g.togo = s.togo.clamp(1.0, 30.0).min(s.yardline_100);
        g.quarter = if s.half_left < 900.0 { 2 } else { 1 };
        g.clock = s.half_left.min(900.0);
        g.ball_y = super::geom::mid();
        g.stats.plays.clear();
        g.drill = s.drill;
        g.drill_rep = reps[s.drill as usize];
        reps[s.drill as usize] += 1;
        let mut r = g.snap_play_as(false, s.run);
        drill_record(&mut r, s.drill);
        if record {
            let of = g.res.frames.iter().rposition(|f| f.0 == r.n);
            film.push(of.map(|i| g.res.frames.swap_remove(i).1));
            g.res.frames.clear();
        }
        stats.book(&r);
        stats.plays.push(r);
    }
    (stats, film)
}

/// A drill's rep as the staff keeps it (practice drills): marked as the
/// drill it was, and a pass-rush one-on-one is the blocker's and the
/// rusher's alone: the passer is the bag they work to, and the rep is the
/// rusher's when he got there or beat the block, the blocker's when he
/// held him up to the whistle.
fn drill_record(r: &mut PlayRecord, drill: Drill) {
    r.drill = drill.code();
    match drill {
        Drill::Team => {}
        Drill::Seven => r.call = format!("7-on-7: {}", r.call),
        Drill::Routes => r.call = format!("One-on-one: {} route", r.route),
        Drill::PassRush => {
            r.call = "One-on-one: pass rush".into();
            if let Some(qb) = r.passer.take() {
                if let Some(k) = r.on_field[0].iter().position(|&id| id == qb) {
                    r.on_field[0].remove(k);
                    if k < r.roles[0].len() {
                        r.roles[0].remove(k);
                    }
                }
                if r.carrier == Some(qb) {
                    r.carrier = None;
                }
            }
            // The rusher's rep if he got to the bag, or if he beat the
            // block as the engine charts it (he won the hand fight, or the
            // blocker gave up the pressure) before the whistle.
            if let (Some(&b), Some(&d)) = (r.on_field[0].first(), r.on_field[1].first()) {
                let block = r.blocks.iter().find(|x| x.0 == b && x.1 == d).copied();
                let beat = block.is_some_and(|x| !x.3 || x.5);
                let won = r.sackers.is_empty() && !beat;
                r.blocks = vec![(b, d, true, won, block.map_or(0.0, |x| x.4), !won)];
            }
        }
    }
}

/// The line's slots a position's men fill on your Offense board, left to
/// right. Your order names them (`spots::board_jobs`).
fn line_slots(pos: Position) -> Option<&'static [ORole]> {
    match pos {
        Position::OT => Some(&[ORole::LT, ORole::RT]),
        Position::IOL => Some(&[ORole::LG, ORole::C, ORole::RG]),
        _ => None,
    }
}

/// Who lines up where at kickoff, every man fresh: the line by slot and the
/// men named to the linebacker, corner and safety jobs, by player id. Your
/// depth chart screens read it, so a spot you haven't set shows the man
/// the game will play there, not your staff's order on the slots' names
/// (playtest bug 12).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seating {
    /// The line, left to right: LT, LG, C, RG, RT (no tackles in arena
    /// football).
    pub line: Vec<(&'static str, u32)>,
    /// The men named to a job, in the order the engine fills its slots: of
    /// the two outside corners the first lines up on the left.
    pub jobs: Vec<(Spot, u32)>,
}

impl Seating {
    /// The man at a board slot the game keeps by name, the `nth` slot of
    /// that name on the board (the second "CB" is 1): the line's five and
    /// SAM, MIKE, WILL, CB, NICKEL, FS, SS. None for any other slot.
    pub fn at(&self, slot: &str, nth: usize) -> Option<u32> {
        let job = match slot {
            "SAM" => Spot::SAM,
            "MIKE" => Spot::MLB,
            "WILL" => Spot::OLB,
            "CB" => Spot::CB,
            "NICKEL" => Spot::NB,
            "FS" => Spot::FS,
            "SS" => Spot::SS,
            _ => return self.line.iter().filter(|x| x.0 == slot).nth(nth).map(|x| x.1),
        };
        self.jobs.iter().filter(|x| x.0 == job).nth(nth).map(|x| x.1)
    }

    /// The men at a position's board slots, in the board's order
    /// (`spots::board_jobs`): LT, RT; LG, C, RG; SAM, MIKE, WILL; the two
    /// corners and the nickel; FS, SS. Empty for any other position.
    pub fn by_slot(&self, pos: Position) -> Vec<Option<u32>> {
        if let Some(slots) = line_slots(pos) {
            return slots.iter().map(|r| self.at(super::scrimmage::orole_label(*r), 0)).collect();
        }
        let jobs = if spots::named_jobs(pos) { spots::board_jobs(pos) } else { &[] };
        (0..jobs.len())
            .map(|k| {
                let nth = jobs[..k].iter().filter(|j| **j == jobs[k]).count();
                self.jobs.iter().filter(|x| x.0 == jobs[k]).nth(nth).map(|x| x.1)
            })
            .collect()
    }
}

/// A team's seating at kickoff (`Seating`), worked out by the game's own
/// lineup code: the same picks and the same fit.
pub fn seating(team: &GameTeam, level: Level) -> Seating {
    let setup = GameSetup::new(team, team, level, 0);
    let side = Side::new(team, setup.two_way_margin[0], setup.rules.timeouts);
    let mut used = Vec::new();
    let qb = side.pick_pref(Position::QB, 1, &mut used, None);
    let lefty = qb.first().is_some_and(|&i| team.players[i].left_handed);
    let mut line: Vec<(ORole, u32)> = Vec::new();
    let mut seat = |pos: Position, rs: &[ORole], used: &mut Vec<usize>| {
        for (k, i) in side.pick_line(pos, rs, used, None, lefty).into_iter().enumerate() {
            if let Some(i) = i {
                line.push((rs[k], team.players[i].id));
            }
        }
    };
    if setup.rules.code.players > 8 {
        seat(Position::OT, &[ORole::LT, ORole::RT], &mut used);
    }
    seat(Position::IOL, &[ORole::LG, ORole::C, ORole::RG], &mut used);
    line.sort_by_key(|x| [ORole::LT, ORole::LG, ORole::C, ORole::RG, ORole::RT].iter().position(|r| *r == x.0));
    Seating {
        line: line.into_iter().map(|(r, id)| (super::scrimmage::orole_label(r), id)).collect(),
        jobs: (0..team.players.len()).filter_map(|i| side.job[i].map(|s| (s, team.players[i].id))).collect(),
    }
}

/// A route that can take a ball this far downfield or more is a deep
/// route for the staff that lines its fastest receiver up on it
/// (`Game::deep_man`): a go, seam, fade, wheel, post or corner (`Route::reach`).
/// The charting counts a deep target from 20 yards in the air.
const DEEP_REACH: f64 = 20.0;
/// Yards to the goal the deep route needs to be one: inside the 20 the end
/// line takes the deep ball away (`END_LINE_*`), and staffs line up for the
/// fade and the back of the end zone instead.
const DEEP_ROOM: f64 = 20.0;
/// How readily the staff lines its fastest receiver up on the deep route:
/// the chance is his edge in the forty over the man there, in seconds, over
/// this, times the play caller's creativity over 20 (calls that fit his
/// players). So a typical NFL caller (creativity about 14) moves a man a
/// tenth faster 16% of the time and one three tenths faster 47%. Sized on
/// the real slope of deep targets on the forty: a 0.1 s slower forty takes
/// 2.85 points off the share of a receiver's targets that go 20 yards or
/// more downfield (nflverse 2018-25 with combine forties, receivers with 40
/// or more targets, `data/real-world/ab_real.json`). The NFL test league
/// (`match_check` with `AFM_RECDIAG`, five seeds) read -1.86 before, -5.77
/// with the move on every chance and -2.83 at this size. Proposed, not
/// confirmed.
const DEEP_MAN_FULL: f64 = 0.45;

/// The depth-chart spot an offensive role asks for.
/// Whether this place is a back's: in the flexbone the slotbacks are.
fn back_in(flex: bool, r: ORole) -> bool {
    r.is_back() || flex && matches!(r, ORole::Slot | ORole::Slot2)
}

/// The spot a man plays at this place in this group (the flexbone's
/// slotbacks play running back).
fn spot_in(flex: bool, r: ORole) -> Spot {
    if back_in(flex, r) && r != ORole::FB { Spot::RB } else { orole_spot(r) }
}

/// How well a back is built for the flexbone's dive: his leg drive, and a
/// pound of him worth a third of a point (option offense OP1; proposed, not
/// confirmed).
fn dive_back(p: &GamePlayer) -> f64 {
    p.a(Attr::LegDrive) + p.weight / 3.0
}

fn orole_spot(r: ORole) -> Spot {
    match r {
        ORole::QB => Spot::QB,
        ORole::RB => Spot::RB,
        ORole::FB => Spot::FB,
        ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3 => Spot::WR,
        ORole::TE | ORole::TE2 | ORole::TE3 => Spot::TE,
        ORole::LT => Spot::LT,
        ORole::RT => Spot::RT,
        ORole::LG | ORole::RG => Spot::G,
        ORole::C => Spot::C,
    }
}

/// Whether a package board's slot (its label) is this defensive slot.
fn board_slot(label: &str, d: DSlot) -> bool {
    match label {
        "MIKE" => d == DSlot::Mike,
        "WILL" => d == DSlot::Will,
        "SAM" => d == DSlot::Sam,
        "CB" => matches!(d, DSlot::CBL | DSlot::CBR),
        "NICKEL" => d == DSlot::NCB,
        "DIME" => d == DSlot::DCB,
        "FS" => d == DSlot::FS,
        "SS" => d == DSlot::SS,
        _ => false,
    }
}

/// Which job a defense fills first from its named men when a man is
/// short: the Mike before the Will before the Sam, the outside corners
/// before the nickel, the strong safety before the free.
fn job_priority(d: DSlot) -> u8 {
    match d {
        DSlot::Mike => 0,
        DSlot::Will => 1,
        DSlot::Sam => 2,
        DSlot::CBL | DSlot::CBR => 0,
        DSlot::NCB => 1,
        DSlot::DCB => 2,
        DSlot::SS => 0,
        DSlot::FS => 1,
        _ => 3,
    }
}

/// The depth-chart spot a defensive slot asks for.
fn dslot_spot(s: DSlot) -> Spot {
    match s {
        DSlot::LE | DSlot::RE => Spot::EDGE,
        DSlot::DTL | DSlot::DTR => Spot::DT,
        DSlot::NT => Spot::NT,
        DSlot::Mike => Spot::MLB,
        DSlot::Sam => Spot::SAM,
        DSlot::Will => Spot::OLB,
        DSlot::CBL | DSlot::CBR => Spot::CB,
        DSlot::NCB | DSlot::DCB => Spot::NB,
        DSlot::FS => Spot::FS,
        DSlot::SS => Spot::SS,
    }
}

/// How much of the fifth back's job is the slot corner's (the rest is the
/// strong safety's: a tight end to cover and the run to fit) by the
/// offense's receivers (one or none, two, three, four or more), for the
/// staff's pick of a corner or a safety there (realism audit item 3, who
/// makes the tackle), and of the sixth back's, who plays underneath in the
/// Will's place (`FLEX_DIME`). Sized on how often the real NFL's fifth back
/// is a third safety (nflverse participation 2023-24,
/// `data/real-world/defenders.json`, `pbp.packages`): 0.45, 0.38, 0.20 and
/// 0.21 of its five-back snaps against one to four receivers, and 0.92,
/// 0.74, 0.73 and 0.77 of its six-back snaps carry three safeties; world
/// seed 321's NFL clubs give 0.45, 0.35, 0.21 and 0.17, and 0.85, 0.73,
/// 0.77 and 0.79. Sized again when a safety taught the nickel stopped
/// being free at outside corner and the nickel corner stayed at his spot
/// (realism audit item 3, men out of position): the first sizes (0.6, 0.6,
/// 0.8 and 0.85, the dime 0.75) then gave 0.42, 0.26, 0.17 and 0.11, and
/// 0.70, 0.49, 0.51 and 0.58, since the free listing had named safeties to
/// the nickel and the dime. Proposed, not confirmed.
const FLEX_COVER: [f64; 4] = [0.3, 0.35, 0.72, 0.72];
const FLEX_DIME: f64 = 0.42;

/// How good his staff takes him for at a position: what he gives there and,
/// for an NFL club in an open career, what it holds him for beside what he is
/// (`GamePlayer::held`).
fn seen_at(p: &GamePlayer, pos: Position) -> f64 {
    p.overall_at(pos) + p.held
}

fn flex_cover(slot: DSlot, wr: usize) -> f64 {
    if slot == DSlot::DCB { FLEX_DIME } else { FLEX_COVER[wr.clamp(1, 4) - 1] }
}

/// Whether a listed position may play a spot without it being an
/// emergency: his own group, a tight end at fullback (3.4), a corner at
/// receiver or a receiver at corner (3.5).
fn same_group(pos: Position, sp: Spot) -> bool {
    let to = sp.position();
    spots::group(pos) == spots::group(to)
        || pos == Position::TE && sp == Spot::FB
        || pos == Position::CB && to == Position::WR
        || pos == Position::WR && to == Position::CB
}

/// What the flags on a kick's return leave (bug 403): the receiving team's
/// ball at this spot in its own frame, or a safety; with the line for the
/// play's why.
enum ReturnFlag {
    Spot(f64, String),
    Safety(String),
}

/// What the flags on a punt from before the ball changed hands leave (item
/// 21, `punt_flags`).
enum PuntFlag {
    /// None taken: the return's own flags as before (`return_fouls`).
    Return,
    /// The punt wiped out (`kick_replay`): the down again from the line
    /// (offsetting fouls), or the foul taken marked from the previous spot.
    Replay(Option<(Foul, fouls::Marked)>),
    /// Ruled on with the return's flags: the receiving team's ball at a spot.
    Ret(Option<ReturnFlag>),
}

/// One way to take a flag on a punt (item 21): the result, the previous
/// spot's penalty, or the receiving team's ball at a spot (its frame) with
/// the yards marked from `from`.
#[derive(Clone, Copy)]
enum Take {
    Result,
    Replay(usize, fouls::Marked),
    Spot(usize, f64, f64),
}

/// A kicker's chance to make a field goal from a distance on an ordinary
/// day (5 mph across, 60 F), as his staff reckons it: the Plans page's
/// 4th-down chart (update 2 G4) and the game plan's range.
pub fn fg_make(p: &GamePlayer, dist: f64) -> f64 {
    fg_make_in(p, dist, 0.0, &Conditions::default(), 0.0)
}

/// A kicker's chance to make a field goal from a distance in the day's
/// weather, with the wind `along` his kick, as his staff reckons it: the
/// kick's own spread and reach (`kicking::fg_spread`, `fg_reach`), so the
/// estimate and the kick move together (engine gaps items 11 and 14; the
/// estimate had its own wider spread at short range, a longer leg and no
/// weather). It leaves out what the staff can't see before the kick: his
/// nerve on the day, his season's form and a bad snap or hold.
pub fn fg_make_in(p: &GamePlayer, dist: f64, across: f64, cond: &Conditions, along: f64) -> f64 {
    let acc = super::kicking::fg_accuracy(p, dist);
    let reach = super::kicking::fg_reach(p, cond, along);
    let sd = super::kicking::fg_spread(dist, acc, reach, cond);
    let half = super::kicking::posts_half(dist, across);
    let z = half / sd;
    let p_line = 1.0 - 2.0 * (1.0 - phi(z));
    let p_range = phi((reach - dist) / 3.0);
    p_line * p_range
}

/// A passing down (G14, item 11): third or fourth and 4 or more, second
/// and 8 or more, or the hurry-up.
fn passing_down(sit: &Situation) -> bool {
    (sit.down >= 3 && sit.togo >= 4.0) || (sit.down == 2 && sit.togo >= 8.0) || sit.hurry()
}

/// How much a quarterback threatens to run, 0-1 (topic 5.4): a spy and the
/// option game key on it (proposed, not confirmed).
/// A quarterback's running threat (0 to 1) from his speed and elusiveness.
/// Read for his weight, as the forty is (A3).
pub fn qb_run(p: &GamePlayer) -> f64 {
    let moves = 0.6 * p.a(Attr::Speed) + 0.4 * p.a(Attr::Elusiveness) - super::sim::size_cost(p.weight, 222.0);
    clamp((moves - 68.0) / 20.0, 0.0, 1.0)
}

/// A quarterback's legs against his league's typical starter, in points
/// (realism audit item 3, college quarterback runs, 2026-11-27): the moves
/// `qb_run` reads (0.6 of his Speed and 0.4 of his Elusiveness, less his
/// size's cost) less the same of the typical starter in his own league
/// (`roster_fit::reference_in`), or at his level when he has none. Read on
/// his league's scale, a college runner counts as one against the men he
/// plays, where `qb_run`'s pro scale left most college starters at zero.
/// College staffs call his runs on it (`calling::run_weights`) and the zone
/// read's read key plays him on it (`scrimmage`, `READ_CRASH`).
pub fn qb_legs(p: &GamePlayer, level: Level, league: Option<&super::roster_fit::LeagueMen>) -> f64 {
    use super::roster_fit::{Slot, WEIGHT, reference_in};
    let typ = |a: Attr| reference_in(level, league, Slot::Qb, a.index() as u8);
    let moves = 0.6 * p.a(Attr::Speed) + 0.4 * p.a(Attr::Elusiveness) - super::sim::size_cost(p.weight, 222.0);
    let typical = 0.6 * typ(Attr::Speed) + 0.4 * typ(Attr::Elusiveness)
        - super::sim::size_cost(reference_in(level, league, Slot::Qb, WEIGHT), 222.0);
    moves - typical
}

/// The running threat a defense spies (minor bug 289): his speed and
/// elusiveness, and how often he leaves the pocket (the Scramble habit).
pub fn qb_spy(p: &GamePlayer) -> f64 {
    let moves = 0.6 * p.a(Attr::Speed) + 0.4 * p.a(Attr::Elusiveness) - super::sim::size_cost(p.weight, 222.0);
    let habit = (p.tend.get(crate::tendencies::Tend::Scramble) - crate::tendencies::MID) / 9.5;
    clamp((moves - 68.0) / 20.0 + 0.5 * habit, 0.0, 1.0)
}

// ------------------------------------------------------------ talks

impl<'a> Game<'a> {
    fn talk_cx(&self, k: usize, moment: super::talk::Moment) -> super::talk::Ctx<'a> {
        let team: &'a GameTeam = self.sides[k].team;
        super::talk::ctx(team, self.rules().level, self.s.playoff, &self.s.context[k], moment)
    }

    /// A talk to one side's whole room (dialogue D4, D5): yours, or the
    /// head coach's own read of his room. The halftime talk takes over from
    /// what is left of the pregame one.
    fn room_talk(
        &mut self,
        k: usize,
        moment: super::talk::Moment,
        pick: Option<super::talk::Pick>,
        tilts: &[super::talk::Tilt],
    ) {
        let team: &'a GameTeam = self.sides[k].team;
        let cx = self.talk_cx(k, moment);
        let half = matches!(moment, super::talk::Moment::Halftime { .. });
        let seed = self.s.seed ^ 0x7A1C_0000 ^ ((k as u64) << 40) ^ ((half as u64) << 44);
        let pick = pick.or(team.day.room).unwrap_or_else(|| super::talk::coach_pick(team, &cx, seed));
        let ls = super::talk::room_tilted(team, &pick, &cx, tilts);
        // The break clears a passer's last hit, and his caller's thought of
        // it; last week's stays (`Stand::rattle`).
        self.sides[k].shaken = None;
        for (i, l) in ls.iter().enumerate() {
            // A flinch outlasts a talk (coach fire, item 5), and what his
            // mood and belief are worth is his all game, read before it and
            // again at halftime with the score (people gap 1).
            let flinch = self.sides[k].pulse[i].flinch;
            let st = super::talk::stand(&team.players[i], &cx);
            self.sides[k].pulse[i] = super::talk::Pulse::standing(l, st);
            self.sides[k].pulse[i].flinch = flinch;
        }
        self.res.talks.rooms.push(super::talk::note(team, &ls, k, half));
        if half {
            self.res.talks.halftime[k] = Some(pick);
        } else {
            self.res.talks.pregame[k] = Some(pick);
        }
    }

    /// Whether a word can come now: he is off the field since his mistake
    /// (an offensive player while his team defends, a defender while it has
    /// the ball, a specialist any time).
    fn word_ready(&self, w: &super::talk::WordDue) -> bool {
        match w.unit {
            0 => self.poss != w.team,
            1 => self.poss == w.team,
            _ => true,
        }
    }

    fn words_ready(&self, k: usize) -> impl Iterator<Item = &super::talk::WordDue> {
        self.due.iter().filter(move |w| w.team == k && self.word_ready(w))
    }

    /// The word the staff gives him: the head coach's read, seeded by the
    /// play it follows so it is the same whether you watch or not.
    fn staff_word(&self, k: usize, i: usize, mistake: super::talk::Mistake, play: u32) -> super::talk::Pick {
        let p = &self.sides[k].team.players[i];
        let cx = self.talk_cx(k, super::talk::Moment::Sideline { mistake });
        super::talk::coach_word(p, &cx, self.s.seed ^ 0x5D1E_0000 ^ ((p.id as u64) << 24) ^ play as u64)
    }

    fn give_word(&mut self, w: super::talk::WordDue, pick: super::talk::Pick, yours: bool, share: f32) {
        let k = w.team;
        let Some(i) = self.sides[k].team.players.iter().position(|p| p.id == w.id) else { return };
        let team: &'a GameTeam = self.sides[k].team;
        let cx = self.talk_cx(k, super::talk::Moment::Sideline { mistake: w.mistake });
        let pick = super::talk::Pick { subject: super::talk::Subject::One, who: w.id, ..pick };
        let l = if share >= 1.0 {
            super::talk::land(&team.players[i], &pick, &cx, None)
        } else {
            super::talk::land_share(&team.players[i], &pick, &cx, share)
        };
        self.sides[k].pulse[i].add(&l);
        // A word that lands takes some of the sting out of the mistake; one
        // that misses adds to it.
        let e = &mut self.sides[k].edge[i];
        if l.lift > 0.0 {
            *e *= (1.0 - 0.35 * (l.lift as f64).min(1.5)).max(0.3);
        } else {
            *e = (*e + 0.5 * l.lift as f64).max(-3.0);
        }
        self.sides[k].worded[i] = self.sides[k].worded[i].saturating_add(1);
        // Your position coach's word in your live game shows in the feed
        // (lane J24): what he said, and how it seemed to sit.
        if !yours && k == self.ctl_team() {
            let sat = if l.lift > 0.15 {
                " It seemed to settle him."
            } else if l.lift < -0.15 {
                " It didn't sit well with him."
            } else {
                ""
            };
            let line = format!(
                "#{} came off after {}. His position coach {}, {}.{sat}",
                w.id,
                w.mistake.after(),
                pick.mv.did(),
                pick.tone.how()
            );
            self.log(k, line);
        }
        let trust = if yours { super::talk::word_trust(&l, &pick) } else { 0.0 };
        self.res.talks.words.push(super::talk::WordNote {
            side: k as u8,
            id: w.id,
            mistake: w.mistake,
            pick,
            yours,
            trust,
            play: w.play,
            why: l.why,
            lift: l.lift,
        });
    }

    /// Your word to one of your players waiting for one.
    fn your_word(&mut self, k: usize, id: u32, pick: super::talk::Pick, share: f32) {
        let Some(at) = self.due.iter().position(|w| w.team == k && w.id == id && self.word_ready(w)) else {
            return;
        };
        let w = self.due.remove(at);
        self.give_word(w, pick, true, share);
    }

    /// An unsportsmanlike flag on team `k`'s sideline between plays (live
    /// talks v3, lane N5d: you went too far with an official): a dead-ball
    /// foul, 15 yards from the succeeding spot, half the distance near a
    /// goal line. Against the defense the NFL gives a first down too; at
    /// every level the yards can reach the line to gain.
    fn bench_flag(&mut self, k: usize) {
        if k > 1 {
            return;
        }
        let nfl = self.rules().level == Level::NFL;
        if k == self.poss {
            let back = 15.0f64.min(self.x / 2.0);
            self.x -= back;
            self.togo += back;
        } else {
            let fwd = 15.0f64.min((goal() - self.x) / 2.0);
            self.x += fwd;
            self.togo -= fwd;
            if nfl || self.togo <= 0.0 {
                self.down = 1;
                self.togo = 10.0f64.min(goal() - self.x);
            }
        }
        self.running = false;
        self.log(k, "Unsportsmanlike conduct on your sideline: 15 yards.".into());
    }

    /// Before a snap: every word that can come now and wasn't given is the
    /// staff's (each side's position coach, for AI teams and yours alike).
    fn settle_words(&mut self) {
        let ready: Vec<super::talk::WordDue> = self.due.iter().filter(|w| self.word_ready(w)).copied().collect();
        if ready.is_empty() {
            return;
        }
        self.due.retain(|w| !ready.contains(w));
        for w in ready {
            if let Some(i) = self.sides[w.team].team.players.iter().position(|p| p.id == w.id) {
                let pick = self.staff_word(w.team, i, w.mistake, w.play);
                self.give_word(w, pick, false, 1.0);
            }
        }
    }

    /// The plays since the last snap, read for mistakes (Cain 2026-10-27):
    /// costly ones (a turnover, a foul that kept their drive alive or
    /// killed ours, a blown assignment on their score) and a third small
    /// one in a game (drops, missed tackles, small fouls, busts). A player
    /// gets at most two words a game.
    fn scan_mistakes(&mut self) {
        use super::talk::Mistake as M;
        use crate::game::sim::FoulKind as F;
        let (from, to) = (self.scanned, self.stats.plays.len());
        self.scanned = to;
        if from >= to {
            return;
        }
        let team_of = |sides: &[Side; 2], id: u32| -> Option<(usize, usize)> {
            (0..2).find_map(|t| sides[t].team.players.iter().position(|p| p.id == id).map(|i| (t, i)))
        };
        let mut costly: Vec<(u32, M, u32)> = Vec::new();
        let mut small: Vec<(u32, super::talk::Slip, u32)> = Vec::new();
        let mut fouls = std::mem::take(&mut self.drive_fouls);
        for r in &self.stats.plays[from..to] {
            let off = r.offense;
            if fouls.first().is_some_and(|f| f.0 != off) {
                fouls.clear();
            }
            if !r.nullified
                && r.interception
                && let Some(qb) = r.passer
            {
                costly.push((qb, M::Interception, r.n));
            }
            if !r.nullified
                && r.fumble_lost
                && let Some(f) = r.fumbled
            {
                costly.push((f, M::Fumble, r.n));
            }
            for &(kind, team, id, yards, accepted) in &r.penalties {
                if !accepted {
                    continue;
                }
                if team == off {
                    match kind {
                        F::FalseStart | F::DelayOfGame | F::IllegalFormation => {
                            small.push((id, super::talk::Slip::Flag(kind), r.n))
                        }
                        _ => {
                            fouls.push((team, id));
                            small.push((id, super::talk::Slip::Flag(kind), r.n));
                        }
                    }
                } else {
                    let personal = kind == F::PassInterference || kind.personal();
                    if personal || (r.down >= 3 && yards + 0.01 >= r.togo) {
                        costly.push((id, M::ExtendedDrive, r.n));
                    } else {
                        small.push((id, super::talk::Slip::Flag(kind), r.n));
                    }
                }
            }
            for &b in &r.busts {
                let on_off = r.on_field[0].contains(&b);
                if (!on_off && r.touchdown && !r.nullified) || (on_off && r.defense_td) {
                    costly.push((b, M::BlownScore, r.n));
                } else {
                    small.push((b, super::talk::Slip::Bust, r.n));
                }
            }
            if r.drop
                && let Some(t) = r.target
            {
                small.push((t, super::talk::Slip::Drop, r.n));
            }
            for &(tk, _) in &r.missed_tackles {
                small.push((tk, super::talk::Slip::MissedTackle, r.n));
            }
            // The drive ends without points: its last offensive foul killed it.
            let scrimmage = matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            let dead = r.kind == PlayType::Punt
                || (r.kind == PlayType::FieldGoal && !r.kick_good)
                || (scrimmage && r.down == 4 && !r.first_down && !r.touchdown && !r.turnover && !r.nullified);
            if dead {
                if let Some(&(_, id)) = fouls.iter().rev().find(|f| f.0 == off) {
                    costly.push((id, M::KilledDrive, r.n));
                }
                fouls.clear();
            } else if r.touchdown || r.turnover || (r.kind == PlayType::FieldGoal && r.kick_good) {
                fouls.clear();
            }
        }
        self.drive_fouls = fouls;
        for (id, m, play) in costly {
            self.word_due(team_of(&self.sides, id), m, play);
        }
        for (id, slip, n) in small {
            if let Some((t, i)) = team_of(&self.sides, id) {
                // Kept for the card (lane J24): the pattern's first three.
                if self.sides[t].slips[i].len() < 3 {
                    self.sides[t].slips[i].push((slip, n));
                }
                let s = &mut self.sides[t].small[i];
                *s = s.saturating_add(1);
                if *s == 3 {
                    let play = self.stats.plays[to - 1].n;
                    self.word_due(Some((t, i)), M::Pattern, play);
                }
            }
        }
    }

    /// The one word at this stoppage that comes to you (lane J24), while it
    /// is still waiting: the costliest of your players' words ready when
    /// the plays were read.
    fn your_word_due(&self) -> Option<super::talk::WordDue> {
        let k = self.ctl_team();
        let id = self.word_pick?;
        self.words_ready(k).find(|w| w.id == id).copied()
    }

    /// Pick the word that comes to you at this stoppage: the one whose
    /// play lost your team the most, as the game page counts a play's
    /// worth (expected points; a pattern word's play is his third small
    /// mistake). The first waiting wins a tie.
    fn pick_your_word(&mut self) {
        let k = self.ctl_team();
        self.word_pick = None;
        if k > 1 || self.ball_pick.is_some() {
            return;
        }
        let lost = |w: &super::talk::WordDue| -> f64 {
            let play = match w.mistake {
                super::talk::Mistake::Pattern => self.sides[k]
                    .team
                    .players
                    .iter()
                    .position(|p| p.id == w.id)
                    .and_then(|i| self.sides[k].slips[i].last().map(|s| s.1))
                    .unwrap_or(w.play),
                _ => w.play,
            };
            self.stats.plays.iter().rev().find(|r| r.n == play).map_or(
                0.0,
                |r| {
                    if r.offense == k { -r.epa } else { r.epa }
                },
            )
        };
        let mut best: Option<(u32, f64)> = None;
        for w in self.words_ready(k) {
            // An assistant has a word with his own men.
            let his = self.sides[k].team.players.iter().find(|p| p.id == w.id).map(|p| p.position);
            if !self.ctl.as_ref().is_some_and(|c| his.is_some_and(|p| c.coaches(p))) {
                continue;
            }
            let l = lost(w);
            if best.is_none_or(|b| l > b.1) {
                best = Some((w.id, l));
            }
        }
        self.word_pick = best.map(|b| b.0);
    }

    fn word_due(&mut self, at: Option<(usize, usize)>, mistake: super::talk::Mistake, play: u32) {
        let Some((t, i)) = at else { return };
        let p = &self.sides[t].team.players[i];
        let id = p.id;
        let waiting = self.due.iter().any(|w| w.id == id);
        if waiting || self.sides[t].worded[i] >= 2 {
            return;
        }
        let unit = match p.position {
            Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL => 0,
            Position::EDGE | Position::DT | Position::LB | Position::CB | Position::S => 1,
            Position::K | Position::P | Position::LS => 2,
        };
        self.due.push(super::talk::WordDue { team: t, id, mistake, play, unit });
    }
}

/// The men who need the ball (`wants_ball`).
impl Game<'_> {
    /// Each side's men who need the ball and their places on its chart, once,
    /// before the first snap from scrimmage.
    fn find_waits(&mut self) {
        let level = self.rules().level;
        for s in self.sides.iter_mut() {
            for pos in [Position::WR, Position::TE, Position::RB] {
                let men = s.depth.list(pos).iter().enumerate();
                let waits: Vec<Wait> = men.filter_map(|(k, &i)| Wait::of(i, &s.team.players[i], k, level)).collect();
                for w in waits {
                    if s.waits.iter().all(|x| x.man != w.man) {
                        s.waits.push(w);
                    }
                }
            }
        }
    }

    /// The plays since the last snap, read for how long each man who needs
    /// the ball has waited for one; the line from the sideline when it starts
    /// to show, and his staff's to see to.
    fn read_waits(&mut self) {
        let from = self.waited.replace(self.stats.plays.len()).unwrap_or_else(|| {
            self.find_waits();
            0
        });
        if self.sides.iter().all(|s| s.waits.is_empty()) {
            return;
        }
        for r in self.stats.plays[from..].iter().filter(|r| !r.nullified) {
            let pass = matches!(r.kind, PlayType::Pass | PlayType::Sack | PlayType::Scramble);
            if !pass && r.kind != PlayType::Run {
                continue;
            }
            let named = r.first_look.as_ref().filter(|l| {
                matches!(l.why, LookWhy::Tag(Tag::Feed) | LookWhy::Covered(Tag::Feed) | LookWhy::Checked(Tag::Feed))
            });
            let s = &mut self.sides[r.offense];
            for w in s.waits.iter_mut() {
                let id = s.team.players[w.man].id;
                if !r.on_field[0].contains(&id) {
                    continue;
                }
                let ball = if r.target == Some(id) {
                    Some(r.complete)
                } else {
                    (r.kind == PlayType::Run && r.carrier == Some(id)).then_some(true)
                };
                w.play(pass, ball, named.is_some_and(|l| l.card == id));
            }
        }
        for k in 0..2 {
            for w in 0..self.sides[k].waits.len() {
                let Some(up) = self.sides[k].waits[w].shows() else { continue };
                if up && !self.ball_due.contains(&(k, w)) {
                    self.ball_due.push((k, w));
                }
                if self.user_is(k) {
                    let x = &self.sides[k].waits[w];
                    let p = &self.sides[k].team.players[x.man];
                    let what = if p.position == Position::RB { "plays" } else { "passes" };
                    let first = if x.balls == 0 { "hasn't had a ball yet" } else { "hasn't had a ball" };
                    self.log(
                        k,
                        format!(
                            "#{} {first} in {} {what}, and your bench can see it. That's who he is: he needs the ball, and he works less for the others while he waits.",
                            p.id, x.chances
                        ),
                    );
                }
            }
        }
        // One who got his ball needs nobody's answer.
        let sides = &self.sides;
        self.ball_due.retain(|&(k, w)| sides[k].waits[w].sour() > 0.0);
    }

    /// The men a staff can see to now: off the field while the other team
    /// has the ball.
    fn balls_ready(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.ball_due.iter().copied().filter(|x| x.0 != self.poss)
    }

    /// The one who comes to you at this stoppage, while nobody has seen to
    /// him: your staff sees to the others and to any word that is due
    /// (`pick_your_word`).
    fn your_ball_due(&self) -> Option<usize> {
        let k = self.ctl_team();
        self.ball_pick.filter(|&w| self.balls_ready().any(|x| x == (k, w)))
    }

    /// Pick him: the furthest gone of the men your job covers.
    fn pick_your_ball(&self) -> Option<usize> {
        let (k, c) = (self.ctl_team(), self.ctl.as_ref()?);
        let yours = |w: usize| {
            let x = &self.sides[k].waits[w];
            c.coaches(self.sides[k].team.players[x.man].position) || c.job.as_ref().is_some_and(|j| j.offense)
        };
        let all = self.balls_ready().filter(|&(t, w)| t == k && yours(w)).map(|x| x.1);
        all.fold(None, |b: Option<usize>, w| {
            let sour = |w: usize| self.sides[k].waits[w].sour();
            if b.is_none_or(|b| sour(w) > sour(b)) { Some(w) } else { b }
        })
    }

    /// What the staff does about him, by its own makeup and a keyed draw.
    fn staff_ball(&self, k: usize, w: usize) -> Answer {
        match super::wants_ball::forced() {
            1 => return Answer::Feed,
            2 => return Answer::Word,
            3 | 4 => return Answer::Keep,
            _ => {}
        }
        let side = &self.sides[k];
        let i = side.waits[w].man;
        let p = &side.team.players[i];
        let edge = scrimmage::receiving_read(self.rules().level, p, side.feed_refs);
        let key = self.s.seed ^ 0xBA11_0000 ^ ((p.id as u64) << 24);
        let draw = crate::world::season::key_uniform(key, self.stats.plays.len() as u64);
        super::wants_ball::choose(&side.team.staff, edge, draw)
    }

    fn answer_ball(&mut self, k: usize, w: usize, how: Answer, yours: bool) {
        use super::talk::{Mistake, Moment, Move, Pick, Subject, Tone};
        let team = self.sides[k].team;
        let p = &team.players[self.sides[k].waits[w].man];
        let pick = Pick { mv: Move::Straight, tone: Tone::Calm, subject: Subject::One, who: p.id };
        let cx = self.talk_cx(k, Moment::Sideline { mistake: Mistake::Pattern });
        let ear = if how == Answer::Word { super::talk::land(p, &pick, &cx, None).ear as f64 } else { 0.0 };
        let x = &mut self.sides[k].waits[w];
        self.res.talks.balls.push(super::wants_ball::Note {
            side: k as u8,
            id: p.id,
            play: self.stats.plays.last().map_or(0, |r| r.n),
            how,
            yours,
            chances: x.chances,
            balls: x.balls,
        });
        x.answer(how, ear);
        if self.user_is(k) {
            let line = match (how, yours) {
                (Answer::Feed, true) => format!("You told the staff to call one early for #{}.", p.id),
                (Answer::Feed, false) => format!("Your coordinator has one drawn up for #{} on the next drive.", p.id),
                (Answer::Word, true) => format!("You had a word with #{}. It helps for a while.", p.id),
                (Answer::Word, false) => format!("His position coach had a word with #{}. It helps for a while.", p.id),
                (Answer::Keep, _) => return,
            };
            self.log(k, line);
        }
    }

    /// Your answer about one of your men.
    fn your_ball(&mut self, k: usize, id: u32, how: Answer) {
        let his = |x: &(usize, usize)| x.0 == k && self.sides[k].team.players[self.sides[k].waits[x.1].man].id == id;
        let Some(at) = self.ball_due.iter().position(his).filter(|_| k != self.poss) else { return };
        let (_, w) = self.ball_due.remove(at);
        self.answer_ball(k, w, how, true);
    }

    /// Before a snap: the staffs see to every man on their sideline you
    /// didn't.
    fn settle_balls(&mut self) {
        let ready: Vec<(usize, usize)> = self.balls_ready().collect();
        if ready.is_empty() {
            return;
        }
        self.ball_due.retain(|x| !ready.contains(x));
        for (k, w) in ready {
            let how = self.staff_ball(k, w);
            self.answer_ball(k, w, how, false);
        }
    }

    /// The man the staff calls one for on this pass: on first and second
    /// down, when the play sends him out. A back gets the ball from the
    /// backfield instead (`situational_back`).
    fn feed_look(&self, o: usize, off: &[(ORole, usize)], runs: &dyn Fn(ORole) -> bool) -> Option<u32> {
        if self.down >= 3 {
            return None;
        }
        let side = &self.sides[o];
        let man = side.waits.iter().filter(|x| x.calls > 0).find(|x| {
            side.team.players[x.man].position != Position::RB
                && off.iter().any(|&(r, i)| i == x.man && (wide_role(r) || tight_role(r)) && runs(r))
        })?;
        Some(side.team.players[man.man].id)
    }
}

/// Changing the lineup during a game (game day topics 5, 8 and 9; what a
/// staff goes by is in `pull`).
impl Game<'_> {
    /// Reads the plays since the last look into each man's day.
    fn read_day(&mut self) {
        let from = std::mem::replace(&mut self.seen, self.stats.plays.len());
        let sides = &mut self.sides;
        for r in &self.stats.plays[from..] {
            pull::read(r, &mut |id, f| {
                for side in sides.iter_mut() {
                    if let Some(i) = side.team.players.iter().position(|p| p.id == id) {
                        f(&mut side.today[i]);
                        return;
                    }
                }
            });
        }
    }

    /// How many series side `k`'s offense or defense has had.
    fn series_of(&self, k: usize, offense: bool) -> u32 {
        self.stats.team[if offense { k } else { 1 - k }].drives
    }

    /// The men whose time on the bench is over go back in: their series is
    /// done, or the man who took the place is lost for the game. While he is
    /// only being looked at, the man he replaced fills in.
    fn bring_back(&mut self, k: usize) {
        while let Some(at) = self.sides[k].subs.iter().position(|s| {
            let side = &self.sides[k];
            let unit = on_offense(side.team.players[s.out].position);
            s.until.is_some_and(|u| self.series_of(k, unit) > u)
                || (s.inn.is_some_and(|i| side.out[i]) && !side.covers(s) && !side.out[s.out])
        }) {
            self.put_back(k, at);
        }
        let side = &self.sides[k];
        if side.subs.iter().any(|s| side.sat[s.out] == side.covers(s)) {
            self.sides[k].reseat();
        }
    }

    fn put_back(&mut self, k: usize, at: usize) {
        let sub = self.sides[k].subs.remove(at);
        self.stats.subs[sub.note].back = Some(self.n);
        self.sides[k].reseat();
        self.log(k, format!("#{} is back in.", self.sides[k].team.players[sub.out].id));
    }

    /// A staff looks over its offense or its defense, once a drive and at
    /// halftime, and what it wants to change waits as an offer. A decided
    /// game has its own rules (`garbage`), and overtime is no time to
    /// change.
    fn look_over(&mut self, k: usize, offense: bool, halftime: bool) {
        let series = self.series_of(k, offense);
        if !halftime {
            if self.looks[k][offense as usize] == series {
                return;
            }
            self.looks[k][offense as usize] = series;
        }
        if self.ot || self.sides[k].coach.read.step > 0 {
            return;
        }
        let side = &self.sides[k];
        let st = &side.team.staff;
        let look = pull::Look {
            level: self.rules().level,
            halftime,
            quarter: self.quarter,
            margin: self.diff(k),
            hot_seat: self.s.context[k].hot_seat,
            gm: st.game_management,
            strict: st.strictness,
            seed: self.s.seed.rotate_left(17) ^ k as u64,
            changes: self.qb_changes[k],
        };
        let mut offers: Vec<Offer> = Vec::new();
        for i in 0..side.team.players.len() {
            let p = &side.team.players[i];
            let pos = p.position;
            // Kickers have their own talks; a man your word keeps on the
            // field (the promises on usage) stays on it.
            if on_offense(pos) != offense
                || pos.is_specialist()
                || !side.can_go(i)
                || side.team.prep.keep.on.contains(&p.id)
                || side.counts.iter().any(|(j, q, _)| *j == i && !q.most)
            {
                continue;
            }
            let (t, before) = (side.today[i], side.looked[i]);
            if t == before && !halftime || self.offers[k].iter().any(|o| o.out == p.id) {
                continue;
            }
            let next = side.next_up(i);
            let gap = next.map_or(0.0, |j| side.rating(i, pos) - side.rating(j, pos));
            let list = side.depth.list(pos);
            let rank = list.iter().position(|&j| j == i).unwrap_or(usize::MAX);
            let slots = side.team.places(pos);
            let mut offer = |span, why, inn: Option<usize>| {
                let inn = inn.map(|j| side.team.players[j].id);
                offers.push(Offer { out: p.id, inn, span, why, today: t });
            };
            if pos == Position::QB {
                if rank == 0
                    && next.is_some()
                    && t.dropbacks >= pull::QB_LOOK
                    && pull::qb_score(&t, gap, &look) > pull::qb_need(&look, k) + side.settled[i]
                {
                    offer(Span::Game, Why::Struggling, next);
                }
                continue;
            }
            let starts = rank < slots.starters;
            if starts && next.is_none() {
                continue;
            }
            let regular = rank < slots.starters + slots.rotation;
            let inn = next.filter(|_| regular);
            if t.fumbles > before.fumbles
                && let Some(span) = pull::fumble(pos, gap, t.fumbles, &look, p.id)
            {
                offer(span, Why::Fumble, inn);
            } else if starts
                && pull::score(t.harm(pos) - side.settled[i], gap, &look, p.id) > pull::need(pos, &look, p.id)
            {
                offer(Span::Game, Why::Struggling, inn);
            } else if t.personal_fouls > before.personal_fouls && pull::foul(t.personal_fouls, &look, p.id) {
                offer(Span::Series, Why::Foul, inn);
            }
        }
        let side = &mut self.sides[k];
        for i in 0..side.team.players.len() {
            if on_offense(side.team.players[i].position) == offense {
                side.looked[i] = side.today[i];
            }
        }
        self.offers[k].extend(offers);
    }

    /// What your staff wants to change, as it waits for you at this stop:
    /// the unit on the field's, everyone's at halftime. An assistant is
    /// asked about his own men; the head coach decides on the others.
    fn offers_at(&self, ask: Ask) -> Vec<Offer> {
        let k = self.ctl_team();
        if k > 1 {
            return Vec::new();
        }
        let unit = match ask {
            Ask::Snap => Some(true),
            Ask::Defense => Some(false),
            Ask::Halftime => None,
            _ => return Vec::new(),
        };
        let his = |id: u32| {
            let p = self.sides[k].team.players.iter().find(|p| p.id == id);
            self.ctl.as_ref().is_some_and(|c| p.is_some_and(|p| c.coaches(p.position)))
        };
        let mine = |o: &&Offer| unit.is_none_or(|u| self.unit(k, o.out) == Some(u)) && his(o.out);
        self.offers[k].iter().filter(mine).copied().collect()
    }

    /// Whether side `k`'s man `id` plays offense; none when he isn't there.
    fn unit(&self, k: usize, id: u32) -> Option<bool> {
        self.sides[k].team.players.iter().find(|p| p.id == id).map(|p| on_offense(p.position))
    }

    /// The changes a staff wants on one unit are made, or turned down: a
    /// call of your own with an offer still open keeps the man in. While
    /// the game is on its way to a stop of yours they stay open.
    fn settle_offers(&mut self, k: usize, offense: bool, made: bool, on_field: bool) {
        if self.offers[k].is_empty() || self.probe.is_some() && k == self.ctl_team() {
            return;
        }
        let (now, later) =
            std::mem::take(&mut self.offers[k]).into_iter().partition(|o| self.unit(k, o.out) == Some(offense));
        self.offers[k] = later;
        let now: Vec<Offer> = now;
        for o in now {
            if made {
                self.change(k, o.out, o.inn, o.span, o.why, false, on_field);
            } else {
                self.turn_down(k, o.out);
            }
        }
    }

    /// He stays in: his staff starts from here when it looks at him again,
    /// and has to be a good deal surer about its quarterback.
    fn turn_down(&mut self, k: usize, id: u32) {
        self.offers[k].retain(|o| o.out != id);
        let side = &mut self.sides[k];
        if let Some(i) = side.team.players.iter().position(|p| p.id == id) {
            let pos = side.team.players[i].position;
            side.settled[i] = if pos == Position::QB { side.settled[i] + 3.0 } else { side.today[i].harm(pos) };
        }
    }

    /// Your change to your lineup at a stop.
    fn your_change(&mut self, k: usize, c: Change, on_field: bool) {
        if k > 1 {
            return;
        }
        match c {
            Change::Keep { id } => self.turn_down(k, id),
            Change::Back { id } => {
                self.offers[k].retain(|o| o.out != id);
                while let Some(at) = self.sat_at(k, id) {
                    self.put_back(k, at);
                }
            }
            Change::Swap { out, inn, span, why } => {
                // A man you sat goes back in for the one who took his place.
                if let Some(at) = inn.and_then(|id| self.sat_at(k, id)) {
                    let took = self.sides[k].subs[at].inn.map(|i| self.sides[k].team.players[i].id);
                    self.put_back(k, at);
                    if took == Some(out) {
                        return;
                    }
                }
                self.change(k, out, inn, span, why, true, on_field);
            }
        }
    }

    fn sat_at(&self, k: usize, id: u32) -> Option<usize> {
        let side = &self.sides[k];
        side.subs.iter().position(|s| side.team.players[s.out].id == id)
    }

    /// Makes a change: `out` sits, `inn` (or the next man up) plays.
    #[allow(clippy::too_many_arguments)]
    fn change(&mut self, k: usize, out: u32, inn: Option<u32>, span: Span, why: Why, yours: bool, on_field: bool) {
        self.offers[k].retain(|o| o.out != out);
        let side = &self.sides[k];
        let at = |id: u32| side.team.players.iter().position(|p| p.id == id);
        let Some(i) = at(out).filter(|&i| !side.out[i] && !side.sat[i]) else { return };
        let inn = inn.and_then(at).filter(|&j| j != i && !side.out[j] && !side.sat[j]);
        let pos = side.team.players[i].position;
        let offense = on_offense(pos);
        let first = side.depth.list(pos).first() == Some(&i);
        let playing = on_field && offense == (self.poss == k);
        let series = self.series_of(k, offense) + !playing as u32;
        let note = pull::Note {
            team: k as u8,
            out,
            inn: inn.map(|j| side.team.players[j].id),
            why,
            span,
            play: self.n,
            quarter: self.quarter,
            yours,
            earned: side.today[i].earned(pos) as f32,
            back: None,
        };
        let sub = Sub { out: i, inn, until: (span == Span::Series).then_some(series), note: self.stats.subs.len() };
        self.stats.subs.push(note);
        let side = &mut self.sides[k];
        side.settled[i] = if pos == Position::QB { side.settled[i] } else { side.today[i].harm(pos) };
        side.subs.push(sub);
        side.reseat();
        if pos == Position::QB && first && why == Why::Struggling {
            self.qb_changes[k] += 1;
        }
        let line = match (note.inn, why) {
            (Some(j), _) if pos == Position::QB => format!("#{j} replaces #{out} at quarterback."),
            (Some(j), Why::Rest) => format!("#{j} gives #{out} a rest."),
            (Some(j), Why::Look) => format!("#{j} gets some snaps for #{out}."),
            (Some(j), Why::Fumble) => format!("#{out} sits after losing the ball. #{j} is in for him."),
            (Some(j), Why::Foul) => format!("#{out} sits after his personal foul. #{j} is in for him."),
            (Some(j), Why::Struggling) => format!("#{out} is benched. #{j} is in for him."),
            (None, Why::Rest | Why::Look) => format!("#{out} gets a rest."),
            (None, Why::Fumble) => format!("#{out} sits after losing the ball."),
            (None, Why::Foul) => format!("#{out} sits after his personal foul."),
            (None, Why::Struggling) => format!("#{out} is benched."),
        };
        self.log(k, line);
    }

    /// Your men for the lineup picker, by position in the chart's order.
    fn men(&self, k: usize) -> Vec<pull::Man> {
        let Some(side) = self.sides.get(k) else { return Vec::new() };
        let mut out = Vec::new();
        for pos in Position::ALL.into_iter().filter(|p| *p != Position::LS) {
            for (rank, &i) in side.depth.list(pos).iter().enumerate() {
                let p = &side.team.players[i];
                if p.position != pos {
                    continue;
                }
                let state = if side.out[i] {
                    pull::State::Out
                } else if side.sat[i] {
                    pull::State::Sat
                } else if side.rest[i] {
                    pull::State::Resting
                } else {
                    pull::State::Up
                };
                out.push(pull::Man {
                    id: p.id,
                    pos,
                    rank: rank as u8,
                    starter: rank < side.team.places(pos).starters,
                    energy: side.energy[i] as f32,
                    state,
                    today: side.today[i],
                });
            }
        }
        out
    }
}

/// A receiver's place, split out or in the slot.
fn wide_role(r: ORole) -> bool {
    matches!(r, ORole::X | ORole::Z | ORole::Slot | ORole::Slot2 | ORole::Slot3)
}

/// How often the best receiver stands in the slot on a run, as a share of
/// how often he would trade places for a play that looks there first
/// (`Game::best_seat`): as often as he does on passes. Proposed, not
/// confirmed.
const RUN_SLOT: f64 = 0.5;

/// Third or fourth down with this many yards to go or fewer: a staff goes at
/// a matchup only from the place the play looks first (`Game::settle_look`).
const NO_ALERT: f64 = 3.0;

/// A tight end's place.
fn tight_role(r: ORole) -> bool {
    matches!(r, ORole::TE | ORole::TE2 | ORole::TE3)
}
