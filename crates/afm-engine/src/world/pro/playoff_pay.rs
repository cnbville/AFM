//! What the league pays the players for the playoffs (2026-12-24; CBA
//! Article 37). A set amount a man for each game, the same for a star and
//! the last man on the 53, from the league and not from his club: it's on
//! no club's cap or cash. The regular season's checks have stopped by then.
//!
//! Who gets it (Article 37, read in excerpts):
//! - Wild card and divisional games: every man on his club's active or
//!   inactive list or its injured reserve that day, the whole amount.
//! - Conference title games and the Super Bowl: a man on the list who had
//!   been on it for three games before, the whole amount; fewer, half. A
//!   veteran who went on injured reserve during the season, the whole
//!   amount while he is still under contract. A man no longer on the list
//!   who was for eight games, the whole amount, for three to seven half,
//!   unless another club in the same conference has him under contract.
//! - From 2020 a club with the first week off is paid the wild card's
//!   smaller amount for it.
//! - A practice squad player called up for the game is paid like the rest.
//!   The others go on drawing their club's weekly pay while it plays on.

use super::{Club, ProCareer, Status, money, pay};
use crate::world::people::available;
use crate::world::{Stage, World};
use std::collections::{BTreeMap, HashMap};

/// One season's amounts in thousands of dollars: a wild card game for a
/// division winner and for any other club, a divisional game, a conference
/// title game, and the Super Bowl won and lost.
///
/// 2011 to 2030 are the 2011 and 2020 agreements' own tables; 2010 is the
/// league's postseason guide as Boston.com printed it, 2008 a fan forum's
/// copy of the rules.
const AMOUNTS: [(i32, [f64; 6]); 22] = [
    (2008, [20.0, 18.0, 20.0, 37.5, 78.0, 40.0]),
    (2010, [21.0, 19.0, 21.0, 38.0, 83.0, 42.0]),
    (2011, [22.0, 20.0, 22.0, 40.0, 88.0, 44.0]),
    (2012, [22.0, 20.0, 22.0, 40.0, 88.0, 44.0]),
    (2013, [23.0, 21.0, 23.0, 42.0, 92.0, 46.0]),
    (2014, [24.0, 22.0, 24.0, 44.0, 97.0, 49.0]),
    (2015, [25.0, 23.0, 25.0, 46.0, 102.0, 51.0]),
    (2016, [27.0, 24.0, 27.0, 49.0, 107.0, 53.0]),
    (2017, [28.0, 26.0, 28.0, 51.0, 112.0, 56.0]),
    (2018, [29.0, 27.0, 29.0, 54.0, 118.0, 59.0]),
    (2019, [31.0, 28.0, 31.0, 56.0, 124.0, 62.0]),
    (2020, [33.0, 30.0, 33.0, 59.0, 130.0, 65.0]),
    (2021, [42.5, 37.5, 42.5, 65.0, 150.0, 75.0]),
    (2022, [46.5, 41.5, 46.5, 69.0, 157.0, 82.0]),
    (2023, [50.5, 45.5, 50.5, 73.0, 164.0, 89.0]),
    (2024, [54.5, 49.5, 54.5, 77.0, 171.0, 96.0]),
    (2025, [58.5, 53.5, 58.5, 81.0, 178.0, 103.0]),
    (2026, [64.5, 59.5, 64.5, 87.0, 188.0, 113.0]),
    (2027, [70.5, 65.5, 70.5, 93.0, 198.0, 123.0]),
    (2028, [76.5, 71.5, 76.5, 99.0, 208.0, 133.0]),
    (2029, [82.5, 77.5, 82.5, 105.0, 218.0, 143.0]),
    (2030, [88.5, 83.5, 88.5, 111.0, 228.0, 153.0]),
];

/// The Super Bowl's two shares before the tables above, from the season
/// each pair began (the NFL's own list, which names a game by the year it
/// was played in).
const SHARES: [(i32, f64, f64); 16] = [
    (1966, 15.0, 7.5),
    (1977, 18.0, 9.0),
    (1982, 36.0, 18.0),
    (1993, 38.0, 23.5),
    (1994, 42.0, 26.0),
    (1995, 42.0, 27.0),
    (1996, 48.0, 29.0),
    (1998, 53.0, 32.5),
    (1999, 58.0, 33.0),
    (2000, 58.0, 34.5),
    (2001, 63.0, 34.5),
    (2002, 63.0, 35.0),
    (2003, 68.0, 36.5),
    (2005, 73.0, 38.0),
    (2006, 78.0, 40.0),
    (2009, 83.0, 42.0),
];

/// The first year a club with the first week off is paid for it.
const BYE_PAID: i32 = 2020;

/// Games on the list for the whole amount: men on it now, and men off it.
const ON_LIST: u8 = 3;
const OFF_LIST: u8 = 8;

/// What a game pays each man, by what it was to his club.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pays {
    /// A wild card game, won the division or not.
    WildCard(bool),
    /// The wild card week off.
    Bye,
    Divisional,
    Conference,
    SuperBowl(bool),
}

impl Pays {
    fn of(round: u32, division: bool, won: bool) -> Pays {
        match round {
            1 => Pays::WildCard(division),
            2 => Pays::Divisional,
            3 => Pays::Conference,
            _ => Pays::SuperBowl(won),
        }
    }

    /// The round where time on the list counts.
    fn late(self) -> bool {
        matches!(self, Pays::Conference | Pays::SuperBowl(_))
    }
}

/// The whole amount in season `year`, in dollars. Before 2008 the earlier
/// rounds weren't found: they keep the share of the Super Bowl winner's
/// they had in 2008, which hardly moved to 2020 (an estimate). After 2030
/// the last table moves with the cap, as the minimum salary does.
pub fn amount(year: i32, what: Pays) -> f64 {
    let k = match what {
        Pays::WildCard(true) => 0,
        Pays::WildCard(false) => 1,
        Pays::Bye if year < BYE_PAID => return 0.0,
        Pays::Bye => 1,
        Pays::Divisional => 2,
        Pays::Conference => 3,
        Pays::SuperBowl(true) => 4,
        Pays::SuperBowl(false) => 5,
    };
    let half_up = |x: f64| (x * 2.0).round() / 2.0;
    let thousands = if let Some(row) = AMOUNTS.iter().find(|r| r.0 == year) {
        row.1[k]
    } else if year > 2030 {
        half_up(AMOUNTS[AMOUNTS.len() - 1].1[k] * money::price_cap(year) / money::price_cap(2030))
    } else {
        let s = SHARES.iter().rev().find(|s| s.0 <= year).unwrap_or(&SHARES[0]);
        match k {
            4 => s.1,
            5 => s.2,
            _ if year == 2009 => AMOUNTS[1].1[k],
            _ => half_up(AMOUNTS[0].1[k] / AMOUNTS[0].1[4] * s.1),
        }
    };
    thousands * 1_000.0
}

impl Club {
    /// Games this season he has been on the club's active or inactive list.
    pub fn games_listed(&self, id: u32) -> u8 {
        self.listed.iter().find(|x| x.0 == id).map_or(0, |x| x.1)
    }
}

/// On the club's active or inactive list today: its 53, less the men the
/// league has off it.
fn on_list(c: &ProCareer) -> bool {
    c.status == Status::Roster && available(c)
}

/// A game played by each of these clubs: its 53 and the squad men it called
/// up (`up`) were on its list for it.
pub(crate) fn listed(w: &mut World, teams: &[usize], up: &[usize]) {
    for &t in teams {
        let Some(club) = w.clubs.get(t) else { continue };
        let men: Vec<u32> = club
            .roster
            .iter()
            .filter(|&&i| up.contains(&i) || w.people[i].pro.as_ref().is_some_and(|c| on_list(c)))
            .map(|&i| w.people[i].player.id)
            .collect();
        let list = &mut w.clubs[t].listed;
        for id in men {
            match list.iter_mut().find(|x| x.0 == id) {
                Some(x) => x.1 = x.1.saturating_add(1),
                None => list.push((id, 1)),
            }
        }
    }
}

/// The practice squad men among a game's dressed men.
pub(crate) fn called_up(w: &World, sides: &[super::games::Side; 2]) -> Vec<usize> {
    let mut up: Vec<usize> = sides
        .iter()
        .flat_map(|s| s.who.values().map(|x| x.0))
        .filter(|&i| w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::PracticeSquad))
        .collect();
    up.sort_unstable();
    up
}

/// A man off the list, by the games he was on it.
fn off_list(games: u8) -> f64 {
    match games {
        OFF_LIST.. => 1.0,
        ON_LIST.. => 0.5,
        _ => 0.0,
    }
}

/// The share of the amount a man on club `t`'s books gets.
fn share(c: &ProCareer, year: i32, late: bool, up: bool, games: u8) -> f64 {
    if !available(c) {
        return 0.0;
    }
    let reserve = c.status == Status::Reserve;
    if !late {
        return f64::from(u8::from(up || reserve || on_list(c)));
    }
    if up || on_list(c) {
        return if games >= ON_LIST { 1.0 } else { 0.5 };
    }
    if !reserve {
        return off_list(games);
    }
    // Hurt: a veteran keeps his pay, whole when it happened in the season.
    // Out since the preseason the article's words weren't found: half for a
    // veteran, a quarter for a man on his second go at a first year, none
    // for a true rookie (proposed, not confirmed).
    let veteran = c.credited > 0;
    match (veteran, games) {
        (true, 1..) => 1.0,
        (true, 0) => 0.5,
        (false, 0) if c.seasons.iter().any(|s| s.year < year) => 0.25,
        _ => off_list(games),
    }
}

/// Everyone club `t` earns the amount for, as (person, dollars).
fn due(w: &World, t: usize, what: Pays, up: &[usize]) -> Vec<(usize, f64)> {
    let year = w.year;
    let club = &w.clubs[t];
    let whole = amount(year, what);
    let mut out: Vec<(usize, f64)> = Vec::new();
    for &i in &club.roster {
        let Some(c) = w.people[i].pro.as_ref() else { continue };
        let games = club.games_listed(w.people[i].player.id);
        out.push((i, whole * share(c, year, what.late(), up.contains(&i), games)));
    }
    if what.late() {
        // The men who have left since: not if a rival in the conference
        // has them now.
        let conf = |x: usize| w.nfl_season.as_ref().and_then(|s| s.conf.get(x).copied());
        for &(id, games) in club.listed.iter().filter(|x| x.1 >= ON_LIST) {
            let Ok(i) = w.people.binary_search_by_key(&id, |p| p.player.id) else { continue };
            let Some(c) = w.people[i].pro.as_ref().filter(|_| !club.roster.contains(&i)) else { continue };
            let rival = c.team.filter(|_| c.held()).is_some_and(|x| conf(x) == conf(t));
            if !rival && available(c) {
                out.push((i, whole * off_list(games)));
            }
        }
    }
    out.retain(|x| x.1 > 0.0);
    out
}

/// The league pays: onto his career and his season, off no club's books.
fn hand_out(w: &mut World, men: impl IntoIterator<Item = (usize, f64)>) {
    let year = w.year;
    for (i, x) in men {
        if let Some(c) = w.people[i].pro.as_mut() {
            c.season_mut(year);
            c.earn(year, x);
            c.season_mut(year).postseason += x as f32;
        }
    }
}

/// A club still playing keeps its practice squad: the men it didn't call up
/// draw `weeks` of its weekly pay (real: the week's pay goes on while the
/// club is in the playoffs).
fn squad_weeks(w: &mut World, t: usize, weeks: f64, up: &[usize]) {
    let year = w.year;
    for i in w.clubs[t].roster.clone() {
        let Some(c) = w.people[i].pro.as_ref().filter(|c| c.status == Status::PracticeSquad && available(c)) else {
            continue;
        };
        let Some(k) = c.contract.as_ref() else { continue };
        let p = k.paid_in(year);
        let base = p.part.filter(|x| x.0 == year).map_or(k.year(year).map_or(0.0, |y| y.base), |x| x.1);
        let n = w.dates.nfl_weeks.len().max(1) as f64;
        // Called up, he has the game's pay for that week instead.
        let on = if up.contains(&i) { weeks - 1.0 } else { weeks };
        pay::book(w, i, t, base / n * on);
    }
}

fn won_division(w: &World, t: usize) -> bool {
    let Some(s) = w.nfl_season.as_ref() else { return false };
    let mut divs: Vec<usize> = (0..s.conf.len()).filter(|&x| s.conf[x] == s.conf[t]).map(|x| s.div[x]).collect();
    divs.sort_unstable();
    divs.dedup();
    s.seed[t].is_some_and(|k| k <= divs.len())
}

/// A playoff game is over (round 1 the wild card to 4 the Super Bowl): the
/// league pays both sides, and each club its practice squad.
pub(crate) fn game(w: &mut World, round: u32, teams: [usize; 2], home_won: bool, up: &[usize]) {
    if w.clubs.is_empty() {
        return;
    }
    // A man both clubs owe is paid once, the better of the two.
    let mut men: BTreeMap<usize, f64> = BTreeMap::new();
    for (k, &t) in teams.iter().enumerate() {
        let what = Pays::of(round, won_division(w, t), (k == 0) == home_won);
        for (i, x) in due(w, t, what, up) {
            let had = men.entry(i).or_default();
            *had = had.max(x);
        }
    }
    hand_out(w, men);
    // Two weeks' practice before most Super Bowls.
    let weeks =
        if round == 4 { (w.dates.conference_title_games.days_to(w.dates.super_bowl) / 7).max(1) as f64 } else { 1.0 };
    for t in teams {
        squad_weeks(w, t, weeks, up);
    }
    listed(w, &teams, up);
}

/// Wild card weekend is over: the clubs that had it off.
pub(crate) fn byes(w: &mut World) {
    let Some(s) = w.nfl_season.as_ref().filter(|_| !w.clubs.is_empty()) else { return };
    let rested: Vec<usize> = s
        .alive
        .iter()
        .flatten()
        .copied()
        .filter(|&t| !s.playoffs.iter().any(|g| g.round == 1 && (g.home == t || g.away == t)))
        .collect();
    for t in rested {
        let men = due(w, t, Pays::Bye, &[]);
        hand_out(w, men);
        squad_weeks(w, t, 1.0, &[]);
    }
}

// --- Files from before ---------------------------------------------------------------------

/// A file from before the playoffs paid: the season's lists are read from
/// each man's weeks, this winter's rounds already played are paid, and the
/// seasons behind get theirs.
pub(crate) fn after_load(w: &mut World) {
    if w.clubs.is_empty() {
        return;
    }
    let paid = |c: &ProCareer| c.seasons.iter().any(|s| s.postseason > 0.0);
    let new = w.people.iter().filter_map(|p| p.pro.as_ref()).any(|c| paid(c));
    let rebuilt = lists(w);
    if new {
        return;
    }
    past(w);
    let Some(s) = w.nfl_season.as_ref().filter(|s| s.year == w.year && s.champion.is_none()) else { return };
    let games = s.playoffs.clone();
    let over = !games.is_empty() && !s.round_games.iter().any(|g| g.0 == 1);
    if !rebuilt {
        return;
    }
    for g in &games {
        game(w, g.round, [g.home, g.away], g.home_won, &[]);
    }
    if over {
        byes(w);
    }
}

/// The season under way: games on each club's list, from the weeks his row
/// counts (a man who has moved counts for the club he is with).
fn lists(w: &mut World) -> bool {
    let year = w.year;
    let Some(s) = w.nfl_season.as_ref().filter(|s| s.year == year && s.started) else { return false };
    let played: Vec<u32> = (0..w.clubs.len()).map(|t| s.wins[t] + s.losses[t] + s.ties[t]).collect();
    if played.iter().all(|&n| n == 0) || w.clubs.iter().any(|c| !c.listed.is_empty()) {
        return false;
    }
    for i in 0..w.people.len() {
        let p = &w.people[i];
        let Some(c) = p.pro.as_ref() else { continue };
        let Some(s) = c.seasons.iter().rev().find(|s| s.year == year) else { continue };
        let Some(t) = c.team.filter(|_| c.held()).or(s.team).filter(|&t| t < played.len()) else { continue };
        let n = s.full_pay_weeks.saturating_sub(s.ir_weeks).max(s.games).min(played[t]);
        if n > 0 {
            w.clubs[t].listed.push((p.player.id, n.min(u8::MAX as u32) as u8));
        }
    }
    true
}

/// The seasons behind, from what each man's row keeps: his club, his games
/// on its list and his playoff games. A few men let go late read as paid,
/// and a man's second club isn't on the row.
fn past(w: &mut World) {
    // Each club's winter: the round it reached, its division, and the
    // playoff games it played (one fewer with the first week off).
    struct Winter {
        round: u32,
        division: bool,
        games: u32,
    }
    let mut runs: HashMap<(i32, usize), Winter> = HashMap::new();
    for r in w.nfl_seasons.iter().filter(|r| r.round > 0) {
        runs.insert((r.year, r.team), Winter { round: r.round, division: r.division_title, games: 0 });
    }
    if runs.is_empty() {
        return;
    }
    let titles: std::collections::HashSet<i32> =
        w.nfl_seasons.iter().filter(|r| r.division_title).map(|r| r.year).collect();
    let everyone = || w.people.iter().map(|p| p.pro.as_deref()).chain(w.alumni.iter().map(|a| a.pro.as_deref()));
    for s in everyone().flatten().flat_map(|c| &c.seasons) {
        if let (Some(t), Some(l)) = (s.team, s.playoffs.as_ref())
            && let Some(x) = runs.get_mut(&(s.year, t))
        {
            x.games = x.games.max(l.games);
        }
    }
    let pay = |c: &mut ProCareer| {
        let first = c.seasons.iter().map(|s| s.year).min();
        for k in 0..c.seasons.len() {
            let s = &c.seasons[k];
            let Some(run) = s.team.and_then(|t| runs.get(&(s.year, t))) else { continue };
            let last = run.round.min(4);
            let bye = run.games > 0 && run.games < last;
            let dressed = s.playoffs.as_ref().map_or(0, |l| l.games);
            let games = s.full_pay_weeks.saturating_sub(s.ir_weeks).max(s.games).min(u8::MAX as u32) as u8;
            let mut sum = 0.0;
            for round in 1..=last {
                // Which division winners a file doesn't name read as one.
                let division = run.division || !titles.contains(&s.year);
                let what = if round == 1 && bye { Pays::Bye } else { Pays::of(round, division, run.round == 5) };
                let here = dressed > 0 || s.ir_weeks > 0 || games >= OFF_LIST;
                let share = match (here, what.late()) {
                    // On the squad: only the games he was called up for.
                    (true, _) if games < ON_LIST && s.ps_weeks > 0 => {
                        let nth = round - u32::from(bye);
                        if nth == 0 || nth > dressed {
                            0.0
                        } else if what.late() {
                            0.5
                        } else {
                            1.0
                        }
                    }
                    (true, false) => 1.0,
                    (true, true) if games >= ON_LIST || s.ir_weeks > 0 && first < Some(s.year) => 1.0,
                    (true, true) if dressed > 0 => 0.5,
                    (_, true) => off_list(games),
                    (false, false) => 0.0,
                };
                sum += amount(s.year, what) * share;
            }
            if sum > 0.0 {
                let year = s.year;
                c.earn(year, sum);
                c.seasons[k].postseason = sum as f32;
            }
        }
    };
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::Pro || p.pro.is_some()) {
        if let Some(c) = p.pro.as_mut() {
            pay(c);
        }
    }
    for a in w.alumni.iter_mut() {
        if let Some(c) = a.pro.as_mut() {
            pay(c);
        }
    }
}
