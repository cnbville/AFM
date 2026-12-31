//! Your interim job (summer start lane SS2, question 2): a college head job
//! taken between the spring game and fall camp is an interim's, as real
//! summer takeovers were (Fickell at Ohio State 2011, Withers at North
//! Carolina 2011, Cubit at Illinois 2015, Luke at Ole Miss 2017, Braun at
//! Northwestern 2023). You coach the season on a deal that runs through it,
//! and after the regular season the athletic director decides whether the
//! job is yours, from your season, the room and the donors (`review`, in
//! the carousel's review of every head coach). Braun, Luke and Cubit got
//! the job; Fickell and Withers did not.
//!
//! Until he decides, your job past this season is in doubt, and the
//! readers of a head coach's security read that as they read a hot seat
//! (`hot_seat::unsure`): a recruit's "your job" and your years here, your
//! players' question about next year, a long promise's doubt, the staff's
//! win-now lean and your own pressure in a talk.
//!
//! An AI program's summer interim gets the same call on the same keep
//! chance, the day its head search comes due (`ai_review`): kept, the tag
//! comes off; passed over, the search goes outside without him.
//!
//! An interim named after an in-season firing gets the same call on a keep
//! chance of his own (`fired_keep_chance`): he takes over a team already
//! losing, coaches a handful of games, and the athletic director fired his
//! boss to start over, so he is read on his own games and kept far less
//! often. Real FBS kept about 1 in 10 from 2010 to 2025 (Claeys at
//! Minnesota and Helton at USC 2015, Orgeron at LSU 2016, Lunsford at
//! Georgia Southern 2017, Dickert at Washington State 2021, Key at Georgia
//! Tech 2022, Danielson at Boise State 2023, Harrell at East Carolina 2024,
//! as Swinney at Clemson 2008 before them), each after a run past what the
//! team had shown.
//!
//! A high school's in-season interim gets the call too, on his own games,
//! when the school decides on the job after the season (`hs_call`, in the
//! high school carousel's review in January): the principal and athletic
//! director post the job, a committee interviews, and the principal's pick
//! goes to the superintendent and the board, as in most districts. The
//! interim is a teacher in the building who knows the boys, and a high
//! school's posting draws a local pool, so he is kept more often than a
//! college's, most at a small school and least at a powerhouse that
//! recruits the state's best coordinators (`HS_FIRED_BASE`).
//!
//! Every size is proposed, not confirmed.

use super::{Employer, Opening, Role, World, college_news, employer_prestige, hire_contract, leave, salary};
use crate::rng::clamp;
use crate::world::folk::boss_moments;
use crate::world::front_office::market;
use crate::world::news::NewsKind;
use crate::world::program::FiredInterim;
use crate::world::season::TeamResult;

/// The athletic director's keep chance for an interim whose season met
/// what the roster should have won, with the room, the donors and himself
/// at the middle, at a middle program: about a third, near the real summer
/// interims' 3 of 7 (Cubit, Luke, Braun kept; Fickell, Withers, and the
/// one-season men Smith and Grobe not).
pub(crate) const KEEP_BASE: f64 = 0.35;
/// The keep chance's floor and ceiling: an interim who wins far past the
/// roster is still not sure of it, and one who falls apart can still be
/// kept by a school with nobody better in reach.
const KEEP_FLOOR: f64 = 0.05;
const KEEP_CAP: f64 = 0.9;
/// An interim's pay through his season, against the program's offensive
/// coordinator's: a promoted assistant's raise, as the NFL's interims are
/// paid (`midseason::name_interim`), never past a head coach's.
const INTERIM_PAY: f64 = 1.15;
/// Why an interim is let go after his season, as his stint's end reads.
pub(crate) const NOT_KEPT: &str = "not kept on after his interim spell";
/// The keep chance for an in-season firing's interim whose games met what
/// the team should have won, with everything else at the middle (proposed,
/// not confirmed): almost nothing, since an athletic director who fires in
/// season is starting over, so only a run past the roster gets him the job.
/// On a rough draw of the world's in-season firings (losing teams, one to
/// seven games left), the chance averages about 0.1, the real share: 8 of
/// the 88 FBS interims named after an in-season firing or resignation from
/// 2010 to 2025 were kept (`data/real-world/in_season_interims.json`).
const FIRED_BASE: f64 = 0.02;
/// Its floor: an interim who loses out after his boss's firing is almost
/// never kept, and none with a game or two left was (Dooley's Tennessee
/// 2012, Mora's UCLA 2017, Mullen's Florida 2021, Fisher's Texas A&M and
/// Babers's Syracuse 2023).
const FIRED_FLOOR: f64 = 0.02;
/// How many games an athletic director reads an interim's run against: his
/// games over what the team should have won, and his win share's distance
/// from even, count at games / (games + 3), so one game is a quarter of a
/// read and six two thirds (proposed, not confirmed). Danielson's 3-0 and a
/// conference title at Boise State read as a run; one game read as noise.
const FIRED_GAMES: f64 = 3.0;
/// A high school in-season interim's keep chance whose own games met what
/// the team should have won, at a middle school (proposed, not confirmed):
/// about twice a college's share for the same run (`FIRED_BASE`), since he
/// teaches in the building, the posting draws a local pool and a small
/// school has few men who want the job; a bigger school reaches outside
/// (the prestige part of `chance`). No real count of high school interims
/// kept was found: districts post and fill the job without a central record.
const HS_FIRED_BASE: f64 = 0.2;
/// Its floor: one who loses out is rarely kept, if more often than at a
/// college, where nobody near would take a small school's job.
const HS_FIRED_FLOOR: f64 = 0.03;
/// The principal's error reading his interim's games: the middle of a
/// college athletic director's (`read_error`), since the world keeps no
/// principal's judgement.
const HS_READ_ERROR: f64 = 0.06;

/// Whether a head job at `e` taken today is a summer takeover: a college
/// head coach leaving between the spring game and fall camp (`take_seat_as`).
pub fn summer_takeover(w: &World, e: Employer) -> bool {
    matches!(e, Employer::College(_)) && summer(w)
}

/// Whether the world stands in the college summer, after the spring game
/// and before fall camp: a summer world's mornings.
pub fn summer(w: &World) -> bool {
    w.today > w.dates.spring_game && w.today < w.dates.fall_camp
}

/// How the man you replace left, for the setup page's file and your first
/// day's note: "was fired for cause after spring ball", from his stint's
/// end (`summer_why`).
pub fn why_words(why: &str) -> String {
    use super::{SUMMER_FAMILY, SUMMER_FOR_CAUSE, SUMMER_HEALTH, SUMMER_RESIGNED, SUMMER_RETIRED};
    match why {
        SUMMER_FOR_CAUSE => "was fired for cause after spring ball".into(),
        SUMMER_RESIGNED => "resigned after spring ball".into(),
        SUMMER_RETIRED => "retired after spring ball".into(),
        SUMMER_HEALTH => "stepped away for his health after spring ball".into(),
        SUMMER_FAMILY => "stepped away to be with his family after spring ball".into(),
        "fired" => "was fired after spring ball".into(),
        other => format!("{other} after spring ball"),
    }
}

/// Why the head coach of program `p` would be gone if you took the job
/// today (the setup page's file): a summer exit's reason, keyed on the man
/// (`summer_why`), so the file says what the takeover will do. Where he has
/// already left this summer (`summer_exits`), the reason he left for. None
/// outside the summer.
pub fn summer_why_for(w: &World, p: usize) -> Option<&'static str> {
    if !summer_takeover(w, Employer::College(p)) {
        return None;
    }
    match w.programs.get(p)?.head_coach {
        Some(c) => Some(super::summer_why(w, c)),
        None => left_this_summer(w, p).map(|x| x.1),
    }
}

/// The head coach who left program `p` this summer and why, while his job
/// waits for the search after the season (`summer_exits`).
pub fn left_this_summer(w: &World, p: usize) -> Option<(usize, &'static str)> {
    let prog = w.programs.get(p)?;
    if prog.head_coach.is_some() || prog.summer_interim.is_none() {
        return None;
    }
    let theirs = |c: &super::super::coach::Coach| {
        let s = c.history.iter().rev().find(|s| s.role == Role::HeadCoach && s.employer == Employer::College(p))?;
        Some((s.to, c.id, s.ended))
    };
    w.coaches.iter().filter_map(theirs).max_by_key(|x| (x.0, x.1)).map(|x| (x.1, x.2))
}

/// Whether coach `c` is you, as the interim head coach of the program you
/// took in the summer, for the season you coach there.
pub fn is_interim(w: &World, c: usize) -> bool {
    let Some(k) = w.career.as_ref().filter(|k| k.coach == c) else { return false };
    let Some((p, season)) = k.interim else { return false };
    w.coaches.get(c).and_then(|x| x.job).is_some_and(|j| {
        j.role == Role::HeadCoach && j.employer == Employer::College(p as usize) && j.first_season() == season
    })
}

/// Your summer start as the interim (called when the career starts, once
/// your seat is the job's): the tag on your career, a deal through the
/// season at an interim's pay, and the news.
pub(crate) fn start(w: &mut World, you: usize) {
    let Some(job) = w.coaches[you].job else { return };
    let Employer::College(p) = job.employer else { return };
    if job.role != Role::HeadCoach {
        return;
    }
    let season = job.first_season();
    if let Some(k) = w.career.as_mut() {
        k.interim = Some((p as u32, season));
    }
    let pay = salary(w, job.employer, Role::OffensiveCoordinator) * INTERIM_PAY;
    if let Some(k) = w.coaches[you].contract.as_mut() {
        k.through = season;
        k.salary = k.salary.min(pay);
    }
    let name = w.programs[p].name(w.options.names).to_string();
    let coach = w.coaches[you].name.clone();
    college_news(
        w,
        p,
        &[you],
        NewsKind::CoachHired,
        format!(
            "{name} names {coach} interim head coach for the {season} season. The athletic director will decide on the job after the regular season."
        ),
    );
}

/// What the athletic director reads at the end of your season, each 0-1
/// but `season`: wins over what the roster should have won a game.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Read {
    pub season: f64,
    pub win: f64,
    /// Your players' trust in you, on average.
    pub room: f64,
    /// The boosters' trust in you, on average.
    pub donors: f64,
    /// His own trust in you.
    pub ad: f64,
    pub prestige: f64,
    /// Still playing for the title.
    pub contending: bool,
}

/// The keep chance (proposed, not confirmed): a season past the roster
/// counts most, as Braun's 7-5 at a Northwestern picked for the bottom did;
/// a room that backs him and the donors and the athletic director's own
/// trust count too; a big program reaches for a big name (Ohio State hired
/// Meyer over Fickell's 6-6).
pub(crate) fn keep_chance(r: Read) -> f64 {
    chance(r, KEEP_BASE, KEEP_FLOOR)
}

/// The keep chance for an in-season firing's interim (proposed, not
/// confirmed): the same parts as a summer interim's on his own games
/// (`fired_read`), from a base near nothing (`FIRED_BASE`).
pub(crate) fn fired_keep_chance(r: Read) -> f64 {
    chance(r, FIRED_BASE, FIRED_FLOOR)
}

/// The keep chance for a high school's in-season interim (proposed, not
/// confirmed): the same parts on his own games (`hs_read`), from
/// `HS_FIRED_BASE`.
pub(crate) fn hs_keep_chance(r: Read) -> f64 {
    chance(r, HS_FIRED_BASE, HS_FIRED_FLOOR)
}

fn chance(r: Read, base: f64, floor: f64) -> f64 {
    let mut k = base
        + 1.5 * r.season
        + 0.5 * (r.win - 0.5)
        + 0.5 * (r.room - 0.5)
        + 0.3 * (r.donors - 0.5)
        + 0.6 * (r.ad - 0.5)
        - 0.3 * (r.prestige - 0.5);
    if r.contending {
        k += 0.2;
    }
    clamp(k, floor, KEEP_CAP)
}

/// The interim's season at `p`: wins over what the roster should have won
/// a game, and his win share.
fn season(w: &World, c: usize, p: usize) -> (f64, f64) {
    use crate::world::led;
    let e = Employer::College(p);
    let t = w.college.as_ref().and_then(|cs| Some(led::his(w, e, cs.year, c, cs.results.get(p)?.into())));
    match &t {
        Some(t) if t.games() > 0 => (t.surplus() / t.games() as f64, t.won() / t.games() as f64),
        _ => (w.coaches[c].recent.last().copied().unwrap_or(0.0), 0.5),
    }
}

/// Whether `p` still plays for the title.
fn contending(w: &World, p: usize) -> bool {
    crate::world::college::title_ahead(w, p)
}

/// The roll on the keep chance, keyed on the world's seed (which each
/// career mixes with its own), the year and the man.
fn roll(w: &World, c: usize) -> f64 {
    let seed = w.options.seed as u64 ^ 0x1E7E_1A11 ^ ((w.year as u64) << 32);
    crate::world::season::key_uniform(seed, c as u64)
}

/// The athletic director's read of your season, the room and the donors.
pub(crate) fn read(w: &World, c: usize, p: usize) -> Read {
    use crate::world::folk::{Team, boss, cast};
    let team = Team::College(p);
    let (season, win) = season(w, c, p);
    let you = c as u32;
    let trusts: Vec<f64> =
        team.roster(w).into_iter().filter(|&i| w.people[i].trust_in == you).map(|i| w.people[i].trust as f64).collect();
    let room = if trusts.is_empty() { 0.5 } else { trusts.iter().sum::<f64>() / trusts.len() as f64 };
    let boosters: Vec<f64> = cast::all(w, team, cast::Role::Booster)
        .iter()
        .map(|b| w.folk.mine.trust_of(b.key()).unwrap_or(0.5) as f64)
        .collect();
    let donors = if boosters.is_empty() { 0.5 } else { boosters.iter().sum::<f64>() / boosters.len() as f64 };
    Read {
        season,
        win,
        room,
        donors,
        ad: boss::trust(w, team) as f64,
        prestige: w.programs[p].prestige_rel,
        contending: contending(w, p),
    }
}

/// Why an AI program's interim got the job, as its hire's news reads.
pub(crate) const KEPT: &str = "the athletic director removed the interim tag after his season";

/// The athletic director's read of an AI program's interim (`ai_review`),
/// on the same parts as yours where the world keeps them for him: his
/// season, read through the athletic director's judgement as his review of
/// a head coach reads it (a read error of 0.02 to 0.1 of a season); the
/// room's mood, which his makeup and the season moved; the donors and the
/// athletic director's own trust at the middle, since the world keeps
/// those only for you; the program's standing and the title chase as yours.
pub(crate) fn ai_read(w: &World, c: usize, p: usize) -> Read {
    let (season, win) = season(w, c, p);
    Read {
        season: season + read_error(w, c, p),
        win,
        room: clamp((w.programs[p].team_mood as f64 + 1.0) / 2.0, 0.0, 1.0),
        donors: 0.5,
        ad: 0.5,
        prestige: w.programs[p].prestige_rel,
        contending: contending(w, p),
    }
}

/// The athletic director's error reading an AI interim's season: 0.02 to
/// 0.1 of a season by his judgement, as his review of a head coach reads.
fn read_error(w: &World, c: usize, p: usize) -> f64 {
    let judgement = w.programs[p].ad.as_ref().map_or(10.0, |a| a.judgement);
    let sd = clamp(0.06 - 0.003 * (judgement - 10.0), 0.02, 0.1);
    let seed = w.options.seed as u64 ^ 0x1E7E_1A12 ^ ((w.year as u64) << 32);
    sd * crate::world::season::key_normal(seed, c as u64)
}

/// The athletic director's read of an in-season firing's interim: his own
/// games since he took over (`FiredInterim`), his games over what the team
/// should have won and his win share each counted at games / (games + 3)
/// (`FIRED_GAMES`), through the same judgement as a summer interim's read;
/// the room, the program and the title chase as `ai_read`. Also returns his
/// record as the interim.
fn fired_read(w: &World, f: FiredInterim, p: usize) -> (Read, u32, u32) {
    let mut r = ai_read(w, f.coach, p);
    let Some(t) = w.college.as_ref().and_then(|cs| cs.results.get(p)) else { return (r, 0, 0) };
    let own = own_games(t, f);
    (r.season, r.win) = shown(&own);
    r.season += read_error(w, f.coach, p);
    (r, own.wins, own.losses)
}

/// An in-season interim's own games: the team's season less what it had
/// the day he took over (`FiredInterim`), the season's titles his.
pub(crate) fn own_games(t: &TeamResult, f: FiredInterim) -> TeamResult {
    let mut own = t.clone();
    own.wins = t.wins.saturating_sub(f.wins);
    own.losses = t.losses.saturating_sub(f.losses);
    own.expected = (t.expected - f.expected).max(0.0);
    own
}

/// An interim's own games as a read: his games over what the team should
/// have won and his win share's distance from even, each counted at
/// games / (games + 3) (`FIRED_GAMES`).
fn shown(own: &TeamResult) -> (f64, f64) {
    let games = own.games() as f64;
    if games == 0.0 {
        return (0.0, 0.5);
    }
    let shown = games / (games + FIRED_GAMES);
    (own.vs_expectation() * shown, 0.5 + (own.win_pct() - 0.5) * shown)
}

/// The principal's read of a high school's in-season interim: his own games
/// as `fired_read` reads a college's, through a middling judgement
/// (`HS_READ_ERROR`); the room, the booster club and the principal's own
/// trust at the middle, since the world keeps them only for you; the
/// school's standing; a state title won under him as a run no school
/// passes over lightly. Also returns his record as the interim.
fn hs_read(w: &World, f: FiredInterim, s: usize) -> (Read, u32, u32) {
    let prestige = w.high_schools[s].prestige;
    let mut r = Read { season: 0.0, win: 0.5, room: 0.5, donors: 0.5, ad: 0.5, prestige, contending: false };
    let Some(t) = w.hs_season.as_ref().and_then(|hs| hs.results.get(s)) else { return (r, 0, 0) };
    let own = own_games(t, f);
    (r.season, r.win) = shown(&own);
    let seed = w.options.seed as u64 ^ 0x1E7E_1A13 ^ ((w.year as u64) << 32);
    r.season += HS_READ_ERROR * crate::world::season::key_normal(seed, f.coach as u64);
    r.contending = own.state_title;
    (r, own.wins, own.losses)
}

/// The high school's decision on its in-season interim, in the carousel's
/// review of its head coach after the season (`hs_review`): kept, he starts
/// next season as the head coach; passed over, he goes and the job opens.
/// True when coach `c` was this season's in-season interim at `s` (the
/// caller's review is done). The call is made once.
pub(crate) fn hs_call(w: &mut World, c: usize, s: usize, openings: &mut Vec<Opening>) -> bool {
    let Some(f) = w.high_schools[s].fired_interim.take() else { return false };
    if f.coach != c || f.season != w.year || market::is_you(w, c) {
        return false;
    }
    let (r, _, _) = hs_read(w, f, s);
    if roll(w, c) < hs_keep_chance(r) {
        return true;
    }
    leave(w, c, NOT_KEPT);
    w.coaches[c].recent.clear();
    let prestige = employer_prestige(w, Employer::HighSchool(s));
    openings.push(Opening { employer: Employer::HighSchool(s), role: Role::HeadCoach, prestige });
    true
}

/// The athletic director's decision on an AI program's summer interim, the
/// day its head search comes due (`fill_opening`): the same keep chance as
/// yours on his read (`ai_read`), so a season past the roster, a room with
/// him and a program that can't reach higher keep him, as Northwestern kept
/// Braun; a big program reaches past a middling one, as Ohio State passed
/// on Fickell. Returns the interim and whether he is kept, once; None when
/// the program has no summer interim still on its staff to decide on (or
/// he is you, or he has moved this cycle). An in-season firing's interim
/// gets the call on his own games and keep chance (`fired_read`,
/// `fired_keep_chance`). Before, an AI interim got the job only when every
/// name outside said no.
pub(crate) fn ai_review(w: &mut World, o: Opening, moved: &std::collections::HashSet<usize>) -> Option<(usize, bool)> {
    let Employer::College(p) = o.employer else { return None };
    if o.role != Role::HeadCoach {
        return None;
    }
    // A summer exit's interim, else an in-season firing's from this season.
    let fired = w.programs[p].fired_interim.take();
    let season = w.college.as_ref().map(|cs| cs.year);
    let (c, fired) = match (w.programs[p].summer_interim.take(), fired) {
        (Some(c), _) => (c, None),
        (None, Some(f)) if Some(f.season) == season => (f.coach, Some(f)),
        _ => return None,
    };
    let on_staff = w.coaches[c].job.is_some_and(|j| j.employer == o.employer && j.role != Role::HeadCoach);
    if !on_staff
        || w.programs[p].head_coach.is_some()
        || moved.contains(&c)
        || market::is_you(w, c)
        || crate::world::folk::you::away(w, c)
    {
        return None;
    }
    let (chance, record) = match fired {
        Some(f) => {
            let (r, wins, losses) = fired_read(w, f, p);
            (fired_keep_chance(r), format!(" after going {wins}-{losses} in his games as the interim"))
        }
        None => {
            let record = w
                .college
                .as_ref()
                .and_then(|cs| cs.results.get(p))
                .map_or(String::new(), |t| format!(" after a {}-{} season", t.wins, t.losses));
            (keep_chance(ai_read(w, c, p)), record)
        }
    };
    let keep = roll(w, c) < chance;
    if !keep {
        let name = w.programs[p].name(w.options.names).to_string();
        let coach = w.coaches[c].name.clone();
        college_news(
            w,
            p,
            &[c],
            NewsKind::CoachSeat,
            format!("{name} passes on interim head coach {coach}{record}; the search for a head coach goes outside."),
        );
    }
    Some((c, keep))
}

/// The athletic director's decision after your interim season (the
/// carousel's review, the Sunday after rivalry week): he offers you the job
/// on a head coach's contract, which you answer the next day
/// (`folk::boss_moments`), or you are let go and his search opens. The
/// no-fire override keeps you. Returns true when the review is done.
pub(crate) fn review(w: &mut World, c: usize, p: usize, openings: &mut Vec<Opening>) -> bool {
    if !is_interim(w, c) {
        return false;
    }
    // His offer is on the table already.
    if boss_moments::offer(w).is_some() {
        return true;
    }
    let keep = keep_chance(read(w, c, p));
    let roll = roll(w, c);
    let name = w.programs[p].name(w.options.names).to_string();
    let coach = w.coaches[c].name.clone();
    let record = w
        .college
        .as_ref()
        .and_then(|cs| cs.results.get(p))
        .map_or(String::new(), |t| format!(" after a {}-{} season", t.wins, t.losses));
    if roll < keep || market::spared(w, c, NOT_KEPT) {
        let since = w.coaches[c].job.map_or(w.year, |j| j.since);
        let contract = hire_contract(w, c, p, since);
        boss_moments::offer_job(w, contract, keep, &record);
        return true;
    }
    if let Some(k) = w.career.as_mut() {
        k.interim = None;
    }
    leave(w, c, NOT_KEPT);
    let prestige = employer_prestige(w, Employer::College(p));
    openings.push(Opening { employer: Employer::College(p), role: Role::HeadCoach, prestige });
    college_news(
        w,
        p,
        &[c],
        NewsKind::CoachFired,
        format!("{name} moves on from interim head coach {coach}{record}; the search for a head coach is on."),
    );
    crate::world::recruiting::decommit_after_firing(w, p);
    true
}

/// The tag comes off, once you signed (`boss_moments::sign`): the news.
pub(crate) fn tag_off(w: &mut World, c: usize, through: i32) {
    let Some(Employer::College(p)) = w.coaches[c].job.map(|j| j.employer) else { return };
    let name = w.programs[p].name(w.options.names).to_string();
    let coach = w.coaches[c].name.clone();
    college_news(
        w,
        p,
        &[c],
        NewsKind::CoachHired,
        format!("{name} removes the interim tag: {coach} is its head coach, signed through the {through} season."),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn even() -> Read {
        Read { season: 0.0, win: 0.5, room: 0.5, donors: 0.5, ad: 0.5, prestige: 0.5, contending: false }
    }

    #[test]
    fn the_keep_chance_reads_the_season_first() {
        assert!((keep_chance(even()) - KEEP_BASE).abs() < 1e-9);
        // Braun: well past a roster picked for the bottom, a room behind him.
        let braun = Read { season: 0.3, win: 0.62, room: 0.7, prestige: 0.35, ..even() };
        assert!(keep_chance(braun) > 0.8);
        // Fickell: 6-6 where the roster should have won ten, at a giant.
        let fickell = Read { season: -0.33, prestige: 0.95, ..even() };
        assert!((keep_chance(fickell) - KEEP_FLOOR).abs() < 1e-9);
        assert!(keep_chance(Read { room: 0.8, ..even() }) > keep_chance(Read { room: 0.3, ..even() }));
        assert!(keep_chance(Read { donors: 0.8, ..even() }) > keep_chance(even()));
    }
}
