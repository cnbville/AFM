//! The hot seat, one store for every head coach at every level (logic lane
//! L3, "the hot seat is read seven ways"). Before it, the players' and
//! recruits' questions, a game's stakes, the college in-season firings, the
//! NFL's late-season games, the press, the hot-seat story and the NFL
//! owner each worked the seat out for themselves, so the press could ask
//! about a seat the boss didn't have and a recruit could ask whether you
//! were staying while no story ran.
//!
//! Now a seat is stored (`Staffs::seats`) and every reader asks `on`:
//!
//! - **In season** the boss reads his head coach on the games played so far
//!   (`read`, the NFL owner's read since 2026-11-25, now for every level):
//!   the record with the benefit of the doubt he gives a man he hired,
//!   against what the roster should have won, and the coach's own last
//!   season. The seat goes hot in public at `SEAT_HOT` and cools at
//!   `SEAT_COOL`: NFL Mondays (`midseason::nfl_week`), college Sundays
//!   (`staff::in_season_firings`), high school Mondays
//!   (`midseason::hs_week`).
//! - **After the season** a head coach his boss kept after a firing chance
//!   of `SEAT_CARRY` or more, or on a prove-it year, carries the seat into
//!   the next season; under it the boss has backed him and the seat ends
//!   (`carry`, from `nfl_firing`, `college_review` and `hs_review`).
//! - **A firing in season** needs a seat public for `SEAT_NOTICE` days
//!   (`ripe`) at every level.
//! - A seat ends with the job (`clear`, from `staff::leave`).
//!
//! The boss's hurry is one store per boss: an NFL owner's patience
//! (`Owner::patience`, the GM's reads use the same), a college athletic
//! director's (`AthleticDirector::patience`); a high school principal has
//! none drawn, so he reads at the middle.
//!
//! Every size is proposed, not confirmed.

use super::{World, college_news, ordinal, story};
use crate::rng::clamp;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::folk::staffing::{Seat, SeatAt};
use crate::world::front_office::market;
use crate::world::led;
use crate::world::news::NewsKind;

/// The benefit of the doubt a boss gives his head coach, in games of .500
/// football added to the record he reads, by the coach's season in the job
/// (first, second, later), for a 17-game season: he hired the man, so a
/// season has to go wrong for a long time before it reads as the coach
/// (NFL 2008-24: 3 of 36 in-season firings came in a first season, none
/// before game 11; 6 in a second; 27 later). A shorter season scales it
/// (`Season::scale`). A boss in a hurry gives less.
pub(crate) const BENEFIT: [f64; 3] = [12.0, 8.0, 3.0];
/// The read where talk of the head coach's job starts: the seat is hot.
pub(crate) const SEAT_HOT: f64 = 0.25;
/// The read where it stops again.
pub(crate) const SEAT_COOL: f64 = 0.12;
/// The firing chance a kept head coach survived from which he starts the
/// next season on the hot seat.
pub(crate) const SEAT_CARRY: f64 = 0.2;
/// Days a seat is public before the boss can act on it.
pub(crate) const SEAT_NOTICE: i32 = 7;
/// Games a college and a high school regular season run, for the benefit
/// of the doubt and a second season's look back.
const COLLEGE_GAMES: f64 = 12.0;
const HS_GAMES: f64 = 10.0;

/// Head coach `c`'s seat in his job today, if he is on it.
pub fn seat(w: &World, c: usize) -> Option<&Seat> {
    let job = w.coaches.get(c)?.job?;
    if job.role != Role::HeadCoach {
        return None;
    }
    w.folk.staff.seats.iter().find(|x| x.coach as usize == c && x.employer() == job.employer)
}

/// Whether head coach `c` is on the hot seat: the one answer for the
/// players, recruits, the press, the stories, a game's stakes and his boss.
pub fn on(w: &World, c: usize) -> bool {
    seat(w, c).is_some()
}

/// Whether head coach `c`'s job past this season is in doubt: his seat is
/// hot, or he is your interim head coach before the athletic director's
/// call (summer start, question 2; `interim::is_interim`). What a
/// coach's security reads (a recruit's "your job" and years here, a
/// player's question about next year, a long promise's doubt, the staff's
/// win-now lean), where the hot seat's own story and the boss's firings
/// read `on`.
pub fn unsure(w: &World, c: usize) -> bool {
    on(w, c) || super::interim::is_interim(w, c)
}

/// Whether program `p`'s head coach's job past this season is in doubt.
pub(crate) fn program_unsure(w: &World, p: usize) -> bool {
    w.programs.get(p).and_then(|x| x.head_coach).is_some_and(|c| unsure(w, c))
}

/// The seat has been public long enough for his boss to act on it.
pub(crate) fn ripe(w: &World, c: usize) -> bool {
    seat(w, c).is_some_and(|x| x.since.days_to(w.today) >= SEAT_NOTICE)
}

/// Whether program `p`'s head coach is on the hot seat.
pub(crate) fn program_on(w: &World, p: usize) -> bool {
    w.programs.get(p).and_then(|x| x.head_coach).is_some_and(|c| on(w, c))
}

/// How a head coach reads his own seat, 0 (safe) to 1: his last two
/// seasons against what was expected (1.5 × the last and 0.7 × the one
/// before, falling to -0.3), and 1 once it has gone hot in public or while
/// he is an interim playing for the job (`unsure`). What he
/// weighs an offer by (`staff::weigh_offer`) and what an AI man's week
/// carries (`folk::coach_life`).
pub(crate) fn feel(w: &World, c: usize) -> f64 {
    if unsure(w, c) {
        return 1.0;
    }
    let r = &w.coaches[c].recent;
    let n = r.len();
    let last = if n >= 1 { r[n - 1] } else { 0.0 };
    let before = if n >= 2 { r[n - 2] } else { 0.0 };
    clamp(-(1.5 * last + 0.7 * before) / 0.3, 0.0, 1.0)
}

/// An NFL owner's hurry, 0.6 (patient) to 1.4, from his patience (0-1),
/// the same store the GM's firings read (`pro::office`).
pub(crate) fn owner_hurry(w: &World, t: usize) -> f64 {
    let patience = w.clubs.get(t).map_or(0.5, |c| c.office.owner.patience);
    clamp(1.0 - 0.48 * (patience - 0.5), 0.6, 1.4)
}

/// A college athletic director's hurry from his patience (1-20), on the
/// same span.
pub(crate) fn ad_hurry(w: &World, p: usize) -> f64 {
    let patience = w.programs[p].ad.as_ref().map_or(10.0, |a| a.patience);
    clamp(1.0 - 0.03 * (patience - 10.0), 0.6, 1.4)
}

/// A season so far, as the boss reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Season {
    /// Wins, ties as half.
    pub won: f64,
    pub games: f64,
    /// The wins the roster should have by now.
    pub expect: f64,
    /// His season in the job, 1 in his first (`Job::season_no`).
    pub nth: i32,
    /// The team's share last season.
    pub last: f64,
    /// Games last season ran.
    pub played: f64,
    /// `BENEFIT` × this for the level's season length.
    pub scale: f64,
    /// The boss's hurry.
    pub hurry: f64,
    /// How far a new NFL owner reads a coach he found as a veteran, 0 to 1
    /// (`pro::owners::not_his`, logic lane L1); 0 at the other levels.
    pub fresh: f64,
}

/// The boss's read of his head coach on the games played so far. The
/// record counts with `BENEFIT` games of .500 football beside it, so four
/// games say little about a man in his first season and a lot about one in
/// his fourth; last season counts only when it was his, and a first season
/// softer. The seat goes hot at `SEAT_HOT`.
pub(crate) fn read(s: Season) -> f64 {
    let doubt = |i: usize| BENEFIT[i] * s.scale / s.hurry;
    // A new owner gives a coach he found no more grace than a veteran's.
    let grace = doubt((s.nth - 1).clamp(0, 2) as usize);
    let benefit = grace + s.fresh * (doubt(2) - grace);
    let n = s.games + benefit;
    let held = (s.won + 0.5 * benefit) / n;
    // Last season counts when it was his, and a first season as the boss
    // read it then: with the benefit of the doubt beside its games.
    let his_last = match s.nth {
        ..=1 => 0.5,
        2 => 0.5 + (s.last - 0.5) * s.played / (s.played + doubt(0)),
        _ => s.last,
    };
    1.2 * (0.5 - held) - 0.8 * (s.won - s.expect) / n + 0.4 * (0.5 - his_last)
}

fn share(wins: u32, losses: u32) -> f64 {
    if wins + losses == 0 { 0.5 } else { wins as f64 / (wins + losses) as f64 }
}

/// A college program's season so far, as its athletic director reads it.
fn college_season(w: &World, p: usize, c: usize) -> Option<Season> {
    // The games he led: a stand-in's aren't his to answer for (`led`).
    let e = Employer::College(p);
    let t = led::own(w, e, c);
    let nth = w.coaches[c].job.map_or(1, |j| j.season_no(w.year));
    let last = w.programs[p].seasons.iter().rev().find(|s| s.year < w.year).map_or(0.5, |s| {
        let (wins, losses) = led::judged(w, e, s.year, c, s.wins, s.losses);
        share(wins, losses)
    });
    Some(Season {
        won: t.won(),
        games: t.games() as f64,
        expect: t.expected,
        nth,
        last,
        played: COLLEGE_GAMES,
        scale: COLLEGE_GAMES / 17.0,
        hurry: ad_hurry(w, p),
        fresh: 0.0,
    })
}

/// A high school's season so far, as its principal reads it.
fn hs_season(w: &World, s: usize, c: usize) -> Option<Season> {
    let e = Employer::HighSchool(s);
    let t = led::own(w, e, c);
    let nth = w.coaches[c].job.map_or(1, |j| j.season_no(w.year));
    let last = w.high_schools[s].seasons.iter().rev().find(|x| x.year < w.year).map_or(0.5, |x| {
        let (wins, losses) = led::judged(w, e, x.year, c, x.wins, x.losses);
        share(wins, losses)
    });
    Some(Season {
        won: t.won(),
        games: t.games() as f64,
        expect: t.expected,
        nth,
        last,
        played: HS_GAMES,
        scale: HS_GAMES / 17.0,
        hurry: 1.0,
        fresh: 0.0,
    })
}

/// "3-8" or "3-8-1".
pub(crate) fn record_text(wins: u32, losses: u32, ties: u32) -> String {
    if ties > 0 { format!("{wins}-{losses}-{ties}") } else { format!("{wins}-{losses}") }
}

/// The team's name and the boss's title.
fn who(w: &World, e: Employer) -> (String, &'static str) {
    match e {
        Employer::Nfl(t) => (w.nfl[t].name.to_string(), "owner"),
        Employer::College(p) => (w.programs[p].name(w.options.names).to_string(), "athletic director"),
        Employer::HighSchool(s) => (w.school_name(s).to_string(), "principal"),
        Employer::Other(_) => (String::new(), "owner"),
    }
}

fn at(e: Employer) -> Option<(SeatAt, u32)> {
    match e {
        Employer::Nfl(t) => Some((SeatAt::Nfl, t as u32)),
        Employer::College(p) => Some((SeatAt::College, p as u32)),
        Employer::HighSchool(s) => Some((SeatAt::HighSchool, s as u32)),
        Employer::Other(_) => None,
    }
}

/// Whether the world's news carries a seat at this employer: every NFL
/// club and the FBS (proposed, not confirmed; smaller seats are the hot-seat
/// story's and your inbox's).
fn in_the_news(w: &World, e: Employer) -> bool {
    match e {
        Employer::Nfl(_) => true,
        Employer::College(p) => w.programs[p].division == Division::FBS,
        _ => false,
    }
}

fn news(w: &mut World, e: Employer, c: usize, text: String) {
    if !w.recording || !in_the_news(w, e) {
        return;
    }
    match e {
        Employer::Nfl(t) => {
            let item = story(w, NewsKind::CoachSeat, None, Some(t), &[c], text);
            w.news.push(item);
        }
        Employer::College(p) => college_news(w, p, &[c], NewsKind::CoachSeat, text),
        _ => {}
    }
}

/// The NFL's verb for a club's name, and a school's.
fn are(e: Employer) -> &'static str {
    if matches!(e, Employer::Nfl(_)) { "are" } else { "is" }
}

/// When the boss acts: NFL and high school Mondays, college Sundays.
fn day(e: Employer) -> &'static str {
    if matches!(e, Employer::College(_)) { "Sunday" } else { "Monday" }
}

/// The seat goes hot: the talk about his job is public from today, and the
/// boss can act from a week on. You hear it from the boss himself.
pub(crate) fn warm(w: &mut World, c: usize, e: Employer, record: &str, nth: i32) {
    let Some((at, team)) = at(e) else { return };
    let today = w.today;
    w.folk.staff.seats.retain(|x| x.coach as usize != c);
    w.folk.staff.seats.push(Seat { team, coach: c as u32, since: today, carried: false, at });
    let (name, boss) = who(w, e);
    let nth = ordinal(nth.max(1) as u32);
    let text = format!(
        "{} {} {record}, and head coach {} is on the hot seat in his {nth} season: the {boss} is said to be weighing a change.",
        the(e, &name),
        are(e),
        w.coaches[c].name
    );
    news(w, e, c, text);
    if market::is_you(w, c) {
        let text = match e {
            Employer::Nfl(_) => format!(
                "The {name}'s owner called you up to his suite: {record} is not what he hired you for, and he said the results have to change. Your seat is hot, and the papers have it. He can make a change any Monday from next week on."
            ),
            _ => format!(
                "{name}'s {boss} called you in: {record} is not what you were hired for, and the results have to change. Your seat is hot, and the papers have it. A change can come any {} from next week on.",
                day(e)
            ),
        };
        market::seat_word(w, text);
    }
}

/// The team steadied: the talk dies down.
pub(crate) fn cool(w: &mut World, c: usize, e: Employer, record: &str) {
    w.folk.staff.seats.retain(|x| x.coach as usize != c);
    let (name, boss) = who(w, e);
    let text = format!(
        "{} have steadied at {record}: the talk about head coach {}'s job has quieted.",
        the(e, &name),
        w.coaches[c].name
    );
    let text = if matches!(e, Employer::Nfl(_)) { text } else { text.replacen(" have ", " has ", 1) };
    news(w, e, c, text);
    if market::is_you(w, c) {
        let text = match e {
            Employer::Nfl(_) => format!(
                "The {name} are {record} and the talk about your job has quieted. The owner is off your back for now."
            ),
            _ => format!(
                "{name} is {record} and the talk about your job has quieted. The {boss} is off your back for now."
            ),
        };
        market::seat_word(w, text);
    }
}

/// "The Bears" for a club, "Alabama" for a school.
fn the(e: Employer, name: &str) -> String {
    if matches!(e, Employer::Nfl(_)) { format!("The {name}") } else { name.to_string() }
}

/// After the season, for a head coach his boss kept: `p` is the firing
/// chance he just survived (1 for a prove-it year). From `SEAT_CARRY` he
/// starts the next season on the hot seat, in public from today, so his
/// boss can act from the first week he may; under it the boss has backed
/// him and any seat from this season is over. `told`: the news already
/// has it (a prove-it extension).
pub(crate) fn carry(w: &mut World, c: usize, e: Employer, p: f64, told: bool) {
    let Some((at, team)) = at(e) else { return };
    let was = on(w, c);
    w.folk.staff.seats.retain(|x| x.coach as usize != c);
    let (name, boss) = who(w, e);
    if p < SEAT_CARRY {
        if was && market::is_you(w, c) {
            let text = match e {
                Employer::Nfl(_) => format!(
                    "The {name}'s owner is keeping you, and he has told the building so. The talk about your job is over."
                ),
                _ => format!("{name} is keeping you, and the {boss} has said so. The talk about your job is over."),
            };
            market::seat_word(w, text);
        }
        return;
    }
    let today = w.today;
    w.folk.staff.seats.push(Seat { team, coach: c as u32, since: today, carried: true, at });
    let next = w.coaches[c].job.map_or(2, |j| j.season_no(w.year) + 1);
    let nth = ordinal(next.max(1) as u32);
    if !told {
        let keep = if matches!(e, Employer::Nfl(_)) { "keep" } else { "keeps" };
        let text = format!(
            "{} {keep} head coach {} for a {nth} season, but the {boss} says the results have to change: he starts it on the hot seat.",
            the(e, &name),
            w.coaches[c].name
        );
        news(w, e, c, text);
    }
    if market::is_you(w, c) {
        let text = match e {
            Employer::Nfl(_) => format!(
                "The {name}'s owner is keeping you for a {nth} season, but it was close, and he told you the results have to change. You start it on the hot seat: he can make a change during the season, from the Monday after week 4."
            ),
            _ => format!(
                "{name} is keeping you for a {nth} season, but it was close, and the {boss} told you the results have to change. You start it on the hot seat: a change can come during the season."
            ),
        };
        market::seat_word(w, text);
    }
}

/// His seat ends with the job (`staff::leave`).
pub(crate) fn clear(w: &mut World, c: usize) {
    w.folk.staff.seats.retain(|x| x.coach as usize != c);
}

/// The college Sundays (weeks 4-10, before that day's firings): each
/// athletic director reads his head coach on the season so far, and the
/// seat goes hot or cools. An interim isn't read; neither is a head
/// coach before his fourth game.
pub(crate) fn college_week(w: &mut World) {
    let Some(cs) = w.college.as_ref() else { return };
    if !cs.started || cs.finished {
        return;
    }
    let mut warmed = Vec::new();
    let mut cooled = Vec::new();
    for p in 0..w.programs.len() {
        let prog = &w.programs[p];
        if prog.sideline.is_some() {
            continue;
        }
        let Some(c) = prog.head_coach else { continue };
        let Some(s) = college_season(w, p, c) else { continue };
        if s.games < 4.0 {
            continue;
        }
        let r = led::own(w, Employer::College(p), c);
        let record = record_text(r.wins, r.losses, 0);
        let bad = read(s);
        match on(w, c) {
            true if bad < SEAT_COOL => cooled.push((c, p, record, s.nth)),
            false if bad >= SEAT_HOT => warmed.push((c, p, record, s.nth)),
            _ => {}
        }
    }
    for (c, p, record, nth) in warmed {
        warm(w, c, Employer::College(p), &record, nth);
    }
    for (c, p, record, _) in cooled {
        cool(w, c, Employer::College(p), &record);
    }
}

/// A high school Monday (before that day's firings): each principal reads
/// his head coach on the season so far. Your own school answers to your
/// boss's trust the same way: the seat is a read, the verdict stays the
/// school's (`front_office::school`).
pub(crate) fn hs_week(w: &mut World) {
    let Some(hs) = w.hs_season.as_ref() else { return };
    let mut warmed = Vec::new();
    let mut cooled = Vec::new();
    for (s, t) in hs.results.iter().enumerate() {
        if t.games() < 4 {
            continue;
        }
        let Some(c) = w.high_schools.get(s).and_then(|x| x.coach) else { continue };
        let Some(season) = hs_season(w, s, c) else { continue };
        if season.games < 4.0 {
            continue;
        }
        let bad = read(season);
        let own = led::own(w, Employer::HighSchool(s), c);
        let record = record_text(own.wins, own.losses, 0);
        match on(w, c) {
            true if bad < SEAT_COOL => cooled.push((c, s, record)),
            false if bad >= SEAT_HOT => warmed.push((c, s, record, season.nth)),
            _ => {}
        }
    }
    for (c, s, record, nth) in warmed {
        warm(w, c, Employer::HighSchool(s), &record, nth);
    }
    for (c, s, record) in cooled {
        cool(w, c, Employer::HighSchool(s), &record);
    }
}
