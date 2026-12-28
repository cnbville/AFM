//! The firing read on the program's bar (lane PB2 of
//! `docs/design/program-bar.md`): a head coach's season is judged against
//! the bar his program has lived up to, not his roster's record alone.
//!
//! - **Heat** is the season's shortfall under the bar that his goodwill bank
//!   doesn't cover (`bar::judged`): the same for every coach at that program
//!   and bar. A thin roster that wins lowers it, a stacked roster that loses
//!   raises it, at a smaller size than the bar (`ROSTER`).
//! - **The firing read** is a second read on top: the boss's chance to make
//!   the change, from the heat, his season in the job, his titles here
//!   (legacy), the big games (a win over a ranked team, the rival game) and
//!   progress in his first three seasons. Its sizes are a logistic fit on
//!   real FBS head coaches still in the job after the regular season,
//!   2010-2025 (`data/real-world/coach_heat.json`, `fit_after_the_season`).
//!   The boss's hurry, a new boss, the buyout and the level then act on the
//!   chance as before. The NFL and high schools read their own ladders on
//!   the same fit, each with its own shift.
//!
//! Every size not from the fit is proposed, not confirmed.

use super::super::World;
use super::super::bar::{self, Level, Rung};
use super::super::coach::{Employer, Job};
use super::super::college::PollKind;
use super::super::data::Division;
use super::super::high_school::HsSeason;
use super::super::led;
use super::super::nfl_year::NflTeamSeason;
use super::super::program::ProgramSeason;
use super::super::schedule::GameKind;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::folk::Team;

/// The heat's bend: the fit reads 1 - e^(-heat / 0.4), so heat past about
/// one rung adds little (real FBS: 27% forced out at 0.5-1, 28% at 1.5-2).
pub const HEAT_SCALE: f64 = 0.4;
/// The fit's terms (`coach_heat.json`, `fit_after_the_season`: 1,690
/// seasons, 85 forced out after the regular season).
pub const INTERCEPT: f64 = -2.976;
pub const HEAT: f64 = 1.992;
pub const SEASON_1: f64 = -2.728;
pub const SEASON_2: f64 = -1.247;
pub const LEGACY: f64 = -1.702;
pub const BEAT_RANKED: f64 = -0.859;
pub const RANKED_LOSSES: f64 = 0.201;
pub const RIVAL_LOST: f64 = -0.024;
pub const RIVAL_WON: f64 = -0.451;
/// On his win share's gain over last season (held to 0.3, over 0.3),
/// weighed 1, 2/3 and 1/3 in his first three seasons.
pub const PROGRESS: f64 = -0.326;
/// The rest of progress a boss can see (the margin season on season, close
/// losses against blowouts, his classes against the three before him and
/// the roster against the one he inherited), on their mean (-1 to 1) with
/// the same weights (proposed, not confirmed).
pub const PROGRESS_SEEN: f64 = -0.6;
/// What he had: heat per share of the season won over (or under) what the
/// roster should have won (proposed, not confirmed). The bar is about 4 a
/// share (`SHARE_HEAT`), so the roster counts at under half its size.
pub const ROSTER: f64 = 1.5;
/// A share of a season's wins in heat, for the reads kept in shares (the
/// boss's trust, the stories, a new owner): from
/// .500 to .750 is about one mark (a winning season 0.87 to 9 wins 1.85).
pub const SHARE_HEAT: f64 = 4.0;
/// A title here fades 5% a year in the legacy shield, never under half
/// (proposed, not confirmed).
pub const LEGACY_FADE: f64 = 0.95;
pub const LEGACY_FLOOR: f64 = 0.5;
/// The NFL's shift on the fit's intercept: sized on a world so it forces out
/// as many head coaches a season as it did before the bar (proposed, not
/// confirmed).
pub const NFL_SHIFT: f64 = 0.75;
/// The high schools' shift: sized on the full-size seed 661 world, so about
/// 8% of the schools let their head coach go a year and, with the men who
/// leave on their own (`teachers`) or for another job, about 22% fill the
/// job (real 15% to 24% by state, `hs_coach_changes.json`; proposed, not
/// confirmed). Never size it on a small world: at scale 0.02 a state has a school or two a classification,
/// so most win the state title every year and are never fired (it read 1.0
/// there, twice the firings).
pub const HS_SHIFT: f64 = 0.2;
/// A college level below the FBS on this share of the FBS's readiness to
/// let a head coach go after the season, fired or not renewed at the end of
/// his deal (an expiring deal is the same draw): less money rides on the
/// season, fewer people watch it, and a Division III coach is often on the
/// faculty. Sized on the seed 701 world
/// (the stand-in's luck at 2.5, every program playing) so each level's
/// after-the-season share meets real's (`coach_firings_lower.json`,
/// Wikipedia's season pages against CFBD's team counts): the FCS 6.0% a
/// season, Division II 3.8%, the NAIA 2.1%, Division III 1.2%. Junior
/// colleges have no real table and take the NAIA's (proposed, not
/// confirmed). Measured again on seed 829 once the review stopped reading
/// six wins as a bowl below the FBS (a review's chance on average 5.98%,
/// 3.63%, 1.82% and 0.58%): the sizes hold.
pub const FCS_SHARE: f64 = 0.85;
pub const D2_SHARE: f64 = 0.42;
pub const NAIA_SHARE: f64 = 0.2;
pub const D3_SHARE: f64 = 0.06;
pub const JUCO_SHARE: f64 = NAIA_SHARE;
/// The same readiness on the season's own Sundays (`staff::in_season_firings`),
/// sized on the same table's in-season shares: the FCS 1.3% a season,
/// Division II 0.8%, the NAIA 0.4%, Division III 0.7% (proposed, not
/// confirmed).
pub const FCS_IN_SEASON: f64 = 0.22;
pub const SMALL_IN_SEASON: f64 = 0.1;
/// The athletic director's read error: heat per share of a season he
/// misreads (his judgement's 0.02-0.1 of a season; proposed, not confirmed).
pub const ERROR_HEAT: f64 = 2.0;
/// A season under the bar, in the read: a vote of confidence and a prove-it
/// year are read from here (the old read's 0.03 of a season under, in heat;
/// proposed, not confirmed).
pub const UNDER_READ: f64 = 0.12;
/// The last-chance season: a coach kept after a season under the bar is
/// judged harder on the next one, on the heat that season left times this
/// one's (both on the fit's bend). Fitted on top of the shipped fit, on real
/// FBS head coaches five seasons or more in the job at the down year and
/// kept after it, 2010-2025 (`coach_heat.json`, `last_chance`: 0.98 ± 0.6).
/// Real: of those kept after heat of 0.5 or more, 23% were forced out after
/// a second season under the bar (6 of 26), 0 of 15 after one at or over
/// it; of those whose goodwill or titles here covered the down year, 8%
/// (4 of 48). Read only in a prove-it year (the college vote of confidence).
pub const PROVE_IT: f64 = 0.977;
/// A new athletic director in his first three seasons who didn't hire the
/// coach (proposed, not confirmed: the old read's 0.03 off the bar).
pub const NEW_AD: f64 = 1.3;

/// One review's read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Read {
    /// The season's mark (so far, at the college and NFL reviews).
    pub mark: f64,
    /// The program's bar before the season (none for a program's first).
    pub bar: Option<f64>,
    /// His goodwill bank before it.
    pub bank: f64,
    /// The shortfall the bank didn't cover.
    pub heat: f64,
    /// The shortfall the bank did cover: the heat his goodwill here took
    /// off this season.
    pub covered: f64,
    /// The heat after what he had, the boss's own reads and his error.
    pub read: f64,
    /// Those reads beside the heat (what he had, the boss's other reads and
    /// his error), in heat, before the read's floor at 0.
    pub beside: f64,
    /// His season in the job (1 = the first).
    pub season_no: i32,
    /// His titles here, 0-1.
    pub legacy: f64,
    pub beat_ranked: bool,
    pub ranked_losses: bool,
    pub rival: Option<bool>,
    /// Win share over last season's.
    pub gain: f64,
    /// The rest of progress, -1 to 1.
    pub seen: f64,
    /// A new owner who didn't hire him, 0-1: he gives the coach he found no
    /// first-season grace (`pro::owners::not_his`).
    pub fresh: f64,
    /// On a prove-it year, the heat the season he was backed after left, on
    /// the fit's bend (1 - e^(-heat / 0.4)); 0 otherwise.
    pub pressed: f64,
}

impl Read {
    /// How far the season stands over (+) or under (-) the bar at the
    /// review, in marks (none without a bar).
    pub fn over(&self) -> Option<f64> {
        self.bar.map(|b| self.mark - b)
    }

    /// The fit's chance before the boss, the level and the buyout.
    pub fn chance(&self, shift: f64) -> f64 {
        let weight = match self.season_no {
            ..=1 => 1.0,
            2 => 2.0 / 3.0,
            3 => 1.0 / 3.0,
            _ => 0.0,
        };
        let hot = 1.0 - (-self.read.max(0.0) / HEAT_SCALE).same_exp();
        let mut z = INTERCEPT + shift + HEAT * hot + PROVE_IT * self.pressed * hot;
        z += (1.0 - self.fresh)
            * match self.season_no {
                ..=1 => SEASON_1,
                2 => SEASON_2,
                _ => 0.0,
            };
        z += LEGACY * self.legacy;
        if self.beat_ranked {
            z += BEAT_RANKED;
        }
        if self.ranked_losses {
            z += RANKED_LOSSES;
        }
        z += match self.rival {
            Some(true) => RIVAL_WON,
            Some(false) => RIVAL_LOST,
            None => 0.0,
        };
        z += weight * (PROGRESS * clamp(self.gain, -0.3, 0.3) / 0.3 + PROGRESS_SEEN * self.seen);
        1.0 / (1.0 + (-z).same_exp())
    }

    /// The read: the heat after what he had (wins over the roster's
    /// expectation as a share of the season), the boss's other reads in
    /// shares, and the boss's error, in heat.
    fn settle(&mut self, roster: f64, push: f64, error: f64) {
        self.beside = -ROSTER * roster + SHARE_HEAT * push + error;
        self.read = (self.heat + self.beside).max(0.0);
    }

    /// The same season read as if he had built nothing here: no titles in
    /// the legacy shield and an empty goodwill bank, so the whole shortfall
    /// under the bar is heat. The gap between its chance and the real one
    /// is what his record with this program bought him, counted once: the
    /// vote of confidence reads it (`staff::college_review`).
    pub fn without_goodwill(&self) -> Read {
        let heat = self.heat + self.covered;
        Read { legacy: 0.0, bank: 0.0, heat, covered: 0.0, read: (heat + self.beside).max(0.0), ..*self }
    }
}

/// The heat a season leaves at its bar and bank, and the shortfall the bank
/// covered (none without a bar).
fn heat_of(standing: bar::Standing, mark: f64) -> (f64, f64) {
    standing.bar.map_or((0.0, 0.0), |b| {
        let heat = bar::judged(b, standing.bank, mark).0;
        (heat, bar::judged(b, 0.0, mark).0 - heat)
    })
}

/// A title's weight in the legacy shield, `ago` seasons on.
fn faded(ago: i32) -> f64 {
    LEGACY_FADE.same_powi(ago.max(0)).max(LEGACY_FLOOR)
}

/// What coach `c`'s titles with `team` before season `year` are worth to him
/// there, 0-1, each fading to half: a national title, a Super Bowl or a
/// state title counts 2, a conference title or a Super Bowl lost 1, and 2
/// is the most. 0 for a man without that job.
pub(crate) fn legacy(w: &World, team: Team, c: usize, year: i32) -> f64 {
    let Some(first) = w.coaches[c].job.filter(|j| Team::from_employer(j.employer) == team).map(|j| j.first_season())
    else {
        return 0.0;
    };
    let mine = |y: i32, coach: Option<usize>| y >= first && y < year && coach == Some(c);
    let titles: f64 = match team {
        Team::College(p) => w.programs[p]
            .seasons
            .iter()
            .filter(|x| mine(x.year, x.coach))
            .map(|x| match (x.national_title, x.conference_title) {
                (true, _) => 2.0 * faded(year - x.year),
                (_, true) => faded(year - x.year),
                _ => 0.0,
            })
            .sum(),
        Team::Nfl(t) => w
            .nfl_seasons
            .iter()
            .filter(|x| x.team == t && mine(x.year, x.coach))
            .map(|x| match x.round {
                5.. => 2.0 * faded(year - x.year),
                4 => faded(year - x.year),
                _ => 0.0,
            })
            .sum(),
        Team::High(h) => w.high_schools[h]
            .seasons
            .iter()
            .filter(|x| x.state_title && mine(x.year, x.coach))
            .map(|x| 2.0 * faded(year - x.year))
            .sum(),
        Team::Other(_) => 0.0,
    };
    titles.min(2.0) / 2.0
}

/// The level's ladder as it stood before season `year` (its latest booked
/// season before it).
fn worths_before(w: &World, level: Level, year: i32) -> [Option<f64>; bar::RUNG_COUNT] {
    let last = w.bars.ladder.iter().filter(|r| r.level == level && r.year < year).map(|r| r.year).max();
    last.map_or([None; bar::RUNG_COUNT], |y| w.bars.worths(level, y))
}

/// What a season at a college level has reached by the review after the
/// regular season, by what is won there. In the FBS, whose picks come later,
/// a bowl once it is eligible (six wins and no losing record). Below it no
/// record earns a bowl: the postseason is the division's own playoff, and
/// `picked` says the team is in its field, its first round still to play or
/// a bye in it. Everywhere, whatever its title games and playoff have shown
/// so far.
pub fn reached_college_so_far(s: &ProgramSeason, division: Division, picked: bool) -> Vec<Rung> {
    let mut out = bar::reached_college(s);
    let wins = s.wins + s.vacated;
    let eligible = division == Division::FBS && wins >= crate::world::folk::standing::BOWL_WINS && wins >= s.losses;
    if eligible && !out.contains(&Rung::Bowl) {
        out.push(Rung::Bowl);
    }
    if picked {
        // As the season's book will have it once the first game is played
        // (`Post::played`).
        for r in [Rung::Bowl, Rung::Playoffs] {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

/// The review of college head coach `c` at program `p` after the regular
/// season. `push` is the boss's other reads in season shares (your boss's
/// trust, the stories) and `error` his read error,
/// in heat.
pub(crate) fn college(w: &World, c: usize, p: usize, job: Job, push: f64, error: f64, direction: f64) -> Read {
    let year = w.year;
    let prog = &w.programs[p];
    let season_no = job.season_no(year);
    let Some(s) = prog.seasons.last().filter(|s| s.year == year) else {
        return Read { season_no, ..Read::default() };
    };
    let division = s.division.unwrap_or(prog.division);
    let level = Level::College(division);
    let worths = worths_before(w, level, year);
    // The season he answers for: a stand-in's games count as his roster
    // should have done in them (`led`).
    let e = Employer::College(p);
    let (wins, losses) = led::judged(w, e, year, c, s.wins, s.losses);
    let s = &ProgramSeason { wins, losses, ..s.clone() };
    let season = w.college.as_ref().filter(|cs| cs.year == year);
    let picked = season.is_some_and(|cs| cs.brackets.iter().any(|b| b.seed.contains_key(&p)));
    let reached = reached_college_so_far(s, division, picked);
    // A postseason a ruling closed isn't his to answer for.
    let mark = if s.post.closed {
        bar::closed_mark(w, level, year, &reached, &worths, (s.wins + s.vacated, s.losses))
    } else {
        bar::mark(&reached, &worths)
    };
    let standing = bar::standing(w, Team::College(p), c, year);
    let (heat, covered) = heat_of(standing, mark);
    let mut r = Read { mark, bar: standing.bar, bank: standing.bank, heat, covered, season_no, ..Read::default() };
    r.legacy = legacy(w, Team::College(p), c, year);
    // The big games: the regular season against teams ranked the week of the
    // game, in the AP poll or below the FBS in the division's own ranking,
    // and the rivalry game (the last one played).
    if let Some(cs) = season {
        let ranked = |d: crate::calendar::Date, t: usize| {
            let top = match division {
                Division::FBS => cs
                    .polls
                    .iter()
                    .filter(|q| matches!(q.kind, PollKind::Ap | PollKind::ApPreseason) && q.date < d)
                    .max_by_key(|q| q.date)
                    .map(|q| &q.top),
                _ => cs
                    .division_polls
                    .iter()
                    .filter(|q| q.division == division && q.date < d)
                    .max_by_key(|q| q.date)
                    .map(|q| &q.top),
            };
            top.is_some_and(|v| v.iter().take(25).any(|&x| x == t))
        };
        let (mut rw, mut rl, mut rival, mut rival_day) = (0, 0, None, None);
        let (mut close, mut blowouts, mut losses) = (0, 0, 0);
        for g in cs.games.iter().filter(|g| g.kind == GameKind::Regular && (g.home == p || g.away == p)) {
            let Some(pl) = g.played.as_ref() else { continue };
            if led::missed(w, e, year, c, g.date) {
                continue;
            }
            let home = g.home == p;
            let them = if home { g.away } else { g.home };
            let won = pl.home_won == home;
            let (us, op) = if home { (pl.score[0], pl.score[1]) } else { (pl.score[1], pl.score[0]) };
            if ranked(g.date, them) {
                if won {
                    rw += 1;
                } else {
                    rl += 1;
                }
            }
            if g.rivalry.is_some() && rival_day.is_none_or(|d| g.date > d) {
                rival = Some(won);
                rival_day = Some(g.date);
            }
            if !won {
                losses += 1;
                let by = op.saturating_sub(us);
                if by <= 8 {
                    close += 1;
                } else if by >= 17 {
                    blowouts += 1;
                }
            }
        }
        r.beat_ranked = rw >= 1;
        r.ranked_losses = rw == 0 && rl >= 2;
        r.rival = rival;
        // Progress parts a boss sees: close losses against blowouts.
        let close_read = (losses > 0).then(|| f64::from(close - blowouts) / f64::from(losses));
        let prev = prog.seasons.iter().rev().find(|x| x.year == year - 1);
        let share = |x: &ProgramSeason| x.wins as f64 / f64::from((x.wins + x.losses).max(1));
        let margin = |x: &ProgramSeason| {
            (f64::from(x.points[0]) - f64::from(x.points[1])) / f64::from((x.wins + x.losses).max(1))
        };
        if let Some(q) = prev {
            r.gain = share(s) - share(q);
        }
        let mut parts = vec![direction];
        if let Some(q) = prev.filter(|q| q.points != [0, 0] && s.points != [0, 0]) {
            parts.push(clamp((margin(s) - margin(q)) / 10.0, -1.0, 1.0));
        }
        parts.extend(close_read);
        r.seen = parts.iter().sum::<f64>() / parts.len() as f64;
    }
    let roster = w.coaches[c].recent.last().copied().unwrap_or(0.0);
    r.settle(roster, push, error);
    r
}

/// A college level's share of the FBS's chance during the season.
pub(crate) fn in_season_share(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => FCS_IN_SEASON,
        _ => SMALL_IN_SEASON,
    }
}

/// A college level's share of the FBS's chance after the season.
pub(crate) fn level_share(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => FCS_SHARE,
        Division::D2 => D2_SHARE,
        Division::NAIA => NAIA_SHARE,
        Division::D3 => D3_SHARE,
        Division::JUCO => JUCO_SHARE,
    }
}

/// The owner's review of NFL head coach `c` of club `t` on Black Monday:
/// the season so far (a winning season, the division, the playoffs) against
/// the club's bar. `push` is in season shares (a new owner).
pub(crate) fn nfl(w: &World, c: usize, t: usize, job: Job, push: f64) -> Read {
    let Some(s) = w.nfl_seasons.iter().rev().find(|s| s.team == t) else { return Read::default() };
    let year = s.year;
    let season_no = job.season_no(year);
    // The season he answers for (`led`).
    let e = Employer::Nfl(t);
    let games = f64::from((s.wins + s.losses + s.ties).max(1));
    let off = led::others_share(w, e, year, c, games);
    let (wins, losses) = led::judged(w, e, year, c, s.wins, s.losses);
    let s = &NflTeamSeason { wins, losses, ..s.clone() };
    let mut reached = bar::reached_nfl(s);
    let in_field = w.nfl_season.as_ref().is_some_and(|x| x.year == year && x.seed.get(t).copied().flatten().is_some());
    if in_field && !reached.contains(&Rung::Playoffs) {
        reached.push(Rung::Playoffs);
    }
    let mark = bar::mark(&reached, &worths_before(w, Level::Nfl, year));
    let standing = bar::standing(w, Team::Nfl(t), c, year);
    let (heat, covered) = heat_of(standing, mark);
    let mut r = Read { mark, bar: standing.bar, bank: standing.bank, heat, covered, season_no, ..Read::default() };
    r.legacy = legacy(w, Team::Nfl(t), c, year);
    let ws = &w.nfl[t].win_share;
    if ws.len() >= 2 {
        r.gain = ws[ws.len() - 1] - off - ws[ws.len() - 2];
    }
    let roster = w.coaches[c].recent.last().copied().unwrap_or(0.0);
    r.settle(roster, push, 0.0);
    r
}

/// The principal's review of high school head coach `c` at school `h` once
/// the state's season is booked.
pub(crate) fn hs(w: &World, c: usize, h: usize, job: Job, push: f64) -> Read {
    let school = &w.high_schools[h];
    let Some(s) = school.seasons.last() else { return Read::default() };
    let year = s.year;
    let season_no = job.season_no(year);
    let book = w.bars.hs.get(h);
    // The season he answers for (`led`).
    let (wins, losses) = led::judged(w, Employer::HighSchool(h), year, c, s.wins, s.losses);
    let whole = wins == s.wins;
    let s = &HsSeason { wins, losses, ..s.clone() };
    let mark = match book.and_then(|b| b.seasons.last()).filter(|m| m.year == year && whole) {
        Some(m) => f64::from(m.mark),
        None => {
            let state = w.states.iter().position(|st| st.schools.contains(&h)).unwrap_or(0) as u16;
            let (level, reached) = (Level::Hs(state), bar::reached_hs(s));
            let worths = worths_before(w, level, year + 1);
            if s.closed {
                bar::closed_mark(w, level, year, &reached, &worths, (s.wins + s.vacated, s.losses))
            } else {
                bar::mark(&reached, &worths)
            }
        }
    };
    let standing = bar::standing(w, Team::High(h), c, year);
    let (heat, covered) = heat_of(standing, mark);
    let mut r = Read { mark, bar: standing.bar, bank: standing.bank, heat, covered, season_no, ..Read::default() };
    r.legacy = legacy(w, Team::High(h), c, year);
    // As played: the wins an association took back after the season count.
    let games = |x: &HsSeason| f64::from((x.wins + x.vacated + x.losses).max(1));
    let share = |x: &HsSeason| f64::from(x.wins + x.vacated) / games(x);
    let n = school.seasons.len();
    if n >= 2 {
        let q = &school.seasons[n - 2];
        r.gain = share(s) - share(q);
        let margin = |x: &HsSeason| (f64::from(x.points[0]) - f64::from(x.points[1])) / games(x);
        if q.points != [0, 0] && s.points != [0, 0] {
            r.seen = clamp((margin(s) - margin(q)) / 10.0, -1.0, 1.0);
        }
    }
    let roster = w.coaches[c].recent.last().copied().unwrap_or(0.0);
    r.settle(roster, push, 0.0);
    r
}
