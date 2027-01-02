//! The season your boss asks for, from the program's bar (lane PB3 of
//! `docs/design/program-bar.md`): the milestones of your level's own ladder
//! (`world::bar`) nearest to where the bar sits: one he expects, one that
//! would be a good year and one that would be special. He says them in
//! words with a reason, never as a number.
//!
//! - The wins he asks for are what teams at your level win in seasons that
//!   reach your bar.
//! - In a build year (`boss::build_years`) the bar he asks by is the one a
//!   team like the one you took over reaches, until you have climbed back.
//! - Only what he expects can count against you. A good or a special year
//!   earns his trust and opens the reward talk (`boss::reward`); missing
//!   one costs nothing.
//!
//! Every size is proposed, not confirmed.

use super::Team;
use super::boss::{self, GoalKind};
use crate::world::World;
use crate::world::bar::{self, Level, RUNG_COUNT, Rung};
use crate::world::data::Division;

/// He expects the rarest milestone no further above the bar than this.
const EXPECT_REACH: f64 = 0.15;
/// A good year is the first milestone this far over the bar, and a special
/// one the first this far over the good year.
pub const GOOD_OVER: f64 = 0.25;
const SPECIAL_OVER: f64 = 0.5;

/// What a goal is to him: expected of you, a good year, or a special one.
pub const EXPECTED: u8 = 0;
pub const GOOD: u8 = 1;
pub const SPECIAL: u8 = 2;

/// What a tier is called on the lists.
pub fn tier_words(tier: u8) -> &'static str {
    match tier {
        EXPECTED => "Expected",
        GOOD => "A good year",
        _ => "A special year",
    }
}

/// A goal as it is written on a card he is played from: a good or a special
/// year is named as one, with `free` saying nobody holds you to it.
pub fn said(tier: u8, words: String, free: &str) -> String {
    match tier {
        EXPECTED => words,
        GOOD => format!("{words} (a good year; {free})"),
        _ => format!("{words} (a special year; {free})"),
    }
}

/// The season he asks for.
#[derive(Clone, Debug)]
pub struct Asks {
    /// The bar he asks by: your program's, with what you said in public on
    /// it, or lower in a build year.
    pub bar: f64,
    /// The win share a season at that bar takes.
    pub share: f64,
    /// Each rung's worth next season.
    pub worths: [Option<f64>; RUNG_COUNT],
    /// The milestones by tier.
    pub reach: [Option<Rung>; 3],
}

/// The bar your program's boss asks by for `season`, none where the team
/// keeps no bar (another league, a world with no season yet).
pub fn asks(w: &World, team: Team, season: i32) -> Option<Asks> {
    let (level, _) = bar::at(w, team)?;
    let you = w.career.as_ref().filter(|_| Team::run(w) == Some(team)).map(|c| c.coach);
    let bar = match you {
        Some(c) => bar::standing(w, team, c, season).bar,
        None => bar::book(w, team)?.bar.map(f64::from),
    }?;
    let share = bar::share_at(w, level, bar)?;
    let mut a = Asks { bar, share, worths: bar::ahead(w, level, season), reach: [None; 3] };
    if let Some(b) = boss::build_years(w, team).filter(|b| b.share < share) {
        a.share = b.share;
        a.bar = bar::mark_at(w, level, b.share).unwrap_or(bar).min(bar);
    }
    a.reach = milestones(&a.worths, a.bar, |r| open_to(w, team, r, season));
    Some(a)
}

/// The three milestones around a bar: the rarest he can expect, the first
/// that would be a good year and the first that would be special. The wins
/// goal says what he expects in wins, so only the two above it may be win
/// marks. Of milestones as rare as each other the ladder's first is named.
pub fn milestones(worths: &[Option<f64>; RUNG_COUNT], bar: f64, open: impl Fn(Rung) -> bool) -> [Option<Rung>; 3] {
    let all: Vec<(Rung, f64)> =
        (0..RUNG_COUNT).filter_map(|i| worths[i].map(|x| (Rung::of(i), x))).filter(|x| open(x.0)).collect();
    let wins = |r: Rung| matches!(r, Rung::Winning | Rung::Wins9 | Rung::Wins10 | Rung::Wins11);
    let expected = all
        .iter()
        .filter(|(r, x)| !wins(*r) && *x > 0.0 && *x <= bar + EXPECT_REACH)
        .fold(None::<(Rung, f64)>, |b, &x| if b.is_none_or(|b| x.1 > b.1) { Some(x) } else { b });
    let first = |from: f64| {
        all.iter()
            .filter(|(_, x)| *x >= from)
            .fold(None::<(Rung, f64)>, |b, &x| if b.is_none_or(|b| x.1 < b.1) { Some(x) } else { b })
    };
    let good = first(bar + GOOD_OVER);
    let special = good.and_then(|g| first(g.1 + SPECIAL_OVER));
    [expected.map(|x| x.0), good.map(|x| x.0), special.map(|x| x.0)]
}

/// Whether `team` can reach a milestone in `season` at all: an independent
/// has no conference to win, some leagues play no title game, only the FBS
/// plays bowls, and a ruling that closes the postseason closes what is won
/// there (`played_after`).
pub(crate) fn open_to(w: &World, team: Team, r: Rung, season: i32) -> bool {
    if played_after(team, r) && crate::world::infractions::arrive::closed_in(w, team, season) {
        return false;
    }
    let Team::College(p) = team else { return true };
    let prog = &w.programs[p];
    let alone = prog.conference.contains("Independent");
    match r {
        Rung::Bowl => prog.division == Division::FBS,
        Rung::TitleGame => !alone && crate::world::league_rules::has_title_game(&prog.conference, season),
        Rung::ConferenceTitle => !alone,
        _ => true,
    }
}

/// Whether a milestone is only won in the games a ruling can close: a bowl
/// or the playoffs, and at a college the conference title, whose game a
/// banned team is left out of. A high school's district title is won in its
/// regular season.
pub fn played_after(team: Team, r: Rung) -> bool {
    match r {
        Rung::Bowl | Rung::Playoffs | Rung::Round(_) | Rung::Title => true,
        Rung::TitleGame | Rung::ConferenceTitle => matches!(team, Team::College(_)),
        _ => false,
    }
}

/// A milestone as a goal: the win marks as wins (a winning season is one
/// win more than half of `games`), the postseason and the league title as
/// the goals they always were, the rest by name.
pub fn goal(level: Level, r: Rung, games: f64) -> GoalKind {
    match (r, level) {
        (Rung::Winning, _) => GoalKind::Wins((games / 2.0).floor() as u8 + 1),
        (Rung::Wins9, _) => GoalKind::Wins(9),
        (Rung::Wins10, _) => GoalKind::Wins(10),
        (Rung::Wins11, _) => GoalKind::Wins(11),
        (Rung::Bowl, _) | (Rung::Playoffs, Level::Nfl | Level::Hs(_)) => GoalKind::Postseason,
        (Rung::ConferenceTitle | Rung::DivisionTitle | Rung::DistrictTitle, _) => GoalKind::Title,
        _ => GoalKind::Reach(r),
    }
}

/// A goal as `team` plays for it: "the postseason" at a college below the
/// FBS is its division's playoff, since only the FBS plays bowls.
pub fn at_level(w: &World, team: Team, g: GoalKind) -> GoalKind {
    match (g, team) {
        (GoalKind::Postseason, Team::College(_)) if !team.plays_bowls(w) => GoalKind::Reach(Rung::Playoffs),
        _ => g,
    }
}

/// Goals set before the bar asked them by level said "go to a bowl" at every
/// college: a file that holds one gets the goal its team plays for.
pub(crate) fn after_load(w: &mut World) {
    let Some(team) = Team::run(w) else { return };
    for k in 0..w.folk.goals.len() {
        w.folk.goals[k].kind = at_level(w, team, w.folk.goals[k].kind);
    }
}

/// The milestone a goal asks for, if it is one.
pub fn rung(team: Team, g: GoalKind) -> Option<Rung> {
    use crate::calendar::Level as L;
    Some(match (g, team.level()) {
        (GoalKind::Postseason, L::College) => Rung::Bowl,
        (GoalKind::Postseason, _) => Rung::Playoffs,
        (GoalKind::Title, L::College) => Rung::ConferenceTitle,
        (GoalKind::Title, L::Nfl) => Rung::DivisionTitle,
        (GoalKind::Title, _) => Rung::DistrictTitle,
        (GoalKind::Reach(r), _) => r,
        _ => return None,
    })
}

/// How rare a milestone goal is for a season, to weigh one against another.
pub fn worth(w: &World, team: Team, g: GoalKind, season: i32) -> Option<f64> {
    let r = rung(team, at_level(w, team, g))?;
    bar::at(w, team).and_then(|(level, _)| bar::ahead(w, level, season)[r.index()])
}

/// The goals the bar asks beyond what he expects, as his meeting adds them:
/// a good year and a special one. A program with no milestone left over its
/// bar is asked for an unbeaten season, so there is always a next step.
pub fn stretch(w: &World, team: Team, season: i32, expected: &[GoalKind], games: f64) -> Vec<(GoalKind, u8)> {
    let Some((level, _)) = bar::at(w, team) else { return Vec::new() };
    let Some(a) = asks(w, team, season) else { return Vec::new() };
    let needs = expected.iter().find_map(|g| if let GoalKind::Wins(n) = g { Some(*n) } else { None }).unwrap_or(0);
    let mut out: Vec<(GoalKind, u8)> = Vec::new();
    for tier in [GOOD, SPECIAL] {
        let g = match a.reach[usize::from(tier)] {
            Some(r) => goal(level, r, games),
            None if a.bar > 1.0 => GoalKind::Unbeaten,
            None => continue,
        };
        let covered = matches!(g, GoalKind::Wins(n) if n <= needs) || expected.contains(&g);
        if !covered && !out.iter().any(|x| x.0 == g) {
            out.push((g, tier));
        }
    }
    out
}

/// A last season this far under the bar, in marks, and a new coach hears it
/// is a long job.
const FALLEN: f64 = 0.8;

/// What a job asks of its head coach, in words, for the lists and letters
/// before his boss has sat down with him: what is expected, a good year and
/// a special one, from the program's own bar. None where the team keeps no
/// bar.
pub fn expectation(w: &World, team: Team) -> Option<String> {
    let season = boss::goal_season(w, team);
    let (level, _) = bar::at(w, team)?;
    let book = bar::book(w, team)?;
    let bar = f64::from(book.bar?);
    let worths = bar::ahead(w, level, season);
    let games = boss::goal_games(w, team);
    let say = |r: Rung| match r {
        Rung::Winning => "have a winning season".to_string(),
        _ => goal(level, r, games).words(team.level()),
    };
    let open = |r: Rung| open_to(w, team, r, season);
    let floor = (0..RUNG_COUNT)
        .filter_map(|i| worths[i].map(|x| (Rung::of(i), x)))
        .filter(|&(r, x)| x > 0.0 && x <= bar + EXPECT_REACH && open(r))
        .fold(None::<(Rung, f64)>, |b, x| if b.is_none_or(|b| x.1 > b.1) { Some(x) } else { b });
    let floor = floor.map_or(format!("compete every week and bring the {} along", team.house()), |x| say(x.0));
    let who = if matches!(team, Team::Nfl(_)) { "The owner expects" } else { "The school expects" };
    let mut out = format!("{who} you to {floor}.");
    match milestones(&worths, bar, open) {
        [_, Some(g), Some(s)] => {
            out.push_str(&format!(" A good year would be to {}, a special one to {}.", say(g), say(s)))
        }
        [_, Some(g), None] => out.push_str(&format!(" A good year would be to {}.", say(g))),
        _ => {}
    }
    if book.seasons.last().is_some_and(|m| f64::from(m.mark) < bar - FALLEN) {
        out.push_str(" They know it takes a few years to get back there.");
    }
    Some(out)
}

/// Where the program's bar stands in its conference, 1 the highest, and how
/// many of the conference keep one.
pub fn conference_rank(w: &World, p: usize) -> Option<(usize, usize)> {
    let of = |q: usize| w.bars.college.get(q).and_then(|b| b.bar);
    let mine = of(p)?;
    let conf = &w.programs[p].conference;
    let mates: Vec<f32> =
        w.programs.iter().filter(|q| &q.conference == conf && q.id != p).filter_map(|q| of(q.id)).collect();
    Some((1 + mates.iter().filter(|&&b| b > mine).count(), 1 + mates.len()))
}

/// How many of the team's last five seasons did what a goal asks, and how
/// many it has, as played: vacated wins still count.
fn done(w: &World, team: Team, g: GoalKind) -> Option<(usize, usize)> {
    let year = boss::goal_season(w, team);
    let seasons: Vec<(u32, Vec<Rung>)> = match team {
        Team::College(p) => w.programs[p]
            .seasons
            .iter()
            .map(|s| (s.year, s.wins + s.vacated, bar::reached_college(s)))
            .collect::<Vec<_>>(),
        Team::Nfl(t) => {
            w.nfl_seasons.iter().filter(|s| s.team == t).map(|s| (s.year, s.wins, bar::reached_nfl(s))).collect()
        }
        Team::High(h) => {
            w.high_schools[h].seasons.iter().map(|s| (s.year, s.wins + s.vacated, bar::reached_hs(s))).collect()
        }
        Team::Other(_) => return None,
    }
    .into_iter()
    .filter(|s| s.0 < year && s.0 >= year - 5)
    .map(|s| (s.1, s.2))
    .collect();
    if seasons.len() < 3 {
        return None;
    }
    let hit = |s: &(u32, Vec<Rung>)| match g {
        GoalKind::Wins(n) => s.0 >= u32::from(n),
        _ => rung(team, at_level(w, team, g)).is_some_and(|r| s.1.contains(&r)),
    };
    Some((seasons.iter().filter(|s| hit(s)).count(), seasons.len()))
}

fn count(n: usize) -> &'static str {
    ["none", "one", "two", "three", "four", "five"][n.min(5)]
}

/// Why he asks for a milestone or a win mark at its tier, from what the
/// program has done lately; none where no season stands behind it.
pub fn why(w: &World, team: Team, g: GoalKind, tier: u8) -> Option<String> {
    if g == GoalKind::Unbeaten {
        return Some("You've done nearly everything else here. Nobody forgets an unbeaten year.".into());
    }
    let (k, n) = done(w, team, g)?;
    let of = format!("{} of the last {} years", count(k), count(n));
    Some(match (tier, k) {
        (EXPECTED, 0) => "Programs with what we have get there. It's time we did.".into(),
        (EXPECTED, _) if k == n => format!("We've done it {} years running. Here that's the least of it.", count(n)),
        (EXPECTED, _) => format!("We did it in {of}. People here count on it now."),
        (GOOD, 0) => format!("We haven't done it in {} years. I'd call that a good one.", count(n)),
        (GOOD, _) => format!("We did it in {of}. That's a good year here."),
        (_, 0) => format!("Nobody here has seen it in {} years. That would be special.", count(n)),
        _ => format!("Only {of} went that far. That's a special year anywhere."),
    })
}
