//! Your boss's leverage (lane LV5, `docs/design/leverage.md`, "Your
//! boss"): what your athletic director, president, owner, general manager,
//! principal or superintendent holds when he talks with you, read from the
//! same places the world's own firing reads (`staff::college_review`,
//! `nfl_firing`, `hs_review`, the hot seat's store), so the card says what
//! truly decides your job.
//!
//! What rides on it is your job, your goals and your budget, and he decides
//! it (an owner, an athletic director, a president, a principal or a
//! superintendent) or his word counts in it (a general manager, a team
//! president, the owner's family, a high school's athletic director). Your
//! record is in a part of its own (`Part::YourCase`): it is his read of
//! you, not his own case, so a challenge to him never presses on it
//! (`leverage::judge`). Each factor is in his second person, with only what
//! he'd know (no hidden value, no dollar figure). Every size is Claude's
//! (proposed, not confirmed).

use super::super::stakes;
use super::{
    CLOSE_BY, CLOSE_FEW_BY, CLOSE_MANY, COLD, COMMIT_BY, COMMITS_BY, DONOR_WARM, Decides, Factor, Frame, HAND_BAR,
    Hand, Leverage, MARKET_BY, Part, WANTED, push, sum,
};
use crate::same::Same;
use crate::world::World;
use crate::world::bar;
use crate::world::coach::{Job, Role};
use crate::world::folk::bonds::{self, Step};
use crate::world::folk::boss::{self, AskKind, Pace};
use crate::world::folk::cast::{self, Cast, CastRef, Role as CastRole};
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::folk::persona::{Them, review};
use crate::world::folk::{Team, facts};
use crate::world::front_office::{market, school};
use crate::world::staff::{self, hot_seat, pay};

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed.

/// His first season and his second: too soon to judge on results (the
/// reviews' own leash).
pub const FIRST_BY: f32 = 1.0;
pub const SECOND_BY: f32 = 0.5;
/// His seat is hot.
pub const HOT_BY: f32 = 1.0;
/// His last two seasons here (1.5 × the last and 0.7 × the one before, the
/// review's weights; at the NFL the record itself, as an owner reads it):
/// short of the bar at or past the first, far short past the second, either
/// way.
pub const SHORT: f64 = 0.12;
pub const FAR_SHORT: f64 = 0.3;
pub const RECORD_BY: f32 = 1.0;
pub const RECORD_FAR_BY: f32 = 1.5;
/// A title under him in his last three seasons here: winning it all, a
/// conference or a trip to the Super Bowl.
pub const TITLE_BY: f32 = 1.5;
pub const CROWN_BY: f32 = 1.0;
/// His last judged goals: more missed than met, or two or more and all met.
pub const GOALS_BY: f32 = 0.5;
/// This season against his wins goal.
pub const PACE_BY: f32 = 0.5;
/// His recruiting classes against the three before him (the review's read,
/// 25% a full swing), at this share of a full swing either way.
pub const CLASSES: f64 = 0.6;
pub const CLASSES_BY: f32 = 0.5;
/// A high school boss who believes in him, at this trust or over.
pub const BELIEVE: f32 = 0.6;
pub const LOST_BY: f32 = 1.0;
pub const BELIEVE_BY: f32 = 0.5;
/// An offer waiting for his answer, a job he turned down in the last year.
pub const OFFER_BY: f32 = 1.0;
pub const PASSED_BY: f32 = 0.5;
/// Hotter names a search for his job would call who'd take it
/// (`staff::hotter_names`): this many or more, or none.
pub const NAMES_MANY: usize = 5;
pub const NAMES_BY: f32 = 1.0;
/// His buyout against a fifth of the money it comes from
/// (`staff::fire_share`): big, some, small.
pub const BUYOUT_BIG: f64 = 0.75;
pub const BUYOUT_SOME: f64 = 0.4;
pub const BUYOUT_SMALL: f64 = 0.2;
pub const BUYOUT_BY: f32 = 1.0;
pub const BUYOUT_SOME_BY: f32 = 0.5;
pub const BUYOUT_SMALL_BY: f32 = 0.5;
/// An NFL deal with this many seasons left after this one, owed in full.
pub const NFL_LEFT: i32 = 3;
pub const NFL_LEFT_BY: f32 = 0.25;
/// A high school coach's year-to-year stipend.
pub const STIPEND_BY: f32 = 0.5;
/// Unsigned commits in his class this many or more count as many (what
/// they count, and the players close to him, are LV1's sizes).
pub const CLASS_COMMITS: usize = 5;
/// His deal ends after this season; his seat ripe in season; the offseason.
pub const CLOCK_BY: f32 = 0.5;
/// The fans and the press: a public story this hot (0-100,
/// `storylines::effects::seat_heat`).
pub const PUBLIC_HOT: f64 = 50.0;
/// Others with a say: what each counts.
pub const SAY_BY: f32 = 0.5;
/// A booster's or a president's trust in him: lost at or under the first,
/// behind him at or over the second.
pub const LOST: f32 = 0.3;
pub const BEHIND: f32 = 0.7;
/// Donors who know him: this cold (warm is LV1's), and this many.
pub const DONOR_COLD: f32 = 0.25;
pub const DONORS_MANY: usize = 2;
/// The NFL owner's hurry (`hot_seat::owner_hurry`), read by his general
/// manager or team president: impatient, patient.
pub const HURRY: f64 = 1.2;
pub const PATIENT: f64 = 0.8;
/// He didn't hire him.
pub const NOT_HIS_BY: f32 = 0.5;
/// Your hand on his yes to an ask (`folk::boss::chance_with`): times this
/// when you hold the better hand, times this when he holds the cards, and
/// no more than this for an extension while your job is on the line,
/// unless you hold the better hand.
pub const ASK_WEAK: f64 = 1.35;
pub const ASK_STRONG: f64 = 0.65;
pub const ASK_SEAT: f64 = 0.02;

// ---------------------------------------------------------------------------
// The read.

/// What your boss holds, when you're the head coach and he is one of the
/// people you answer to at your team. None otherwise (an assistant's head
/// coach has no read yet).
pub(super) fn read(w: &World, him: Them) -> Option<Leverage> {
    let Them::Cast(r, _) = him else { return None };
    if stakes::your_role(w) != "head coach" {
        return None;
    }
    let you = makeup::your_coach(w)?;
    let job = w.coaches.get(you)?.job?;
    let team = Team::from_employer(job.employer);
    if Team::seat(w) != Some(team) || r.team != team {
        return None;
    }
    let b = cast::get(w, r);
    let decides = if r.role == cast::boss_role(team) || matches!(r.role, CastRole::President | CastRole::Superintendent)
    {
        Decides::Him
    } else {
        Decides::Above
    };
    let mut f: Vec<Factor> = Vec::new();
    let now = Now::of(w, team, you, job);
    case(w, you, job, team, &b, &now, &mut f);
    way_out(w, you, team, &mut f);
    your_way_out(w, you, job, team, &mut f);
    cost(w, you, team, &mut f);
    clock(w, you, team, &now, &mut f);
    say(w, you, team, &b, &mut f);
    needs(w, job, team, &b, &mut f);
    // Every he here is the head coach, in your coach's own words.
    let you_are = crate::world::pronoun::you(w);
    for x in f.iter_mut() {
        x.words = you_are.say(&x.words);
    }
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage {
        him,
        stake: you_are.say("his job, his goals and his budget"),
        decides,
        on_the_line: hot_seat::on(w, you),
        // His own case doesn't ride on this talk: a challenge to him is
        // never fair on your numbers.
        case: Hand::Even,
        hand,
        factors: f,
        // Your job is the stake and it's his to decide; his stance is his
        // own (`stance`).
        frame: Frame::Job,
    })
}

/// Your boss's read at `team`, for his answers to your asks.
pub fn yours(w: &World, team: Team) -> Option<Leverage> {
    let b = boss::boss(w, team);
    read(w, Them::Cast(b.r, b.term))
}

/// Where the season stands: your finished seasons here, newest last, and
/// this season's record while it's being played.
struct Now {
    here: Vec<facts::Season>,
    won: u32,
    lost: u32,
    /// Games played this season, its row not yet written.
    playing: bool,
    /// The season is over and the world's review of it is still ahead.
    due: bool,
    /// Past the season's review, or before this season's first game.
    offseason: bool,
    /// This season's row is written.
    done: bool,
}

impl Now {
    fn of(w: &World, team: Team, you: usize, job: Job) -> Now {
        let first = job.first_season();
        let here: Vec<facts::Season> = facts::seasons(w, team, 3)
            .into_iter()
            .filter(|s| s.year >= first && s.coach.is_none_or(|k| k == you))
            .map(|s| {
                let (wins, losses) = facts::his_row(w, team, you, &s);
                facts::Season { wins, losses, ..s }
            })
            .collect();
        // Your own record, never the games before you arrived; the season's
        // state is the team's.
        let (won, lost) = facts::coach_record(w, team, you);
        let (team_won, team_lost) = facts::record_now(w, team);
        let done = here.last().is_some_and(|s| s.year == w.year);
        let reviewed = done && review_day(w, team).is_none_or(|d| w.today > d);
        Now {
            here,
            won,
            lost,
            playing: !done && team_won + team_lost > 0,
            due: done && !reviewed,
            offseason: reviewed || (!done && team_won + team_lost == 0),
            done,
        }
    }
}

/// The day the world decides a head coach's job after this season (the
/// carousel's review, `staff::carousel`): the Sunday after rivalry week at a
/// college, Black Monday in the NFL, 20 January at a high school. None in
/// another league, whose owners don't review yet.
fn review_day(w: &World, team: Team) -> Option<crate::calendar::Date> {
    match team {
        Team::College(_) => Some(w.dates.fbs_regular_end.add(1)),
        Team::Nfl(_) => Some(w.dates.black_monday),
        Team::High(_) => Some(crate::world::clock::hs_carousel_day(&w.dates)),
        Team::Other(_) => None,
    }
}

/// The place he coaches, in words.
fn place(team: Team) -> &'static str {
    match team {
        Team::College(_) => "the program",
        Team::High(_) => "the school",
        _ => "the team",
    }
}

/// Your record as he reads it: your season in the job, your last two
/// seasons here against what the job expects, a title, your last judged
/// goals, this season against his wins goal, your classes in your first
/// seasons, your hot seat, and at a high school his own trust.
fn case(w: &World, you: usize, job: Job, team: Team, b: &Cast, now: &Now, f: &mut Vec<Factor>) {
    let nth = job.season_no(w.year);
    let (by, words) = match nth {
        1 if now.here.is_empty() && now.won + now.lost == 0 => {
            (-FIRST_BY, "he hasn't coached a game here yet: far too soon to judge him on results".to_string())
        }
        1 => (-FIRST_BY, "it's his first season here: too soon to judge him on results".into()),
        2 => (-SECOND_BY, "it's only his second season here".into()),
        n => (0.0, format!("he's in his {} season here", review::ordinal(n as usize))),
    };
    push(f, Part::YourCase, by, words);
    if let Some((by, words)) = record(w, team, you, &now.here) {
        push(f, Part::YourCase, by, words);
    }
    if let Some((by, words)) = title(&now.here) {
        push(f, Part::YourCase, -by, words);
    }
    goals(w, f);
    if now.playing && now.won + now.lost > 0 {
        let bar = w.folk.goals.iter().filter(|g| g.season == w.year && g.tier == 0).find_map(|g| match g.kind {
            boss::GoalKind::Wins(n) => Some(n),
            _ => None,
        });
        let (won, lost) = (now.won, now.lost);
        match (bar, boss::pace(w, team)) {
            (Some(n), Some(Pace::Behind)) => push(
                f,
                Part::YourCase,
                PACE_BY,
                format!("this season he's {won}-{lost}, on course to miss the {n} wins he was set"),
            ),
            (Some(n), Some(Pace::Ahead)) => push(
                f,
                Part::YourCase,
                -PACE_BY,
                format!("this season he's {won}-{lost}, on course to clear the {n} wins he was set"),
            ),
            _ => push(f, Part::YourCase, 0.0, format!("this season he's {won}-{lost} so far")),
        }
    }
    if let Team::College(p) = team {
        classes(w, p, job, f);
    }
    if let Some(seat) = hot_seat::seat(w, you) {
        let words = if seat.carried {
            "he started this season on the hot seat, kept after a year that nearly cost him the job".to_string()
        } else {
            format!("he's on the hot seat: everyone around {} knows his job is in question", place(team))
        };
        push(f, Part::YourCase, HOT_BY, words);
    }
    if let Team::High(_) = team
        && let Some((t, line)) = school_trust(w, b.r.role)
    {
        if t < line {
            push(f, Part::YourCase, LOST_BY, "you've lost faith in him");
        } else if t >= BELIEVE {
            push(f, Part::YourCase, -BELIEVE_BY, "you believe in him");
        }
    }
}

/// His last two finished seasons here against what the job expects: the
/// program's bar (1.5 × the last and 0.7 × the one before). Where none is
/// booked yet, at a college and a high school the review's read of what the roster should
/// have won (`Coach::recent`, 1.5 × the last and 0.7 × the one before), at
/// the NFL the owner's (the record, and half the last season against the
/// roster), in another league the record. Plus is good for him; the factor
/// counts for the boss, so it flips.
fn record(w: &World, team: Team, you: usize, here: &[facts::Season]) -> Option<(f32, String)> {
    let two: Vec<&facts::Season> = here.iter().rev().take(2).rev().collect();
    let last = *two.last()?;
    let before = (two.len() == 2).then(|| two[0]);
    let r = &w.coaches[you].recent;
    let n = r.len();
    let vs = |i: usize| if i < two.len() && i < n { r[n - 1 - i] } else { 0.0 };
    let share = |s: &facts::Season| s.wins as f64 / (s.wins + s.losses).max(1) as f64;
    let on_record = 1.6 * (share(last) - 0.5) + 0.6 * before.map_or(0.0, |b| share(b) - 0.5);
    // Against the program's bar where it keeps one (lane PB3), in win
    // shares (`review::SHARE_HEAT` marks a season).
    let booked = bar::book(w, team).map_or(&[][..], |b| &b.seasons[..]);
    let over = |s: &facts::Season| {
        booked.iter().rev().find(|m| m.year == s.year).and_then(|m| m.over()).map(|x| x / staff::review::SHARE_HEAT)
    };
    let on_bar = over(last).map(|x| 1.5 * x + 0.7 * before.and_then(over).unwrap_or(0.0));
    let read = match team {
        _ if on_bar.is_some() => on_bar.unwrap_or(0.0),
        Team::College(_) | Team::High(_) => 1.5 * vs(0) + 0.7 * vs(1),
        Team::Nfl(_) => on_record + 0.5 * vs(0),
        Team::Other(_) => on_record,
    };
    let (by, band) = if read <= -FAR_SHORT {
        (RECORD_FAR_BY, "far short of")
    } else if read <= -SHORT {
        (RECORD_BY, "short of")
    } else if read >= FAR_SHORT {
        (-RECORD_FAR_BY, "far past")
    } else if read >= SHORT {
        (-RECORD_BY, "past")
    } else {
        (0.0, "about")
    };
    let bar = match (team, before.is_some()) {
        (Team::Nfl(_), _) if on_bar.is_some() => "what this club has lived up to",
        _ if on_bar.is_some() => "what this program has lived up to",
        (Team::College(_) | Team::High(_), true) => "what his rosters should win",
        (Team::College(_) | Team::High(_), false) => "what his roster should win",
        _ => "what this job expects",
    };
    let seasons: Vec<String> = two.iter().map(|s| format!("{}-{} in {}", s.wins, s.losses, s.year)).collect();
    let went = if before.is_some() { "his teams went" } else { "his team went" };
    Some((by, format!("{went} {}: {band} {bar}", seasons.join(" and "))))
}

/// The best title under him in his last three seasons here, newest first
/// on a tie: (what it counts for him, the words).
fn title(here: &[facts::Season]) -> Option<(f32, String)> {
    let mut best: Option<(f32, String)> = None;
    for s in here.iter().rev().take(3) {
        let (by, what) = match s.note.as_str() {
            "national champions" => (TITLE_BY, "won the national title"),
            "won the Super Bowl" => (TITLE_BY, "won the Super Bowl"),
            "state champions" => (TITLE_BY, "won the state title"),
            "conference champions" => (CROWN_BY, "won the conference"),
            "lost the Super Bowl" => (CROWN_BY, "took the team to the Super Bowl"),
            _ => continue,
        };
        if best.as_ref().is_none_or(|b| by > b.0) {
            best = Some((by, format!("he {what} here in {}", s.year)));
        }
    }
    best
}

/// His last judged goals, when they were last season's or this one's: what
/// he expected and missed counts against him, a good or a special year
/// only for him (lane PB3).
fn goals(w: &World, f: &mut Vec<Factor>) {
    let Some(s) = w.folk.goals.iter().filter(|g| g.met.is_some()).map(|g| g.season).max() else { return };
    if s < w.year - 1 {
        return;
    }
    let counts = |g: &&boss::Goal| g.season == s && (g.met == Some(true) || (g.met == Some(false) && g.tier == 0));
    let judged = w.folk.goals.iter().filter(counts);
    let (met, missed) = judged.fold((0, 0), |a, g| if g.met == Some(true) { (a.0 + 1, a.1) } else { (a.0, a.1 + 1) });
    if missed > met {
        push(f, Part::YourCase, GOALS_BY, format!("he missed {missed} of his {} goals for {s}", met + missed));
    } else if missed == 0 && met >= 2 {
        push(f, Part::YourCase, -GOALS_BY, format!("he met all {met} of his goals for {s}"));
    }
}

/// His recruiting classes against the three before him, in his first three
/// seasons (the review's direction, `staff::college_review`).
fn classes(w: &World, p: usize, job: Job, f: &mut Vec<Factor>) {
    if w.year - job.since > 3 {
        return;
    }
    let Some(dir) = crate::world::class_rank::swing(&w.programs[p], job.since, w.year) else { return };
    if dir >= CLASSES {
        push(f, Part::YourCase, -CLASSES_BY, "his recruiting classes are well ahead of the ones before him");
    } else if dir <= -CLASSES {
        push(f, Part::YourCase, CLASSES_BY, "his recruiting classes have fallen behind the ones before him");
    }
}

/// A high school boss's own trust in you and the line under which his
/// verdict goes against you (`front_office::school::verdict`: the
/// principal 0.25, the athletic director 0.35; the superintendent reads as
/// the principal).
fn school_trust(w: &World, role: CastRole) -> Option<(f32, f32)> {
    let d = &w.front_office.school;
    match role {
        CastRole::Principal => Some((school::trust_of(w, &d.principal), 0.25)),
        CastRole::SchoolAd => Some((school::trust_of(w, &d.ad), 0.35)),
        CastRole::Superintendent => Some((school::trust_of(w, &d.superintendent), 0.25)),
        _ => None,
    }
}

/// His way out: the hotter names he could hire, and what it costs to fire
/// you.
fn way_out(w: &World, you: usize, team: Team, f: &mut Vec<Factor>) {
    if let Some((n, top)) = staff::hotter_names(w, you) {
        if n == 0 {
            push(f, Part::WayOut, -NAMES_BY, "no coach you could get for this job is a hotter name than him");
        } else if n >= NAMES_MANY && !top.is_empty() {
            let named: Vec<String> = top.iter().map(|&k| name_line(w, k)).collect();
            push(
                f,
                Part::WayOut,
                NAMES_BY,
                format!("you could hire a hotter name than him: {} would take this job", named.join(" or ")),
            );
        }
    }
    let deal = w.coaches[you].contract;
    match team {
        Team::College(p) => {
            if deal.is_some_and(|k| k.through > w.year) {
                let (buyout, money) = staff::fire_cost(w, p, you, w.year);
                let share = staff::fire_share(buyout, money);
                if share >= BUYOUT_BIG {
                    push(
                        f,
                        Part::WayOut,
                        -BUYOUT_BY,
                        "firing him means a buyout big enough to strain the athletic budget, boosters' money and all",
                    );
                } else if share >= BUYOUT_SOME {
                    push(f, Part::WayOut, -BUYOUT_SOME_BY, "his buyout would be a real cost to the athletic budget");
                } else if share <= BUYOUT_SMALL {
                    push(f, Part::WayOut, BUYOUT_SMALL_BY, "his buyout is small enough for the budget to pay");
                }
            }
        }
        Team::Nfl(_) => {
            if let Some(k) = deal
                && k.through - w.year >= NFL_LEFT
            {
                push(
                    f,
                    Part::Cost,
                    -NFL_LEFT_BY,
                    format!("he has {} seasons left on a deal you'd owe in full", k.through - w.year),
                );
            }
        }
        Team::High(_) => push(
            f,
            Part::WayOut,
            STIPEND_BY,
            "his coaching job is a stipend renewed year to year: letting him go costs the school nothing",
        ),
        Team::Other(_) => {}
    }
}

/// A coach as a name he'd know: his job, or the last one he held.
fn name_line(w: &World, k: usize) -> String {
    let c = &w.coaches[k];
    match (c.job, c.history.last()) {
        (Some(j), _) => format!("{}, the {} at {}", c.name, j.role.name(), market::employer_name(w, j.employer)),
        (None, Some(s)) => {
            format!(
                "{}, out of work since leaving {} as {}",
                c.name,
                market::employer_name(w, s.employer),
                role_as(s.role)
            )
        }
        (None, None) => c.name.clone(),
    }
}

fn role_as(r: Role) -> String {
    match r {
        Role::HeadCoach => "head coach".into(),
        _ => r.name().to_string(),
    }
}

/// Your way out as he sees it: an offer waiting, a job you turned down,
/// your name on your rung's market.
fn your_way_out(w: &World, you: usize, job: Job, team: Team, f: &mut Vec<Factor>) {
    if let Some(car) = w.career.as_ref() {
        let today = w.today;
        let m = &car.market;
        let offer = m
            .offers
            .iter()
            .filter(|o| o.employer != job.employer && o.until >= today)
            .max_by(|a, b| a.prestige.same_cmp(&b.prestige));
        if let Some(o) = offer {
            push(
                f,
                Part::YourWayOut,
                -OFFER_BY,
                format!("{} has offered him its {} job", market::employer_name(w, o.employer), o.role.name()),
            );
        } else if let Some(x) = m
            .passed
            .iter()
            .rev()
            .find(|x| x.0 != job.employer && m.job_since.is_none_or(|d| x.2 > d) && x.2.days_to(today) < 365)
        {
            push(
                f,
                Part::YourWayOut,
                -PASSED_BY,
                format!("he turned down the {} job at {} in the last year", x.1.name(), market::employer_name(w, x.0)),
            );
        }
    }
    let others = if matches!(team, Team::College(_) | Team::High(_)) { "schools" } else { "teams" };
    match pay::heat_place(w, you) {
        Some(p) if p < WANTED => push(
            f,
            Part::YourWayOut,
            -MARKET_BY,
            format!("his name is among the hottest head coaches: other {others} would hire him"),
        ),
        Some(p) if p >= COLD => {
            push(f, Part::YourWayOut, MARKET_BY, format!("few {others} would come after him right now"))
        }
        _ => {}
    }
}

/// What a break costs: the players close to you, your unsigned commits.
fn cost(w: &World, you: usize, team: Team, f: &mut Vec<Factor>) {
    let close: Vec<usize> = team
        .roster(w)
        .into_iter()
        .filter(|&i| bonds::step_with(w, w.people[i].player.id, Some(you)) >= Step::InHisCorner)
        .collect();
    match close.len() {
        0 => {}
        n if n >= CLOSE_MANY => push(
            f,
            Part::Cost,
            -CLOSE_BY,
            format!("{n} of his players would follow him anywhere: firing him would hit the locker room hard"),
        ),
        _ => push(f, Part::Cost, -CLOSE_FEW_BY, format!("{} would follow him anywhere", w.people[close[0]].name)),
    }
    if let Team::College(p) = team {
        let class = crate::world::front_office::college::next_class(w);
        let n = w
            .people
            .iter()
            .filter(|x| {
                x.class_of == class
                    && matches!(x.stage, crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool)
                    && x.cal.signed.is_none()
                    && x.cal.commit.is_some_and(|k| k.0 == p)
            })
            .count();
        match n {
            0 => {}
            n if n >= CLASS_COMMITS => push(
                f,
                Part::Cost,
                -COMMITS_BY,
                format!("{n} recruits are committed to his class, and a change could lose them"),
            ),
            1 => push(f, Part::Cost, -COMMIT_BY, "a recruit is committed to his class and could go with him"),
            n => push(f, Part::Cost, -COMMIT_BY, format!("{n} recruits are committed to his class")),
        }
    }
}

/// The clock: a deal that ends after this season, a seat hot long enough
/// to act on in season, the season over with the decision on his job due,
/// or past that decision until the next season starts.
fn clock(w: &World, you: usize, team: Team, now: &Now, f: &mut Vec<Factor>) {
    if !matches!(team, Team::High(_)) && w.coaches[you].contract.is_some_and(|k| k.through <= w.year) {
        push(f, Part::Clock, CLOCK_BY, "his deal ends after this season: letting it run out costs you nothing");
    }
    if now.playing && hot_seat::ripe(w, you) {
        push(
            f,
            Part::Clock,
            CLOCK_BY,
            "his seat has been hot long enough that you could make a change before the season ends",
        );
    } else if now.due {
        push(f, Part::Clock, CLOCK_BY, "his season is over and the decision on his job is due now");
    } else if now.offseason {
        let words = if now.done {
            format!(
                "the season's review is behind him: a change now would set {} back a year, so he'll be judged on the next season",
                place(team)
            )
        } else {
            format!(
                "the season hasn't started: a change now would set {} back a year, so he'll be judged on the season",
                place(team)
            )
        };
        push(f, Part::Clock, -CLOCK_BY, words);
    }
}

/// Others with a say: the fans and the press, the boosters and donors, and
/// whoever sits above or beside you.
fn say(w: &World, you: usize, team: Team, b: &Cast, f: &mut Vec<Factor>) {
    if crate::world::storylines::effects::seat_heat(w, you) >= PUBLIC_HOT {
        push(f, Part::Say, SAY_BY, "the fans and the press are calling for a change");
    }
    let trust = |c: &Cast| w.folk.mine.trust_of(c.key());
    match team {
        Team::College(p) => {
            let big =
                cast::all(w, team, CastRole::Booster).into_iter().find(|c| c.booster.as_ref().is_some_and(|x| x.big));
            if let Some(big) = big
                && let Some(t) = trust(&big)
            {
                if t <= LOST {
                    push(
                        f,
                        Part::Say,
                        SAY_BY,
                        format!("{}, the program's biggest booster, has lost faith in him", big.name),
                    );
                } else if t >= BEHIND {
                    push(
                        f,
                        Part::Say,
                        -SAY_BY,
                        format!("{}, the program's biggest booster, is firmly behind him", big.name),
                    );
                }
            }
            let (mut warm, mut cold) = (0usize, 0usize);
            for d in w.capital.donors.iter().filter(|d| d.alive() && d.home == p as u32) {
                if let Some(x) = d.bond(you as u32).filter(|x| x.met > 0) {
                    if x.warmth >= DONOR_WARM {
                        warm += 1;
                    } else if x.warmth <= DONOR_COLD {
                        cold += 1;
                    }
                }
            }
            if warm >= DONORS_MANY && warm > cold {
                push(f, Part::Say, -SAY_BY, "the big donors who know him are behind him");
            } else if cold >= DONORS_MANY && cold > warm {
                push(f, Part::Say, SAY_BY, "the big donors who know him have cooled on him");
            }
            let (role, who) = if b.r.role == CastRole::President {
                (CastRole::AthleticDirector, "your athletic director")
            } else {
                (CastRole::President, "the president")
            };
            if let Some(t) = trust(&cast::get(w, CastRef::new(team, role, 0))) {
                if t <= LOST {
                    push(f, Part::Say, SAY_BY, format!("{who} wants a change too"));
                } else if t >= BEHIND {
                    push(f, Part::Say, -SAY_BY, format!("{who} is behind him"));
                }
            }
        }
        Team::Nfl(t) if b.r.role != CastRole::Owner => {
            let hurry = hot_seat::owner_hurry(w, t);
            if hurry >= HURRY {
                push(f, Part::Say, SAY_BY, "the owner is impatient for a winner");
            } else if hurry <= PATIENT {
                push(f, Part::Say, -SAY_BY, "the owner is a patient man");
            }
        }
        Team::High(_) => {
            // The other one the verdict reads (the principal and the
            // athletic director), and the booster club's president.
            let (role, who) = if b.r.role == CastRole::SchoolAd {
                (CastRole::Principal, "the principal")
            } else {
                (CastRole::SchoolAd, "your athletic director")
            };
            if let Some((t, line)) = school_trust(w, role) {
                if t < line {
                    push(f, Part::Say, SAY_BY, format!("{who} has lost faith in him too"));
                } else if t >= BELIEVE {
                    push(f, Part::Say, -SAY_BY, format!("{who} believes in him"));
                }
            }
            let club = school::trust_of(w, &w.front_office.school.boosters.president);
            if club <= LOST {
                push(f, Part::Say, SAY_BY, "the booster club's president wants a change");
            } else if club >= BEHIND {
                push(f, Part::Say, -SAY_BY, "the booster club's president is firmly behind him");
            }
        }
        _ => {}
    }
}

/// His own needs: a boss who didn't hire you wants his own man (the
/// reviews' new athletic director, `pro::owners::not_his`).
fn needs(w: &World, job: Job, team: Team, b: &Cast, f: &mut Vec<Factor>) {
    if b.r.role != cast::boss_role(team) {
        return;
    }
    let not_his = match team {
        Team::College(_) | Team::High(_) => b.since > job.since && w.year - b.since <= 3,
        Team::Nfl(t) => crate::world::pro::owners::not_his(w, t, w.year, job.first_season()) > 0.0,
        Team::Other(_) => false,
    };
    if not_his {
        push(
            f,
            Part::Needs,
            NOT_HIS_BY,
            "you didn't hire him: you came in after he did, and the next head coach would be your own hire",
        );
    }
}

// ---------------------------------------------------------------------------
// What the read drives.

/// How your boss carries himself, by his hand and whether your job is on
/// the line, coloured by his makeup.
pub(super) fn stance(l: &Leverage, m: &Makeup) -> String {
    let base = match (l.on_the_line, l.hand) {
        (true, Hand::Strong) => {
            "His job is on the line and you hold the cards. You're plain about what has to change and by when, and you promise nothing about his future. You never belittle him or lecture him on his own trade"
        }
        (true, Hand::Even) => {
            "His job is on the line, but you don't hold every card. You're plain about where things stand, you hear him out, and you promise nothing either way. You don't threaten what you haven't decided"
        }
        (true, Hand::Weak) => {
            "His seat is hot, but the cards aren't yours: letting him go would cost you more than it fixes. You tell him what you need to see, make no threat you can't back, and look for a way through with him"
        }
        (false, Hand::Strong) => {
            "You hold the cards: you set the bar and hold him to it, without making him feel it in every sentence"
        }
        (false, Hand::Even) => "",
        (false, Hand::Weak) => {
            "He holds the better hand right now: losing him would cost you more than him. You make no threats, you work with him, and you look for what he needs within the budget"
        }
    };
    if !l.on_the_line {
        return base.to_string();
    }
    let then = if m.temper >= 14.0 {
        "Your patience is short and it can show, but you keep it on the results, never on him as a man"
    } else if m.warmth >= 14.0 {
        "You like him, which makes this harder: you say the hard part kindly, but you say it"
    } else if m.ego >= 14.0 {
        "You expect him to know who decides, without your having to say it"
    } else {
        "You keep it businesslike: the results, the goals, the next step"
    };
    format!("{base}. {then}")
}

/// No extension while your job is on the line, unless you hold the better
/// hand.
pub fn no_extension(l: &Leverage, k: AskKind) -> bool {
    k == AskKind::Extension && l.on_the_line && l.hand != Hand::Weak
}

/// His yes chance for an ask, with your hand (`folk::boss::chance_with`).
pub fn ask_share(l: &Leverage) -> f64 {
    match l.hand {
        Hand::Weak => ASK_WEAK,
        Hand::Even => 1.0,
        Hand::Strong => ASK_STRONG,
    }
}

// ---------------------------------------------------------------------------
// Respect and who he is to you.

/// Whether he was in the job when you were hired, for the one who hires.
fn hired(w: &World, him: Them) -> bool {
    let Them::Cast(r, _) = him else { return false };
    let Some(job) = makeup::your_coach(w).and_then(|c| w.coaches.get(c)).and_then(|c| c.job) else { return false };
    let team = Team::from_employer(job.employer);
    r.team == team && r.role == cast::boss_role(team) && cast::get(w, r).since <= job.since
}

/// Your boss's respect for you, in his terms (`leverage::respect_words`).
pub(super) fn respect_words(w: &World, him: Them, natural: &str) -> String {
    if stakes::your_role(w) != "head coach" {
        return format!(
            "You respect him as a coach on your staff: you're plain about what you need from him, and you never belittle him. {natural}"
        );
    }
    let coach = if hired(w, him) { "the head coach you hired" } else { "the head coach here" };
    match Team::seat(w) {
        Some(Team::College(_)) => format!(
            "You respect him as {coach} and the face of the program: you're direct about the goals, the results and the money, even when you're unhappy, and you never talk down to him or belittle him. {natural}"
        ),
        Some(Team::High(_)) => format!(
            "You respect him as {coach} and a colleague: you're direct about what the school expects and the money, and you never talk down to him or belittle him. {natural}"
        ),
        _ => format!(
            "You treat him with a professional's respect as {coach}: blunt about results and money when it's needed, never belittling, never mocking him. {natural}"
        ),
    }
}

/// Who you are to him, for the card (`stakes::to_you`): his boss who hired
/// him or came after, one of the people he answers to, or his head coach.
pub fn to_you(w: &World, him: Them) -> String {
    match him {
        Them::Coach(_) => {
            "You're his head coach: you judge his work, and you decide whether he stays on your staff".into()
        }
        Them::Cast(r, _) => {
            let team = r.team;
            if r.role == cast::boss_role(team) || matches!(r.role, CastRole::President | CastRole::Superintendent) {
                if hired(w, him) {
                    "You're his boss: you hired him, you judge his work and you decide his future".into()
                } else if r.role == cast::boss_role(team) {
                    "You're his boss: you didn't hire him, but you judge his work and you decide his future".into()
                } else {
                    "You're one of the people he answers to: you judge his work, and you have the last word on his future".into()
                }
            } else {
                "You're one of the people he answers to: you judge his work, and your word counts in his future".into()
            }
        }
        _ => "You're his boss: you judge his work and you decide his future".into(),
    }
}
