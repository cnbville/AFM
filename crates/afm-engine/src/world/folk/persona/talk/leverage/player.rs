//! Your players (leverage lane LV2, `docs/design/leverage.md`, "Your
//! players"): what a player of yours holds in a talk with you, read from
//! the world, so a backup with poor film asks what it takes to play more
//! and a starter the portal would want carries himself like one.
//!
//! What rides on it is his role and snaps, his place on the team, his
//! money, or a choice that is his (the draft, the portal). His case is his
//! place as he sees it (`seen`, never your chart) and his film against a
//! typical starter's; his way out the portal's market at his spot, his
//! eligibility and the window, the scouts' word, a high schooler's college
//! offers, a pro's deal; yours the man behind him and who is coming at his
//! spot; then what losing him costs, others with a say and his own needs.
//!
//! Hidden values are gates only: his words carry only what he'd know (his
//! film grades, his offers, the scouts' word), never a rating or a dollar
//! figure. Every size is Claude's (proposed, not confirmed).

use super::{CASE_BAR, Decides, Factor, Frame, HAND_BAR, Hand, Leverage, NEEDS_BY, Part, SEAT_BY, SEAT_HOT, push, sum};
use crate::calendar::text::date_words;
use crate::calendar::{Date, YearDates};
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::folk::bonds::{self, Seat, Step};
use crate::world::folk::claims::{self, Kind as K, Sheet, words::spot};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::folk::persona::talk::{
    stakes,
    standing::{self, Road},
};
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::talks::Subject;
use crate::world::folk::{Team, seen, ties};
use crate::world::norms::{self, Pool, Rated};
use crate::world::{Stage, World};

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed (the spec's "Your players (LV2)").

/// His film: the average grade of his graded games in your games this
/// season (last season's until he has enough), 60 a typical starter's day.
/// At or over the first two it counts for him, under the last two against
/// him (the first and third are the fact sheet's good and bad seasons).
pub const TAPE_GOOD: f64 = claims::GOOD_SEASON;
pub const TAPE_GREAT: f64 = 76.0;
pub const TAPE_POOR: f64 = claims::BAD_SEASON;
pub const TAPE_BAD: f64 = 46.0;
pub const TAPE_BY: f32 = 1.0;
pub const TAPE_FAR_BY: f32 = 1.5;
/// Graded games it takes for his film to count.
pub const TAPE_GAMES: usize = 3;
/// His place as he sees it: benched for his play, benched for breaking
/// team rules, buried (third or lower after two seasons), a starting job
/// won, starting now, in the rotation last season.
pub const BENCHED_BY: f32 = 1.0;
pub const BENCHED_RULES_BY: f32 = 0.5;
pub const BURIED_BY: f32 = 1.0;
pub const WON_BY: f32 = 0.5;
pub const STARTER_BY: f32 = 0.5;
pub const ROTATION_BY: f32 = 0.25;
/// A slump, his effort flagged, an award.
pub const SLUMP_BY: f32 = 0.5;
pub const EFFORT_BY: f32 = 0.5;
pub const AWARD_BY: f32 = 0.5;
/// The portal's market at his spot: the share of a level's starters his
/// play (as the market reads it) beats. At or over the first they'd start
/// him; at or over the second he'd get a shot.
pub const MARKET_START: f64 = 0.5;
pub const MARKET_SHOT: f64 = 0.2;
pub const PORTAL_START_BY: f32 = 1.0;
pub const PORTAL_SHOT_BY: f32 = 0.5;
pub const PORTAL_DOWN_BY: f32 = 0.25;
pub const PORTAL_NONE_BY: f32 = 0.5;
/// The window open now, when the portal holds something for him.
pub const WINDOW_BY: f32 = 0.25;
/// His last college season: no transferring away from it.
pub const LAST_SEASON_BY: f32 = 0.5;
/// The scouts' word: a first-rounder, a day-two pick, a day-three pick,
/// likely undrafted (against him).
pub const DRAFT_FIRST_BY: f32 = 1.0;
pub const DRAFT_TWO_BY: f32 = 0.75;
pub const DRAFT_THREE_BY: f32 = 0.25;
pub const UNDRAFTED_BY: f32 = 0.25;
/// A high schooler's college recruiting: FBS offers or a commitment there,
/// any other offer.
pub const OFFERS_BY: f32 = 0.5;
pub const OFFER_BY: f32 = 0.25;
/// Your way out: the first man behind a starter at his spot within this
/// many overall points of him pushes him; none within the second and the
/// spot is his alone. Hidden: a gate only, the words name the man.
pub const PUSHED_WITHIN: f64 = 2.0;
pub const ALONE_GAP: f64 = 6.0;
pub const PUSHED_BY: f32 = 0.5;
pub const ALONE_BY: f32 = 0.5;
/// A commit at his spot (a four-star or better counts more), a transfer
/// your staff has offered at his spot.
pub const COMMIT_STARS: u8 = 4;
pub const COMMIT_BIG_BY: f32 = 0.5;
pub const COMMIT_BY: f32 = 0.25;
pub const TRANSFER_BY: f32 = 0.25;
/// An open case, a suspension or a team-rule break: cause, if you want it.
pub const CAUSE_BY: f32 = 1.0;
pub const RULES_BY: f32 = 0.5;
/// What losing him costs: a captain, the leadership council, close friends
/// on the team, a commit who is close to him.
pub const CAPTAIN_BY: f32 = 0.5;
pub const COUNCIL_BY: f32 = 0.25;
pub const FRIENDS_MANY: usize = 3;
pub const FRIENDS_BY: f32 = 0.25;
pub const RECRUIT_BY: f32 = 0.25;
/// A pro's deal: dead money at or over this share of his cap number makes
/// cutting him cost; a deal ending this season with the market paying past
/// the first share of it, or under the second.
pub const DEAD_SHARE: f64 = 0.5;
pub const DEAD_BY: f32 = 0.5;
pub const MARKET_OVER: f64 = 1.1;
pub const MARKET_UNDER: f64 = 0.75;
pub const DEAL_END_BY: f32 = 0.5;
/// Others with a say: his position coach in his corner, a parent who
/// called; a high schooler's colleges asking his coach about him.
pub const CORNER_BY: f32 = 0.25;
pub const PARENT_BY: f32 = 0.25;
pub const ASKED_BY: f32 = 0.25;
/// A pro this old or older.
pub const PRO_OLD: u32 = 30;

// What rides on it, in his words.
const RULES: &str = "how he rules on what you did, and what it costs you: snaps, games, maybe your place on the team";

// ---------------------------------------------------------------------------
// The read.

/// What a player of yours holds: a college, high school or pro player on
/// the team you coach. None for anyone else (a recruit, a transfer
/// shopping, another team's man).
pub(super) fn read(w: &World, s: Option<&Scene>, id: u32) -> Option<Leverage> {
    let i = crate::world::folk::person(w, id)?;
    let team = mine(w, i)?;
    let road = standing::road(w, i);
    let (stake, decides, on_the_line) = stake(w, s, i, team, road);
    let sheet = claims::player(w, i);
    let mut f: Vec<Factor> = Vec::new();
    let starter = case(w, i, team, &sheet, &mut f);
    let case_hand = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    let recruited = way_out(w, i, team, road, &mut f);
    your_way_out(w, i, team, road, starter, &sheet, &mut f);
    cost(w, i, team, &mut f);
    say(w, i, case_hand, recruited, &sheet, &mut f);
    needs(w, i, team, road, starter, &sheet, &mut f);
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage {
        him: Them::Player(id),
        stake,
        decides,
        on_the_line,
        case: case_hand,
        hand,
        factors: f,
        frame: Frame::Job,
    })
}

/// His team, when he plays for the team you coach.
fn mine(w: &World, i: usize) -> Option<Team> {
    let team = makeup::team_of(w, i)?;
    let p = &w.people[i];
    (Team::seat(w) == Some(team) && matches!(p.stage, Stage::College | Stage::HighSchool | Stage::Pro)).then_some(team)
}

/// His place on the team is in play now, read without a talk: his staff
/// told him he isn't in the plans, he is in the portal, or he is a pro on
/// the bubble before cutdown. The cheap gate for his wants
/// (`wanting::raw`).
pub(super) fn place_on_the_line(w: &World, id: u32) -> bool {
    let Some(i) = crate::world::folk::person(w, id) else { return false };
    let Some(team) = mine(w, i) else { return false };
    told(w, id) || w.people[i].cal.portal.is_some() || bubble(w, i, team)
}

fn told(w: &World, id: u32) -> bool {
    crate::world::folk::roster_call::told_ids(w).contains(&id)
}

/// A pro who isn't starting, from the day the rookies report to cutdown.
fn bubble(w: &World, i: usize, team: Team) -> bool {
    matches!(team, Team::Nfl(_))
        && w.today >= w.dates.rookies_report
        && w.today <= w.dates.cutdown.date
        && !seen::starter(w, i)
}

/// What rides on the talk for him, who decides it and whether it is in
/// play now: a ruling on a rule he broke, his place after his staff told
/// him he isn't in the plans, coming back from the portal, his spot on the
/// 53, the draft while it is his to decide, the portal when he raises it,
/// his money, his last college season, else his role and snaps (in play
/// when the talk is about them).
fn stake(w: &World, s: Option<&Scene>, i: usize, team: Team, road: Road) -> (String, Decides, bool) {
    let p = &w.people[i];
    let id = p.player.id;
    let you = if stakes::your_role(w) == "head coach" { Decides::You } else { Decides::Above };
    let about = s.filter(|s| s.a == u64::from(id));
    if about.is_some_and(|s| s.kind == SceneKind::Discipline) {
        return (RULES.into(), you, true);
    }
    if told(w, id) {
        return ("your place here: your coaches told you you aren't in their plans".into(), you, true);
    }
    if p.cal.portal.is_some() {
        return ("whether you leave in the portal or come back here".into(), Decides::Both, true);
    }
    if bubble(w, i, team) {
        return ("your spot on the 53-man roster at cutdown".into(), you, true);
    }
    let topic = about
        .filter(|s| s.kind == SceneKind::OneOnOne)
        .map(|s| crate::world::folk::talk_points::Topic::of(s.b).subject());
    // A star's word: 0 his role, 1 the coach he wants gone, 3 his money (a meeting from before
    // 2026-12-25, `life::star_open`).
    let star = about.filter(|s| s.kind == SceneKind::StarPower).map(|s| s.b);
    if road == Road::Deciding && (topic == Some(Subject::Future) || standing::scouts_word(w, i).is_some()) {
        return ("whether you declare for the draft or come back for another season".into(), Decides::Him, true);
    }
    if road == Road::DraftBound {
        return ("what he tells the NFL's scouts about you before the draft".into(), you, false);
    }
    if topic == Some(Subject::Future) && matches!(team, Team::College(_)) && !road.college_ends() {
        return ("whether you stay here or go into the portal".into(), Decides::Him, true);
    }
    if topic == Some(Subject::Money) || star == Some(3) {
        // A pro's money is his club's front office's to decide.
        let d = if matches!(team, Team::Nfl(_)) { Decides::Above } else { you };
        return ("your money here".into(), d, false);
    }
    if star == Some(1) {
        return ("what your side of the ball runs and who coaches it".into(), you, false);
    }
    let role_talk = matches!(topic, Some(Subject::Role | Subject::Usage)) || star == Some(0);
    if road == Road::LastSeason {
        return ("your last college season: your snaps, and the film the NFL will see".into(), you, role_talk);
    }
    ("your role and your snaps".into(), you, role_talk)
}

/// The day his team's camp opened for the season being played (or the one
/// before it): the NFL's veterans report, the college and high school fall
/// camp.
fn camp(team: Team, year: i32) -> Date {
    let d = YearDates::new(year);
    match team {
        Team::Nfl(_) | Team::Other(_) => d.veterans_report,
        _ => d.fall_camp,
    }
}

fn season_open(w: &World, team: Team) -> Date {
    let now = camp(team, w.year);
    if w.today >= now { now } else { camp(team, w.year - 1) }
}

/// His film in your games: the average grade of his graded games this
/// season, else last season's, with the games and whether it is this
/// season's. None with fewer than `TAPE_GAMES` graded games either way.
fn tape(w: &World, i: usize, team: Team) -> Option<(f64, usize, bool)> {
    let id = w.people[i].player.id;
    let grades = |from: Date, to: Date| -> Vec<f64> {
        w.seat_games
            .iter()
            .filter(|g| g.date >= from && g.date < to && g.date <= w.today)
            .filter_map(|g| claims::side_of(g, team).and_then(|s| g.stats.players[s].get(&id)))
            .filter(|l| l.graded >= claims::player::GRADED_MIN)
            .map(|l| l.grade())
            .collect()
    };
    let open = season_open(w, team);
    let now = grades(open, w.today.add(1));
    let (v, this) =
        if now.len() >= TAPE_GAMES { (now, true) } else { (grades(camp(team, open.year() - 1), open), false) };
    (v.len() >= TAPE_GAMES).then(|| (v.iter().sum::<f64>() / v.len() as f64, v.len(), this))
}

/// His case: who he is here, his place as he sees it, his starts this
/// season, his film against a typical starter's, a slump, his effort, an
/// award. Whether he is a starter in his own eyes.
fn case(w: &World, i: usize, team: Team, sheet: &Sheet, f: &mut Vec<Factor>) -> bool {
    let p = &w.people[i];
    let at = spot(p.player.position);
    let who = match p.stage {
        Stage::Pro => match p.pro.as_ref().map_or(0, |c| c.seasons.len()) {
            0 => format!("you're a rookie {at} here"),
            1 => format!("you're a {at} with one season in the league"),
            n => format!("you're a {at} with {n} seasons in the league"),
        },
        _ => format!("you're a {} {at} here", crate::world::folk::facts::class_words(w, i)),
    };
    push(f, Part::Case, 0.0, who);
    let starter = place(w, i, sheet, at, f);
    let open = season_open(w, team);
    let games = seen::games(w, p.player.id, open, w.today, None);
    if !games.is_empty() {
        let n = games.len();
        let played = games.iter().filter(|g| g.snaps() > 0).count();
        let started = games.iter().filter(|g| g.started()).count();
        let words = if played == 0 {
            format!("you haven't played in any of the team's {n} games this season")
        } else if started == played {
            format!("you've started {started} of the team's {n} games this season")
        } else {
            format!("you've played in {played} of the team's {n} games this season, starting {started}")
        };
        push(f, Part::Case, 0.0, words);
    }
    if let Some((avg, n, this)) = tape(w, i, team) {
        let (by, how) = if avg >= TAPE_GREAT {
            (TAPE_FAR_BY, "far better than")
        } else if avg >= TAPE_GOOD {
            (TAPE_BY, "better than")
        } else if avg < TAPE_BAD {
            (-TAPE_FAR_BY, "far under")
        } else if avg < TAPE_POOR {
            (-TAPE_BY, "under")
        } else {
            (0.0, "about")
        };
        let when = if this { "this season" } else { "last season" };
        push(
            f,
            Part::Case,
            by,
            format!(
                "your film {when} grades {} a game over {n} games: {how} a typical starter's (about 60)",
                avg.round() as i64
            ),
        );
    }
    if let Some(pt) = sheet.get(K::Slump) {
        let n = pt.get("games").unwrap_or("three");
        push(f, Part::Case, -SLUMP_BY, format!("you've graded well under your own level {n} games running"));
    }
    if let Some(pt) = sheet.get(K::Effort) {
        let prep = pt.check("prep").unwrap_or("unprepared");
        push(f, Part::Case, -EFFORT_BY, format!("your position coach has had you down as {prep} two weeks running"));
    }
    // His word to you on his own work: kept, he can point at it; not kept,
    // you can.
    if let Some((words, kept)) = crate::training::word::on_the_table(w, p.player.id) {
        push(f, Part::Case, if kept { EFFORT_BY } else { -EFFORT_BY }, words);
    }
    if let Some(pt) = sheet.get(K::Award) {
        let award = pt.get("award").unwrap_or("an award");
        let got = if award.contains("-team ") { "made" } else { "won" };
        push(f, Part::Case, AWARD_BY, format!("you {got} {award} this month"));
    }
    starter
}

/// His place as he sees it: a job lost in the last four weeks and why,
/// buried after two seasons, a job won, starting now (his practice group
/// and his games), else last season's role. Whether he is a starter.
fn place(w: &World, i: usize, sheet: &Sheet, at: &str, f: &mut Vec<Factor>) -> bool {
    let rival = |pt: &claims::Point| pt.get("rival").map(|r| format!(", and {r} has your snaps")).unwrap_or_default();
    if let Some(pt) = sheet.get(K::LostJob) {
        let (by, why) = match pt.check("why") {
            Some("discipline") => (-BENCHED_RULES_BY, "for breaking team rules"),
            Some("injury") => (0.0, "while you were hurt"),
            _ => (-BENCHED_BY, "for your play"),
        };
        push(f, Part::Case, by, format!("you lost your starting job in the last month {why}{}", rival(pt)));
        return false;
    }
    if let Some(pt) = sheet.get(K::Buried) {
        let ahead = pt.get("ahead").unwrap_or("the men ahead of you");
        let words = if pt.is("group", "apart") {
            format!("after two seasons you're still outside the two-deep at {at}, behind {ahead}")
        } else {
            format!("after two seasons you're third or lower at {at}, behind {ahead}")
        };
        push(f, Part::Case, -BURIED_BY, words);
        return false;
    }
    if let Some(pt) = sheet.get(K::WonJob) {
        push(
            f,
            Part::Case,
            WON_BY,
            format!("you won a starting job in the last month{}", rival(pt).replace("has your snaps", "lost his")),
        );
        return true;
    }
    match seen::first_now(w, i) {
        Some(true) => {
            push(f, Part::Case, STARTER_BY, "you're a starter: with the ones in practice and starting games");
            true
        }
        Some(false) => {
            push(f, Part::Case, 0.0, "you're not starting right now");
            false
        }
        None => match w.people[i].last_role {
            Some(PlayingTime::Starter) => {
                push(f, Part::Case, STARTER_BY, "you started last season");
                true
            }
            Some(PlayingTime::Rotation) => {
                push(f, Part::Case, ROTATION_BY, "you were in the rotation last season");
                false
            }
            Some(PlayingTime::Redshirt) => {
                push(f, Part::Case, 0.0, "you redshirted last season");
                false
            }
            Some(PlayingTime::Backup) => {
                push(f, Part::Case, 0.0, "you were a backup last season");
                false
            }
            _ => false,
        },
    }
}

/// His way out: the portal's market at his spot with his eligibility and
/// the window (or none in his last season), the scouts' word, a high
/// schooler's college offers, a pro's deal running out. Whether colleges
/// are recruiting him (a high schooler).
fn way_out(w: &World, i: usize, team: Team, road: Road, f: &mut Vec<Factor>) -> bool {
    match team {
        Team::College(_) => {
            portal(w, i, road, f);
            draft(w, i, road, f);
            false
        }
        Team::High(_) => colleges(w, i, f),
        Team::Nfl(_) => {
            deal(w, i, f);
            false
        }
        Team::Other(_) => false,
    }
}

/// The portal's market at his spot: his play as the market reads it
/// (`nil_bid::season_read`, as `recruiting::place_at` reads an entrant)
/// against the starters at his spot at his level, then the level below.
fn portal(w: &World, i: usize, road: Road, f: &mut Vec<Factor>) {
    let p = &w.people[i];
    let Some(c) = p.college else { return };
    if road.college_ends() {
        push(
            f,
            Part::WayOut,
            -LAST_SEASON_BY,
            "this is your last college season: there's no transferring away from it, and the film you put down here is what the NFL sees",
        );
        return;
    }
    use crate::world::recruiting::competition_discount as off;
    let from = w.programs[c].division;
    let pos = p.player.position;
    // hidden: the market's read is a gate only, never a number in his words.
    let read = crate::world::nil_bid::market_read_one(w, p) - off(from);
    let beats = |tier: u8, d: Division| {
        norms::marks(w, Pool::College(tier), pos, Rated::Overall).map(|m| m.below(read + off(d)))
    };
    let own = norms::tier(from);
    let level = match own {
        0 => "FBS schools",
        1 => "FCS schools",
        _ => "schools at your level",
    };
    let left = match standing::seasons_after(w, i) {
        1 => "with one season left to play".to_string(),
        n => format!("with {n} seasons left to play"),
    };
    let (by, words) = match beats(own, from) {
        Some(x) if x >= MARKET_START => {
            (PORTAL_START_BY, format!("{level} would start you if you went into the portal, {left}"))
        }
        Some(x) if x >= MARKET_SHOT => {
            (PORTAL_SHOT_BY, format!("{level} would give you a shot to start if you went into the portal, {left}"))
        }
        _ => {
            let below = match own {
                0 => Some((Division::FCS, "FCS schools")),
                1 => Some((Division::D2, "smaller schools")),
                _ => None,
            };
            match below.and_then(|(d, name)| beats(own + 1, d).map(|x| (x, name))) {
                Some((x, name)) if x >= MARKET_START => {
                    (PORTAL_DOWN_BY, format!("{name} would start you if you went into the portal, {left}"))
                }
                _ => {
                    (-PORTAL_NONE_BY, "the portal wouldn't hold much for you: few schools would start you".to_string())
                }
            }
        }
    };
    push(f, Part::WayOut, by, words);
    if by > 0.0
        && let Some((open, close)) = crate::world::folk::roster_call::next_window(w)
    {
        if open <= w.today {
            push(f, Part::Clock, WINDOW_BY, format!("the portal window is open now, until {}", date_words(close)));
        } else {
            push(f, Part::Clock, 0.0, format!("the next portal window opens {}", date_words(open)));
        }
    }
}

/// The scouts' word, once it is out, while the draft is near: a way out
/// when going is still his choice (with the deadline), and his worth to
/// the NFL either way.
fn draft(w: &World, i: usize, road: Road, f: &mut Vec<Factor>) {
    if !road.draft_near() {
        return;
    }
    let (Some(word), Some(r)) = (standing::scouts_word(w, i), w.people[i].cal.draft_read) else { return };
    let by = match r.round {
        1 => DRAFT_FIRST_BY,
        2..=3 => DRAFT_TWO_BY,
        4..=7 => DRAFT_THREE_BY,
        _ => -UNDRAFTED_BY,
    };
    let words = if road == Road::Deciding {
        format!(
            "the scouts' word on you is {word}: you could leave for the NFL, and you have until {} to decide",
            date_words(crate::world::scouting::public::Window::of(w).decides_by(w, i))
        )
    } else {
        format!("the scouts' word on you is {word}")
    };
    push(f, Part::WayOut, by, words);
}

/// A high schooler's college recruiting: signed or committed, else his
/// offers. Whether colleges are after him.
fn colleges(w: &World, i: usize, f: &mut Vec<Factor>) -> bool {
    let p = &w.people[i];
    let fbs = |k: usize| w.programs.get(k).is_some_and(|x| x.division == Division::FBS);
    if let Some(s) = &p.cal.signed {
        let by = if fbs(s.program) { OFFERS_BY } else { OFFER_BY };
        push(f, Part::WayOut, by, format!("you've signed with {}", w.program_name(s.program)));
        return false;
    }
    if let Some((k, _, _)) = p.cal.commit {
        let by = if fbs(k) { OFFERS_BY } else { OFFER_BY };
        push(f, Part::WayOut, by, format!("you're committed to {}", w.program_name(k)));
        return true;
    }
    let mut offers: Vec<usize> = p.cal.offers.iter().copied().chain(p.cal.early_offers.iter().map(|x| x.0)).collect();
    offers.sort_unstable();
    offers.dedup();
    let big = offers.iter().filter(|&&k| fbs(k)).count();
    match (offers.len(), big) {
        (0, _) => return false,
        (1, 1) => push(f, Part::WayOut, OFFERS_BY, "an FBS school has offered you"),
        (1, _) => push(f, Part::WayOut, OFFER_BY, "a college has offered you"),
        (n, 0) => push(f, Part::WayOut, OFFER_BY, format!("{n} colleges have offered you")),
        (n, b) => push(f, Part::WayOut, OFFERS_BY, format!("{n} colleges have offered you, {b} of them FBS")),
    }
    true
}

/// A pro's deal: dead money that makes cutting him cost, and a deal that
/// runs out after this season against what the market would pay him.
fn deal(w: &World, i: usize, f: &mut Vec<Factor>) {
    let Some(k) = w.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()) else { return };
    let y = w.year;
    let hit = k.cap_hit(y);
    if hit > 0.0
        && crate::world::pro::release::if_cut(w, i, w.today, crate::world::pro::after_june1(w, w.today))
            .is_some_and(|x| x.now >= DEAD_SHARE * hit)
    {
        push(f, Part::Cost, DEAD_BY, "cutting you would leave the club most of your cap number as dead money");
    }
    if k.last_year() <= y
        && let Some((apy, worth)) = crate::world::people::pay_and_worth(w, i)
        && apy > 0.0
    {
        if worth >= MARKET_OVER * apy {
            push(
                f,
                Part::Clock,
                DEAL_END_BY,
                "your deal ends after this season, and the market pays men who play like you more",
            );
        } else if worth < MARKET_UNDER * apy {
            push(
                f,
                Part::Clock,
                -DEAL_END_BY,
                "your deal ends after this season, and the market won't pay you what you make now",
            );
        }
    }
}

/// Your way out as he can see it: the man behind a starter at his spot,
/// a commit or an offered transfer coming at his spot, cause in a case or
/// a broken rule.
fn your_way_out(w: &World, i: usize, team: Team, road: Road, starter: bool, sheet: &Sheet, f: &mut Vec<Factor>) {
    let p = &w.people[i];
    let pos = p.player.position;
    let at = spot(pos);
    if starter {
        // hidden: overall ratings are a gate only; the words name the man.
        let ov = |j: usize| w.people[j].player.overall();
        let mut others: Vec<usize> =
            team.roster(w).into_iter().filter(|&j| j != i && w.people[j].player.position == pos).collect();
        others.sort_by(|&a, &b| ov(b).same_cmp(&ov(a)).then(a.cmp(&b)));
        // The men who start beside him at his spot aren't behind him.
        let starters = crate::world::folk::parts::catalogue::places(w, team, pos).starters;
        let next = others.get(starters.saturating_sub(1)).copied();
        match next {
            Some(j) if ov(j) >= ov(i) - PUSHED_WITHIN => push(
                f,
                Part::YourWayOut,
                -PUSHED_BY,
                format!("{} is right behind you at {at} and pushing you for your snaps", w.people[j].name),
            ),
            Some(j) if ov(j) >= ov(i) - ALONE_GAP => {}
            _ => {
                push(f, Part::YourWayOut, ALONE_BY, format!("nobody behind you at {at} is close to taking your snaps"))
            }
        }
    }
    if let Team::College(prog) = team
        && !road.college_ends()
    {
        let class = crate::world::front_office::college::next_class(w);
        let best = w
            .people
            .iter()
            .enumerate()
            .filter(|(_, x)| {
                x.class_of == class
                    && matches!(x.stage, Stage::HighSchool | Stage::PrepSchool)
                    && x.player.position == pos
                    && match &x.cal.signed {
                        Some(s) => s.program == prog,
                        None => x.cal.commit.is_some_and(|k| k.0 == prog && !k.2),
                    }
            })
            .map(|(j, x)| (j, crate::world::recruiting::recruiting_stars(x)))
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));
        match best {
            Some((j, stars)) if stars >= COMMIT_STARS => push(
                f,
                Part::YourWayOut,
                -COMMIT_BIG_BY,
                format!(
                    "{}, a {}-star {at}, is coming in next year",
                    w.people[j].name,
                    if stars >= 5 { "five" } else { "four" }
                ),
            ),
            Some((j, _)) => {
                push(f, Part::YourWayOut, -COMMIT_BY, format!("{} is coming in at {at} next year", w.people[j].name))
            }
            None => {}
        }
        let offered = w.front_office.college.portal.iter().find_map(|t| {
            let j = crate::world::folk::person(w, t.id)?;
            let x = &w.people[j];
            (t.offered.is_some() && x.cal.portal.is_some() && x.college != Some(prog) && x.player.position == pos)
                .then_some(j)
        });
        if let Some(j) = offered {
            push(
                f,
                Part::YourWayOut,
                -TRANSFER_BY,
                format!("the staff has offered {}, a transfer at {at}", w.people[j].name),
            );
        }
    }
    // Trouble gives the staff cause, if it wants it.
    if let Some(pt) = sheet.get(K::Arrest) {
        let charge = pt.get("charge").unwrap_or("a charge");
        push(f, Part::YourWayOut, -CAUSE_BY, format!("you have a case open ({charge}), and that gives him cause"));
    } else if sheet.has(K::Suspended) {
        push(f, Part::YourWayOut, -RULES_BY, "you're serving a suspension");
    } else if let Some(pt) = sheet.get(K::RuleBreak) {
        let rule = pt.get("rule").unwrap_or("a team rule");
        push(f, Part::YourWayOut, -RULES_BY, format!("you broke a team rule ({rule}) in the last month"));
    }
}

/// What losing him costs: a captain's or a council member's voice, close
/// friends on the team, a commit who is close to him.
fn cost(w: &World, i: usize, team: Team, f: &mut Vec<Factor>) {
    let id = w.people[i].player.id;
    if crate::world::folk::captain::is_captain(w, team, i) {
        push(f, Part::Cost, CAPTAIN_BY, "you're a captain: the room listens to you");
    } else if w.folk.rules.council.contains(&id) {
        push(f, Part::Cost, COUNCIL_BY, "you sit on the leadership council");
    }
    let roster = team.roster(w);
    let friends = ties::friends(w, id);
    let close =
        friends.iter().filter(|&&x| crate::world::folk::person(w, x).is_some_and(|j| roster.contains(&j))).count();
    if close >= FRIENDS_MANY {
        push(
            f,
            Part::Cost,
            FRIENDS_BY,
            format!("{close} of your close friends are on this team: losing you would hit them too"),
        );
    }
    if let Team::College(prog) = team {
        let class = crate::world::front_office::college::next_class(w);
        let commit = friends.iter().find_map(|&x| {
            let j = crate::world::folk::person(w, x)?;
            let r = &w.people[j];
            let ours = match &r.cal.signed {
                Some(s) => s.program == prog,
                None => r.cal.commit.is_some_and(|k| k.0 == prog),
            };
            (r.class_of == class && matches!(r.stage, Stage::HighSchool | Stage::PrepSchool) && ours).then_some(j)
        });
        if let Some(j) = commit {
            push(f, Part::Cost, RECRUIT_BY, format!("{}, a commit, is close to you", w.people[j].name));
        }
    }
}

/// Others with a say: his position coach in his corner, a parent who
/// called you, your own seat (hot, you need results now), and for a high
/// schooler the colleges who ask his coach about him.
fn say(w: &World, i: usize, case: Hand, recruited: bool, sheet: &Sheet, f: &mut Vec<Factor>) {
    let id = w.people[i].player.id;
    let me = makeup::your_coach(w);
    let corner = bonds::coaches_of(w, i).into_iter().find(|&(c, seat)| {
        matches!(seat, Seat::Position) && Some(c) != me && bonds::step_with(w, id, Some(c)) >= Step::InHisCorner
    });
    if let Some((c, _)) = corner {
        push(f, Part::Say, CORNER_BY, format!("{}, your position coach, is in your corner", w.coaches[c].name));
    }
    if let Some(pt) = sheet.get(K::ParentCalled) {
        let who = pt.get("parent").unwrap_or("family");
        push(f, Part::Say, PARENT_BY, format!("your {who} called the staff about you in the last two weeks"));
    }
    if recruited {
        push(f, Part::Say, -ASKED_BY, "college coaches ask him about you, and his word carries with them");
    }
    let Some(you) = me else { return };
    if crate::world::staff::hot_seat::feel(w, you) < SEAT_HOT {
        return;
    }
    match case {
        Hand::Weak => {
            push(f, Part::Say, -SEAT_BY, "he's under pressure to win now: he'll play whoever gives him the best chance")
        }
        Hand::Strong => push(f, Part::Say, SEAT_BY, "he's under pressure to win now, and he needs you on the field"),
        Hand::Even => {}
    }
}

/// His own needs: his grades, home, his pay against what players like him
/// get, snaps on tape before the draft, a pro's age.
fn needs(w: &World, i: usize, team: Team, road: Road, starter: bool, sheet: &Sheet, f: &mut Vec<Factor>) {
    let p = &w.people[i];
    if let Some(pt) = sheet.get(K::Grades) {
        // The line is academic support's at-risk mark, not the NCAA's.
        let side = if pt.is("line", "under") { "under" } else { "close to" };
        push(
            f,
            Part::Needs,
            -NEEDS_BY,
            format!(
                "your grades are {side} the {:.1} where academic support starts to worry: you need to stay eligible",
                claims::GRADE_LINE
            ),
        );
    }
    if sheet.has(K::Homesick) {
        push(f, Part::Needs, NEEDS_BY, "you miss home, so leaving wouldn't scare you");
    } else if let Team::College(prog) = team
        && w.high_schools.get(p.hs).is_some_and(|h| h.state == w.programs[prog].state)
    {
        push(f, Part::Needs, -NEEDS_BY, "you're playing close to home, where your family can see you play");
    }
    let ends = p.pro.as_ref().and_then(|c| c.contract.as_ref()).is_some_and(|k| k.last_year() <= w.year);
    // A teammate's pay is a grievance, not a hand: `standing::words` says it.
    if let Some(pt) = sheet.get(K::Pay).filter(|pt| !pt.is("gap", "mate"))
        && !ends
    {
        let by = if pt.is("gap", "big") { 2.0 * NEEDS_BY } else { NEEDS_BY };
        let words = if p.stage == Stage::Pro {
            "you've outplayed your deal"
        } else {
            "you're paid less here than players like you get"
        };
        push(f, Part::Needs, by, words);
    }
    if matches!(road, Road::Deciding | Road::LastSeason) && !starter {
        push(f, Part::Needs, -NEEDS_BY, "you need snaps on tape before the draft");
    }
    if p.stage == Stage::Pro {
        let age = p.age_on(w.today);
        if age >= PRO_OLD {
            push(
                f,
                Part::Needs,
                -NEEDS_BY,
                format!("at {age}, clubs look for younger men at {}", spot(p.player.position)),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// How he carries himself.

/// A player's stance, by who decides what rides on it, whether it is in
/// play now and his hand, coloured by his makeup (never what his hand is).
pub(super) fn stance(l: &Leverage, m: &Makeup) -> String {
    let rules = l.stake == RULES;
    let base = match l.decides {
        Decides::Him => match l.hand {
            Hand::Strong => {
                "The choice is yours, and your options are real. You listen to him and weigh what he says, and you're honest with him that you're keeping them open, without committing to anything today"
            }
            Hand::Even => {
                "The choice is yours, but it's a close call: you want his honest read, and you weigh what he tells you"
            }
            Hand::Weak => {
                "The choice is yours, but your options aren't what you hoped: you need his honest read, and you listen hard to what it would take here"
            }
        },
        Decides::Both => match l.hand {
            Hand::Strong => {
                "You're in the portal and other schools want you: you'd come back only on terms that work for you, and you say so without burning the bridge"
            }
            Hand::Even => {
                "You're in the portal and your options are mixed: coming back is a real option, and you're honest about what you'd need"
            }
            Hand::Weak => {
                "You're in the portal, and it hasn't come for you the way you hoped: you'd like to come back, and you ask humbly"
            }
        },
        // A player's read is never decided by the rules or others alone
        // (those are everyone else's, lane LV9): it reads as decided over him.
        Decides::You | Decides::Above | Decides::Rules | Decides::Others(_) => match (l.on_the_line, l.hand) {
            (true, Hand::Weak) if rules => {
                "Your hand is weak, and you know it. So you own what you did first, plainly, with no excuses and without blaming anyone else. You ask what it takes to earn his trust back, and you mean it. You don't make demands or threaten to leave: he's the one deciding"
            }
            (true, Hand::Weak) => {
                "Your hand is weak, and you know it: your film doesn't back you. So you own it first, plainly, with no excuses and without blaming your coaches, your teammates or the scheme. You ask what it takes to earn more, and you mean to do the work. You don't make demands or threaten to leave: he's the one deciding"
            }
            (true, Hand::Even) => {
                "It could go either way, and you know it. You own what hasn't gone well, point to what has with the facts behind it, and ask what it takes. You don't demand anything, and you don't lecture him"
            }
            (true, Hand::Strong) => {
                "Your hand is strong, and you know it. You make your case on your play, with confidence, and you can let him know you'd have options, without a threat you don't mean"
            }
            (false, Hand::Weak) => {
                "You're in no position to push for anything: you keep your head down, ask what it takes to earn more and do the work"
            }
            (false, Hand::Even) => "",
            (false, Hand::Strong) => "You've earned some room: you can push for what you want, on your play",
        },
    };
    if !l.on_the_line || l.decides == Decides::Him {
        return base.to_string();
    }
    let charges = "When he raises your play or what you did, answer him straight, one thing at a time; when he's on something else, you're on it with him";
    let then = if m.temper >= 14.0 {
        "If he comes down hard, it stings and he hears it in your voice, but you don't lose your head"
    } else if m.ego >= 14.0 && l.hand == Hand::Strong {
        "You won't beg: you argue on your play, and if he won't budge you let him know you have options"
    } else if m.ego >= 14.0 {
        "Owning it costs your pride, but you do it: you won't grovel, and you don't argue what the film doesn't back"
    } else if m.loyalty >= 13.0 {
        "You talk about the team and the men beside you as much as yourself: you want to make it right here"
    } else {
        "Whatever he decides, you keep your composure and ask what comes next"
    };
    format!("{base}. {charges}. {then}")
}
