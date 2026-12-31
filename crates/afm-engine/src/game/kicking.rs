//! Special teams (topic 7): kickoffs, punts, field goals and extra points.
//! Kicks follow ball flight (leg, accuracy, wind, cold, altitude); snaps,
//! holds and protection are their own battles; returns are full tracked
//! plays. For kickers and punters, composure is the biggest factor.

use super::geom::{DT, V2, back_line, field, goal, mid, v2, width};
use super::roster::GamePlayer;
use super::rules::Rules;
use super::scrimmage::escort;
use super::sim::*;
use crate::attributes::Attr;
use crate::player::Level;
use crate::rng::{Rng, clamp};
use crate::same::Same;
use crate::tendencies::{Instruction, MID as MID_T, Tend};

/// The kicking team and the return team for a kick.
pub struct KickTeams<'a> {
    pub kick: &'a [GamePlayer],
    pub ret: &'a [GamePlayer],
    /// The 11 on each side (player indexes). The kicker or punter is
    /// `kick_on[0]`, the returners `ret_on[0]` (and `ret_on[1]` on kickoffs).
    pub kick_on: Vec<usize>,
    pub ret_on: Vec<usize>,
    pub snapper: usize,
    pub holder: usize,
    pub energy: [&'a [f64]; 2],
    /// Who plays hurt, and with what (update 3, F7).
    pub hurt: [&'a [Option<super::sim::InjuryKind>]; 2],
    /// What the game does to habits (kicking team, return team).
    pub mood: super::sim::Mood,
    /// How much the kicking team's plan kicks to a returner who brings
    /// everything out (tendencies topic 4.4), 0-1.
    pub kick_deep: f64,
    /// The kicking team's plan for the kick (update 2, G18): kickoffs 1
    /// deep, 2 squib, 3 pooch; punts 1 directional, 2 coffin corner; 0 the
    /// staff's usual.
    pub style: u8,
    /// A surprise onside kick: the return team's front line left early.
    pub surprise: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct KickResult {
    /// Where the receiving team takes over, yards from its own goal line.
    pub spot: f64,
    pub touchback: bool,
    pub fair_catch: bool,
    pub out_of_bounds: bool,
    pub returned: bool,
    pub return_yards: f64,
    pub return_td: bool,
    /// Kicking team got it back (onside, muff) at `spot` in the kicking team's frame.
    pub recovered_by_kicking: bool,
    pub muffed: bool,
    pub blocked: bool,
    pub bad_snap: bool,
    /// A punt's snap in seconds (0: a kickoff).
    #[serde(skip)]
    pub snap_time: f64,
    /// Gross distance of the kick, and hang time.
    pub distance: f64,
    pub hang: f64,
    pub inside20: bool,
    /// The seconds of game clock it took: a kickoff's from when a man
    /// touches the ball in the field of play (0 when nobody does), a punt's
    /// from the snap, until the ball is dead.
    pub duration: f64,
    pub returner: Option<u32>,
    pub notes: Notes,
    pub frames: Option<Vec<Frame>>,
    /// A blocked punt played out (engine gaps item 12), in the kicking
    /// team's frame; the flow reads where it ended.
    #[serde(skip)]
    pub live: Option<LiveBlock>,
    /// An NFL kickoff that came down short of the landing zone (from 2024).
    #[serde(default)]
    pub short: bool,
    /// The flags on the punt itself before the ball changed hands (item
    /// 21), side 0 the kicking team: its protection's holds; side 1 the
    /// receiving team: a man into the punter or the snapper, and its
    /// jammers' holds on the gunners. `at` in the kicking team's frame. The
    /// return's own flags are `notes.fouls`.
    #[serde(default)]
    pub kick_fouls: Vec<Foul>,
}

/// How deep the punter stands behind the line (scrimmage formations too).
pub fn punt_depth(level: Level) -> f64 {
    match level {
        Level::NFL => 15.0,
        Level::HS => 12.0,
        _ => 14.0,
    }
}

/// The rush's call (engine gaps item 12): the share of punts, field goals
/// and extra points it rushes all out to block, the rest a return call or
/// a safe rush with men held back for a fake (proposed, not confirmed).
pub const PUNT_ALL_OUT: f64 = 0.15;

/// How far the punter steps up from his depth before the ball leaves his
/// foot (two steps), yards.
pub const PUNT_STEP: f64 = 2.5;

/// The officials on a return (bug 403): how much more often a beaten
/// blocker grabs than on a scrimmage down, on a kickoff and on a punt (the
/// jammers on the gunners), how much more often a blocker throws a block in
/// the back (cover men run past the return's blockers), and the share of
/// the personal fouls a scrimmage down draws that stand on a return; sized
/// to real NFL returned kicks in 2025 by kind (proposed, not confirmed). On
/// a punt the jammers' holds on the gunners come from the release on every
/// punt (item 21, `JAM_GRAB`), so the return's own blocks keep only the
/// rest: the return team's holds 0.063 a returned punt with the release's
/// (real 2025 0.062).
pub const RET_GRAB_KICKOFF: f64 = 1.2;
pub const RET_GRAB_PUNT: f64 = 0.6;
pub const RET_IBB: f64 = 10.5;
pub const RET_PERSONAL: f64 = 0.6;
pub const XP_ALL_OUT: f64 = 0.15;

/// The punt rush rep by rep (item 21; proposed, not confirmed). A rusher
/// beats the man in front of him at `PUNT_BEAT` times e to the power of his
/// rush over the man's stop by ten points; the man beaten grabs him as a
/// beaten scrimmage blocker does (`sim::grab_chance`), a hold the crew
/// calls as on a scrimmage down (`HOLD_CALLED`); one he lets go is clean
/// through at `PUNT_CLEAN`, and otherwise ridden wide of the punter and
/// late to him by `RIDE` seconds (a range). Sized to real NFL punts
/// 2021-25 (nflverse): the punt team's holds 0.0059 flagged a punt (2025
/// 0.0067), blocked punts 0.0048; on 8,000 NFL test games 0.0061 and
/// 0.0048.
pub const PUNT_BEAT: f64 = 0.0122;
pub const PUNT_CLEAN: f64 = 0.215;
pub const RIDE: (f64, f64) = (0.15, 0.9);

/// A rusher at the kicker just after the ball left his foot (item 21;
/// proposed, not confirmed): inside `KICKER_WINDOW` seconds of the kick he
/// hits him unless he pulls up or goes round, at `PUNT_HIT` (a punter) or
/// `PLACE_HIT` (a place kicker or his holder, a yard or two behind the spot
/// the rush dives at) times the window left and his want of discipline.
/// The sooner he comes the harder he hits: roughing (the plant leg, the
/// kicker down) at `ROUGH_SHARE` times twice the window left, else running
/// into him. Sized to real NFL kicks 2021-25: on punts running into 0.0048
/// and roughing 0.0024 flagged a punt (8,000 NFL test games 0.0050 and
/// 0.0022); on field goals and tries 0.0008 a kick together (0.0008).
pub const KICKER_WINDOW: f64 = 0.6;
pub const ROUGH_SHARE: f64 = 0.29;
pub const PUNT_HIT: f64 = 0.195;
pub const PLACE_HIT: f64 = 0.0084;

/// The man over the long snapper's shoulder on a place kick, and on a punt
/// where the book guards the snapper (item 21; proposed, not confirmed):
/// he fires into him as the snap goes, at `SNAP_HIT` times his want of
/// discipline, twice that on an all-out call. Sized to real NFL field goals
/// and tries 2021-25: the defense's unnecessary roughness 0.0041 and 0.0036
/// flagged a kick (8,000 NFL test games 0.0039 and 0.0035).
pub const SNAP_HIT: f64 = 0.00145;

/// The release on every punt (item 21; proposed, not confirmed): a gunner
/// beats his jammer off the line at `JAM_BEAT` times e to the power of his
/// release over the jam by ten points; the jammer beaten grabs him as a
/// beaten blocker does, `JAM_GRAB` times as often (the vise is hand
/// fighting down the field), a hold the crew calls as on a scrimmage down;
/// a gunner held is `JAM_SLOW` yards late to the ball. Sized to real NFL
/// punts that weren't returned in 2025 (the season lane EG3 sized the
/// return on; the call has grown each year since 2021's 0.010): the return
/// team's holds 0.033 a punt (8,000 NFL test games 0.032).
pub const JAM_BEAT: f64 = 0.3;
pub const JAM_GRAB: f64 = 3.0;
pub const JAM_SLOW: f64 = 1.5;

/// The rush's all-out share on a field goal: short kicks are near the goal,
/// where a fake can score, so the rush keeps men home; on a long one a fake
/// is rare and it sends everyone (proposed, not confirmed).
pub fn fg_all_out(distance: f64) -> f64 {
    clamp(0.3 + 0.025 * (distance - 35.0), 0.03, 0.7)
}

/// The share of kickoffs a kicker of typical technique mis-hits (EG5;
/// proposed, not confirmed).
const MISHIT: f64 = 0.039;

/// High snaps in the wet (individual practice): in rain or snow the
/// snapper's skill reads the flaw lower (five rating points a step).
fn wet_snaps(snapper: &GamePlayer, cond: &Conditions, level: Level) -> f64 {
    let wet = cond.wet();
    if wet > 0.0 { wet * snapper.craft_vs(crate::craft::Craft::WetSnaps, level, 0.0) / 5.0 } else { 0.0 }
}

/// A kicker's accuracy on a field goal of this distance: short kick
/// accuracy to 30 yards, long from 50, blended between (one kicker is
/// lethal short, another long; Raichel, topic 7), so there is no cliff at 40.
pub fn fg_accuracy(kicker: &GamePlayer, distance: f64) -> f64 {
    let t = clamp((distance - 30.0) / 20.0, 0.0, 1.0);
    // Plant foot drift (individual practice): the long kicks miss more.
    let drift = kicker.craft.pts(crate::craft::Craft::PlantDrift, 0.0);
    (1.0 - t) * kicker.a(Attr::ShortKickAccuracy) + t * (kicker.a(Attr::LongKickAccuracy) + drift)
}

/// How far his leg carries a place kick today (yards in the air): his
/// Kick Power in the day's air, rain and wind along the kick's line. The
/// kick rolls about it (3 yards either way at one standard deviation), and
/// his staff reads his range from it (engine gaps item 14).
pub fn fg_reach(kicker: &GamePlayer, cond: &Conditions, along: f64) -> f64 {
    leg(kicker, Attr::KickPower, PLACE_REACH.0, PLACE_REACH.1, cond, along)
}

/// A place kick's reach: yards without a leg, and a point of Kick Power.
const PLACE_REACH: (f64, f64) = (40.0, 0.3);

/// The reach of a leg of this Kick Power on a plain day.
pub fn plain_reach(power: f64) -> f64 {
    PLACE_REACH.0 + PLACE_REACH.1 * power
}

/// A place kick's miss spread in degrees before the snap (engine gaps
/// items 11 and 14), from the distance, his accuracy `acc` there
/// (`fg_accuracy`), how hard he must swing to get it there and the wind.
/// A kick near the end of his leg takes his full swing, and a full swing
/// sprays: the spread grows with the square of the share of his reach the
/// kick needs past `KICK_EASY` (real NFL kickers make 93% from 30-39 and
/// 60% from 55 on; FBS kickers 81% and 51% from 50 on). The kick rolls on
/// it with his consistency, the moment and his season's form on top, and
/// his staff's make estimate (`flow::fg_make_in`) reads the same number.
/// Sizes proposed, not confirmed.
pub fn fg_spread(distance: f64, acc: f64, reach: f64, cond: &Conditions) -> f64 {
    let effort = distance / reach.max(1.0);
    let strain = 1.0 + KICK_STRAIN * (effort - KICK_EASY).max(0.0).same_powi(2);
    (2.6 + 0.018 * (distance - 35.0).max(0.0)) * fg_aim(acc) * strain * (1.0 + 0.012 * cond.wind)
}

/// How wide a kicker of this accuracy sprays against one at 81. A pro's
/// spread falls 0.0207 a point; below the pros it opens at `AIM_BELOW` a
/// point, and once more by `AIM_RAW` where a kicker is still learning a
/// repeatable swing (`AIM_RAW_AT`, high school). It fell at the pros' rate
/// all the way down, so an FBS kicker sprayed 4.2 degrees where his real
/// misses inside 40 yards read 3.5 at every distance (cfbfastR 2022-25:
/// 94.7% from 17-24, 98.0% on extra points; the NFL's 2.65), and he missed
/// four times the real extra points (last college pass, piece 15).
/// Proposed, not confirmed.
fn fg_aim(acc: f64) -> f64 {
    if acc >= AIM_PRO {
        return (2.681 - 0.02066 * acc).max(0.55);
    }
    2.681 - 0.02066 * AIM_PRO
        + AIM_BELOW * (AIM_PRO - acc)
        + AIM_RAW / (1.0 + ((acc - AIM_RAW_AT.0) / AIM_RAW_AT.1).same_exp())
}
const AIM_PRO: f64 = 78.0;
const AIM_BELOW: f64 = 0.0085;
const AIM_RAW: f64 = 0.55;
const AIM_RAW_AT: (f64, f64) = (48.5, 4.0);

/// The posts as he sees them from the hold `off` yards across from the
/// middle, in degrees: half the angle between them. A kick from the hash
/// sees less of them the shorter it is (college's hashes, 6.67 yards off
/// the middle, take 9% of the window at 20 yards), where every kick used to
/// be read from the middle.
pub fn posts_half(distance: f64, off: f64) -> f64 {
    let p = field().posts;
    0.5 * (((off + p) / distance).same_atan() - ((off - p) / distance).same_atan()).to_degrees()
}

/// How much a full swing widens a place kick (`fg_spread`), and the share
/// of his reach a kick can need before it starts to. Proposed, not
/// confirmed.
pub const KICK_STRAIN: f64 = 28.0;
pub const KICK_EASY: f64 = 0.8;

/// Kick distance for a leg (yards in the air), with weather and altitude:
/// kick power for place kicks, punt power for punts.
fn leg(kicker: &GamePlayer, power: Attr, base: f64, per: f64, cond: &Conditions, along: f64) -> f64 {
    let kp = kicker.a(power);
    let mut d = base + per * kp;
    // Thin air carries the ball; cold air doesn't.
    d *= 1.0 + 0.000015 * cond.altitude;
    d *= 1.0 - 0.0018 * (55.0 - cond.temperature).max(0.0);
    d += 0.35 * cond.wind * along;
    d * cond.wet_times(0.96)
}

/// A kickoff's carry for his leg (yards in the air with the weather,
/// `leg`): 55 + 0.23 a point of Kick Power, sized on the NFL's touchbacks
/// (minor bug 139) and holding college's under the staff's call, less what a
/// weak leg loses below the typical FBS kicker's, `LEG_SHORT`: 35 /
/// (1 + e^((Kick Power - 37.6) / 3)) yards, so the carry falls fast through
/// high school's range and levels off at 20 yards for a man who never
/// kicks. The typical starter's carry: the NFL's 74 yards (Kick Power 83),
/// FBS's 69 (61), FCS's 67 (53), the small colleges' 65 (48), high
/// school's 47 (38), where every leg was the line and high school kickoffs
/// went 59.5 yards with 44% touchbacks (MaxPreps 2026: 43.4 and 21.7%,
/// `hs_special_teams.json`); now 48.1 and 23.5%, FBS v FBS touchbacks 0.545
/// (0.563 before, real 0.569) (`match_check`, 2,000 games; kickoff lane,
/// 2026-12-09). Proposed, not confirmed.
fn kickoff_leg(kicker: &GamePlayer, cond: &Conditions, along: f64) -> f64 {
    let kp = kicker.a(Attr::KickPower);
    let (d, m, w) = LEG_SHORT;
    leg(kicker, Attr::KickPower, KICKOFF_LEG.0 - d / (1.0 + ((kp - m) / w).same_exp()), KICKOFF_LEG.1, cond, along)
}

/// A kickoff's carry: the base and yards a point of Kick Power, and what a
/// weak leg loses: the most yards, the Kick Power where it has lost half,
/// and the points of the fall. Proposed, not confirmed.
pub const KICKOFF_LEG: (f64, f64) = (55.0, 0.23);
pub const LEG_SHORT: (f64, f64, f64) = (35.0, 37.6, 3.0);

/// How long a kickoff hangs, from the carry of his full kick and how
/// steeply he launches it: a ball that carries `carry` yards at launch
/// angle θ hangs √(2 · carry · tan θ / g), and tan θ reads his Kickoff
/// Technique (`LAUNCH`: 0.90 for the typical FBS kicker, 45 degrees at 1.07
/// for the NFL's, 36 at 0.73 for high school's), so a big leg's kick hangs
/// as before (3.85 s for the typical NFL kicker, 3.40 for FBS's) and a weak
/// leg's comes down sooner (2.55 s for high school's, where every leg hung
/// 3.4 s less 0.014 a point of Kick Power under 60, 2.95). Proposed, not
/// confirmed.
fn kick_hang(carry: f64, tech: f64) -> f64 {
    let tan = clamp(LAUNCH.0 + LAUNCH.1 * tech, 0.55, 1.3);
    (2.0 * carry.max(10.0) * 0.9144 * tan / 9.8).sqrt()
}

/// The launch's tan θ at Kickoff Technique 0 and a point.
pub const LAUNCH: (f64, f64) = (0.441, 0.00782);

/// Whether the book lets the cover team take a running start on a kickoff:
/// college and high school let them line up 5 yards behind the ball, the
/// NFL from 2018 to 2023 a yard (`cover_run`). Under the NFL's kickoff
/// since 2024 they stand at the setup line until the ball lands.
pub fn running_start(rules: &Rules) -> bool {
    !(rules.level == Level::NFL
        && !rules.nfl_kickoff
        && rules.code.book == super::books::Book::American
        && (rules.year == 0 || rules.year >= 2018))
}

/// Yards a cover man has run `t` seconds after the kick, and his pace then:
/// at 0.9 of his top speed all the way with a running start, and from a
/// standing start on his sprint's build-up (`GamePlayer::sprint_tau`)
/// without one. The NFL's coverage from 2018 to 2023 started from a stand
/// and got 3 to 5 yards less far through a kick's hang, where it used to
/// run as though it had the old running start: its returns from the goal
/// line went 19.6 yards (real 25.1, nflverse 2022), from the 3 to the 9 9.6
/// (22.2) and from the 10 to the 24 6.7 (14.8) (`match_check nfl`,
/// `AFM_YEAR=2022`; kickoff lane, 2026-12-09).
fn cover_run(p: &GamePlayer, t: f64, running: bool) -> (f64, f64) {
    let v = 0.9 * p.top_speed();
    if running {
        return (v * t, v);
    }
    let tau = p.sprint_tau().max(0.05);
    let e = (-t / tau).same_exp();
    (v * (t - tau + tau * e), v * (1.0 - e))
}

/// A kicker's form for a season (minor bug 334): his miss spread that year
/// against his usual, a keyed draw on his id and the season, about 12% up
/// or down at one standard deviation. Real kickers' seasons swing far more
/// than their skill does: their make rate over the league's under 40 yards
/// carries 0.15 from one season to the next, and 0.06 from 40 yards on
/// (nflverse 2018-25, `results_real.json`). Without it the shipped seed 41
/// world carried 0.37 under 40 (2021-25, kickers with 30 or more tries and
/// extra points), its spread 0.028 against real's 0.034. A 12% swing adds
/// about 0.022 to a season's make rate at a short kick's 2.1 standard
/// deviations of aim, which works out to about 0.23 and 0.036 (worked from
/// the world's season rows, not yet seen in a new world). The mean is held.
/// Proposed, not confirmed.
pub fn season_form(id: u32, year: i32) -> f64 {
    let z = crate::world::season::key_normal(0x4B1C_F0E3 ^ ((year as u64) << 20), id as u64);
    (KICK_FORM_SD * z - KICK_FORM_SD * KICK_FORM_SD / 2.0).same_exp()
}

/// The spread of a kicker's season form, in the log of his miss spread
/// ([`season_form`]). Proposed, not confirmed.
pub const KICK_FORM_SD: f64 = 0.12;

/// Composure under pressure (topic 7): how much a big moment widens his miss.
fn pressure_factor(kicker: &GamePlayer, pressure: f64, level: Level) -> f64 {
    let c = kicker.composure(level);
    1.0 + pressure * clamp(1.15 - c / 15.0, 0.0, 1.0) * 0.9
}

/// The long snapper's nerve (lineman footwork lane, 2026-12-06): a big
/// moment (`pressure`, 0-1, the same the kicker feels) makes a snapper short
/// of his level's typical composure more likely to send a bad snap, and a
/// cool one less. Read against the level (10 on the 1-20 scale), so the
/// typical snapper snaps as before: at 0.8 pressure a 4 is 29% more likely to
/// miss, a 16 29% less. Proposed, not confirmed.
pub const SNAP_NERVE: f64 = 0.06;

fn snap_nerve(snapper: &GamePlayer, pressure: f64, level: Level) -> f64 {
    (1.0 + pressure * SNAP_NERVE * (10.0 - snapper.composure(level))).max(0.3)
}

/// The hold's depth behind the line of scrimmage on a place kick.
pub const HOLD_DEPTH: f64 = 7.0;

/// The protection on a place kick or a punt and the rush against it
/// (engine gaps item 12), as player indexes into each team.
pub struct KickLine<'a> {
    pub kick: &'a [GamePlayer],
    pub rush: &'a [GamePlayer],
    /// The protection: the long snapper first, then the wall (a place
    /// kick), or the line and the shield (a punt).
    pub protect: &'a [usize],
    pub rushers: &'a [usize],
    /// The rush's call: all out for the block, an overload off one edge.
    pub all_out: bool,
    /// The officials and the book (item 21): the crew, the level the men's
    /// discipline is read against, the line of scrimmage in the kicking
    /// team's frame, and whether the book guards the snapper on this kick
    /// (`fouls::snapper_guard`).
    pub crew: Crew,
    pub level: Level,
    pub los: f64,
    pub snapper_guard: bool,
    /// Each side's league (`GameTeam::league`): its typical men, whom a
    /// place kick's rush and wall are read about (realism audit item 19).
    pub kick_league: Option<&'a super::roster_fit::LeagueMen>,
    pub rush_league: Option<&'a super::roster_fit::LeagueMen>,
}

/// A beaten protector or jammer grabs the man who beat him (item 21, the
/// scrimmage grab): true when he held him, with the flag on `fouls` when
/// the crew calls it (`side` the holder's team: 0 kicking, 1 receiving).
#[allow(clippy::too_many_arguments)]
fn kick_grab(
    holder: &GamePlayer,
    tech: f64,
    man: &GamePlayer,
    rush: f64,
    lean: f64,
    side: usize,
    at: f64,
    line: (&Crew, Level),
    fouls: &mut Vec<Foul>,
    rng: &mut Rng,
) -> bool {
    let beat = 0.5 * (rush + man.a(Attr::HandUse)) - 0.5 * (tech + holder.a(Attr::HandUse));
    if !rng.chance(grab_chance(line.0.discipline(holder, line.1), beat, lean)) {
        return false;
    }
    if rng.chance(HOLD_CALLED * line.0.holding) {
        let kind = grab_kind(holder.a(Attr::HandUse), rng);
        fouls.push(Foul { kind, side, player: holder.id, at });
    }
    true
}

/// A rusher at the kicker `lag` seconds after the kick (item 21): `hit` the
/// base (`PUNT_HIT`, `PLACE_HIT`), read on the window left and his want of
/// discipline; the flag when the crew calls it. The kicker's spot `at`.
fn kicker_contact(r: &GamePlayer, lag: f64, hit: f64, line: &KickLine, at: f64, rng: &mut Rng) -> Option<Foul> {
    if !(0.0..KICKER_WINDOW).contains(&lag) {
        return None;
    }
    let left = 1.0 - lag / KICKER_WINDOW;
    let want = (1.7 - line.crew.discipline(r, line.level) / 14.0).max(0.2);
    if !rng.chance(hit * left * want * line.crew.personal) {
        return None;
    }
    let kind =
        if rng.chance(ROUGH_SHARE * 2.0 * left) { FoulKind::RoughingKicker } else { FoulKind::RunningIntoKicker };
    Some(Foul { kind, side: 1, player: r.id, at })
}

/// The man over the snapper fires into him as the snap goes (item 21,
/// `SNAP_HIT`), read on his want of discipline and the call.
fn snapper_hit(r: &GamePlayer, line: &KickLine, rng: &mut Rng) -> Option<Foul> {
    if !line.snapper_guard {
        return None;
    }
    let want = (1.7 - line.crew.discipline(r, line.level) / 14.0).max(0.2);
    let call = if line.all_out { 2.0 } else { 1.0 };
    if !rng.chance(SNAP_HIT * want * call * line.crew.personal) {
        return None;
    }
    Some(Foul { kind: FoulKind::RoughingSnapper, side: 1, player: r.id, at: line.los })
}

/// A blocked kick (engine gaps item 12): the rusher who got a hand on it
/// (an index into `KickLine::rushers`), where (yards in front of the spot
/// it was kicked from, and across from the ball's line), and how far each
/// rusher got (yards past the line of scrimmage).
#[derive(Clone, Debug, Default)]
pub struct Block {
    pub by: usize,
    /// How he got there: 0 pushing the middle back, 1 off the edge, 2 the
    /// overload's free man, 3 through a punt's protection.
    pub how: u8,
    pub at: f64,
    pub across: f64,
    pub depth: Vec<f64>,
    /// Where each rusher is across the field from the ball's line.
    pub lane: Vec<f64>,
}

/// Seconds a man needs to run `l` yards from a standing start, on his top
/// speed and the build-up of his sprint (`GamePlayer::sprint_tau`).
fn sprint_time(p: &GamePlayer, l: f64) -> f64 {
    let (v, tau) = (p.top_speed().max(1.0), p.sprint_tau().max(0.05));
    let mut t = l / v + tau;
    for _ in 0..5 {
        let e = (-t / tau).same_exp();
        let f = v * (t - tau + tau * e) - l;
        t = (t - f / (v * (1.0 - e)).max(0.1)).max(0.05);
    }
    t
}

/// The typical rush and wall a place kick is read about (realism audit
/// item 19): the interior pair over the snapper's shoulders (the typical
/// first and second defensive tackles' power), the snapper and guard they
/// push (the typical long snapper's and first guard's anchor), the edge
/// rushers (the typical first and second edges) and the wings (the
/// typical second and third tight ends), in the rush's and the kicking
/// team's leagues (`GameTeam::league`), or at the level without one.
/// Read raw, a world's real rosters blocked far too many: the rush's
/// tackles carry Power Rush and the wall's snapper and wings carry little
/// Pass Blocking, which the test league's men don't, so world seed 321's
/// NFL clubs blocked 0.55 kicks a team game and its FBS teams 0.37 (real
/// 0.072), 9% and 5% of extra points, which took finals off 7 and 3.
/// Read about each league's typical men, as the calls are, the clubs
/// block 0.06 and the FBS teams 0.13, and a better rush or wall still
/// blocks more or fewer (proposed, not confirmed).
#[derive(Clone, Copy)]
struct KickMen {
    power: f64,
    hold: f64,
    rush: f64,
    stop: f64,
}

fn kick_men(
    level: Level,
    rush: Option<&super::roster_fit::LeagueMen>,
    kick: Option<&super::roster_fit::LeagueMen>,
) -> KickMen {
    use super::roster_fit::{Slot, reference_in};
    let at = |league, slot, a: Attr| reference_in(level, league, slot, a.index() as u8);
    let power = |slot| {
        0.4 * at(rush, slot, Attr::Strength)
            + 0.35 * at(rush, slot, Attr::PowerRush)
            + 0.25 * at(rush, slot, Attr::LowerBody)
    };
    let ls = |a: Attr| {
        kick.and_then(|l| l.snapper_at(a))
            .unwrap_or_else(|| super::synthetic::typical_at(level, crate::positions::Position::LS, 0).0[a.index()])
    };
    let anchor_ls = 0.4 * ls(Attr::Strength) + 0.35 * ls(Attr::PassBlocking) + 0.25 * ls(Attr::LowerBody);
    let anchor_g = 0.4 * at(kick, Slot::Iol1, Attr::Strength)
        + 0.35 * at(kick, Slot::Iol1, Attr::PassBlocking)
        + 0.25 * at(kick, Slot::Iol1, Attr::LowerBody);
    let edge = |slot| {
        0.4 * at(rush, slot, Attr::Speed)
            + 0.3 * at(rush, slot, Attr::Acceleration)
            + 0.3 * at(rush, slot, Attr::FinesseRush)
    };
    let wing = |slot| {
        0.5 * at(kick, slot, Attr::PassBlocking)
            + 0.3 * at(kick, slot, Attr::Agility)
            + 0.2 * at(kick, slot, Attr::Speed)
    };
    KickMen {
        power: 0.5 * (power(Slot::Dt1) + power(Slot::Dt2)),
        hold: 0.5 * (anchor_ls + anchor_g),
        rush: 0.5 * (edge(Slot::Edge1) + edge(Slot::Edge2)),
        stop: 0.5 * (wing(Slot::Te2) + wing(Slot::Te3)),
    }
}

/// How high a man gets a hand at a kick, in yards: his shoulder height and
/// arm, and the spring he has on a lunge in traffic (Jumping: 4 inches at 40,
/// about 19 at 99). Proposed, not confirmed.
fn kick_reach(p: &GamePlayer) -> f64 {
    (0.818 * p.height + 1.05 * p.arm + 4.0 + 0.25 * (p.a(Attr::Jumping) - 40.0).max(0.0)) / 36.0
}

/// The rush against a place kick (engine gaps item 12), man by man against
/// the clock: the snap, the hold and his approach take `op` seconds. The
/// wall stands shoulder to shoulder, so nobody runs through the middle: the
/// two men over the snapper's shoulders push it back, each by his power
/// against the snapper's and the guard's anchor, and get a hand up as the
/// kick goes over. Whether it clears them is the ball's height there: its
/// launch reads his Kick Trajectory, a long kick he must drive goes lower,
/// and a mis-hit, a bad snap or a bad hold lower still. Off the edge each
/// wing takes the man outside him; one who beats him clean, or the extra
/// man of an overload, runs at the spot a yard in front of the kicker and
/// blocks it if he is there first. `hold` is the hold's depth behind the
/// line. Every size is proposed, not confirmed.
#[allow(clippy::too_many_arguments)]
fn place_block(
    line: &KickLine,
    kicker: &GamePlayer,
    snapper: &GamePlayer,
    distance: f64,
    hold: f64,
    bad: bool,
    fouls: &mut Vec<Foul>,
    rng: &mut Rng,
) -> Option<Block> {
    let n = line.rushers.len();
    if n == 0 || line.protect.is_empty() {
        return None;
    }
    let (ps, rs) = (line.kick, line.rush);
    let op = 1.32 - 0.0025 * (snapper.a(Attr::LongSnapping) - 60.0) - 0.003 * (kicker.a(Attr::GetOff) - 60.0)
        + rng.normal(0.0, 0.04)
        + if bad { 0.35 } else { 0.0 };
    let theta = LAUNCH_FG + LAUNCH_FG_TRAJ * (kicker.a(Attr::KickTrajectory) - 60.0)
        - LAUNCH_FG_YARD * (distance - 35.0)
        + rng.normal(0.0, 3.0)
        - if bad { 5.0 } else { 0.0 };
    let tan = theta.max(5.0).to_radians().same_tan();
    let height = |s: f64| 0.25 + s.max(0.0) * tan;
    let power = |p: &GamePlayer| 0.4 * p.a(Attr::Strength) + 0.35 * p.a(Attr::PowerRush) + 0.25 * p.a(Attr::LowerBody);
    let anchor =
        |p: &GamePlayer| 0.4 * p.a(Attr::Strength) + 0.35 * p.a(Attr::PassBlocking) + 0.25 * p.a(Attr::LowerBody);
    let snap = &ps[line.protect[0]];
    // Each matchup read about the typical one: the level's typical rush
    // against its typical wall, and this man's edge over the league's
    // typical man, bent as every block reads it (realism audit item 19).
    let (lvl, own) = (kick_men(line.level, None, None), kick_men(line.level, line.rush_league, line.kick_league));
    // The wall from the middle out by weight: the guards, the tackles, the
    // ends, and the two lightest outside as the wings.
    let mut wall: Vec<usize> = line.protect[1..].to_vec();
    wall.sort_by(|&a, &b| ps[b].weight.same_cmp(&ps[a].weight));
    // The rush: its two heaviest over the snapper's shoulders, its two
    // fastest of the rest off the edges, the others in the gaps between.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| rs[line.rushers[b]].weight.same_cmp(&rs[line.rushers[a]].weight));
    let inside: Vec<usize> = order.iter().take(2).copied().collect();
    let mut rest: Vec<usize> = order[inside.len()..].to_vec();
    rest.sort_by(|&a, &b| rs[line.rushers[b]].top_speed().same_cmp(&rs[line.rushers[a]].top_speed()));
    let mut depth = vec![0.4; n];
    let mut lane = vec![0.0; n];
    let wide = 4.6;
    for (k, &j) in rest.iter().enumerate() {
        lane[j] = match k {
            0 => -wide,
            1 => wide,
            _ => [-1.5, 1.5, -2.5, 2.5, -3.4, 3.4][(k - 2) % 6],
        };
    }
    let mut best: Option<(f64, usize, f64, f64, u8)> = None;
    for (g, &j) in inside.iter().enumerate() {
        let r = &rs[line.rushers[j]];
        let guard = wall.get(g).map_or(snap, |&i| &ps[i]);
        let hold_up = 0.5 * (anchor(snap) + anchor(guard));
        let edge = lvl.power - lvl.hold + bend((power(r) - own.power) - (hold_up - own.hold));
        let push = 0.5 * (op - 0.2).max(0.0) * (edge / 15.0).same_exp() * rng.normal(0.0, 0.35).same_exp();
        let push = push.min(hold - 1.0);
        let across = if g == 0 { -0.5 } else { 0.5 };
        depth[j] = push;
        lane[j] = across;
        let margin = kick_reach(r) - height(hold - push);
        if margin > 0.0 && best.is_none_or(|b| margin > b.0) {
            best = Some((margin, j, hold - push, across, 0));
        }
    }
    // Off the edges: the wings are the two lightest of the wall.
    let wings: Vec<usize> = wall.iter().rev().take(2).copied().collect();
    let run_in = |r: &GamePlayer, w: f64| {
        let l = ((hold - 1.0).same_powi(2) + w * w).sqrt() - (0.9 + r.arm / 36.0);
        0.25 - 0.002 * (r.a(Attr::Acceleration) - 60.0) + sprint_time(r, l.max(0.5))
    };
    let edges = rest.len().min(2);
    // The men who got round the edge, and how far behind the kick each came
    // (item 21).
    let mut late: Vec<(usize, f64)> = Vec::new();
    // An all-out call overloads one edge: its extra man outside the wing
    // makes it two on one there.
    let over_side = if line.all_out && rng.chance(0.5) { -1.0 } else { 1.0 };
    for (e, &j) in rest.iter().take(edges).enumerate() {
        let r = &rs[line.rushers[j]];
        let wing = wings.get(e).map_or(snap, |&i| &ps[i]);
        let rush = 0.4 * r.a(Attr::Speed) + 0.3 * r.a(Attr::Acceleration) + 0.3 * r.a(Attr::FinesseRush);
        let stop = 0.5 * wing.a(Attr::PassBlocking) + 0.3 * wing.a(Attr::Agility) + 0.2 * wing.a(Attr::Speed);
        let two_on_one = if line.all_out && lane[j].same_signum() == over_side { 25.0 } else { 1.0 };
        let beat = lvl.rush - lvl.stop + bend((rush - own.rush) - (stop - own.stop));
        if !rng.chance(0.0015 * two_on_one * (beat / 10.0).same_exp()) {
            continue;
        }
        let t = run_in(r, wide);
        depth[j] = (hold - 1.0) * (op / t).min(1.0);
        if t < op + 0.04 && best.is_none_or(|b| b.0 < 1.0) {
            best = Some((1.0, j, 1.0, lane[j].same_signum() * 0.6, 1));
        }
        late.push((j, t - op));
    }
    // An overload: the call's extra man off one edge, outside the wing.
    if line.all_out
        && let Some(&j) = rest.get(2)
    {
        let r = &rs[line.rushers[j]];
        let w = 6.2;
        let side = over_side;
        lane[j] = side * w;
        let t = run_in(r, w);
        depth[j] = (hold - 1.0) * (op / t).min(1.0);
        if t < op + 0.04 && best.is_none_or(|b| b.0 < 1.0) {
            best = Some((1.0, j, 1.0, side * 0.6, 2));
        }
        late.push((j, t - op));
    }
    // The kicker and holder (item 21): with the kick away, a man off the
    // edge who missed it comes on at them; and the two over the snapper's
    // shoulders may have fired into him as the ball went.
    if best.is_none() {
        let spot = line.los - hold;
        for &(j, lag) in &late {
            let r = &rs[line.rushers[j]];
            fouls.extend(kicker_contact(r, lag, PLACE_HIT, line, spot, rng));
        }
    }
    for &j in &inside {
        fouls.extend(snapper_hit(&rs[line.rushers[j]], line, rng));
    }
    best.map(|(_, by, at, across, how)| Block { by, how, at, across, depth, lane })
}

/// The rush against a punt (engine gaps item 12), man by man against the
/// clock: the snap and his catch to his kick take `op` seconds, and he kicks
/// `deep` yards behind the line. Each rusher takes on the man in front of
/// him (item 21): one who beats him may be grabbed, a hold; one let go is
/// clean through or ridden wide of the punter, late. The three in the
/// shield pick up who comes through clean, one each; a man still free runs
/// at the spot of the kick and blocks it if he is there first, diving at
/// the ball off the foot. With the ball away, a man who missed it or came
/// late may still get to the punter (`kicker_contact`), and the man over
/// the snapper may fire into him where the book guards him
/// (`snapper_hit`). Only the men the call sends (`rushed`) go for the kick;
/// the rest hold their men up for the return.
/// Every size is proposed, not confirmed.
fn punt_block(
    line: &KickLine,
    rushed: &[bool],
    op: f64,
    deep: f64,
    fouls: &mut Vec<Foul>,
    rng: &mut Rng,
) -> Option<Block> {
    let n = line.rushers.len();
    if n == 0 || line.protect.is_empty() {
        return None;
    }
    let (ps, rs) = (line.kick, line.rush);
    let mut men: Vec<usize> = line.protect.to_vec();
    let snap = men.remove(0);
    men.sort_by(|&a, &b| ps[b].weight.same_cmp(&ps[a].weight));
    let shield: Vec<usize> = men.split_off(men.len().min(4));
    let front: Vec<usize> = std::iter::once(snap).chain(men).collect();
    let mut depth = vec![0.4; n];
    let lane: Vec<f64> = (0..n).map(|j| -4.0 + 8.0 * j as f64 / (n.max(2) - 1) as f64).collect();
    let mut free = Vec::new();
    // The men ridden wide of the punter, and how late each comes.
    let mut ridden: Vec<(usize, f64)> = Vec::new();
    // The men over the snapper.
    let mut on_snapper: Vec<usize> = Vec::new();
    let officials = (&line.crew, line.level);
    for j in 0..n {
        if !rushed[j] {
            continue;
        }
        let r = &rs[line.rushers[j]];
        let mi = front[j * front.len() / n];
        let man = &ps[mi];
        if mi == snap {
            on_snapper.push(j);
        }
        let power = r.a(Attr::FinesseRush).max(r.a(Attr::PowerRush));
        let rush = 0.35 * r.a(Attr::Speed) + 0.35 * power + 0.3 * r.a(Attr::Acceleration);
        let stop = 0.5 * man.a(Attr::PassBlocking) + 0.3 * man.a(Attr::Agility) + 0.2 * man.a(Attr::Strength);
        if !rng.chance(PUNT_BEAT * ((rush - stop) / 10.0).same_exp()) {
            continue;
        }
        // Beaten: the man may grab him, a hold behind the line.
        let tech = man.a(Attr::PassBlocking);
        if kick_grab(man, tech, r, power, 1.0, 0, line.los - 0.5, officials, fouls, rng) {
            continue;
        }
        if rng.chance(PUNT_CLEAN) {
            free.push(j);
        } else {
            ridden.push((j, rng.range(RIDE.0, RIDE.1)));
        }
    }
    let mut pick = shield.len();
    free.retain(|&j| {
        let r = &rs[line.rushers[j]];
        let take = pick > 0 && {
            let s = &ps[shield[shield.len() - pick]];
            rng.chance(clamp(0.9 + 0.004 * (s.a(Attr::PassBlocking) - r.a(Attr::FinesseRush)), 0.5, 0.99))
        };
        if take {
            pick -= 1;
            depth[j] = 5.0;
        }
        !take
    });
    let mut best: Option<(f64, usize)> = None;
    // Each man's time to the punter's spot, from the snap.
    let to_punter = |r: &GamePlayer, j: usize| {
        let ahead = deep - PUNT_STEP;
        let l = (ahead * ahead + lane[j] * lane[j]).sqrt() - (1.4 + r.arm / 36.0);
        0.25 - 0.002 * (r.a(Attr::Acceleration) - 60.0) + sprint_time(r, l.max(0.5))
    };
    let mut late: Vec<(usize, f64)> = Vec::new();
    for j in free {
        let r = &rs[line.rushers[j]];
        let t = to_punter(r, j);
        depth[j] = deep * (op / t).min(1.0);
        if t < op + 0.03 && best.is_none_or(|b| t < b.0) {
            best = Some((t, j));
        }
        late.push((j, t - op));
    }
    // The punter (item 21): with the ball away, a man past the shield who
    // missed it, or one ridden wide, may still get to him.
    if best.is_none() {
        for (j, ride) in ridden {
            late.push((j, (to_punter(&rs[line.rushers[j]], j) - op).max(0.0) + ride));
        }
        let spot = line.los - deep + PUNT_STEP;
        for &(j, lag) in &late {
            let r = &rs[line.rushers[j]];
            fouls.extend(kicker_contact(r, lag, PUNT_HIT, line, spot, rng));
        }
    }
    for &j in &on_snapper {
        fouls.extend(snapper_hit(&rs[line.rushers[j]], line, rng));
    }
    best.map(|(_, by)| Block { by, how: 3, at: 0.7, across: lane[by].same_signum() * 0.4, depth, lane })
}

/// A blocked kick played out (engine gaps item 12, on item 4's loose ball):
/// how it ended in the kicking team's frame (its goal line at 0), whether it
/// was recovered past the line of scrimmage, the side that touched it last,
/// the man who came up with it and how far he ran, and the play's time and
/// notes.
#[derive(Clone, Debug)]
pub struct LiveBlock {
    pub end: LooseEnd,
    pub past: bool,
    pub touched: usize,
    pub by: Option<u32>,
    /// Where he came up with it (the kicking team's frame).
    pub rec_x: Option<f64>,
    pub ran: f64,
    pub duration: f64,
    pub notes: Notes,
    pub frames: Option<Vec<Frame>>,
}

/// Where everyone is when a kick is blocked (engine gaps item 12), in the
/// kicking team's frame: each side's men (player index and spot), the
/// blocker (an index into the second side's men), the ball and the line.
pub struct LiveSetup<'a> {
    pub teams: [&'a [GamePlayer]; 2],
    pub men: [Vec<(usize, V2)>; 2],
    pub blocker: usize,
    pub ball: V2,
    pub punt: bool,
    /// A try: the book may end it when the defense has the ball (`defense_ends`).
    pub try_ends: bool,
    pub energy: [&'a [f64]; 2],
    pub hurt: [&'a [Option<super::sim::InjuryKind>]; 2],
    pub mood: super::sim::Mood,
    pub los: f64,
}

/// A blocked kick is a live ball (engine gaps item 12, on item 4's loose
/// ball): it comes off the hand that blocked it, back toward the kicking
/// team's goal or out to the side (a punt off the foot harder), now and
/// then on past the line, and everyone goes for it. Behind the line either
/// side may pick it up and run; the kicking team falls on it. Past the
/// line it is a kick again: the receiving team may run it back, and the
/// kicking team only downs it (the flow reads `past` and `touched`).
pub fn blocked_live(
    set: &LiveSetup,
    rules: &Rules,
    cond: &Conditions,
    crew: &Crew,
    record: bool,
    rng: &mut Rng,
) -> LiveBlock {
    let mut agents = Vec::with_capacity(22);
    for side in 0..2 {
        for (n, &(i, pos)) in set.men[side].iter().enumerate() {
            let p = &*super::sim::hampered(&set.teams[side][i], set.hurt[side].get(i).copied().flatten());
            let label = if side == 0 && n == 0 { "K" } else { "ST" };
            let mut a = Agent::new(side, i, p, label, pos, set.energy[side][i], 0.0);
            a.job = Job::Pursue;
            agents.push(a);
        }
    }
    let k0 = set.men[0].len();
    let ang = if rng.chance(if set.punt { 0.04 } else { 0.15 }) {
        rng.normal(0.0, 0.5)
    } else {
        std::f64::consts::PI + rng.normal(0.0, if set.punt { 0.8 } else { 1.1 })
    };
    let speed = if set.punt { rng.range(7.0, 16.0) } else { rng.range(3.0, 12.0) };
    let mut sim = kick_sim(set.teams, rng, rules, cond, crew, 1.0, record, set.mood, set.los);
    sim.agents = agents;
    sim.progress = set.ball.x;
    sim.fumble_rule = FumbleSnap { defense_ends: set.try_ends, ..FumbleSnap::plain(rules) };
    sim.loose = Some(Loose {
        vel: v2(ang.same_cos(), ang.same_sin()).scale(speed),
        at: set.ball,
        side: 0,
        by: 0,
        how: super::sim::FumbleHow::Hit,
        since: 0.0,
        bounce: 0.25,
        // The block's own touch behind the line does not count: past the
        // line the ball is the kicking team's kick until a receiver touches it.
        touched: 0,
        rec: None,
        out: None,
    });
    sim.ball = Ball::Loose(set.ball);
    // The man who blocked it knows where it went.
    if let Some(a) = sim.agents.get_mut(k0 + set.blocker) {
        a.last_try = -1.0;
    }
    while sim.t < super::sim::LONGEST_PLAY && !sim.dead {
        sim.t += DT;
        sim.link_speeds();
        if !live_tick(&mut sim) {
            break;
        }
    }
    sim.close_blocks();
    // The play's work, as on a return: time in blocks, and strains and
    // plants with nobody touching him (engine gaps items 1 and 2).
    sim.wear();
    let l = sim.loose;
    // Out of bounds in the field of play: the kicking team's ball where it
    // went out behind the line, the receiving team's past it (a kick).
    let end = match l.and_then(|l| l.out) {
        Some(o) if o.x > 0.0 && o.x < goal() => LooseEnd::Ball { side: usize::from(o.x > set.los), x: o.x },
        _ => sim.loose_end().unwrap_or(LooseEnd::Ball { side: 0, x: set.ball.x }),
    };
    let past = l.and_then(|l| l.rec).is_some_and(|(_, at)| at.x > set.los)
        || l.and_then(|l| l.out).is_some_and(|o| o.x > set.los);
    let touched = l.map_or(1, |l| l.touched);
    let (by, ran) = match l.and_then(|l| l.rec) {
        Some((w, at)) => {
            let dir = if sim.agents[w].side == 0 { 1.0 } else { -1.0 };
            let to = match end {
                LooseEnd::Ball { x, .. } => x,
                LooseEnd::Touchdown(0) => goal(),
                LooseEnd::Touchdown(_) => 0.0,
                _ => sim.progress,
            };
            (Some(sim.agents[w].id), ((to - at.x) * dir).max(0.0))
        }
        None => (None, 0.0),
    };
    let rec_x = l.and_then(|l| l.rec).map(|(_, at)| at.x);
    LiveBlock {
        end,
        past,
        touched,
        by,
        rec_x,
        ran,
        duration: sim.t
            + if matches!(end, LooseEnd::Touchdown(_)) || l.and_then(|l| l.out).is_some() { 0.0 } else { TACKLE_DOWN },
        notes: std::mem::take(&mut sim.notes),
        frames: sim.record.take(),
    }
}

/// Seconds from the snap until a place kick of `dist` yards is ruled on.
pub(super) fn place_time(dist: f64) -> f64 {
    PLACE_GET_OFF + dist / PLACE_PACE
}

/// A fair catch kick (`Rules::fair_catch_kick`): a free kick at the posts
/// from the spot of the catch, `distance` that spot plus ten for the end
/// zone. No snap, and the other side stands ten yards off, so nobody rushes
/// it: his leg, his accuracy, the wind and the moment, off a holder's hold.
#[allow(clippy::too_many_arguments)]
pub fn fair_catch_kick(
    kicker: &GamePlayer,
    holder: &GamePlayer,
    distance: f64,
    across: f64,
    pressure: f64,
    form: f64,
    cond: &Conditions,
    along: f64,
    level: Level,
    rng: &mut Rng,
) -> FieldGoal {
    let mut fg = FieldGoal {
        made: false,
        blocked: false,
        block: None,
        distance,
        bad_snap: false,
        why: String::new(),
        carry: 0.0,
        fouls: Vec::new(),
    };
    let bad_hold = rng.chance(bad_hold_rate(holder));
    place_kick(&mut fg, kicker, across, pressure, form, cond, along, level, bad_hold, rng);
    fg.why = format!("Free kick after the fair catch. {}", fg.why);
    fg
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct FieldGoal {
    pub made: bool,
    pub blocked: bool,
    /// Who blocked it and where (engine gaps item 12).
    #[serde(skip)]
    pub block: Option<Block>,
    pub distance: f64,
    pub bad_snap: bool,
    pub why: String,
    /// How far the kick carried, yards from the spot of the hold (0 when
    /// it never got off): a short one comes down in front of the posts.
    #[serde(default)]
    pub carry: f64,
    /// The rush's flags (item 21): a man into the kicker or holder, or
    /// into the snapper. Side 1, `at` in the kicking team's frame.
    #[serde(default)]
    pub fouls: Vec<Foul>,
}

/// A field goal or extra point try from `distance` yards (spot of the hold
/// plus ten for the end zone). `pressure` is 0-1: the game on the line, an
/// icing timeout, a playoff. `form` is his season's form ([`season_form`]).
#[allow(clippy::too_many_arguments)]
pub fn field_goal(
    kicker: &GamePlayer,
    snapper: &GamePlayer,
    holder: &GamePlayer,
    line: &KickLine,
    distance: f64,
    across: f64,
    pressure: f64,
    form: f64,
    cond: &Conditions,
    along: f64,
    level: Level,
    rng: &mut Rng,
) -> FieldGoal {
    // The snap and the hold are their own battles (topic 7).
    let snap_skill = snapper.on20(Attr::LongSnapping) + wet_snaps(snapper, cond, level);
    let bad_snap =
        rng.chance(0.004 * (1.0 + (10.0 - snap_skill).max(-5.0) * 0.18) * snap_nerve(snapper, pressure, level));
    let bad_hold = !bad_snap && rng.chance(bad_hold_rate(holder));
    let mut fg = FieldGoal {
        made: false,
        blocked: false,
        block: None,
        distance,
        bad_snap,
        why: String::new(),
        carry: 0.0,
        fouls: Vec::new(),
    };
    if bad_snap && rng.chance(0.6) {
        fg.why = format!("The snap got away from holder #{}.", holder.id);
        return fg;
    }
    // The rush against the wall and off the edges, man by man against the
    // operation's clock (engine gaps item 12, `place_block`), from the hold
    // seven yards behind the line.
    if let Some(b) = place_block(line, kicker, snapper, distance, HOLD_DEPTH, bad_snap || bad_hold, &mut fg.fouls, rng)
    {
        fg.blocked = true;
        let yards = format!("{distance:.0}");
        let by = line.rush[line.rushers[b.by]].id;
        fg.why = match b.how {
            0 => format!(
                "Blocked: #{by} pushed the middle back and got a hand on {}-yard try.",
                crate::text::with_article(&yards)
            ),
            _ => format!(
                "Blocked: #{by} came free off the edge and got a hand on {}-yard try.",
                crate::text::with_article(&yards)
            ),
        };
        fg.block = Some(b);
        return fg;
    }
    place_kick(&mut fg, kicker, across, pressure, form, cond, along, level, bad_snap || bad_hold, rng);
    fg
}

/// How often the holder doesn't get it down right.
fn bad_hold_rate(holder: &GamePlayer) -> f64 {
    let hold = holder.a(Attr::Catching) * 0.5 + holder.a(Attr::Concentration) * 0.5;
    0.004 * (1.6 - hold / 100.0)
}

/// The kick itself, once it is away (`fg.distance`): where it goes and
/// whether it is good. `off`: the snap or the hold was off.
#[allow(clippy::too_many_arguments)]
fn place_kick(
    fg: &mut FieldGoal,
    kicker: &GamePlayer,
    across: f64,
    pressure: f64,
    form: f64,
    cond: &Conditions,
    along: f64,
    level: Level,
    off: bool,
    rng: &mut Rng,
) {
    let distance = fg.distance;
    // Plant foot drift read against the level's typical kicker (a coach's
    // estimate, `fg_accuracy`, reads his own).
    let t = clamp((distance - 30.0) / 20.0, 0.0, 1.0);
    let acc = fg_accuracy(kicker, distance)
        - t * super::synthetic::typical_craft(level, kicker.position, crate::craft::Craft::PlantDrift);
    // Spread in degrees: an average NFL kicker misses by about 2.5 degrees,
    // more near the end of his leg (`fg_spread`).
    let reach_today = fg_reach(kicker, cond, along);
    let mut sd = fg_spread(distance, acc, reach_today, cond);
    sd *= 1.18 - 0.018 * kicker.traits.consistency;
    sd *= pressure_factor(kicker, pressure, level);
    sd *= form;
    if off {
        sd *= 1.6;
    }
    let angle = sd * rng.normal(0.0, 1.0);
    let reach = reach_today + rng.normal(0.0, 3.0);
    let wide = angle.abs() > posts_half(distance, across);
    let short_of = reach < distance;
    fg.made = !wide && !short_of;
    fg.carry = reach;
    let composure = kicker.composure(level);
    fg.why = if fg.made {
        if pressure > 0.6 && composure > 14.0 {
            format!("Good from {:.0}: ice in his veins with the game on the line.", distance)
        } else {
            format!("Good from {:.0}.", distance)
        }
    } else if short_of {
        format!("Short from {:.0}: his leg ran out at about {:.0} yards.", distance, reach)
    } else if pressure > 0.6 && composure < 8.0 {
        format!("Wide {} from {:.0}: the moment got to him.", if angle > 0.0 { "left" } else { "right" }, distance)
    } else {
        format!("Wide {} from {:.0}.", if angle > 0.0 { "left" } else { "right" }, distance)
    };
}

/// A kickoff (topic 7), in the receiving team's frame: it goes toward +x
/// from its own goal line. `onside` is a called onside kick.
#[allow(clippy::too_many_arguments)]
pub fn kickoff(
    k: &KickTeams,
    rules: &Rules,
    cond: &Conditions,
    crew: &Crew,
    along: f64,
    onside: bool,
    injury_scale: f64,
    record: bool,
    rng: &mut Rng,
) -> KickResult {
    let kicker = &k.kick[k.kick_on[0]];
    let from = goal() - rules.kickoff_from;
    let mut res = KickResult::default();
    if onside {
        // A short kick and a scramble for it; the hands team waits for it.
        // The onside touch (individual practice).
        let acc =
            kicker.a(Attr::KickoffTechnique) + kicker.craft_vs(crate::craft::Craft::OnsideTouch, rules.level, 0.0);
        let p = clamp(0.08 + 0.0025 * (acc - 50.0) + if rules.nfl_kickoff { -0.02 } else { 0.03 }, 0.03, 0.25);
        // A true surprise is recovered about half the time (real NFL
        // 2009-2023, unexpected onside kicks).
        let p = if k.surprise { clamp(0.5 + 0.003 * (acc - 60.0), 0.35, 0.65) } else { p };
        res.distance = 11.0 + rng.range(0.0, 3.0);
        let spot = from - res.distance;
        res.spot = spot;
        res.recovered_by_kicking = rng.chance(p);
        res.duration = ONSIDE_SCRAMBLE;
        return res;
    }
    // A real NFL kickoff leg carries about 70 yards (before 2024 most went
    // five to nine yards deep from the 35); a college leg a few less, a high
    // school one far less (proposed, not confirmed: was 44 + 0.23 per point,
    // which put almost no kick in the end zone at any level, then 49, which
    // left NFL touchbacks at 14% under the 2025 rule, real 22%, and 45%
    // before 2024, real about 55%; minor bug 139).
    let full = kickoff_leg(kicker, cond, along);
    let max = full + rng.normal(0.0, 3.0);
    // Where he aims: under the NFL's 2025 rule a kick into the end zone is a
    // touchback to the 35, so most kickers drop it in the landing zone and
    // make the return team bring it out (real 2025: 76% returned). The
    // staff's target is a five-yard band of the landing zone, the 2 to the 7
    // (`KO_ZONE_AIM`), and his leg's own swing decides how many
    // carry into the end zone (below). Only a returner more dangerous than
    // the league's typical one gets kicked away from, more often the more
    // dangerous he is (`KO_AWAY`). Elsewhere a big leg aims for a touchback.
    // Against a returner who brings everything out, the plan kicks it to
    // land just inside the goal line and lets him (tendencies topic 4.4).
    let deep = k.kick_deep > 0.0 && rng.chance(0.6 * k.kick_deep);
    // A touchback as good as the return the landing zone gives, or better
    // (the 20 on a kick from the 50 from 2026): everyone kicks it deep
    // (`SHORT_TB`).
    let short_tb = rules.nfl_kickoff && rules.kickoff_touchback <= SHORT_TB;
    let aim = if deep && from - max < -1.0 {
        -1.0 - rng.range(0.0, 3.0)
    } else if rules.nfl_kickoff && !short_tb {
        let r = &k.ret[k.ret_on[0]];
        // Read for his weight, as the forty is (A3).
        let danger = 0.5 * (r.a(Attr::Speed) + r.a(Attr::Elusiveness)) - super::sim::size_cost(r.weight, 200.0) - 80.0;
        let away = clamp(KO_AWAY * danger, 0.0, 0.45);
        if from - max < -1.0 && rng.chance(away) {
            -2.0 - rng.range(0.0, 5.0)
        } else {
            KO_ZONE_AIM.0 + rng.range(0.0, KO_ZONE_AIM.1 - KO_ZONE_AIM.0)
        }
    } else if from - max < back_line() - THROUGH {
        // The leg to put it out of the back with yards to spare (a kick from
        // the 50 after a foul): nobody returns that one.
        from - max
    } else if from - max < -2.0 {
        -5.0
    } else {
        from - max
    };
    // Technique puts it where he wants it, with hang to let the coverage
    // arrive (proposed, not confirmed).
    let tech = kicker.a(Attr::KickoffTechnique);
    let spread = clamp(1.0 - 0.01 * (tech - 60.0), 0.6, 1.4);
    // Your plan's kickoff (update 2, G18): a squib skips along the ground
    // to the up-backs about the 25 (a ground ball: no fair catch, fielded
    // after its bounces with the coverage on top of it); under the NFL's
    // landing-zone rule it is a line drive that bounces in the zone (short
    // of it the ball goes to the 40). A pooch hangs high to about the 12
    // (a fair catch or a short return). Proposed, not confirmed.
    // The staff's hang kick (`kick_call`): dropped from the goal line to
    // about the 12, high, so the coverage is closer when it comes down.
    let aim = match k.style {
        2 if rules.nfl_kickoff => (from - max).max(12.0 + rng.range(0.0, 6.0)),
        2 => (from - max).max(24.0 + rng.range(0.0, 8.0)),
        3 => (from - max).max(10.0 + rng.range(0.0, 7.0)),
        4 => (from - max).max(rng.range(HANG_AIM.0, HANG_AIM.1)),
        _ => aim,
    };
    // A mis-hit (EG5, item 28): now and then he catches it wrong and it
    // carries little more than half its usual, by his technique. Under the
    // NFL's landing zone one that comes down short of it goes to the 40
    // (real 2025: 0.079 a team game, about 1 kickoff in 60); elsewhere it
    // is a short kick to return. Proposed, not confirmed.
    let mishit = rng.chance(MISHIT * clamp(1.4 - tech / 100.0, 0.4, 1.2));
    let carry = if mishit { rng.range(0.45, 0.7) } else { 1.0 };
    // A kick placed in the landing zone is a controlled drive short of his
    // full leg, and it swings with his leg as a full one does: this kick's
    // swing (`max` against `full`) in proportion to the yards he kicks it.
    // It used to land where he aimed give or take his technique alone (2.5
    // yards at the typical NFL kicker's), so almost none carried into the
    // end zone by mistake (`KO_ZONE_AIM`).
    let swing = if rules.nfl_kickoff && aim > from - max { (full - max) * (from - aim) / full } else { 0.0 };
    let land_x =
        if mishit { from - max * carry } else { (from - max).max(aim) + swing + rng.normal(0.0, 2.5 * spread) };
    let land_y = clamp(mid() + rng.normal(0.0, 7.0), 2.0, width() - 2.0);
    let hang = clamp(kick_hang(full, tech) + rng.normal(0.0, 0.2), 2.0, 4.8);
    // A mis-hit comes off low, a line drive that hangs for the share of its
    // usual carry it gets, so the coverage is still on its way when it
    // comes down (real NFL 2022 and 2023: none of the 74 kicks from the 35
    // that came down past the 15 was fair caught, under either rule;
    // proposed, not confirmed).
    // The staff's hang kick goes up steeper than his deep kick, so it
    // hangs as long as his full kick though it comes down shorter.
    let hang = match k.style {
        2 => 1.8 + rng.range(0.0, 0.4),
        _ if mishit => hang * carry,
        3 => hang + 0.5,
        _ => hang,
    };
    res.distance = from - land_x;
    res.hang = hang;
    // Out of bounds: rare; the ball goes where the level's rule puts it
    // (the NFL's 40, college's 35 from the 35, high school's 35 from the
    // 40: `fouls::kick_out_spot`, engine gaps lane EG5, item 25).
    // (0.006 before EG5 booked it: 1.7% of the test league's kickoffs, real
    // NFL 2025 1.4%, 0.072 flagged a team game; then 0.0042, sized when
    // every return run out of bounds was booked as a kick out of bounds too,
    // so the NFL's kicks went out 0.010 a team game once it wasn't;
    // `KO_OUT`; proposed, not confirmed.)
    if rng.chance(KO_OUT * (1.4 - kicker.a(Attr::KickoffTechnique) / 100.0)) {
        // One that goes out behind the goal line is a touchback under
        // every book with an end zone (it used to be the out-of-bounds
        // foul's spot).
        if land_x < 0.0 && !rules.code.arena_kickoff {
            res.touchback = true;
            res.spot = rules.kickoff_touchback;
            return res;
        }
        res.out_of_bounds = true;
        res.spot = super::fouls::kick_out_spot(rules, rules.kickoff_from, goal());
        return res;
    }
    if rules.nfl_kickoff && land_x > 20.0 {
        // Short of the landing zone.
        res.short = true;
        res.spot = if rules.code.american() {
            super::fouls::kick_out_spot(rules, rules.kickoff_from, goal())
        } else {
            rules.code.short_kick_spot
        };
        return res;
    }
    // Arena football: a kick into the rebound nets stays live and comes
    // back into the end zone, and the returner brings it out.
    let land_x =
        if rules.code.arena_kickoff && land_x < back_line() + 0.5 { back_line() + rng.range(1.0, 4.0) } else { land_x };
    if land_x < back_line() + 0.5 {
        res.touchback = true;
        res.spot = rules.kickoff_touchback;
        return res;
    }
    // Under the NFHS's rules a kick that breaks the plane of the goal line
    // is dead, a touchback: nobody brings one out of the end zone in high
    // school (MHSAA's officials, NFHS rule 6-2; Texas plays the NCAA's).
    // It used to be the returner's call, as in college.
    if land_x < 0.0 && rules.foul_book() == super::fouls::Fouls::Nfhs && !rules.code.arena_kickoff {
        res.touchback = true;
        res.spot = rules.kickoff_touchback;
        return res;
    }
    // The returner's call: take a knee deep in the end zone, or bring it out.
    let returner = k.ret_on[0];
    let rp = &k.ret[returner];
    let judgment = rp.a(Attr::Decisions);
    let tb_value = rules.kickoff_touchback;
    // Returner risk (tendencies): a risk-taker believes he will get more
    // out of it than he will. An order to kneel past a depth decides it
    // when he follows it.
    let level = rules.level;
    let risk = rp.tend_now(Tend::ReturnRisk, k.mood.gamble[1], k.mood.stakes[1], k.energy[1][returner], level);
    let ordered = rp.orders.kneel_depth().filter(|_| rp.follows(k.mood.strict[1], level, rng));
    // Following the order, he weighs the kick at its returner risk too
    // (update 3, F17: `Instruction::sets`), not his own.
    let risk = if ordered.is_some() { rp.orders.sets(Tend::ReturnRisk).unwrap_or(risk) } else { risk };
    // The order only adds kneels: deeper than his depth he takes the knee
    // whatever he thinks of his chances.
    let kneel = land_x < 0.0 && !rules.code.arena_kickoff && {
        // He weighs where he thinks he will get to against the touchback;
        // good judgment makes it a sharper call.
        let expected = land_x + 22.0 + 0.1 * (rp.a(Attr::Speed) - 70.0) + 0.9 * (risk - MID_T);
        let width = clamp(5.5 - 0.04 * judgment, 1.5, 4.5);
        let own = !rng.chance(1.0 / (1.0 + ((tb_value - expected) / width).same_exp()));
        own || ordered.is_some_and(|d| -land_x > d)
    };
    let mut res_deep = None;
    if land_x < 0.0 {
        res_deep = Some(!kneel);
    }
    res.notes.tend.deep_kick = res_deep;
    if kneel {
        res.touchback = true;
        res.spot = tb_value;
        return res;
    }
    // A squib is a ground ball: it skips on a few yards and an up-back
    // fields it on the bounce, about 3.5 to 4 seconds after the kick, with
    // the coverage running all that time (under the NFL's rule they go
    // when it hits in the zone). Nobody fair-catches a bouncing ball.
    if k.style == 2 && land_x > 0.0 {
        let field_x = (land_x - rng.range(2.0, 6.0)).max(1.0);
        let fielded = 3.5 + rng.range(0.0, 0.5);
        let mut ret_on = k.ret_on.clone();
        if ret_on.len() > 2 {
            // The up-back in front of the deep men fields it.
            let up = ret_on.remove(2);
            ret_on.insert(0, up);
        }
        let up = KickTeams {
            kick: k.kick,
            ret: k.ret,
            kick_on: k.kick_on.clone(),
            ret_on,
            snapper: k.snapper,
            holder: k.holder,
            energy: k.energy,
            hurt: k.hurt,
            mood: k.mood,
            kick_deep: k.kick_deep,
            style: k.style,
            surprise: k.surprise,
        };
        let catch = v2(field_x, land_y);
        let start_cover = if rules.nfl_kickoff { hang } else { 0.0 };
        run_return(
            &up,
            catch,
            fielded,
            start_cover,
            from,
            rules,
            cond,
            crew,
            injury_scale,
            record,
            rng,
            &mut res,
            true,
            None,
            None,
        );
        return res;
    }
    // A kick that comes down in the NFL's landing zone and gets by him rolls
    // into the end zone: a touchback at the 20, not the 35, so a kicker with
    // technique skids it past him and a returner who tracks the ball gets in
    // front of it (`KO_ROLL`).
    if rules.nfl_dynamic().is_some() && land_x >= 0.0 {
        let typ = |p, a| super::synthetic::typical(level, p, a);
        let edge = (tech - typ(crate::positions::Position::K, Attr::KickoffTechnique))
            - (rp.a(Attr::BallTracking) - typ(crate::positions::Position::WR, Attr::BallTracking));
        let p = KO_ROLL * (1.0 - land_x / KO_ROLL_FROM).max(0.0) * clamp(1.0 + KO_ROLL_EDGE * edge, 0.3, 2.0);
        if rng.chance(p) {
            res.touchback = true;
            res.spot = rules.touchback;
            return res;
        }
    }
    // The fair catch is his call too (engine gaps item 19), where the rule
    // has one.
    if let Some((spot, p)) = fair_catch_call(k, rules, from, land_x, hang, rp.a(Attr::Speed), risk, judgment)
        && rng.chance(p)
    {
        res.fair_catch = true;
        res.returner = Some(rp.id);
        res.spot = spot;
        return res;
    }
    // The return: a full tracked play.
    let catch = v2(land_x, land_y);
    let start_cover = if rules.nfl_kickoff { hang } else { 0.0 };
    run_return(
        k,
        catch,
        hang,
        start_cover,
        from,
        rules,
        cond,
        crew,
        injury_scale,
        record,
        rng,
        &mut res,
        true,
        None,
        None,
    );
    res
}

/// The returner's call on a kickoff he can catch in the air in the field of
/// play (engine gaps item 19): fair-catch it or bring it back, his own call
/// from the ball and the coverage, as on a punt. Where the rule has a fair
/// catch on a kickoff (not under the XFL's kickoff, which the UFL and the
/// NFL from 2024 took, nor in arena football or a book without a fair catch,
/// the CFL's and the 2001 XFL's), he reads where the first cover man
/// will be when the ball comes down: the cover team runs from its line
/// through the ball's hang, as the return sets them going (`run_return`),
/// so a high pooch brings them onto the catch and a deep drive leaves him
/// room. The room is the return he expects, up to `KO_RET_MAX` yards, with
/// his speed as the kneel call reads it; a risk-taker expects more (return
/// risk, which the score, the plan's return rule and an order he follows
/// move); a cover man on him as the ball comes down is the hit he takes.
/// He weighs that against what the fair catch gives under the rule: the
/// touchback's spot from inside the 25 where it is a touchback (college
/// from 2018, the NFL in 2023), else the spot of the catch, worth it only
/// with the coverage on him. His Decisions sharpen the call (the kneel
/// call's width). Returns the spot and the chance he signals.
///
/// Sized on real kicks by where they came down: FBS 2025 fair-caught 28% of
/// the kicks caught in the field inside the 25 (cfbfastR's play text), the
/// NFL in 2023 19% (nflverse), and in 2022, when the fair catch was the
/// spot, none of 2,698 kickoffs. Real returns of kicks caught at the goal
/// line end about the 24 on average (FBS 2025) and three in four still come
/// out, so a returner expects 3 to 5 yards more than he gets; the engine's
/// college returners who bring one out from inside the 10 expect 3.5 more.
/// Proposed, not confirmed.
#[allow(clippy::too_many_arguments)]
fn fair_catch_call(
    k: &KickTeams,
    rules: &Rules,
    from: f64,
    land_x: f64,
    hang: f64,
    speed: f64,
    risk: f64,
    judgment: f64,
) -> Option<(f64, f64)> {
    if !rules.code.fair_catch || rules.nfl_kickoff || rules.code.arena_kickoff || land_x < 0.0 {
        return None;
    }
    let spot =
        if rules.fair_catch_touchback && land_x < FAIR_CATCH_LINE { rules.kickoff_touchback } else { land_x.max(1.0) };
    let cover = k
        .kick_on
        .iter()
        .skip(1)
        .map(|&i| {
            let p = &*super::sim::hampered(&k.kick[i], k.hurt[0].get(i).copied().flatten());
            from - 1.0 - cover_run(p, hang, running_start(rules)).0
        })
        .fold(f64::INFINITY, f64::min);
    let room = (cover - land_x).max(0.0);
    let ret = KO_RET_MAX * (1.0 - (-room / KO_RET_ROOM).same_exp());
    let hit = KO_HIT * (KO_HIT_ROOM - room).max(0.0);
    let expected = land_x + ret + 0.1 * (speed - 70.0) + 0.9 * (risk - MID_T) - hit;
    let width = clamp(5.5 - 0.04 * judgment, 1.5, 4.5);
    Some((spot, 1.0 / (1.0 + ((expected - spot) / width).same_exp())))
}

/// The staff's kickoff (engine gaps item 19's follow-on), where the book
/// leaves the choice to the kicking team (not the NFL's kickoff since 2024,
/// whose landing zone sets it) and your plan leaves it to the staff: 1 deep,
/// 2 squib, 4 hang kick.
///
/// Real staffs weigh a touchback against dropping the ball short of the
/// goal line with hang, which makes the returner fair-catch it (the 25 where
/// that is a touchback) or bring it out into a cover team already on him.
/// The staff reads it in yards of field position the hang kick gives up
/// against the touchback: `HANG_BASE` for the typical staff, kicker,
/// returner and cover team under the fair-catch touchback rule (its own
/// sizes under the NFL's books, `HANG_BASE_NFL`); less where a fair catch is
/// the spot of the catch (the returner seldom calls it there); more for a returner who is dangerous for the
/// level (his Speed and Elusiveness for his weight, as the NFL's kick away
/// reads him, against the level's typical receiver, `HANG_DANGER` a point);
/// less for a cover team faster than the level's typical safety and
/// linebacker (`HANG_COVER` a point of Speed); less again for every yard
/// his full kick would come down short of 2 yards deep in the end zone
/// (wind, cold and a short leg, `leg`), where the deep kick gives no
/// touchback anyway; and the head coach's own habit (`Staff::kick_lean`,
/// `HANG_LEAN` yards a standard deviation). The call is a logistic on it,
/// `HANG_WIDTH` wide. The hang kick comes down from the goal line to the 12
/// (`HANG_AIM`). In the last minute of the first half he squibs
/// `SQUIB_HALF` of the time, so nobody breaks one for a last shot.
///
/// Sized on FBS v FBS 2025 (cfbfastR's play text, both feeds, 7,975
/// kickoffs that name their length): 0.569 touchbacks, 0.174 caught from
/// the end zone to the 2 (the play text writes a return out of the end zone
/// from the goal line), 0.151 from the 3 to the 9, 0.062 from the 10 to the
/// 24 and 0.035 past the 25; past the 25 0.025 in the first three
/// quarters and 0.090 in the half's last minute; teams with 30 or more kicks
/// put 0.45 to 0.70 into touchbacks (10th to 90th). Proposed, not confirmed.
pub fn kick_call(
    k: &KickTeams,
    rules: &Rules,
    cond: &Conditions,
    along: f64,
    lean: f64,
    half_end: bool,
    rng: &mut Rng,
) -> u8 {
    if half_end && rng.chance(SQUIB_HALF) {
        return 2;
    }
    let level = rules.level;
    let typ = |p: crate::positions::Position, a: Attr| super::synthetic::typical(level, p, a);
    use crate::positions::Position as Pos;
    let kicker = &k.kick[k.kick_on[0]];
    let from = goal() - rules.kickoff_from;
    // Where his full kick comes down, as he and his staff know his leg.
    let reach = from - kickoff_leg(kicker, cond, along);
    let r = &k.ret[k.ret_on[0]];
    let danger = 0.5 * (r.a(Attr::Speed) + r.a(Attr::Elusiveness))
        - super::sim::size_cost(r.weight, 200.0)
        - 0.5 * (typ(Pos::WR, Attr::Speed) + typ(Pos::WR, Attr::Elusiveness));
    let cover_on = &k.kick_on[1..];
    let cover = cover_on.iter().map(|&i| k.kick[i].a(Attr::Speed)).sum::<f64>() / cover_on.len().max(1) as f64
        - 0.5 * (typ(Pos::S, Attr::Speed) + typ(Pos::LB, Attr::Speed));
    let (base, spot_rule) = if level == Level::NFL { HANG_BASE_NFL } else { HANG_BASE };
    let mut gives = base + HANG_DANGER * danger - HANG_COVER * cover - HANG_LEAN * lean;
    if !rules.fair_catch_touchback {
        gives -= spot_rule;
    }
    if reach > -2.0 {
        gives -= reach + 2.0;
    }
    if !rng.chance(1.0 / (1.0 + (gives / HANG_WIDTH).same_exp())) {
        return 1;
    }
    4
}

/// The staff's kickoff call (`kick_call`; proposed, not confirmed): the
/// yards a hang kick gives up against a touchback for the typical staff and
/// what a book with the fair catch at its spot takes off that, in college
/// and high school (sized on FBS 2025's 0.569 touchbacks; 2017's books,
/// before the fair catch inside the 25 was a touchback, put 0.43 in and
/// 2018's 0.47) and under the NFL's books before 2024 (2022, the spot:
/// 0.617; 2023, the touchback: 0.748; nflverse, kicks from the 35); the
/// call's width; and its reads, each in yards.
const HANG_BASE: (f64, f64) = (1.2, 0.5);
const HANG_BASE_NFL: (f64, f64) = (4.3, 2.5);
const HANG_WIDTH: f64 = 2.0;
const HANG_DANGER: f64 = 0.15;
const HANG_COVER: f64 = 0.12;
const HANG_LEAN: f64 = 0.8;
/// In the first half's last minute, the share he squibs.
const SQUIB_HALF: f64 = 0.07;
/// Where the hang kick is aimed, yards from the goal line (FBS 2025: of
/// the kicks that came down from the 3 to the 24, 0.71 by the 9).
const HANG_AIM: (f64, f64) = (0.5, 12.0);

/// A place kick's clock (`place_time`): the snap, the hold and the kick,
/// then the ball's yards a second to the posts. It was 3.0 s at any
/// distance. Real NFL kicks take 3.2 s of clock from under 30 yards and 4.6
/// from 50 and more, 3.98 on average (nflverse 2025-26); with the whistle
/// (`flow::KICK_WHISTLE`) the engine's take 3.2, 4.6 and 3.93. Proposed, not
/// confirmed.
const PLACE_GET_OFF: f64 = 1.3;
const PLACE_PACE: f64 = 21.0;

/// The seconds of clock an onside kick takes, from the touch (real NFL
/// 2021-25: 1.37 s, 231 kicks; 2.5 before). Proposed, not confirmed.
const ONSIDE_SCRAMBLE: f64 = 1.4;

/// The seconds a kickoff returner takes to look the ball in and put it away
/// before he can run with it, at the pace he caught it at. He used to run on
/// the tick the ball touched his hands, so NFL returns came out 28.4 yards
/// on average (real 25.9 in 2025 and 2026), FBS ones 1.5 yards too far up
/// the field and high school ones 18.2 (16.8); with it 25.7, 74.4 yards from
/// the end zone (real 74.6) and 16.9. Proposed, not confirmed.
const KO_GATHER: f64 = 0.4;
/// The same for a punt returner, who looks at the men coming too. He kept
/// his start while everybody ran a forty at him and he had only his own to
/// get away with; at real speeds he needs it less, and NFL punt returns
/// averaged 12.1 yards (real 9.9; the open-field speed lane, 2026-12-30).
/// Proposed, not confirmed.
const PUNT_GATHER: f64 = 0.3;

/// How long a punt that comes down in the field of play and is left alone
/// stays live: the bounce, and the cover men downing it. Real downed punts
/// take 3.4 s past their flight in the NFL and 2.2 at FBS; it was 1.5, the
/// time of one that rolls out of bounds or into the end zone (`PUNT_DEAD`).
/// Proposed, not confirmed.
const PUNT_DOWNED: f64 = 2.8;
const PUNT_DEAD: f64 = 1.5;

/// How far in front of the first cover man the return wall sets on a short
/// kickoff, and the most of his top speed a returner fields a kick on the
/// move with (kickoff lane, 2026-12-09). Proposed, not confirmed.
const WALL_FRONT: f64 = 2.0;
const KR_CATCH_PACE: f64 = 0.7;

/// A fair catch of a kickoff short of this line is a touchback where the
/// rule makes it one (college from 2018, the NFL in 2023).
const FAIR_CATCH_LINE: f64 = 25.0;
/// The return a kickoff returner expects from the room he has:
/// `KO_RET_MAX` yards at most, half of it with `KO_RET_ROOM` × ln 2 yards
/// of room (proposed, not confirmed).
const KO_RET_MAX: f64 = 36.0;
const KO_RET_ROOM: f64 = 20.0;
/// The hit he sees coming: yards off his return for each yard the first
/// cover man is closer than `KO_HIT_ROOM` when the ball comes down.
const KO_HIT: f64 = 3.6;

/// Under the NFL's kickoff since 2024, the staff's target for a kick it
/// wants returned: the 2 to the 7, drawn evenly. Real 2025 kickoffs from the
/// 35 were fielded around the 3 (nflverse, 2,706: 21.2% touchbacks, 27.2%
/// fielded from the end zone to the 2, 43.2% at the 3 to the 9, 5.6% at the
/// 10 to the 24), and in 2026, with more kicked short of the goal line on
/// purpose, 16.0% were touchbacks. It was the goal line to the 5, sized on
/// the test league before it was built like a world: a world's legs put
/// 28.3% in the end zone; the 2 to the 10, with the leg's swing left out,
/// before that (kickoff field position lane, 2026-12-10). Proposed, not
/// confirmed.
const KO_ZONE_AIM: (f64, f64) = (2.0, 7.0);
/// A kick that comes down at the goal line gets by the returner into the end
/// zone this often, less the farther up the field it lands and never past
/// `KO_ROLL_FROM` yards; `KO_ROLL_EDGE` is the lean a point of the kicker's
/// technique or the returner's Ball Tracking over the level's typical man.
/// Real NFL: 2.9% of kickoffs in 2025 and 3.1% in 2026 ended in a touchback
/// at the 20; the engine had none. Proposed, not confirmed.
const KO_ROLL: f64 = 0.085;
const KO_ROLL_FROM: f64 = 7.0;
const KO_ROLL_EDGE: f64 = 0.02;
/// A touchback at this line or short of it beats a kick into the landing
/// zone, whose returns reach about the 27 (2025), for every staff: the 20 a
/// kick from the 50 gives in the NFL from 2026. Proposed, not confirmed.
const SHORT_TB: f64 = 25.0;
/// The yards past the end line a kicker's full leg has to reach before he
/// kicks it through the end zone, not five yards deep in it. From the 35 no
/// leg gets there on a still day. Proposed, not confirmed.
const THROUGH: f64 = 3.0;
/// The share of his kicks a staff puts in the end zone a point of a
/// returner's danger over the league's typical returner (his Speed and
/// Elusiveness read for his weight, less 80): none against a typical one,
/// 24% against one 20 points better. It was 20% plus this against every
/// returner, at least 8%, which took the touchbacks to 34% once the kicks
/// came down where real ones do (real 21.2%; real clubs' touchback shares
/// spread about as chance alone would, so few kick away on purpose).
/// Proposed, not confirmed.
const KO_AWAY: f64 = 0.012;
/// A kickoff's chance to go out of bounds, times (1.4 - Kickoff Technique
/// / 100): 0.070 a team game in the NFL (real 2025 0.070 flagged). Proposed,
/// not confirmed.
const KO_OUT: f64 = 0.029;
const KO_HIT_ROOM: f64 = 8.0;
/// The return wall on a kickoff the coverage runs under (everywhere but the
/// NFL since 2024). Each man of the return team drops with the cover man he
/// has and fits from in front, `WALL_FRONT_MAN` yards short of him and a
/// yard to the lane's side, the two spare men doubling at the lane; the
/// returner runs to the lane until he is `WALL_OUT` yards up the field. The
/// wall used to stand spread evenly across the field at set depths with no
/// lane, so half its men started beside or behind the man they had, and a
/// returner found no seam: FBS returns went 16.2 yards with 1.1% of 40 or
/// more and 0.09 in 100 to the house (real 19.2, 3.9% and 0.54; cfbfastR
/// 2022-25). With it 21.4, 4.0% and 0.65, high school's 17.5 (MaxPreps 16.8)
/// and the NFL's under its 2022 rules 23.5 (real 22.9), from the one change.
/// Proposed, not confirmed.
const WALL_FRONT_MAN: f64 = 4.0;
const WALL_LANE: f64 = 12.0;
const WALL_OUT: f64 = 25.0;

/// A place kick's launch angle (engine gaps item 12): at 35 yards, a point
/// of Kick Trajectory and a yard farther. A longer kick comes off lower, but
/// real ones are blocked only about twice as often from 45 on as inside 30
/// (FBS 1.5% to 3.3%, cfbfastR 2022-25; NFL 0.4% to 2.9%): it fell 0.37 a
/// yard, so FBS tries from 45 were blocked 8.7% of the time and short ones
/// 0.3%. Proposed, not confirmed.
const LAUNCH_FG: f64 = 32.8;
const LAUNCH_FG_TRAJ: f64 = 0.07;
const LAUNCH_FG_YARD: f64 = 0.16;

/// How far in front of the returner the cover safeties and a kickoff's
/// kicker hold until he is on them, in yards. They stood at 10 and 15 while
/// he came at them at a forty's speed. Proposed, not confirmed.
const SAFETY_BACK: f64 = 8.0;
const KICKER_BACK: f64 = 13.0;

/// A punt's flight and bounce (last college pass, piece 15): the hang of a
/// punter at 60 (FBS about 3.9 s, the NFL's about 4.3), how far a punt lands
/// from his usual and from his line (yards at one standard deviation for a
/// 43-yard leg, less with Placement), how often he shanks one, how often a
/// college staff rolls him out, and where a pin is aimed. Sized to where real
/// punts end by where they are kicked from (cfbfastR 2022-25, 22,751 FBS
/// punts; nflverse 2021-25). Proposed, not confirmed.
const PUNT_HANG: f64 = 3.87;
const PUNT_SWING: f64 = 9.0;
const PUNT_WIDE: f64 = 9.5;
const SHANK: f64 = 0.05;
/// Yards of every usual punt on top of what the leg's own line gives.
const PUNT_MORE: f64 = 14.7;
/// The yards a weak leg loses more, on a curve about 40 Punt Power.
const PUNT_WEAK: f64 = 6.7;
const ROLL_PUNT: f64 = 0.25;
const PIN_AIM: f64 = 6.0;
/// Seconds the jam costs a typical gunner: high school (whose ends block the
/// edge before they go), college, and the NFL (where only the two of them may
/// go at the snap and most see two jammers); and seconds a college front
/// blocks before it goes, at least. Proposed, not confirmed.
const GUN_LATE: [f64; 3] = [1.6, 0.65, 0.9];
const FRONT_LATE: f64 = 0.8;
/// Seconds a returner wants under the ball once he is there and stopped.
/// Proposed, not confirmed.
const SETTLE: f64 = 0.2;
/// Seconds a bouncing punt takes to come to a man's hands, and the yards a
/// returner wants between it and the first cover man before he picks it up.
/// Proposed, not confirmed.
const BOUNCE: f64 = 0.6;
const BOUNCE_ROOM: f64 = 4.0;
/// How close the first cover man is when a returner is as likely to signal
/// for a fair catch as not, and how far off he reads it with his eyes on the
/// ball (yards). He used to signal every time a man was within 1.5 yards and
/// hardly ever past 5, so no return was stopped where it was caught, as a
/// quarter of real college ones are. Proposed, not confirmed.
const FC_GAP: f64 = 0.0;
const FC_READ: f64 = 4.0;
/// How far in front of the returner the punter stays as the last man on a
/// punt, yards; once the returner is nearer he goes for him. Held back like a
/// kickoff's kicker, 15 yards off and until the returner was on him, he was
/// run past, and three in five returns of 40 yards went all the way (real FBS
/// under half, NFL four in ten). Proposed, not confirmed.
const PUNTER_BACK: f64 = 30.0;
/// Yards from the ball where a cover man coming down his lane turns in on it.
/// Proposed, not confirmed.
const CLOSE_IN: f64 = 25.0;

/// Where a punt's hold-up man is when the ball comes down: from this far in
/// front of the cover man he ran down the field with (between him and the
/// ball) to this far behind him, drawn evenly. With it NFL punt returns go
/// 10.3 yards with 9.3% of 20 or more (real 2025 10.2 and 9.4%, nflverse,
/// 827 returns; 8.1 and 3.8% when the return team stood in a band in front
/// of the catch). Proposed, not confirmed.
const HOLD_UP_SPOT: (f64, f64) = (0.5, 2.0);
/// Yards farther behind his man a hold-up man is a point of Speed the cover
/// man has over him (proposed, not confirmed).
const HOLD_UP_SPEED: f64 = 0.05;

/// A punt from the kicking team's `los`. Everything in the receiving team's
/// frame on the way out. `pressure` (0-1) is the moment's weight on the
/// snapper (`snap_nerve`).
#[allow(clippy::too_many_arguments)]
pub fn punt(
    k: &KickTeams,
    los: f64,
    rules: &Rules,
    cond: &Conditions,
    crew: &Crew,
    along: f64,
    injury_scale: f64,
    pressure: f64,
    record: bool,
    rng: &mut Rng,
) -> KickResult {
    let punter = &k.kick[k.kick_on[0]];
    let snapper = &k.kick[k.snapper];
    let mut res = KickResult::default();
    // The snap.
    let snap_skill = snapper.on20(Attr::LongSnapping) + wet_snaps(snapper, cond, rules.level);
    let bad =
        rng.chance(0.005 * (1.0 + (10.0 - snap_skill).max(-5.0) * 0.2) * snap_nerve(snapper, pressure, rules.level));
    res.bad_snap = bad;
    // The rush against the shield; a slow operation gets blocked. Snap to
    // kick is the snap (about 0.75 s) and the punter's catch to kick (about
    // 1.3 s), 2.05 s together for an average pair (proposed, not confirmed).
    let snap_time = clamp(0.75 - 0.003 * (snapper.a(Attr::LongSnapping) - 60.0), 0.62, 0.95);
    res.snap_time = snap_time;
    let get_off = clamp(1.3 - 0.004 * (punter.a(Attr::GetOff) - 60.0), 1.12, 1.55);
    let op = snap_time + get_off + if bad { 0.7 } else { 0.0 } + rng.normal(0.0, 0.08);
    let from = goal() - los; // receiving team frame: the kicking spot
    // The rush (engine gaps item 12, `punt_block`): mostly a return call
    // with half the front holding its man up, now and then all out for the
    // block; the punter kicks from his depth behind the line.
    let all_out = rng.chance(PUNT_ALL_OUT);
    // Any other call sends some of the front and has the rest hold their
    // men up for the return: a safe call keeps nearly everyone on his man,
    // another sends most of them, half on average.
    let send = if all_out { 1.0 } else { rng.next() };
    let rushed: Vec<bool> = k.ret_on.iter().enumerate().map(|(n, _)| n >= 3 && rng.chance(send)).collect();
    let deep = punt_depth(rules.level);
    let gunners: Vec<usize> = k.kick_on.iter().skip(1).take(2).copied().collect();
    let protect: Vec<usize> = std::iter::once(k.snapper)
        .chain(k.kick_on.iter().skip(1).copied().filter(|&i| i != k.snapper && !gunners.contains(&i)))
        .collect();
    let rushers: Vec<usize> = k.ret_on.iter().skip(3).copied().collect();
    let line = KickLine {
        kick: k.kick,
        rush: k.ret,
        protect: &protect,
        rushers: &rushers,
        all_out,
        crew: *crew,
        level: rules.level,
        los,
        snapper_guard: super::fouls::snapper_guard(rules.foul_book(), true),
        kick_league: None,
        rush_league: None,
    };
    if let Some(b) = punt_block(&line, &rushed[k.ret_on.len().min(3)..], op, deep, &mut res.kick_fouls, rng) {
        res.blocked = true;
        let mid = super::geom::mid();
        let mut men0 = vec![(k.kick_on[0], v2(los - deep, mid))];
        for (g, &i) in gunners.iter().enumerate() {
            men0.push((i, v2(los + 9.0, mid + if g == 0 { -15.0 } else { 15.0 })));
        }
        men0.push((k.snapper, v2(los - 0.3, mid)));
        let mut rest: Vec<usize> = protect[1..].to_vec();
        rest.sort_by(|&a, &b| k.kick[b].weight.same_cmp(&k.kick[a].weight));
        let spots = [(-0.5, -1.2), (-0.5, 1.2), (-0.5, -2.4), (-0.5, 2.4), (-3.0, -1.8), (-3.0, 1.8), (-6.0, 0.5)];
        for (n, &i) in rest.iter().enumerate() {
            let (dx, dy) = spots[n.min(spots.len() - 1)];
            men0.push((i, v2(los + dx, mid + dy)));
        }
        let mut men1: Vec<(usize, V2)> =
            rushers.iter().enumerate().map(|(j, &i)| (i, v2(los - b.depth[j], mid + b.lane[j]))).collect();
        for (n, &i) in k.ret_on.iter().enumerate().take(3) {
            let at = match n {
                0 => v2((los + 42.0).min(goal() - 2.0), mid),
                1 => v2(los + 9.0, mid - 14.0),
                _ => v2(los + 9.0, mid + 14.0),
            };
            men1.push((i, at));
        }
        let set = LiveSetup {
            teams: [k.kick, k.ret],
            men: [men0, men1],
            blocker: b.by,
            ball: v2(los - deep + PUNT_STEP + b.at, mid + b.across),
            punt: true,
            try_ends: false,
            energy: k.energy,
            hurt: k.hurt,
            mood: k.mood,
            los,
        };
        let live = blocked_live(&set, rules, cond, crew, record, rng);
        res.duration = op + live.duration;
        res.live = Some(live);
        return res;
    }
    // Punt Power: 0.14 yard a point about his level's typical punter, who
    // kicks as far as he did at 0.215 a point (minor bug 282: at 0.215 a ±15
    // swing moved the net punt 1.28 times real regulars' spread, at 0.14
    // 0.90; proposed, not confirmed).
    let per = 0.14;
    let typ = super::synthetic::typical(rules.level, crate::positions::Position::P, Attr::PuntPower);
    // Drop inconsistency (individual practice): a wider spread, so more
    // shanks.
    let drop = punter.craft_vs(crate::craft::Craft::DropInconsistent, rules.level, 0.0);
    // His usual punt in the air. A weak leg loses more (`PUNT_WEAK`): the
    // typical high school punter's goes 5 yards shorter.
    let usual = leg(punter, Attr::PuntPower, 17.0 + (0.215 - per) * typ, per, cond, along) + PUNT_MORE
        - PUNT_WEAK / (1.0 + ((punter.a(Attr::PuntPower) - 40.0) / 3.0).same_exp());
    // Below the NFL the whole unit may go at the snap, so many staffs roll
    // the punter out and he kicks on the move, low and rolling
    // (`ROLL_PUNT`): his own habit by his id, more with a weak leg.
    let rolls = rules.level != Level::NFL
        && rng.chance(clamp(
            2.0 * if rules.level == Level::HS { 0.5 * ROLL_PUNT } else { ROLL_PUNT }
                * crate::world::season::key_uniform(0x9C6B_11D7, punter.id as u64)
                + 0.01 * (typ - punter.a(Attr::PuntPower)),
            0.0,
            0.9,
        ));
    // A shank: off the side of his foot, short, low and wide of where he
    // aimed.
    let shank = rng.chance(SHANK * (1.5 - punter.composure(rules.level) / 20.0) * (1.0 + 0.3 * drop));
    let share = if shank { rng.range(0.55, 0.9) } else { 1.0 };
    // How far each punt lands from his usual: by his placement, and in
    // proportion to the yards he kicks it.
    let far = usual / 43.0;
    let max = (usual - if rolls { 4.0 } else { 0.0 }) * share
        + rng.normal(0.0, (PUNT_SWING - 0.03 * punter.a(Attr::PuntPlacement)) * far * (1.0 - 0.06 * drop));
    // Placement: from midfield he aims inside the 10 rather than the end zone.
    let dist_goal = from + 15.0;
    // Your plan's punt (update 2, G18): the coffin corner from their 45 in,
    // aimed at the corner by the sideline; farther out it is a punt like
    // any other.
    let pin = from < 62.0;
    let coffin = k.style == 2 && from <= 45.0;
    // The pooch and coffin corner (individual practice): pinning from
    // midfield, his placement reads the tool higher.
    let acc = punter.a(Attr::PuntPlacement)
        + if pin { punter.craft_vs(crate::craft::Craft::CoffinCorner, rules.level, 0.0) } else { 0.0 };
    let aim_land = if pin { PIN_AIM + rng.normal(0.0, 6.0 - 0.04 * acc) } else { from - max };
    let land_x = aim_land.max(from - max);
    let _ = dist_goal;
    let hang = clamp(
        PUNT_HANG + 0.016 * (punter.a(Attr::PuntPower) - 60.0) + 0.003 * (acc - 60.0) + rng.normal(0.0, 0.35)
            - if rolls { 0.8 } else { 0.0 }
            - if shank { 0.6 } else { 0.0 },
        2.2,
        5.4,
    );
    // Pinning, he aims at the numbers on one side, away from the middle of
    // the field where the return has room; placement sets how close he
    // comes (proposed, not confirmed).
    // A directional punt goes to the numbers away from the middle on every
    // punt, a little shorter and lower (proposed, not confirmed).
    let directional = k.style == 1 && !pin;
    let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
    let (out, wide) = if pin || directional {
        (if coffin { 19.0 } else { 14.0 }, clamp(5.0 - 0.05 * (acc - 60.0), 3.0, 7.0))
    } else if rolls {
        (12.0, 7.0)
    } else {
        // Any other punt goes a little to one side, nearer the sideline the
        // better he places it.
        ((7.0 + 0.25 * (acc - 62.0)).max(2.0), (PUNT_WIDE - 0.03 * (acc - 60.0)) * far)
    };
    let wide = if shank { wide + 12.0 } else { wide };
    let land_y = mid() + side * out + rng.normal(0.0, wide);
    let land_x = if directional { land_x + 2.5 } else { land_x };
    let hang = if directional { hang - 0.15 } else { hang };
    res.distance = from - land_x;
    res.hang = hang;
    // The clock starts on the snap, not when the ball leaves his foot.
    let up = op + hang;
    // The release (item 21): each jammer on his gunner off the line, on
    // every punt (`JAM_BEAT`, `JAM_GRAB`); a gunner held is late to the ball
    // (`JAM_SLOW`).
    let mut held = 0.0;
    for g in 1..=2 {
        let (Some(&gi), Some(&ji)) = (k.kick_on.get(g), k.ret_on.get(g)) else { continue };
        let (gp, jp) = (&k.kick[gi], &k.ret[ji]);
        let gun = 0.5 * gp.a(Attr::Speed) + 0.3 * gp.a(Attr::Release) + 0.2 * gp.a(Attr::Strength);
        let jam = 0.4 * jp.a(Attr::Press) + 0.3 * jp.a(Attr::Strength) + 0.3 * jp.a(Attr::Speed);
        if !rng.chance(JAM_BEAT * ((gun - jam) / 10.0).same_exp()) {
            continue;
        }
        let officials = (crew, rules.level);
        let grab = JAM_GRAB;
        let (release, press) = (gp.a(Attr::Release), jp.a(Attr::Press));
        if kick_grab(jp, press, gp, release, grab, 1, los + 6.0, officials, &mut res.kick_fouls, rng) {
            held += JAM_SLOW;
        }
    }
    // Out of bounds in the air (a coffin corner, a ball aimed too fine or a
    // shank).
    if !(0.0..=width()).contains(&land_y) {
        res.out_of_bounds = true;
        // Out where its flight crossed the sideline.
        let part = 0.5 * width() / (land_y - mid()).abs();
        let land_x = from - (from - land_x) * part;
        res.distance = from - land_x;
        res.spot = land_x.max(rules.touchback.min(1.0));
        if land_x <= 0.0 {
            res.touchback = true;
            res.spot = rules.touchback;
        }
        res.inside20 = res.spot <= 20.0 && !res.touchback;
        res.duration = up;
        return res;
    }
    // How far each man of the cover team still is from the ball when it
    // comes down: his own sprint against its flight.
    let gaps: Vec<f64> = k
        .kick_on
        .iter()
        .enumerate()
        .map(|(n, &i)| {
            let p = &*super::sim::hampered(&k.kick[i], k.hurt[0].get(i).copied().flatten());
            if n == 0 {
                // The punter stays back.
                return 30.0;
            }
            let (y0, back, t) = if n <= 2 {
                let jam = k.ret_on.get(n).map_or(50.0, |&j| {
                    let p = &k.ret[j];
                    0.4 * p.a(Attr::Press) + 0.3 * p.a(Attr::Strength) + 0.3 * p.a(Attr::Speed)
                });
                let gun = 0.5 * p.a(Attr::Speed) + 0.3 * p.a(Attr::Release) + 0.2 * p.a(Attr::Strength);
                let base = match rules.level {
                    Level::HS => GUN_LATE[0],
                    Level::NFL => GUN_LATE[2],
                    _ => GUN_LATE[1],
                };
                let late = (base + 0.012 * (jam - gun) + rng.normal(0.0, 0.35)).max(0.0);
                (mid() + if n == 1 { -20.0 } else { 20.0 }, 0.0, op + hang - late)
            } else if n >= 8 {
                // The shield, 6 yards back, blocks until the ball is away.
                (mid() + 2.0 * (n as f64 - 9.0), 6.0, hang - rng.range(0.1, 0.5))
            } else if matches!(rules.level, Level::NFL | Level::HS) {
                // The NFL's line may not go before the kick, and a high
                // school's blocks until it is away.
                (mid() + 1.5 * (n as f64 - 5.0), 0.0, hang - rng.range(0.0, 0.7))
            } else {
                // A college's goes once it has had a hand on its man.
                (mid() + 2.5 * (n as f64 - 5.0), 0.0, op + hang - FRONT_LATE - rng.range(0.0, 0.7))
            };
            let (ran, _) = cover_run(p, t.max(0.0), false);
            (from + back - land_x).same_hypot(y0 - land_y) - ran
        })
        .collect();
    let mut cover_gap = clamp(gaps[1..].iter().copied().fold(f64::INFINITY, f64::min) + held, -6.0, 15.0);
    // Near the numbers the sideline helps the coverage.
    if directional {
        cover_gap -= 0.8;
    }
    // No fair catch (the CFL, the XFL of 2001): the cover men must give the
    // returner his halo until he touches the ball; one who gets there
    // first draws "no yards", 15 yards on the kicking team (5 in the XFL).
    let no_fc = !rules.code.fair_catch;
    let mut no_yards = 0.0;
    if no_fc {
        if cover_gap < 0.5 * rules.code.halo && rng.chance(0.25) {
            no_yards = if rules.code.book == super::books::Book::Cfl { 15.0 } else { 5.0 };
        }
        // He has his halo when it comes down, and the cover men, held off
        // until he touches it, are still closing when he starts to run
        // (real CFL punt returns about 10 yards against the NFL's 9.5 on
        // returned ones; Claude's reading).
        cover_gap = cover_gap.max(rules.code.halo) + 0.5 * rules.code.halo;
    }
    let shift = if no_fc { 1.5 * rules.code.halo } else { 0.0 };
    let gaps: Vec<f64> =
        gaps.iter().enumerate().map(|(n, g)| g + shift + if n == 1 || n == 2 { 0.5 * held } else { 0.0 }).collect();
    let returner = &k.ret[k.ret_on[0]];
    let judgment = returner.a(Attr::Decisions);
    // Returner risk (tendencies): a risk-taker fields punts he could let
    // bounce and returns ones he could fair-catch; an order to fair-catch
    // inside the 10 and let the rest bounce decides it when he follows it.
    let level = rules.level;
    let r_i = k.ret_on[0];
    let risk = returner.tend_now(Tend::ReturnRisk, k.mood.gamble[1], k.mood.stakes[1], k.energy[1][r_i], level);
    let safe = returner.orders.has(|o| matches!(o, Instruction::FairCatchInsideTen))
        && returner.follows(k.mood.strict[1], level, rng);
    // Following the order, the rest of his calls read its returner risk
    // (update 3, F17).
    let risk = if safe { returner.orders.sets(Tend::ReturnRisk).unwrap_or(risk) } else { risk };
    let lean = (risk - MID_T) / 9.5;
    // He stands where this punter's usual punt comes down, on the side he
    // punts to, no deeper than his 10. He fields what he can get under and
    // stop at (`SETTLE`); what lands short, wide or too low for that he lets
    // bounce, as he does most balls inside his 10. He used to field every
    // punt outside it, so 51% of FBS punts came back (real about 32%).
    let spot = v2((from - usual).max(10.0), mid() + 0.6 * (side * out));
    let react = clamp(0.7 - 0.005 * (returner.a(Attr::BallTracking) - 50.0), 0.35, 1.0);
    let run = sprint_time(returner, spot.dist(v2(land_x, land_y)));
    let pace = returner.top_speed() * (1.0 - (-run / returner.sprint_tau().max(0.05)).same_exp());
    let slack = hang - react - run - pace / 14.0;
    let set = 1.0 / (1.0 + (-(slack - SETTLE + 0.4 * lean) / 0.25).same_exp());
    let deep_ball = land_x < 10.0;
    let field = if deep_ball {
        // The nearer his 10, the more he takes it.
        let near = 0.1 * (land_x - 5.0).max(0.0);
        !safe
            && land_x > 0.0
            && rng.chance(clamp((0.1 + near + 0.004 * (60.0 - judgment)) * (1.0 + 1.3 * lean).max(0.1), 0.02, 0.9))
    } else {
        rng.chance(set)
    };
    if deep_ball {
        res.notes.tend.fielded_inside_10 = Some(field);
    }
    if !field {
        // Its bounce: a ball dropped to pin dies, a low one runs on.
        let (on, spread) = if pin { (2.0, 7.0) } else { (3.0 + 4.0 * (4.0 - hang), 6.5) };
        // In the end zone it is dead where it lands.
        let roll = if land_x <= 0.0 { 0.0 } else { rng.normal(on, spread) };
        let mut end = land_x - roll;
        // Off its bounce it can go out over the sideline.
        let y1 = land_y + side * 0.3 * roll.abs() + rng.normal(0.0, 6.0);
        if end > 0.0 && land_x > 0.0 && !(0.0..=width()).contains(&y1) {
            let edge = if y1 < 0.0 { land_y } else { width() - land_y };
            end = land_x - roll * edge / (y1 - land_y).abs().max(0.1);
            res.out_of_bounds = true;
        }
        // Off the bounce: a ball that hits the ground with nobody near it he
        // may still go and get, once it has slowed, if the first cover man
        // is `BOUNCE_ROOM` yards from it by then.
        let there =
            (hang + BOUNCE + roll.abs() / 15.0).max(react + sprint_time(returner, spot.dist(v2(end, y1))) + 0.2);
        let gaps: Vec<f64> = k
            .kick_on
            .iter()
            .zip(&gaps)
            .enumerate()
            .map(
                |(n, (&i, g))| {
                    if n == 0 { *g } else { g + land_x - end - 0.8 * (there - hang) * k.kick[i].top_speed() }
                },
            )
            .collect();
        let room = gaps[1..].iter().copied().fold(f64::INFINITY, f64::min);
        if !safe
            && end > 10.0
            && !res.out_of_bounds
            && !rules.code.punt_live
            && rng.chance(1.0 / (1.0 + (-(room - BOUNCE_ROOM + 3.0 * lean)).same_exp()))
        {
            // Nobody may fair catch a ball that has hit the ground.
            let muffed = muff(returner, punter, cond, rng).then_some(false);
            res.muffed = muffed.is_some();
            let catch = v2(end, y1.clamp(2.0, width() - 2.0));
            // The punt goes in the book to where he got it, its bounce with it.
            res.distance = from - end;
            res.duration = op + there;
            run_return(
                k,
                catch,
                there,
                0.0,
                from,
                rules,
                cond,
                crew,
                injury_scale,
                record,
                rng,
                &mut res,
                false,
                Some(PuntCover { gaps: &gaps, rushed: &rushed }),
                muffed,
            );
            res.inside20 = res.spot <= 20.0;
            return res;
        }
        // A live punt (the XFL of 2001): past 25 yards it is anybody's
        // ball once it hits the ground.
        if rules.code.punt_live && end > 0.0 && !res.out_of_bounds && rng.chance(0.08) {
            res.recovered_by_kicking = true;
            res.spot = goal() - end;
            res.distance = from - end;
            res.duration = up + 2.0;
            return res;
        }
        if end <= 0.0 {
            res.touchback = true;
            res.spot = rules.touchback;
        } else {
            // Downed by the coverage team, or out of bounds.
            res.spot = end;
            res.inside20 = end <= 20.0;
        }
        res.distance = from - end.max(0.0);
        res.duration = up + if res.touchback || res.out_of_bounds { PUNT_DEAD } else { PUNT_DOWNED };
        return res;
    }
    // Fair catch when coverage is on him: a risk-taker brings more of them
    // back and muffs more doing it.
    let fc = if safe { 0.99 } else { clamp(0.95 - 0.004 * (judgment - 50.0) - 0.3 * lean, 0.45, 0.99) };
    let reach = if safe { 7.0 } else { FC_GAP - 1.5 * lean };
    let fc = fc / (1.0 + ((cover_gap - reach) / FC_READ).same_exp());
    let catch = v2(land_x, land_y.clamp(2.0, width() - 2.0));
    if !no_fc && rng.chance(fc) {
        res.returner = Some(returner.id);
        // A muff is no fair catch: the ball is loose with the gunners on
        // him, and his side may only fall on it.
        if muff(returner, punter, cond, rng) {
            res.muffed = true;
            res.duration = up;
            run_return(
                k,
                catch,
                hang,
                0.0,
                from,
                rules,
                cond,
                crew,
                injury_scale,
                record,
                rng,
                &mut res,
                false,
                Some(PuntCover { gaps: &gaps, rushed: &rushed }),
                Some(true),
            );
            res.inside20 = res.spot <= 20.0;
            return res;
        }
        res.fair_catch = true;
        res.spot = land_x.max(1.0);
        res.inside20 = res.spot <= 20.0;
        res.duration = up;
        return res;
    }
    // Returning one with coverage close is how muffs happen.
    let crowded = if cover_gap < 5.0 { 2 } else { 1 };
    if (0..crowded).any(|_| muff(returner, punter, cond, rng)) {
        res.muffed = true;
    }
    let muffed = res.muffed.then_some(false);
    res.duration = up;
    run_return(
        k,
        catch,
        hang,
        0.0,
        from,
        rules,
        cond,
        crew,
        injury_scale,
        record,
        rng,
        &mut res,
        false,
        Some(PuntCover { gaps: &gaps, rushed: &rushed }),
        muffed,
    );
    if no_yards > 0.0 && !res.return_td && !res.recovered_by_kicking {
        res.spot = (res.spot + no_yards).min(goal() - 1.0);
    }
    res.inside20 = res.spot <= 20.0;
    res
}

/// A muffed punt (engine gaps item 20, the muff): tracking the ball off the foot,
/// then the hands, more in the wind. Real NFL returners muffed 3.16% of
/// the punts they fielded (fair caught, returned or muffed; nflverse
/// 2021-25 regular seasons, 233 of 7,382), 2.2% indoors and about 4% in a
/// wind of 8 mph or more: `MUFF_WIND` is the best fit of the rate on the
/// game's wind (2.15% calm, plus 8.5% of that a mile an hour). Rain or
/// snow in the forecast moved it nowhere (3.1% against 3.6% dry, 13
/// muffs in 426), so a wet ball reads no more. A left-footed punter's ball
/// spins the other way, which returners see less (about 20% more muffs;
/// proposed, not confirmed). `MUFF` is sized so the level's returners
/// muff at the real rate in the real wind.
pub const MUFF: f64 = 0.0265;
pub const MUFF_WIND: f64 = 0.085;
fn muff(p: &GamePlayer, punter: &GamePlayer, cond: &Conditions, rng: &mut Rng) -> bool {
    let hands = 0.6 * p.a(Attr::BallTracking) + 0.4 * p.a(Attr::Catching);
    let spin = if punter.left_footed { 1.2 } else { 1.0 };
    rng.chance(MUFF * spin * (1.5 - hands / 100.0) * (1.0 + MUFF_WIND * cond.wind))
}

/// The ball off his hands on a muff: the punt carries on along its flight
/// toward his goal at up to `MUFF_CARRY` yards a second, and comes off his
/// hands, arms or chest at `MUFF_POP` yards a second in any direction;
/// he is after it `MUFF_FIND` seconds on. Sized to who came up with real
/// muffs and where (nflverse 2021-25: the kicking team 36%; the middle half
/// of its recoveries from 3 yards nearer his goal than the muff to 2
/// farther, the receiving team's from 2 nearer to 1 farther). Proposed, not
/// confirmed.
pub const MUFF_CARRY: f64 = 1.5;
pub const MUFF_POP: (f64, f64) = (2.0, 10.0);
pub const MUFF_FIND: f64 = 0.7;

/// The coverage and the rush behind a punt's return.
#[derive(Clone, Copy)]
struct PuntCover<'a> {
    /// How far each cover man still is from the ball when it comes down.
    gaps: &'a [f64],
    /// Which men of the return team rushed the punter rather than hold their
    /// man up.
    rushed: &'a [bool],
}

impl PuntCover<'_> {
    fn rushed(&self, n: usize) -> bool {
        self.rushed.get(n).copied().unwrap_or(false)
    }
}

/// Seconds a man who rushed the punter takes to stop and turn before he runs
/// back down the field. Proposed, not confirmed.
const RUSH_TURN: f64 = 0.8;

/// A tracked return (topic 7): the returner catches at `catch`, his
/// blockers set up, the coverage arrives from where it was when the ball
/// came down, and the return plays out like any run.
/// A return blocker on his assigned man: get between him and the ball and
/// put hands on him. False once the man is down, blocked by someone else or
/// past the returner, and the blocker goes back to walling off.
fn block_man(sim: &mut Sim, i: usize, d: usize, cp: V2) -> bool {
    let (me, dp) = (sim.agents[i].pos, sim.agents[d].pos);
    if !sim.blockable(d) || sim.agents[d].engaged.is_some() || dp.x < cp.x - 1.0 {
        return false;
    }
    if sim.closest(i, d) < 1.3 && sim.lands_block(i, d, cp) {
        sim.engage(i, d, false);
        return true;
    }
    // Stay square in front of him, a few yards toward the ball, and let him
    // come (a blocker who runs at a cover man in space whiffs); close the
    // last yards matching his speed.
    let vm = sim.agents[i].vmax;
    // A man still getting started a few yards away (the 2025 NFL setup
    // zone, five yards from the coverage): go get him before he builds
    // speed and an angle, as on the line of scrimmage.
    let want = if sim.agents[d].vel.len() < 4.0 && me.dist(dp) < 7.0 {
        (dp - me).norm().scale(vm)
    } else if me.dist(dp) > 3.0 {
        // The first spot on his path to the ball that the blocker reaches
        // before him.
        let (path, len) = ((cp - dp).norm(), dp.dist(cp));
        let vd = sim.agents[d].vel.len().max(sim.agents[d].vmax * 0.8);
        // He wants to be there and set (feet under him) half a second
        // before the man arrives, so he slows into the spot.
        let mut k = 1.5;
        while k < len && me.dist(dp + path.scale(k)) / vm + 0.5 > k / vd {
            k += 1.0;
        }
        let set = dp + path.scale(k.min(len));
        let gap = set.dist(me);
        if gap > 0.3 { (set - me).norm().scale(vm.min(2.0 * gap)) } else { V2::default() }
    } else {
        // Set: only slide across to stay on his line to the ball.
        let path = (cp - dp).norm();
        let rel = me - dp;
        let off = rel - path.scale(rel.dot(path));
        off.scale(-3.0)
    };
    sim.steer(i, want);
    true
}

/// The sim for a play on a kick (a return, or a blocked kick's live ball):
/// the two teams (side 0 first), no silent count, the same lunge in the
/// open field as on a scrimmage play, and the book's fumble rules.
#[allow(clippy::too_many_arguments)]
fn kick_sim<'a>(
    teams: [&'a [GamePlayer]; 2],
    rng: &'a mut Rng,
    rules: &Rules,
    cond: &Conditions,
    crew: &Crew,
    injury_scale: f64,
    record: bool,
    mood: super::sim::Mood,
    los: f64,
) -> Sim<'a> {
    Sim {
        teams,
        passer_league: None,
        agents: Vec::new(),
        // Room for a return's blocks in one allocation: capacity changes no
        // value or index (world speed lane).
        eng: Vec::with_capacity(16),
        ball: Ball::Held(0),
        t: 0.0,
        los,
        rng,
        notes: Notes::default(),
        record: if record { Some(Vec::new()) } else { None },
        // No silent count on kicks.
        cond: Conditions { crowd: 0.0, ..*cond },
        crew: *crew,
        goal: 1.0,
        carrier_side: 0,
        dead: false,
        out_of_bounds: false,
        pocket: None,
        progress: los,
        contact_force: 0.0,
        injury_scale,
        down_on_fall: rules.down_on_fall,
        fight: Vec::new(),
        fight_since: 0.0,
        screen: None,
        convoy: None,
        screen_from: 0.0,
        hold_edge: None,
        hold_slip: [0.0; super::sim::MAX_AGENTS],
        // The same lunge in the open field as on a scrimmage play.
        open_reach: SCRIMMAGE_REACH,
        press: 0.0,
        clock_run: ClockRun::Normal,
        designed_run: false,
        lane: None,
        lane_at: f64::INFINITY,
        bites: Vec::new(),
        doubled: None,
        sooner: [0.0; super::sim::MAX_AGENTS],
        caller: None,
        said: 0.0,
        triggers: Vec::new(),
        two_gap: false,
        pass_down: 0.0,
        pass_sure: 0.0,
        help_on: None,
        chip: None,
        gap_run: None,
        fake: None,
        toss: None,
        read_key: None,
        opt: None,
        cuts: None,
        read_sit: false,
        rpo_key: None,
        tagged: None,
        rpo_fit: false,
        read_at: 0.0,
        drill_seen: 0,
        stunt: None,
        level: rules.level,
        mood,
        targeting: rules.targeting,
        concussion: rules.concussion,
        fouls: rules.foul_book(),
        loose: None,
        fumble_rule: FumbleSnap::plain(rules),
        grab: 1.0,
        ibb: 1.0,
        resume: None,
        caught: -9.0,
        tend_memo: super::sim::tend_memo(),
        reach_memo: super::sim::reach_memo(),
        ways: Default::default(),
        ways_of: None,
    }
}

/// One tick of a loose ball and of whoever comes up with it (engine gaps
/// items 4 and 12): the ball on the ground with everyone after it; then the
/// man with it runs, his side blocking for him and the other chasing. False
/// once nobody has it.
fn live_tick(sim: &mut Sim) -> bool {
    if matches!(sim.ball, Ball::Loose(_)) {
        sim.loose_tick();
        sim.record_frame();
        return true;
    }
    let Some(c) = sim.carrier() else { return false };
    sim.update_blocks(None, Some(c));
    for i in 0..sim.agents.len() {
        if i == c || !sim.agents[i].up(sim.t) || sim.agents[i].engaged.is_some() {
            continue;
        }
        match sim.agents[i].job {
            Job::Escort => escort(sim, i),
            Job::Pursue => sim.pursue(i, c),
            _ => {}
        }
    }
    sim.run_carrier(c, None);
    sim.advance();
    sim.tackles(c);
    if !sim.dead {
        sim.check_carrier(c);
    }
    sim.record_frame();
    true
}

/// Where the return team's man `n` (of `men`, the returner first) stands in
/// the NFL's setup zone: `line` of them with a foot on the 35, the men at
/// the sides of the field, the ones inside behind it, `at` (0 to 5) yards
/// past the 30 on the way to it.
pub(crate) fn setup_spot(line: usize, n: usize, men: usize, at: f64) -> f64 {
    let blockers = men.saturating_sub(1);
    let off = blockers.saturating_sub(line);
    let first = 1 + (blockers - off) / 2;
    if (first..first + off).contains(&n) { 30.0 + 0.8 * at } else { 35.0 }
}

#[allow(clippy::too_many_arguments)]
fn run_return(
    k: &KickTeams,
    catch: V2,
    hang: f64,
    start_cover: f64,
    from: f64,
    rules: &Rules,
    cond: &Conditions,
    crew: &Crew,
    injury_scale: f64,
    record: bool,
    rng: &mut Rng,
    res: &mut KickResult,
    kickoff: bool,
    gap: Option<PuntCover>,
    muff: Option<bool>,
) {
    let mut agents = Vec::with_capacity(22);
    let ret_id = k.ret[k.ret_on[0]].id;
    res.returner = Some(ret_id);
    res.returned = true;
    // Coverage has run (hang - start) seconds by the catch, in lanes.
    let run = (hang - start_cover).max(0.0);
    let cover_start = if kickoff && rules.nfl_kickoff { rules.code.cover_line } else { from - 1.0 };
    let running = !kickoff || running_start(rules);
    for (n, &i) in k.kick_on.iter().enumerate() {
        let p = &*super::sim::hampered(&k.kick[i], k.hurt[0].get(i).copied().flatten());
        // A punt's line fans out from its place on the line, the shield comes
        // down behind it on both sides and its last man stays in the middle.
        // Counted across the unit's list, as a kickoff's are, the shield all
        // ran down the right and the left side was one man deep, so a
        // returner who beat him was gone.
        let lane = if gap.is_some() {
            match n {
                3..=7 => mid() + 9.0 * (n as f64 - 5.0),
                8 => mid() - 12.0,
                9 => mid() + 12.0,
                _ => mid(),
            }
        } else {
            4.0 + (n as f64) * (width() - 8.0) / (rules.code.players as f64 - 1.0)
        };
        let (ran, speed) = cover_run(p, run, running);
        // A punt: how far each man still is from the ball when it comes down;
        // one who beat it there waits a step or two off.
        let off = gap.map(|g| g.gaps[n].max(rng.range(1.0, 4.0)));
        // He has come down his lane and closes on the ball over the last
        // `CLOSE_IN` yards, a gunner from the side.
        let aside = off.map_or(0.0, |o| {
            if n == 1 || n == 2 {
                let y = 0.7 * o;
                if n == 1 { -y } else { y }
            } else {
                ((lane - catch.y) * (o / CLOSE_IN).min(1.0)).clamp(-0.9 * o, 0.9 * o)
            }
        });
        let x = if n == 0 {
            // The kicker trails as the safety: under the 2025 NFL rule he
            // stays at the kick spot until the ball lands.
            if kickoff && rules.nfl_kickoff { from } else { catch.x + 30.0 + rng.range(0.0, 8.0) }
        } else if let Some(o) = off {
            catch.x + (o * o - aside * aside).max(0.0).sqrt()
        } else {
            (cover_start - ran).max(catch.x + 5.0 + rng.range(0.0, 6.0))
        };
        let y = if n == 0 {
            // The kicker kicks from between the hashes and trails in the
            // middle as the last man (it used to start him at the sideline).
            mid() + rng.range(-3.0, 3.0)
        } else if gap.is_some() {
            // Inside the lines: a catch near the sideline would put a man
            // out of bounds, his jammer driving him farther.
            (catch.y + aside + rng.range(-0.5, 0.5)).clamp(1.0, width() - 1.0)
        } else {
            lane + (catch.y - lane) * (1.0 - (x - catch.x).abs() / 40.0).clamp(0.0, 0.6)
        };
        let mut a = Agent::new(1, i, p, if n == 0 { "K" } else { "ST" }, v2(x, y), k.energy[0][i], 0.0);
        a.job = Job::Pursue;
        // Under the NFL's 2025 rules nobody moves until the ball lands.
        a.vel = if kickoff && rules.nfl_kickoff { V2::default() } else { v2(-speed.min(8.0), 0.0) };
        a.read_at = 0.0;
        agents.push(a);
    }
    let setup = rules.setup_line().filter(|_| kickoff);
    // The first cover man's spot as the ball comes down.
    let front = agents.iter().filter(|a| a.label == "ST").map(|a| a.pos.x).fold(f64::INFINITY, f64::min);
    for (n, &i) in k.ret_on.iter().enumerate() {
        let p = &*super::sim::hampered(&k.ret[i], k.hurt[1].get(i).copied().flatten());
        let pos = if n == 0 {
            catch
        } else if gap.is_some() && n <= 2 && agents.len() > n {
            // A punt: each jammer has run down the field on his gunner and
            // is on him when the ball comes down, a step in front of him or
            // a step beaten (real vise play). They used to start with the
            // wall, so the gunners came free and NFL punt returns went 5.5
            // yards against the real 9.5 (minor bug 139).
            let g = agents[n].pos;
            v2(g.x + rng.range(-1.5, 1.0), (g.y + rng.range(-0.7, 0.7)).clamp(0.5, width() - 0.5))
        } else if gap.is_some_and(|g| g.rushed(n)) {
            // He rushed the punter, so he turns and trails the coverage back
            // down the field: the man he would have held up comes free.
            let (ran, _) = cover_run(p, (hang - RUSH_TURN).max(0.0), false);
            v2(from + 6.0 - ran, mid() + 1.5 * (n as f64 - 6.0))
        } else if gap.is_some() && n < k.kick_on.len() {
            // A punt: every other man of the return team held up the cover
            // man across from him at the line and ran down the field with
            // him, so he is at his hip when the ball comes down: from half a
            // yard in front of him to two behind, farther behind the more
            // the cover man outruns him (`HOLD_UP_SPOT`, `HOLD_UP_SPEED`).
            // They used to stand in a band 8 to 16 yards in front of the
            // catch with nobody to block, so the coverage ran past them
            // free and NFL punt returns bunched at 5 to 9 yards (field
            // position lane, 2026-12-10).
            let g = agents[n].pos;
            let lag = rng.range(-HOLD_UP_SPOT.0, HOLD_UP_SPOT.1)
                + HOLD_UP_SPEED * (k.kick[k.kick_on[n]].a(Attr::Speed) - p.a(Attr::Speed));
            let inside = 0.5 * (catch.y - g.y).same_signum();
            v2(g.x + lag, (g.y + inside + rng.range(-0.7, 0.7)).clamp(0.5, width() - 0.5))
        } else {
            // The wall forms between him and the coverage.
            let lane = 6.0 + ((n - 1) as f64) * (width() - 12.0) / (rules.code.players as f64 - 2.0);
            // The NFL since 2024: nine of the return team line up in the
            // setup zone (their 30 to 35), at least so many of them with a
            // foot on the 35 (`Rules::setup_line`: seven in 2024, six in
            // 2025, five from 2026), and may not move until the ball
            // lands. The men off the line are the ones inside, a second
            // row that picks up who comes through (proposed, not
            // confirmed). The XFL's and the UFL's stand anywhere in it.
            // Elsewhere the front line starts ten yards off the ball and drops
            // to set the wall about 25 yards in front of the catch, the middle
            // men 15, the up-back 8 (real return schemes; proposed, not
            // confirmed: they all used to sit 8 to 16 yards in front).
            let x = if kickoff && rules.nfl_kickoff {
                let at = rng.range(0.0, 5.0);
                match setup {
                    Some(line) => setup_spot(line, n, k.ret_on.len(), at),
                    None => 30.0 + at,
                }
            } else if kickoff {
                let depth = match n {
                    1 => 8.0 + rng.range(0.0, 4.0),
                    2..=5 => 15.0 + rng.range(0.0, 5.0),
                    _ => 23.0 + rng.range(0.0, 6.0),
                };
                // On a short kick the coverage is down the field before
                // the wall can drop to its depth, so each man sets where
                // he meets it, `WALL_FRONT` yards in front of the first
                // cover man (he used to set at his depth behind men
                // already past him, out of the play).
                (catch.x + depth).min(front - WALL_FRONT).max(catch.x + 2.0)
            } else {
                catch.x + 8.0 + rng.range(0.0, 8.0)
            };
            v2(x, lane)
        };
        let mut a = Agent::new(0, i, p, if n == 0 { "KR" } else { "ST" }, pos, k.energy[1][i], 0.0);
        a.job = if n == 0 { Job::Carrier } else { Job::Escort };
        // A hold-up man on a punt is running with his man.
        if gap.is_some_and(|g| !g.rushed(n)) && n >= 3 && n < k.kick_on.len() {
            a.vel = agents[n].vel;
        }
        // A kickoff returner lines up at his goal line and comes up to a
        // kick that comes down short of it, so he fields it on the move:
        // the pace he builds over the yards he comes up, at most
        // `KR_CATCH_PACE` of his top speed (he used to field every kick
        // standing still). Not a squib, which an up-back fields on the
        // bounce, nor under the NFL's kickoff since 2024, whose returns are
        // at real from a stand (`KO_GATHER`).
        if n == 0 && kickoff && gap.is_none() && k.style != 2 && !rules.nfl_kickoff && catch.x > 0.5 {
            let t = sprint_time(p, catch.x);
            let v = p.top_speed() * (1.0 - (-t / p.sprint_tau().max(0.05)).same_exp());
            a.vel = v2(v.min(KR_CATCH_PACE * p.top_speed()), 0.0);
        }
        agents.push(a);
    }
    let ret_idx = agents.len() - k.ret_on.len();
    // The sim's side 0 is the return team.
    // The officials on a return (bug 403): the blocks and tackles draw their
    // fouls as on a scrimmage down, a beaten blocker in space grabs more often
    // (most of all a jammer on a gunner), and fewer personal fouls stand
    // (sized to real returned kicks by kind, `RET_*`).
    let crew = Crew { personal: crew.personal * RET_PERSONAL, ..*crew };
    let mut sim = kick_sim([k.ret, k.kick], rng, rules, cond, &crew, injury_scale, record, k.mood.swap(), catch.x);
    sim.grab = if kickoff { RET_GRAB_KICKOFF } else { RET_GRAB_PUNT };
    sim.ibb = RET_IBB;
    // Reorder so the return team (side 0) comes first: the same order as
    // moving them into a new list, done in place (world speed lane).
    agents.rotate_left(ret_idx);
    sim.agents = agents;
    sim.ball = Ball::Held(0);
    // A muff (Some(whether he signaled for a fair catch)): the ball is loose
    // at his hands as the coverage arrives, under the kick's rules.
    if let Some(signaled) = muff {
        sim.fumble_rule.signaled = signaled;
        let ang = sim.rng.range(-std::f64::consts::PI, std::f64::consts::PI);
        let pop = sim.rng.range(MUFF_POP.0, MUFF_POP.1);
        let carry = sim.rng.range(0.0, MUFF_CARRY);
        let vel = v2(-carry, 0.0) + v2(ang.same_cos(), ang.same_sin()).scale(pop);
        sim.muff(0, vel, MUFF_FIND);
    }
    // Each cover man's lane: he stays in it until he is near the returner,
    // so the coverage doesn't bunch up and open a seam.
    let lanes: Vec<f64> =
        sim.agents.iter().map(|a| if a.side == 1 && a.label == "ST" { a.pos.y } else { f64::NAN }).collect();
    // The widest cover man on each side keeps contain: outside the returner.
    let mut contain = vec![0.0; lanes.len()];
    let widest = |f: &dyn Fn(f64, f64) -> bool| {
        let mut best: Option<usize> = None;
        for (i, &l) in lanes.iter().enumerate() {
            if !l.is_nan() && best.is_none_or(|b| f(l, lanes[b])) {
                best = Some(i);
            }
        }
        best
    };
    if let Some(i) = widest(&|a, b| a < b) {
        contain[i] = -1.0;
    }
    if let Some(i) = widest(&|a, b| a > b) {
        contain[i] = 1.0;
    }
    // Kickoff return blocking is man to man: each blocker takes the cover
    // man in his lane, counted from the outside in, as real return units
    // are taught; the kicker is left for the returner. Punt returns keep
    // the old rule (hold the gunners, then wall off).
    // Two cover men, one on each side inside the contain men, are the
    // safeties: they trail the first wave by about eight yards, so a returner
    // who breaks the wall still has men to beat (real kickoff coverage; the
    // first wave is eight). The two spare blockers double the first wave.
    // The return's designed lane, up the middle or `WALL_LANE` yards to
    // either side, that the wall opens and the returner runs to (kickoffs
    // where the coverage runs with the ball in the air; the NFL's setup zone
    // since 2024 has its own).
    let walled = kickoff && !rules.nfl_kickoff;
    let lane_y = if walled { catch.y + WALL_LANE * *sim.rng.pick(&[-1.0, 0.0, 1.0]) } else { 0.0 };
    let mut man: Vec<Option<usize>> = vec![None; sim.agents.len()];
    let mut safety = vec![false; sim.agents.len()];
    if kickoff {
        let mut blockers: Vec<usize> = (1..sim.agents.len()).filter(|&i| sim.agents[i].side == 0).collect();
        let mut cover: Vec<usize> =
            (0..sim.agents.len()).filter(|&i| sim.agents[i].side == 1 && sim.agents[i].label == "ST").collect();
        blockers.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
        cover.sort_by(|&a, &b| sim.agents[a].pos.y.same_cmp(&sim.agents[b].pos.y));
        if cover.len() >= 8 {
            let n = cover.len();
            for k in [2, n - 3] {
                safety[cover[k]] = true;
            }
            cover.retain(|&c| !safety[c]);
        }
        let (nb, nc) = (blockers.len(), cover.len());
        if walled {
            // The spare blockers double the men nearest the lane.
            let mut order = cover.clone();
            order.sort_by(|&a, &b| (lanes[a] - lane_y).abs().same_cmp(&(lanes[b] - lane_y).abs()));
            let mut slots: Vec<usize> = cover.clone();
            slots.extend(order.iter().take(nb.saturating_sub(nc)));
            slots.sort_by(|&a, &b| lanes[a].same_cmp(&lanes[b]));
            for (&b, &c) in blockers.iter().zip(&slots) {
                man[b] = Some(c);
                // He drops with his man and fits from in front, on the
                // side of the lane.
                let (cp, me) = (sim.agents[c].pos, sim.agents[b].pos);
                let to = (lane_y - cp.y).same_signum() * 1.0;
                let y = cp.y + to;
                if (me.y - y).abs() < 12.0 {
                    sim.agents[b].pos = v2((cp.x - WALL_FRONT_MAN).max(sim.agents[0].pos.x + 3.0), y);
                }
            }
        } else {
            for (j, &b) in blockers.iter().enumerate() {
                man[b] = cover.get(j * nc / nb.max(1)).copied();
            }
        }
    } else if gap.is_some() {
        // On a punt the two jammers stay on the gunners and every hold-up
        // man on the cover man he ran down the field with (the return team
        // comes first, then the kicker, his two gunners and the rest in
        // the same order).
        let r = k.ret_on.len();
        for j in 1..r {
            if !gap.is_some_and(|g| g.rushed(j)) && r + j < sim.agents.len() {
                man[j] = Some(r + j);
            }
        }
        // The punt team's last shield man is its safety and the punter the
        // last man, as on a kickoff: they used to run at the ball with
        // everyone else, so a returner who broke the first wave was gone.
        if sim.agents.len() > r + 8 {
            safety[sim.agents.len() - 1] = true;
        }
    }
    // How far in front of the returner each deep man holds.
    let deep = |i: usize| {
        if safety[i] {
            SAFETY_BACK
        } else if kickoff {
            KICKER_BACK
        } else {
            PUNTER_BACK
        }
    };
    let ktrace = super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed);
    let mut buf = String::new();
    // The first wave's spots: one list for the whole return, refilled each
    // tick (the same values in the same order; world speed lane).
    let mut wave: Vec<f64> = Vec::with_capacity(sim.agents.len());
    // Nobody runs with a ball he hasn't put away yet (`KO_GATHER`).
    let gather = if kickoff { KO_GATHER } else { PUNT_GATHER };
    while sim.t < super::sim::LONGEST_PLAY && !sim.dead {
        sim.t += DT;
        sim.link_speeds();
        if ktrace && ((sim.t / DT).round() as i64) % 5 == 0 {
            buf.push_str(&sim.snapshot());
            buf.push('\n');
        }
        // A fumbled return (engine gaps item 4): the ball loose on the
        // ground, everyone after it; then whoever came up with it runs, his
        // side blocking for him and the other chasing.
        if matches!(sim.ball, Ball::Loose(_)) || sim.loose.is_some() {
            if !live_tick(&mut sim) {
                break;
            }
            continue;
        }
        sim.update_blocks(None, Some(0));
        // Where the first wave is: the safeties trail it by about eight yards
        // and the kicker sits behind them as the last man, so a returner
        // who breaks the wall still meets two levels (real kickoff coverage).
        wave.clear();
        wave.extend(
            (1..sim.agents.len())
                .filter(|&i| sim.agents[i].side == 1 && !safety[i] && sim.agents[i].label == "ST")
                .map(|i| sim.agents[i].pos.x),
        );
        let wave_x = if wave.is_empty() { sim.agents[0].pos.x } else { wave.iter().sum::<f64>() / wave.len() as f64 };
        // The kicker stays the last man while a cover man is still free in
        // front of the returner (realism audit item 3, who makes the
        // tackle): he used to come up as soon as the returner was inside his
        // depth and made 0.44 tackles a team game on world seed 321's NFL
        // clubs, a tenth of all kickoff tackles (real NFL 2023-24: 0.03).
        // Holding, he makes 0.07; returns of 40 yards or more go from 0.037
        // a team game to 0.057 (real 0.050).
        let rx = sim.agents[0].pos.x;
        let front = (1..sim.agents.len()).any(|j| {
            let a = &sim.agents[j];
            a.side == 1 && a.label == "ST" && a.up(sim.t) && a.engaged.is_none() && a.pos.x > rx + 1.0
        });
        for i in 1..sim.agents.len() {
            if !sim.agents[i].up(sim.t) || sim.agents[i].engaged.is_some() {
                continue;
            }
            match sim.agents[i].job {
                Job::Escort => {
                    let q = if walled && sim.agents[0].pos.x < catch.x + WALL_OUT {
                        let cp = sim.agents[0].pos;
                        v2(cp.x, cp.y + 0.5 * (lane_y - cp.y))
                    } else {
                        sim.agents[0].pos
                    };
                    if !man[i].is_some_and(|d| block_man(&mut sim, i, d, q)) {
                        escort(&mut sim, i)
                    }
                }
                Job::Pursue => {
                    let (me, rp) = (sim.agents[i].pos, sim.agents[0].pos);
                    let ahead = me.x > rp.x + 1.0;
                    if contain[i] != 0.0 && ahead && me.dist(rp) > 4.0 {
                        let aim = v2(rp.x + 3.0, rp.y + contain[i] * 2.5);
                        let vm = sim.agents[i].vmax;
                        sim.steer(i, (aim - me).norm().scale(vm));
                    } else if (kickoff || gap.is_some())
                        && (safety[i] || sim.agents[i].label == "K")
                        && (me.x - rp.x > deep(i)
                            || (front && kickoff && sim.agents[i].label == "K" && me.x - rp.x > 5.0))
                    {
                        // A safety or the kicker holds his level behind the
                        // wave, shaded to the ball, until the returner is on
                        // him; then he attacks with a deep angle.
                        let level = (rp.x + deep(i)).max(wave_x + deep(i) - 3.0);
                        let shade = if safety[i] { (lanes[i] - mid()) * 0.3 } else { 0.0 };
                        let aim = v2(level, rp.y + shade);
                        let vm = sim.agents[i].vmax;
                        let gap = (me.x - level).abs();
                        sim.steer(i, (aim - me).norm().scale(vm.min(2.5 * gap + 2.0)));
                    } else if kickoff && !lanes[i].is_nan() && me.x - rp.x > 20.0 {
                        // Lane discipline: down the field in his lane, spread
                        // across the ball, until he is about 20 yards from it,
                        // so the return can't bounce to an empty side (real
                        // coverage rules; the distance is sized against real
                        // return averages, proposed, not confirmed).
                        // His lane moves with the ball and narrows as he
                        // closes, so the unit arrives spread across it.
                        let squeeze = clamp((me.x - rp.x) / 35.0, 0.6, 1.0);
                        let aim = v2(rp.x, rp.y + (lanes[i] - mid()) * squeeze);
                        let vm = sim.agents[i].vmax;
                        sim.steer(i, (aim - me).norm().scale(vm));
                    } else {
                        sim.pursue(i, 0);
                    }
                }
                _ => {}
            }
        }
        let aim = (walled && sim.agents[0].pos.x < catch.x + WALL_OUT).then(|| v2(sim.agents[0].pos.x + 12.0, lane_y));
        if sim.t < gather {
            let v = sim.agents[0].vel;
            sim.steer(0, v);
        } else {
            sim.run_carrier(0, aim);
        }
        sim.advance();
        sim.tackles(0);
        if !sim.dead {
            sim.check_carrier(0);
        }
        sim.record_frame();
        if super::sim::TRACE.load(std::sync::atomic::Ordering::Relaxed) && ((sim.t / DT).round() as i64) % 5 == 0 {
            sim.trace();
        }
    }
    sim.close_blocks();
    // The play's work: time in blocks, and strains and plants with nobody
    // touching him (engine gaps items 1 and 2).
    sim.wear();
    let mut end = sim.progress;
    // A fumbled return (engine gaps item 4): who has it where, or the score,
    // the kicking team's spot in its own frame. A safety on a return is
    // kept as a touchback (`GAPS.md`); the return's yards run to where the
    // ball came out.
    if let Some(e) = sim.loose_end() {
        let at = sim.loose.map_or(end, |l| l.at.x);
        match e {
            LooseEnd::Ball { side: 0, x } => res.spot = x,
            LooseEnd::Ball { x, .. } => {
                res.recovered_by_kicking = true;
                res.spot = goal() - x;
            }
            LooseEnd::Touchdown(0) => {
                res.spot = goal();
                res.return_td = true;
            }
            LooseEnd::Touchdown(_) => {
                res.recovered_by_kicking = true;
                res.spot = goal();
            }
            LooseEnd::Safety(0) | LooseEnd::Touchback(0) => {
                res.touchback = true;
                res.spot = rules.touchback;
            }
            LooseEnd::Safety(_) | LooseEnd::Touchback(_) => {
                res.recovered_by_kicking = true;
                res.spot = rules.touchback;
            }
        }
        if let (Some(l), Some(f)) = (sim.loose, sim.notes.fumble.as_mut())
            && let Some((w, rat)) = l.rec
        {
            let dir = if sim.agents[w].side == 0 { 1.0 } else { -1.0 };
            let to = match e {
                LooseEnd::Ball { x, .. } => x,
                LooseEnd::Touchdown(0) => goal(),
                LooseEnd::Touchdown(_) => 0.0,
                _ => end,
            };
            f.ran = ((to - rat.x) * dir).max(0.0) as f32;
        }
        end = at;
    } else {
        res.spot = end;
        if end >= goal() {
            res.return_td = true;
        }
        if end <= 0.0 {
            // Tackled in his own end zone after catching it there: a touchback.
            res.touchback = true;
            res.spot = rules.touchback;
        }
    }
    // The clock until the whistle: the return, and until he is down.
    let scored = res.return_td || res.recovered_by_kicking && res.spot >= goal();
    res.duration += sim.t + if scored || sim.out_of_bounds { 0.0 } else { TACKLE_DOWN };
    // The NCAA's statisticians measure a return of a kickoff that went
    // over the goal line from the goal line (Football Statisticians'
    // Manual, returns, article 2), and high school keeps the same book; the
    // NFL's from where he caught it.
    // (none when he is downed in it, a touchback).
    res.return_yards = if kickoff && rules.level != Level::NFL && catch.x < 0.0 { end.max(0.0) } else { end - catch.x };
    // A muff is no return: the yards are his side's run from where it came
    // up with it, as the book keeps them, and none when the kicking team
    // has it.
    if muff.is_some() {
        res.return_yards = match sim.loose.and_then(|l| l.rec) {
            Some((w, at)) if sim.agents[w].side == 0 && !res.recovered_by_kicking => {
                let to = if res.return_td {
                    goal()
                } else if res.touchback {
                    at.x
                } else {
                    res.spot
                };
                to - at.x
            }
            _ => 0.0,
        };
    }
    if ktrace && res.return_yards >= 40.0 {
        eprintln!(
            "=== {} return {:.0} yds from {:.0}\n{buf}",
            if kickoff { "kickoff" } else { "punt" },
            res.return_yards,
            catch.x
        );
    }
    // A return run out of bounds is no kick out of bounds: the returner's
    // spot is the spot (`res.spot`), and `out_of_bounds` stays the kick's
    // own (it used to take the return's, so the flow booked the kicking
    // team's foul for a kick out of bounds and wrote the play as one, and
    // the UFL's punt rule moved a return run out inside the 35 to it).
    let before = res.notes.tend;
    res.notes = std::mem::take(&mut sim.notes);
    res.notes.tend.deep_kick = before.deep_kick;
    res.notes.tend.fielded_inside_10 = before.fielded_inside_10;
    res.frames = sim.record.take();
}
