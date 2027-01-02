//! Who led each game (infractions lane IF8's stand-in gap, 2026-12-23): a
//! game goes on the record of the man who led it, once. A team's season
//! belongs to the man in its head coach's chair (`chair`) but for the games
//! on this store: the ones a stand-in led while the head coach was
//! suspended, and the ones a man led before he left the job in season.
//! Those are credited as they come, and the season's book credits what is
//! left.
//!
//! What real life does:
//! - Suspended: the man who coached gets the games. The Saints' 2012 season
//!   is Aaron Kromer's 2-4 and Joe Vitt's 5-5, none of it Sean Payton's,
//!   and the NCAA's statistics policies credit the interim whenever its
//!   committee suspends a head coach.
//! - Out sick: the head coach keeps them (Chuck Pagano's 2012 Colts, Jerry
//!   Kill's 2013 Minnesota), so a coach out on his doctor's orders never
//!   comes here.
//! - Gone for good: each man has the games he coached.
//!
//! No source was found for high schools; they follow the same rule
//! (proposed, not confirmed).

use super::World;
use super::coach::{Employer, Role, TitleKind};
use super::infractions::suspension;
use super::season::TeamResult;
use crate::calendar::{Date, Level};
use crate::same::Same;

/// Games on somebody's record already: one a stand-in led (`out` is the
/// head coach he stood in for, `date` its day), or all a man led before he
/// left the job in season (`out` none, `date` the day he left).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Led {
    pub at: Employer,
    pub season: i32,
    pub date: Date,
    /// None when he is no coach of the world: your own high school's
    /// teacher (`HsAssistant::led`).
    pub coach: Option<usize>,
    pub out: Option<usize>,
    pub games: Tally,
}

/// Games won, lost and tied, and the wins the roster should have had.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tally {
    pub wins: u32,
    pub losses: u32,
    pub ties: u32,
    pub expected: f64,
}

impl Tally {
    pub fn games(&self) -> u32 {
        self.wins + self.losses + self.ties
    }

    /// Wins, a tie counting half.
    pub fn won(&self) -> f64 {
        self.wins as f64 + 0.5 * self.ties as f64
    }

    /// Wins over what the roster should have had.
    pub fn surplus(&self) -> f64 {
        self.won() - self.expected
    }

    fn plus(self, o: Tally) -> Tally {
        Tally {
            wins: self.wins + o.wins,
            losses: self.losses + o.losses,
            ties: self.ties + o.ties,
            expected: self.expected + o.expected,
        }
    }

    /// What is left of these games without some of them.
    pub fn less(self, o: Tally) -> Tally {
        Tally {
            wins: self.wins.saturating_sub(o.wins),
            losses: self.losses.saturating_sub(o.losses),
            ties: self.ties.saturating_sub(o.ties),
            expected: (self.expected - o.expected).max(0.0),
        }
    }
}

impl From<&TeamResult> for Tally {
    fn from(t: &TeamResult) -> Tally {
        Tally { wins: t.wins, losses: t.losses, ties: 0, expected: t.expected }
    }
}

/// An NFL club's regular season so far.
pub(crate) fn nfl_season(s: &super::nfl_year::NflSeason, t: usize) -> Tally {
    let n = |v: &[u32]| v.get(t).copied().unwrap_or(0);
    let expected = s.expect.get(t).copied().unwrap_or(0.0);
    Tally { wins: n(&s.wins), losses: n(&s.losses), ties: n(&s.ties), expected }
}

/// A team's games in the season under way, with the season's year; none
/// once its book is written (a college's when its last game is played, an
/// NFL club's on Black Monday, a high school's at its state's finals).
fn so_far(w: &World, e: Employer) -> Option<(i32, Tally)> {
    if !w.recording {
        return None;
    }
    match e {
        Employer::College(p) => {
            let cs = w.college.as_ref().filter(|cs| cs.started && !cs.finished)?;
            Some((cs.year, cs.results.get(p)?.into()))
        }
        Employer::Nfl(t) => {
            let s = w.nfl_season.as_ref().filter(|s| s.started && !s.booked)?;
            Some((s.year, nfl_season(s, t)))
        }
        Employer::HighSchool(h) => {
            let hs = w.hs_season.as_ref()?;
            let school = w.high_schools.get(h)?;
            if hs.states.get(school.state)?.start.year() < w.year
                || school.seasons.last().is_some_and(|s| s.year == w.year)
            {
                return None;
            }
            Some((w.year, hs.results.get(h)?.into()))
        }
        Employer::Other(_) => None,
    }
}

/// A season's entries at a team.
fn at(w: &World, e: Employer, season: i32) -> impl Iterator<Item = &Led> {
    w.led.iter().filter(move |x| x.at == e && x.season == season)
}

/// A season's games at a team that are on this store.
pub(crate) fn on_record(w: &World, e: Employer, season: i32) -> Tally {
    at(w, e, season).fold(Tally::default(), |a, x| a.plus(x.games))
}

/// A team's games in the season under way that are on somebody's record.
fn credited(w: &World, e: Employer, season: i32) -> Tally {
    let kept = on_record(w, e, season);
    match e {
        // A college books its regular season before its title games.
        Employer::College(p) => {
            let (wins, losses) =
                w.college.as_ref().and_then(|cs| cs.credited.get(p)).copied().unwrap_or((kept.wins, kept.losses));
            Tally { wins, losses, ..kept }
        }
        _ => kept,
    }
}

/// The man a team's games not on this store belong to: the head coach, the
/// interim who has the team since he left, or the head coach still while a
/// college's stand-in coaches out his suspension.
pub(crate) fn chair(w: &World, e: Employer) -> Option<usize> {
    match e {
        Employer::College(p) => {
            let prog = w.programs.get(p)?;
            match prog.sideline {
                Some(i) if !suspension::stands_in(w, p, i) => Some(i),
                _ => prog.head_coach,
            }
        }
        Employer::Nfl(t) => {
            let interim = w.nfl_takeover().filter(|x| x.0 == t).and_then(|x| x.1);
            interim.or(w.nfl.get(t)?.head_coach)
        }
        Employer::HighSchool(h) => w.high_schools.get(h)?.coach,
        Employer::Other(_) => None,
    }
}

/// The head coach suspended from a team's games today and the man who has
/// them.
pub(crate) fn stand_in(w: &World, e: Employer) -> Option<(usize, Option<usize>)> {
    let head = chair(w, e)?;
    match e {
        Employer::College(p) => {
            let i = w.programs[p].sideline.filter(|&i| i != head)?;
            Some((head, Some(i)))
        }
        Employer::Nfl(t) => {
            let out = w.nfl[t].head_coach == Some(head) && w.infractions.held.coach_out(head, w.today);
            out.then(|| (head, super::folk::you::stand_in(w, e)))
        }
        Employer::HighSchool(h) => super::infractions::association::head_out(w, h).then(|| {
            let school = &w.high_schools[h];
            let staff = [school.oc, school.dc].into_iter().flatten().filter(|&c| !super::folk::you::away(w, c));
            let best = staff.max_by(|&a, &b| w.coaches[a].reputation.same_cmp(&w.coaches[b].reputation));
            (head, best)
        }),
        Employer::Other(_) => None,
    }
}

/// A team whose head coach is suspended as a day's games kick off.
pub(crate) struct Out {
    at: Employer,
    head: usize,
    stand_in: Option<usize>,
    before: Tally,
}

/// The teams of a level whose head coaches are suspended today, read before
/// the day's games (`played` credits them after).
pub(crate) fn kickoff(w: &World, level: Level) -> Vec<Out> {
    let mut teams: Vec<Employer> = match level {
        Level::College => {
            // A conference's leaves the games on his record (Michigan, 2023).
            let his = |s: &&suspension::Sits| s.by != suspension::By::Conference;
            suspension::today(w).iter().filter(his).map(|s| Employer::College(s.at)).collect()
        }
        _ => {
            let held = w.infractions.held.coaches.iter().filter_map(|x| w.coaches.get(x.coach)?.job);
            let mut v: Vec<Employer> = held.filter(|j| j.role == Role::HeadCoach).map(|j| j.employer).collect();
            // A week of practice past the limits sits you with no ruling.
            v.extend(w.seat_school().map(Employer::HighSchool));
            v.retain(|e| match e {
                Employer::Nfl(_) => level == Level::Nfl,
                Employer::HighSchool(_) => level == Level::HighSchool,
                _ => false,
            });
            v
        }
    };
    let mut seen: Vec<Employer> = Vec::new();
    teams.retain(|e| {
        !seen.contains(e) && {
            seen.push(*e);
            true
        }
    });
    teams
        .into_iter()
        .filter_map(|e| {
            let (head, stand_in) = stand_in(w, e)?;
            Some(Out { at: e, head, stand_in, before: so_far(w, e)?.1 })
        })
        .collect()
}

/// The day's games are over: each one a stand-in led goes on his record.
pub(crate) fn played(w: &mut World, out: Vec<Out>) {
    for mut o in out {
        let Some((season, now)) = so_far(w, o.at) else { continue };
        let games = now.less(o.before);
        if games.games() > 0 {
            if let (None, Employer::HighSchool(h)) = (o.stand_in, o.at) {
                o.stand_in = assistant(w, h, games);
            }
            let date = w.today;
            keep(w, Led { at: o.at, season, date, coach: o.stand_in, out: Some(o.head), games });
        }
    }
}

/// The man who led a high school's games with its head coach out and no
/// coordinator on its books: the assistant who did steps up into the empty
/// chair. At your school the chair is yours to fill: the teacher who has
/// been on your staff longest keeps the games on his own record.
fn assistant(w: &mut World, h: usize, games: Tally) -> Option<usize> {
    if w.seat_school() == Some(h) {
        super::hs_assistants::led(w, games.wins, games.losses);
        return None;
    }
    let school = &w.high_schools[h];
    let role = match (school.oc, school.dc) {
        (None, _) => Role::OffensiveCoordinator,
        (_, None) => Role::DefensiveCoordinator,
        // Both away on leave.
        _ => return None,
    };
    let age = w.rng.int(24, 60) as u32;
    Some(super::staff::new_hs_coordinator(w, h, role, age))
}

/// Puts games on a man's record and on the store.
fn keep(w: &mut World, x: Led) {
    if let Some(c) = x.coach {
        credit(w, c, x.at, x.games.wins, x.games.losses, 0);
    }
    mark_credited(w, x.at, x.games);
    store(w, x);
}

/// A college's games now on a man's record.
fn mark_credited(w: &mut World, e: Employer, games: Tally) {
    if let Employer::College(p) = e
        && let Some(k) = w.college.as_mut().and_then(|cs| cs.credited.get_mut(p))
    {
        k.0 += games.wins;
        k.1 += games.losses;
    }
}

fn store(w: &mut World, x: Led) {
    // Last season's games are still read beside this one's.
    w.led.retain(|y| y.season >= x.season - 1);
    w.led.push(x);
}

/// Credits a coach's games and titles at a team: to the job he holds there,
/// or to his last stint there when he has left it but coached through the
/// team's last game (part B 45).
pub(crate) fn credit(w: &mut World, c: usize, e: Employer, wins: u32, losses: u32, titles: u32) {
    let coach = &mut w.coaches[c];
    coach.career_titles += titles;
    if coach.job.is_some_and(|j| j.employer == e) {
        coach.wins += wins;
        coach.losses += losses;
        coach.titles += titles;
    } else if let Some(s) = coach.history.iter_mut().rev().find(|s| s.employer == e) {
        s.wins += wins;
        s.losses += losses;
        s.titles += titles;
    }
}

/// A team's games in the season under way that aren't on anybody's record
/// yet: the chair's.
pub(crate) fn uncredited(w: &World, e: Employer) -> Tally {
    so_far(w, e).map_or(Tally::default(), |(y, t)| t.less(credited(w, e, y)))
}

/// A coach leaves his job (`staff::leave`): if the team's games are his,
/// the ones he led this season go on his record that day, with a college
/// title already won, and the next man starts with none of them. A college
/// books its regular season before the bowls, so those games go on the
/// store too, though they are on his record already: without them the next
/// man's season would read as holding them.
pub(crate) fn leaves(w: &mut World, c: usize) {
    let Some(e) = w.coaches[c].job.map(|j| j.employer) else { return };
    let Some((season, _)) = so_far(w, e) else { return };
    if chair(w, e) != Some(c) {
        return;
    }
    // Every game of his this season that isn't stored yet, and the ones of
    // them not on his record yet.
    let games = so_far(w, e).map_or(Tally::default(), |(_, t)| t.less(on_record(w, e, season)));
    let new = uncredited(w, e);
    if games.games() > 0 {
        let date = w.today;
        credit(w, c, e, new.wins, new.losses, 0);
        mark_credited(w, e, new);
        store(w, Led { at: e, season, date, coach: Some(c), out: None, games });
    }
    let Employer::College(p) = e else { return };
    let stage = w.programs[p].prestige_rel;
    let Some(cs) = w.college.as_mut() else { return };
    let title = cs.results[p].best_title();
    if title != TitleKind::None && !cs.title_credited.contains(&(p, title)) {
        cs.title_credited.push((p, title));
        credit(w, c, e, 0, 0, 1);
        let seen = super::staff::employer_seen(w, e);
        w.coaches[c].title_reputation(title, true, stage, seen);
    }
}

/// The games of a season at a team that other men led.
fn others(w: &World, e: Employer, season: i32, c: usize) -> Tally {
    at(w, e, season).filter(|x| x.coach != Some(c)).fold(Tally::default(), |a, x| a.plus(x.games))
}

/// The games a coach has led this season at a team: for the man in its
/// chair, its season so far without the ones other men led; for anyone
/// else (a head coach who arrived while an interim has the games), only
/// those stored as his.
pub(crate) fn own(w: &World, e: Employer, c: usize) -> Tally {
    so_far(w, e).map_or(Tally::default(), |(y, t)| {
        if chair(w, e) == Some(c) {
            his(w, e, y, c, t)
        } else {
            at(w, e, y).filter(|x| x.coach == Some(c)).fold(Tally::default(), |a, x| a.plus(x.games))
        }
    })
}

/// Whether a team's season with this year is under way and not booked yet.
pub(crate) fn running(w: &World, e: Employer, year: i32) -> bool {
    so_far(w, e).is_some_and(|(y, _)| y == year)
}

/// A team's `season` without the games other men led.
pub(crate) fn his(w: &World, e: Employer, year: i32, c: usize, season: Tally) -> Tally {
    season.less(others(w, e, year, c))
}

/// A coach's season against what the roster should have done, as a share of
/// the team's `season`: the games other men led count as neither won nor
/// lost by him.
pub(crate) fn vs_expectation(w: &World, e: Employer, year: i32, c: usize, season: Tally) -> f64 {
    let own = his(w, e, year, c, season);
    if own.games() == 0 { 0.0 } else { own.surplus() / season.games() as f64 }
}

/// How far other men's games moved a team's win share in a season: what
/// the boss takes off its share to judge `c`.
pub(crate) fn others_share(w: &World, e: Employer, year: i32, c: usize, games: f64) -> f64 {
    others(w, e, year, c).surplus() / games.max(1.0)
}

/// A season's wins and losses as the boss judges a coach on them: the games
/// other men led count as his roster should have done in them.
pub(crate) fn judged(w: &World, e: Employer, year: i32, c: usize, wins: u32, losses: u32) -> (u32, u32) {
    let off = others(w, e, year, c).surplus();
    if off == 0.0 {
        return (wins, losses);
    }
    let all = wins + losses;
    let his = (wins as f64 - off).round().clamp(0.0, all as f64) as u32;
    (his, all - his)
}

/// The head coach a season's boss judges when its row in the books is
/// `row`: the one a stand-in coached most of it for, or the row's own.
pub(crate) fn judged_coach(w: &World, e: Employer, year: i32, row: Option<usize>) -> Option<usize> {
    let c = row?;
    at(w, e, year).find(|x| x.coach == Some(c) && x.out.is_some()).and_then(|x| x.out).or(row)
}

/// Whether a coach was suspended from a team's game on a day.
pub(crate) fn missed(w: &World, e: Employer, year: i32, c: usize, d: Date) -> bool {
    at(w, e, year).any(|x| x.out == Some(c) && x.date == d)
}

/// The stand-in who had a team's game on a day.
pub(crate) fn stood_in(w: &World, e: Employer, year: i32, d: Date) -> Option<usize> {
    at(w, e, year).find(|x| x.out.is_some() && x.date == d)?.coach
}

/// The coach a team's season row goes to, the way the record books credit
/// it (minor bug 124): the man who led most of its games; level, the one
/// who left, then the one in the chair, then a stand-in.
pub(crate) fn season_coach(w: &World, e: Employer, year: i32, season: Tally) -> Option<usize> {
    let mut men: Vec<(usize, u32, u8)> = Vec::new();
    let mut left = season.games();
    let mut add = |c: usize, n: u32, rank: u8| match men.iter_mut().find(|m| m.0 == c) {
        Some(m) => {
            m.1 += n;
            m.2 = m.2.max(rank);
        }
        None => men.push((c, n, rank)),
    };
    for x in at(w, e, year) {
        left = left.saturating_sub(x.games.games());
        if let Some(c) = x.coach {
            add(c, x.games.games(), if x.out.is_none() { 2 } else { 0 });
        }
    }
    let head = chair(w, e);
    if let Some(h) = head {
        add(h, left, 1);
    }
    men.iter().max_by_key(|m| (m.1, m.2, std::cmp::Reverse(m.0))).map(|m| m.0).or(head)
}

/// The college season's expected wins are fitted again to its results
/// (`college::refit_expectations`): the wins expected in each entry's games
/// with them, from every game's two teams, day and home side's chance.
pub(crate) fn refit(w: &mut World, season: i32, games: &[(usize, usize, Date, f64)]) {
    let mine = |x: &Led| x.season == season && matches!(x.at, Employer::College(_));
    if !w.led.iter().any(mine) {
        return;
    }
    for x in w.led.iter_mut().filter(|x| mine(x)) {
        x.games.expected = 0.0;
    }
    for &(h, a, d, chance) in games {
        for (p, pe) in [(h, chance), (a, 1.0 - chance)] {
            let here = |x: &Led| x.season == season && x.at == Employer::College(p);
            let led = w.led.iter().position(|x| here(x) && x.out.is_some() && x.date == d).or_else(|| {
                let left = w.led.iter().enumerate().filter(|(_, x)| here(x) && x.out.is_none() && x.date >= d);
                left.min_by_key(|(k, x)| (x.date, *k)).map(|x| x.0)
            });
            if let Some(k) = led {
                w.led[k].games.expected += pe;
            }
        }
    }
}

/// A win an association takes back from a high school on a day (`home`'s
/// win of `date` over its opponent): if another man led it, it comes off
/// his record too.
pub(crate) fn forfeited(w: &mut World, e: Employer, season: i32, date: Date) {
    let game = |x: &Led| x.at == e && x.season == season && x.games.wins > 0;
    let k = w.led.iter().position(|x| game(x) && x.out.is_some() && x.date == date).or_else(|| {
        let away = |x: &Led| x.at == e && x.season == season && x.out.is_some() && x.date == date;
        if w.led.iter().any(away) {
            return None;
        }
        let left = w.led.iter().enumerate().filter(|(_, x)| game(x) && x.out.is_none() && x.date >= date);
        left.min_by_key(|(k, x)| (x.date, *k)).map(|x| x.0)
    });
    let Some(k) = k else { return };
    let x = &mut w.led[k];
    x.games.wins -= 1;
    x.games.losses += 1;
    if let Some(c) = x.coach {
        let coach = &mut w.coaches[c];
        let held = coach.job.is_some_and(|j| j.employer == e);
        let stint = coach.history.iter_mut().rev().find(|s| s.employer == e);
        let (wins, losses) = match stint {
            Some(s) if !held => (&mut s.wins, &mut s.losses),
            _ => (&mut coach.wins, &mut coach.losses),
        };
        *wins = wins.saturating_sub(1);
        *losses += 1;
    }
}

/// A file from before this store, saved during a season: the games already
/// on a man's record who left before the save go on it, and an NFL head
/// coach fired in season, whose games no file credited, gets them.
pub(crate) fn after_load(w: &mut World) {
    let mut found: Vec<(Employer, Option<usize>, Tally, bool)> = Vec::new();
    let gone = |e: Employer, year: i32| {
        w.coaches.iter().position(|c| {
            c.history.last().is_some_and(|s| {
                s.employer == e && s.role == Role::HeadCoach && s.to == year && s.ended.starts_with("fired")
            })
        })
    };
    if let Some(cs) = w.college.as_ref() {
        for (p, prog) in w.programs.iter().enumerate() {
            let e = Employer::College(p);
            // Once the regular season is booked, its row has its coach.
            if prog.seasons.last().is_some_and(|s| s.year == cs.year) || so_far(w, e).is_none() {
                continue;
            }
            let (wins, losses) = cs.credited.get(p).copied().unwrap_or_default();
            let expected = prog.fired_interim.filter(|f| f.season == cs.year).map_or(0.0, |f| f.expected);
            found.push((e, gone(e, cs.year), Tally { wins, losses, ties: 0, expected }, true));
        }
    }
    // Before the opener there is no game to credit, and the season's win
    // chances aren't read yet.
    if let Some(s) = w.nfl_season.as_ref().filter(|s| s.started) {
        let share = |t: usize, g: Tally| {
            let all = (s.wins[t] + s.losses[t] + s.ties[t]).max(1);
            Tally { expected: s.expect[t] * g.games() as f64 / all as f64, ..g }
        };
        if let Some((t, _, (wins, losses, ties))) = w.nfl_takeover().filter(|x| x.0 < s.wins.len()) {
            let old = w.folk.takeover.as_ref().and_then(|k| k.old_coach);
            found.push((Employer::Nfl(t), old, share(t, Tally { wins, losses, ties, expected: 0.0 }), true));
        }
        for &(t, _, wins, losses) in w.folk.staff.interims.iter().filter(|x| (x.0 as usize) < s.wins.len()) {
            let e = Employer::Nfl(t as usize);
            let games = share(t as usize, Tally { wins, losses, ties: 0, expected: 0.0 });
            found.push((e, gone(e, s.year), games, false));
        }
    }
    for (h, school) in w.high_schools.iter().enumerate() {
        if let Some(f) = school.fired_interim.filter(|f| f.season == w.year) {
            let e = Employer::HighSchool(h);
            let games = Tally { wins: f.wins, losses: f.losses, ties: 0, expected: f.expected };
            found.push((e, gone(e, w.year), games, true));
        }
    }
    booked_before_you(w);
    after_load_ats(w);
    for (e, coach, games, has) in found {
        let Some((season, _)) = so_far(w, e) else { continue };
        let games = games.less(on_record(w, e, season));
        if games.games() == 0 {
            continue;
        }
        if let (false, Some(c)) = (has, coach) {
            credit(w, c, e, games.wins, games.losses, 0);
        }
        w.led.push(Led { at: e, season, date: w.today, coach, out: None, games });
    }
}

/// A career taken over on 1 January from a college still playing, saved
/// before the old coach's booked regular season went on the store: it goes
/// on it now, so nothing reads those games as yours. Only when the facts
/// say it: you took the job in January, the season row is the old coach's
/// and he isn't the man with the games now.
fn booked_before_you(w: &mut World) {
    let Some(tk) = w.folk.takeover.as_ref() else { return };
    let (Some(super::folk::Team::College(p)), Some(o), Some(d)) = (tk.team, tk.old_coach, tk.started) else { return };
    let e = Employer::College(p);
    if d.month() != 1 || chair(w, e) == Some(o) {
        return;
    }
    let Some((season, now)) = so_far(w, e) else { return };
    let booked = w.programs[p].seasons.last().filter(|s| s.year == season && s.coach == Some(o));
    let credited = w.college.as_ref().and_then(|cs| cs.credited.get(p)).copied();
    let (Some(_), Some((wins, losses))) = (booked, credited) else { return };
    let kept = on_record(w, e, season);
    let games = Tally { wins, losses, ..Tally::default() }.less(kept);
    if games.games() == 0 {
        return;
    }
    // The booked games' share of the season's expected wins.
    let expected = now.expected * games.games() as f64 / now.games().max(1) as f64;
    let date = d;
    store(w, Led { at: e, season, date, coach: Some(o), out: None, games: Tally { expected, ..games } });
}

/// A record against the spread on a coach who has coached no game of his
/// own (a career whose interim had the last games) is not his: the line's
/// tally went to the head coach in name.
fn after_load_ats(w: &mut World) {
    let Some(you) = w.career.as_ref().map(|c| c.coach).filter(|&c| c < w.coaches.len()) else { return };
    if w.career_record(you) == (0, 0) && w.finance.ats.get(&you).is_some() {
        w.finance.ats.remove(&you);
    }
}
