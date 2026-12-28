//! College eligibility and the long roads through college (final build,
//! lane 5: A3 and S11).
//!
//! The rules by era, all real:
//! - Through the 2025 season every level used four seasons of competition
//!   inside a five-year clock that starts at first full-time collegiate
//!   enrollment. A season he never played in, a redshirt, doesn't count.
//! - **Medical hardship** (NCAA Bylaw 12.8.4, through 2025-26): a season
//!   ended by injury in its first half, with no more than three games or 30%
//!   of the team's games played, doesn't count. Two seasons lost to things
//!   beyond his control (injuries, a redshirt year he was hurt in) can earn
//!   a **sixth year** on the clock (Bylaw 12.8.1.7).
//! - **The 2020 COVID year**: the NCAA (Division I Council, Aug 21, 2020;
//!   Division II and the NAIA and NJCAA alike) gave every fall athlete the
//!   2020 season back and a year on the clock. Seniors who came back in 2021
//!   did not count against the 85 scholarships that one year. An AP review
//!   of 129 FBS rosters found "more than 1,000" scholarship players planning
//!   to use it (Feb 28, 2021), about 8 a team, from seniors who mostly
//!   could have left.
//! - **Five years to play five (S11)**: the Division I Cabinet adopted the
//!   age-based model on June 23-24, 2026 (NCAA.org, "Division I adopts
//!   age-based eligibility model"; ESPN; PBS). From 2026-27 a Division I
//!   player has five seasons inside five years, the clock starting at
//!   full-time enrollment or the academic year after his 19th birthday,
//!   whichever comes first. Redshirt rules, season-of-competition limits
//!   and extension waivers are gone; injuries no longer extend it. Religious
//!   missions, active military duty and maternity still pause the clock.
//!   Players with eligibility left after 2025-26 use whichever model is
//!   better for them (the new one never gives less); a player whose last
//!   season was 2025-26 gets nothing more. Division II's Executive Board
//!   adopted the same model on August 5, 2026, for 2026-27. The NAIA's
//!   members voted on November 4, 2026 for five seasons inside its ten
//!   semesters, competition from August 2027, for anyone with three used or
//!   fewer on August 1, 2026. Division III (its members voted a change down
//!   in January 2026) and the junior colleges keep their old rules.
//! - **Games that don't cost the year** (`free_games`): any game did before
//!   2018. Division I let a redshirt play four from 2018 to 2025; Division
//!   II let a first-year man play three in 2023 and 2024 and four in 2025;
//!   the NAIA lets anyone play two from 2021 to 2026 (20% of the games), and
//!   a playoff game costs him the year. At a junior college one game always
//!   has.
//! - **Division III has no redshirts**: since August 2004 a season is one he
//!   practiced in after the first game, played or not (Bylaw 14.2.4.1), so
//!   every year on the roster counts (`every_year_counts`). Its medical
//!   hardship stays.
//!
//! The long roads (A3), the ones the world lacked:
//! - **Missions**: a Latter-day Saint player may serve a two-year mission,
//!   right after high school (signing first and enrolling on his return,
//!   most of them once the church lowered the age to 18 in October 2012) or
//!   after his first college year. The clock stops while he serves; he comes
//!   back two years older and rusty, and his school holds his place.
//! - **Military service**: a few unsigned seniors enlist, serve a four-year
//!   term, and walk on at 22 (Daniel Rodriguez at Clemson at 24, Nate Boyer
//!   at Texas at 29). Active duty pauses the clock.
//! - **Older walk-ons**: the returned missionaries and veterans who come
//!   back without a scholarship, and walk on.
//! - **A prep school year** (built earlier) no longer costs a year of the
//!   five-year clock, which starts at college enrollment (real through
//!   2025-26; from 2026-27 the age clause can start it, see `clock_start`).
//! - **Moving up from below** (built earlier for FCS to FBS and Division II
//!   to FCS): a Division II standout can now go straight to FBS, and NAIA
//!   and Division III standouts can move up (`recruiting.rs`, the portal).
//! - **Junior college** was built before (`recruiting.rs`).

use super::data::Division;
use super::{Person, Stage};
use crate::player::{DevelopmentEvent, PlayingTime};
use crate::same::Same;

/// The first season under the five-year model (2026-27).
pub const FIVE_IN_FIVE_FROM: i32 = 2026;

/// The NAIA's first season of it, a year after the NCAA's.
const NAIA_FIVE_FROM: i32 = 2027;

/// The first season Division III counts whether he plays or not.
const D3_ALL_COUNT_FROM: i32 = 2004;

/// The COVID season: it didn't count, and added a year to the clock.
pub const COVID_SEASON: i32 = 2020;

/// What a two-year mission or a military term is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum AwayKind {
    Mission,
    Military,
    /// An academy graduate's active duty before the pros (`ncaa::active_first`).
    Service,
}

impl AwayKind {
    pub fn name(self) -> &'static str {
        match self {
            AwayKind::Mission => "a church mission",
            AwayKind::Military => "military service",
            AwayKind::Service => "his active duty as an officer",
        }
    }
}

/// A mission or a military term in progress: what it is, the summer he
/// comes back, and the program holding his place (a signee or a player who
/// left after a college year), if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Away {
    pub kind: AwayKind,
    /// The summer he comes back.
    pub until: i16,
    /// The program holding his place (index into the world's programs).
    pub program: Option<u16>,
    /// An academy graduate's NFL rights while he serves: the club that
    /// drafted him holds them on its reserve/military list until his
    /// active years are done.
    #[serde(default)]
    pub rights: Option<Rights>,
}

/// The NFL club holding a drafted academy graduate's rights while he serves,
/// and the pick it spent on him.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rights {
    pub club: u16,
    pub year: i16,
    pub round: u8,
    pub pick: u16,
}

/// A player's road through college: what moved his clock and why. Every
/// field defaults, so a world saved before the final build loads with none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Roads {
    /// Years his clock was stopped before or during college: a mission, a
    /// military term or a prep school year.
    #[serde(default)]
    pub away_years: u8,
    /// Years added to his clock: the 2020 COVID year, a sixth-year waiver.
    #[serde(default)]
    pub clock_bonus: u8,
    /// He was on a college roster in the fall of 2020.
    #[serde(default)]
    pub covid: bool,
    /// Seasons lost to injury (a medical hardship or a hurt redshirt year),
    /// toward a sixth year.
    #[serde(default)]
    pub injury_seasons: u8,
    /// A sixth year was granted.
    #[serde(default)]
    pub sixth: bool,
    /// A mission or military term in progress.
    #[serde(default)]
    pub away: Option<Away>,
    /// The service academy he entered as a cadet or midshipman (index into
    /// the world's programs), kept by `mark_cadet`. While he is still there
    /// (`cadet`) his clock is the academy's four years in school.
    #[serde(default)]
    pub cadet: Option<u16>,
    /// His undergraduate moves between four-year schools under the college
    /// sports law (`sports_act::sits`): one is free, each later one sits a
    /// season. Moves before the law was signed don't count.
    #[serde(default)]
    pub act_transfers: u8,
}

/// Whether a season ran under the five-year model at a division.
pub fn five_in_five(season: i32, division: Division) -> bool {
    match division {
        Division::FBS | Division::FCS | Division::D2 => season >= FIVE_IN_FIVE_FROM,
        Division::NAIA => season >= NAIA_FIVE_FROM,
        Division::D3 | Division::JUCO => false,
    }
}

/// Whether every year on a roster at a division counts against his seasons,
/// played or not: the five-year model, and Division III from 2004.
pub fn every_year_counts(season: i32, division: Division) -> bool {
    five_in_five(season, division) || division == Division::D3 && season >= D3_ALL_COUNT_FROM
}

/// The games a man may play in `season` and still not use one of his
/// seasons, 0 where any game costs it. `first_year`: his first year in
/// college, the only one Division II's rule covered.
pub fn free_games(season: i32, division: Division, first_year: bool) -> u32 {
    match (division, season) {
        (Division::FBS | Division::FCS, 2018..FIVE_IN_FIVE_FROM) => 4,
        (Division::D2, 2023..=2024) if first_year => 3,
        (Division::D2, 2025) if first_year => 4,
        (Division::NAIA, 2021..NAIA_FIVE_FROM) => 2,
        _ => 0,
    }
}

/// [`free_games`] for a man, by his year in school.
pub fn free_games_of(p: &Person, season: i32, division: Division) -> u32 {
    free_games(season, division, school_year(p, season) <= 1)
}

/// Seasons of competition a player gets at his division in `season`. The
/// NAIA's fifth reaches the men of 2026 too: one whose fourth season that
/// is comes back for 2027.
pub fn seasons_allowed(season: i32, division: Division) -> u32 {
    if five_in_five(season, division) || division == Division::NAIA && season >= FIVE_IN_FIVE_FROM { 5 } else { 4 }
}

/// The seasons of football a junior college player gets, in every era: the
/// NJCAA counts each one he played at any college, a four-year school's
/// included, however long he has been in school (2026-27 bylaws, seasons of
/// participation; the 2005-06 student brochure says the same).
pub const JUCO_SEASONS: u32 = 2;

/// The seasons a man can play for a school at `division` in all, the ones
/// he has used counted: the division's allowance ([`seasons_allowed`]), and
/// at a junior college its own two, whatever a four-year school could still
/// get from him.
fn seasons_there(season: i32, division: Division) -> u32 {
    if division == Division::JUCO { JUCO_SEASONS } else { seasons_allowed(season, division) }
}

/// Whether a junior college could still play him: a season of its two left,
/// the one in play or just played counted.
pub fn juco_open(p: &Person) -> bool {
    p.college_seasons + (p.cal.count_pending as u32) < JUCO_SEASONS
}

/// Whether he is a junior college's own player: on one's roster, and not
/// just arrived there from a four-year school. A man who moves down in
/// January owes it his fall before a four-year school can sign him: the
/// NCAA asks a "4-2-4" transfer to graduate from the junior college and a
/// year to pass since he left his first school (Bylaw 14.5.6). His last
/// row in `college_staff` is the last fall he spent on a college roster,
/// and it has to be at a junior college he has been to since his last
/// four-year school: one who went up in January and came back down by
/// summer owes a new fall. A man who never went up owes none.
pub fn juco_player(p: &Person, programs: &[super::program::Program]) -> bool {
    let juco = |c: usize| programs.get(c).is_some_and(|x| x.division == Division::JUCO);
    if p.stage != Stage::College || !p.college.is_some_and(juco) {
        return false;
    }
    let last = p.college_staff.last().map(|s| s.1);
    match p.path.iter().rposition(|&c| !juco(c)) {
        Some(up) => last.is_some_and(|c| p.path[up + 1..].contains(&c)),
        None => last.is_none_or(juco),
    }
}

/// Seasons he has left to play at `division` from `season` on, this one
/// included: the division's allowance less the seasons he has used, within
/// his five-year clock. Every screen reads it here (minor bug B9), so five
/// seasons show only where the engine gives them (`seasons_allowed`).
pub fn seasons_left(p: &Person, division: Division, season: i32) -> u32 {
    let clock = (clock_last(p) - season + 1).max(0) as u32;
    seasons_allowed(season, division).saturating_sub(p.college_seasons).min(clock)
}

/// Seasons he can still give the school he is at, from `season` on, within
/// his five-year clock. A junior college's sophomore has two seasons left
/// ([`seasons_left`]) and none for the room he leaves.
pub fn seasons_here(p: &Person, division: Division, season: i32) -> u32 {
    let clock = (clock_last(p) - season + 1).max(0) as u32;
    seasons_there(season, division).saturating_sub(p.college_seasons).min(clock)
}

/// Seasons he has left to play after `season` is played, from `season + 1`
/// on: what next July's payday and the portal read. The season in play, or
/// just played and not yet counted (`cal.count_pending`, January 2), counts
/// as used. It is the one read behind `college::no_season_left` (0 means no
/// season left), so no screen counts a man out of eligibility as a year left.
pub fn seasons_after(p: &Person, division: Division, season: i32) -> u32 {
    let clock = (clock_last(p) - season).max(0) as u32;
    seasons_allowed(season + 1, division).saturating_sub(p.college_seasons + p.cal.count_pending as u32).min(clock)
}

/// Seasons he has left after `season` with `season` counted as played,
/// whether or not the engine has counted it yet (`seasons_after` counts it
/// only from fall camp, `cal.count_pending`). Next July's payday reads it
/// from July 1 to fall camp (`front_office::college::payroll_seasons`).
pub fn seasons_after_played(p: &Person, division: Division, season: i32) -> u32 {
    let clock = (clock_last(p) - season).max(0) as u32;
    seasons_allowed(season + 1, division).saturating_sub(p.college_seasons + 1).min(clock)
}

/// Whether `season`, not yet begun, will count against him once he is on
/// the roster at fall camp: every season does under five-in-five and in
/// Division III (`every_year_counts`), and under the old rules one does
/// unless he takes a redshirt, so a man with his redshirt still to use is
/// settled at camp.
pub fn sure_to_count(p: &Person, division: Division, season: i32) -> bool {
    every_year_counts(season, division) || p.redshirt_used
}

/// The first season not yet counted against anyone's eligibility: this
/// football year's until it is counted (January 2, or a January 1 career's
/// first morning: `counted_on`), then the next. The football year itself
/// turns only after the Super Bowl, so from the count to then `w.year` is a
/// season already played: every screen that says what a player has left
/// reads it from here, not from `w.year`.
pub fn next_season(w: &super::World) -> i32 {
    if counted_on(w, w.year).is_some() { w.year + 1 } else { w.year }
}

/// The seasons a man on a roster can play there from `fall` on, `fall`
/// included: 0 when he is gone by then, a junior college's sophomore too.
/// Every page that plans a fall to come reads it here. A season between
/// today and `fall` counts as played, whether or not January 2 has counted
/// it yet, and each fall's own rules say whether he plays it (a senior of
/// 2025 gets a fifth year in 2026). A redshirt sitting the season in play
/// under the old rules doesn't use one on it. Before, a page that read
/// `seasons_left` at the season just played took it off twice from January 2
/// to the Super Bowl, so every man with one season to come read as gone in
/// the portal window.
pub fn seasons_open(w: &super::World, p: &Person, division: Division, fall: i32) -> u32 {
    let next = next_season(w);
    if fall < next {
        // Played already: it stands beside the ones still to come.
        return seasons_open(w, p, division, next) + (next - fall) as u32;
    }
    let sitting = next == w.year
        && w.today >= w.dates.fall_camp
        && !every_year_counts(next, division)
        && !p.cal.count_pending
        && p.stage == Stage::College;
    let plays = |f: i32| {
        let used = p.college_seasons + ((f - next) as u32).saturating_sub(sitting as u32);
        used < seasons_there(f, division)
    };
    (fall..=clock_last(p)).take_while(|&f| plays(f)).count() as u32
}

/// The season in play for a man whose team still has a game of it left
/// after January 2 counted it (`counted_on`): None once his team is done,
/// or he is in the portal and out of it. His roster lists his class and his
/// season left as they were in the fall until then, as a real one does: a
/// senior in a semifinal is a senior. A career that starts before the count
/// reads next season's classes everywhere from its first morning (Cain
/// 2026-12-09), so nothing holds there.
pub fn season_in_play(w: &super::World, p: &Person) -> Option<i32> {
    let day = counted_on(w, w.year)?;
    let cs = w.college.as_ref().filter(|c| c.year == w.year)?;
    let team = p.college?;
    let playing = day >= crate::calendar::anchors::eligibility_day(w.year)
        && matches!(p.stage, Stage::College | Stage::Declared)
        && !p.cal.portal.is_some_and(|e| e.open(w.today))
        && super::college::playing_on(cs, team);
    playing.then_some(w.year)
}

/// Whether a college player has no season left to play: every season his
/// division gives him used, or his five-year clock run out, from the next
/// season he could play on (the engine's own read, `college::no_season_left`,
/// once the season is counted). He stays on the roster until he leaves, and
/// the screens mark him in red (Cain 2026-12-12: "players that have no more
/// eligiblity left to be marked red").
pub fn out_of_eligibility(w: &super::World, p: &Person) -> bool {
    p.stage == Stage::College && seasons_left(p, division_of(p, &w.programs), next_season(w)) == 0
}

/// The last season his five-year clock allows: five seasons from the fall
/// after his class, plus the years it stopped and the years added.
///
/// A cadet or midshipman's clock is his academy's, not the NCAA's: Army,
/// Navy and Air Force graduate and commission their men at the end of
/// their fourth year in school, so his last season is that fourth fall
/// (`cadet`). Nothing the NCAA gives (five in five from 2026, a redshirt,
/// the 2020 COVID year, a sixth year) keeps him on past it: he has a
/// commission and his service waiting. Before 2026-12-22 every academy
/// senior inside five years read as back for a fifth season.
pub fn clock_last(p: &Person) -> i32 {
    if cadet(p) {
        return p.class_of + ACADEMY_YEARS - 1 + p.roads.away_years as i32;
    }
    p.class_of + 4 + p.roads.away_years as i32 + p.roads.clock_bonus as i32
}

/// The years a service academy keeps its cadets and midshipmen: four, to
/// graduation and a commission.
pub const ACADEMY_YEARS: i32 = 4;

/// Whether he is a cadet or midshipman at a service academy today: the
/// academy he entered (`Roads::cadet`) is still his college. One who left
/// for another school plays on that school's clock.
pub fn cadet(p: &Person) -> bool {
    p.roads.cadet.is_some() && p.roads.cadet.map(usize::from) == p.college
}

/// Notes a college man at a service academy as its cadet (`cadet`), so
/// his clock reads the academy's four years. Called where a man joins an
/// academy's roster (enrollment, a walk-on), at every fall camp and
/// January count, and on load for a file from before the field.
pub(crate) fn mark_cadet(p: &mut Person, programs: &[super::program::Program]) {
    if p.stage == Stage::College
        && let Some(c) = p.college
        && super::ncaa::service_academy(&programs[c])
    {
        p.roads.cadet = Some(c as u16);
    }
}

/// Every man on an academy's roster marked as its cadet (`mark_cadet`):
/// for a file saved before the field, read when it loads.
pub(crate) fn mark_cadets(w: &mut super::World) {
    let programs = &w.programs;
    for p in w.people.iter_mut() {
        mark_cadet(p, programs);
    }
}

/// His year in school in `season` (1 for a first-year player), not
/// counting years away.
pub fn school_year(p: &Person, season: i32) -> i32 {
    season - p.class_of + 1 - p.roads.away_years as i32
}

/// The years in school he has behind him as of the season in play (or the
/// one to come once it's counted): `school_year` less one, never below 0.
/// It is the "freshman", "sophomore" and "senior" of every line, tip and
/// storyline, so a redshirt or a man who sat for grades is read by the
/// years he has been enrolled, not the seasons he has played
/// (`college_seasons` is for eligibility only).
pub fn years_done(w: &super::World, p: &Person) -> u32 {
    (school_year(p, next_season(w)) - 1).max(0) as u32
}

/// The football years he has been on his team before `season`: on his
/// college's roster (a year he practised and didn't play counts: a
/// redshirt, a transfer's sit, a year out for grades), or seasons with his
/// NFL club. A transfer starts again at his new school. What he knows of
/// his team's playbook reads it, and whether he is new to the room; his
/// eligibility reads his seasons played (`college_seasons`) and his class
/// his year in school (`college_class`).
pub fn years_on_team(p: &Person, season: i32) -> u32 {
    match p.stage {
        Stage::College => {
            let Some(c) = p.college else { return 0 };
            let mut years: Vec<i32> =
                p.college_staff.iter().filter(|s| s.1 == c && s.0 < season).map(|s| s.0).collect();
            years.dedup();
            years.len() as u32
        }
        Stage::Pro => p.pro.as_ref().map_or(0, |c| {
            let mut years: Vec<i32> = c
                .seasons
                .iter()
                .filter(|s| s.team.is_some() && s.team == c.team && s.year < season)
                .map(|s| s.year)
                .collect();
            years.dedup();
            years.len() as u32
        }),
        _ => 0,
    }
}

/// The years he has been in school before `next` without a season of
/// competition counting: a redshirt, a medical hardship, a year sat as a
/// transfer, for grades or on suspension. `next` is the first season not
/// yet counted (`next_season`), so `college_seasons` holds every season
/// before it. The 2020 COVID year isn't one: nobody's counted.
pub fn uncounted_years(p: &Person, next: i32) -> u32 {
    let before = (school_year(p, next) - 1).max(0) as u32;
    let covid = (p.roads.covid && next > COVID_SEASON) as u32;
    before.saturating_sub(p.college_seasons + covid)
}

/// His class in `season` as a college roster lists it (Cain 2026-12-20: a
/// man on campus his fourth year, in his last season, read "RS Fr"): his
/// year in school, one back with a redshirt once he has had a year that
/// didn't count (a redshirt freshman is in his second year, a redshirt
/// senior his fifth). Returns the class from 0 (freshman) to 4 (a fifth
/// year or more without a redshirt, or a sixth with one; rosters call both
/// seniors) and whether he is a redshirt. `next` is the first season not
/// yet counted (`next_season`). A season after `next` reads him as playing
/// every year from now, except the one in play when he is sitting it under
/// the old rules (a redshirt or a sit, counted as not played on January 2).
/// Before, every screen read his class from the seasons he had used, so
/// each year sat held him back another class: a redshirt year, a transfer
/// sit and a year out for grades left a man at 22 a redshirt freshman.
pub fn college_class(p: &Person, season: i32, next: i32, division: Division) -> (u32, bool) {
    let year = school_year(p, season).max(1) as u32;
    let sitting_now = season > next
        && p.stage == Stage::College
        && !five_in_five(next, division)
        && (p.redshirt_used || p.cal.academic_sit)
        && !p.cal.count_pending;
    let rs = uncounted_years(p, next) > 0 || sitting_now;
    ((year - 1).saturating_sub(rs as u32).min(4), rs)
}

/// His class today as his roster lists it (`college_class` for the next
/// season not yet counted: the season in play until January 2 counts it,
/// then the one to come). A team still in its playoff keeps the season's
/// classes until its last game (`season_in_play`).
pub fn class_now(w: &super::World, p: &Person) -> (u32, bool) {
    let next = next_season(w);
    if let Some(season) = season_in_play(w, p) {
        // The class he had before the count: a year it left uncounted isn't
        // one of his redshirt years yet.
        let sat = w.college.as_ref().is_some_and(|c| c.sat.contains(&p.player.id)) as u32;
        let rs = uncounted_years(p, next).saturating_sub(sat) > 0;
        let year = school_year(p, season).max(1) as u32;
        return ((year - 1).saturating_sub(rs as u32).min(4), rs);
    }
    college_class(p, next, next, division_of(p, &w.programs))
}

/// His depth chart role as a label reads it. Where every year on the roster
/// counts (`every_year_counts`: five years to play five, and Division III)
/// there are no redshirts: the chart's "redshirt" there is only a man held
/// off the travel squad, a backup. A man who really sat (a redshirt kept from the old rules,
/// a grades sit, a transfer's sit) keeps the word. Only labels read it: the
/// chart's own role still decides growth and the travel squad.
pub fn label_role(w: &super::World, p: &Person) -> Option<crate::player::PlayingTime> {
    use crate::player::PlayingTime;
    match p.last_role {
        Some(PlayingTime::Redshirt)
            if p.stage == Stage::College
                && !p.redshirt_used
                && !p.cal.academic_sit
                && !p.cal.sitting_transfer
                && !p.cal.transfer_sit
                && every_year_counts(next_season(w), division_of(p, &w.programs)) =>
        {
            Some(PlayingTime::Backup)
        }
        r => r,
    }
}

/// The role on the `k`th row of his season history as a label reads it,
/// the row's own season in hand (the rows keep none: `record_season` counts
/// it back from his birth date), and `below`, the division he played it at
/// where the row says only that it was below Division I. The same rule as
/// `label_role`: where every year counts a row's "redshirt" is only a man
/// held off the travel squad, a backup. A row can't say whether that year was a real sit, so only his
/// latest row keeps the word, and only while a grades or transfer sit is
/// still on his card.
pub fn label_row_role(p: &Person, k: usize, season: i32, below: Option<Division>) -> crate::player::PlayingTime {
    use crate::player::{Level, PlayingTime};
    let h = &p.player.history[k];
    let division = match h.level {
        Level::FBS => Division::FBS,
        Level::FCS => Division::FCS,
        Level::SmallCollege if below.is_some() => below.unwrap_or(Division::JUCO),
        _ => return h.playing_time,
    };
    let real_sit =
        k + 1 == p.player.history.len() && (p.cal.academic_sit || p.cal.sitting_transfer || p.cal.transfer_sit);
    if h.playing_time == PlayingTime::Redshirt && every_year_counts(season, division) && !real_sit {
        PlayingTime::Backup
    } else {
        h.playing_time
    }
}

/// Settles the 2020 season for a college man: it counted for nobody and gave
/// every clock a year. A camp redshirt of 2020 (the chart's redshirt, set at
/// fall camp, no grades sit) hadn't used his redshirt either, so the flag
/// goes back to unused: he can still take it in 2021.
pub(crate) fn settle_covid_year(p: &mut Person) {
    let camp_redshirt = p.last_role == Some(crate::player::PlayingTime::Redshirt)
        && p.redshirt_used
        && !p.cal.academic_sit
        && !p.cal.sitting_transfer;
    if camp_redshirt {
        p.redshirt_used = false;
    }
}

/// Whether he has no college football left after `season` at `division`:
/// his seasons are used up, or his clock has run out.
pub fn exhausted_after(p: &Person, division: Division, season: i32) -> bool {
    p.college_seasons >= seasons_allowed(season, division) || season >= clock_last(p)
}

/// The division a player's eligibility is read at: his program's, or
/// FBS's for someone between programs (the stricter old rule never applies
/// to the five-year model's players).
pub fn division_of(p: &Person, programs: &[super::program::Program]) -> Division {
    p.college.map_or(Division::FBS, |c| programs[c].division)
}

/// Whether the 2020 COVID year is the only thing keeping him eligible
/// after `season`: without it, his seasons or his clock would be done.
pub fn on_covid_year(p: &Person, division: Division, season: i32) -> bool {
    // A cadet graduates on his academy's clock: no year comes back to him.
    if !p.roads.covid || cadet(p) || exhausted_after(p, division, season) {
        return false;
    }
    // Without the COVID year his 2020 season would have counted (if he
    // played in it) and his clock would end a year sooner.
    p.college_seasons + 1 >= seasons_allowed(season, division) || season + 1 >= clock_last(p)
}

/// The chance a player whose COVID year is all he has left comes back for
/// it: starters most, as the AP's count of 2021's super seniors (about 8 a
/// FBS team) and its team examples (New Mexico 14, Appalachian State 13)
/// show. Claude's pick inside that count (proposed in the final build):
/// starters 60%, rotation 45%, backups 25%, the rest 12%.
pub fn covid_return_chance(p: &Person) -> f64 {
    match p.last_role {
        Some(PlayingTime::Starter) => 0.6,
        Some(PlayingTime::Rotation) => 0.45,
        Some(PlayingTime::Backup) => 0.25,
        _ => 0.12,
    }
}

/// Whether he is a 2020 senior back for his COVID year in 2021, when the
/// NCAA left such players out of the scholarship limits for that year.
pub fn covid_senior(p: &Person, season: i32) -> bool {
    season == COVID_SEASON + 1
        && p.roads.covid
        && !cadet(p)
        && (p.college_seasons + 1 >= 4 || COVID_SEASON >= clock_last(p) - 1)
}

/// Whether a season's injury took most of it: a major injury, or half the
/// season's games missed.
pub fn hurt_most_of_season(p: &Person) -> bool {
    p.player.history.last().is_some_and(|h| {
        h.events.has(DevelopmentEvent::MajorInjury)
            || h.games_missed * 2 >= crate::development::season_games(h.level).max(1)
    })
}

/// The medical hardship line: three games or 30% of his team's games,
/// whichever is more (Bylaw 12.8.4.2).
pub fn hardship_games(team_games: u32) -> u32 {
    3.max((0.3 * team_games as f64).floor() as u32)
}

/// The share of a state's people who are Latter-day Saints (church
/// membership against state population, about 2020-24: Utah about 42%,
/// Idaho 19%, Wyoming 9%, Nevada and Arizona 6%, Hawaii and Alaska 5%,
/// Montana, Oregon and Washington 4%; under 2% elsewhere). Pacific
/// Islander families are far more often members (about a third of
/// Tongans and Samoans in the U.S.). Read from the church's own state
/// counts against the Census; rounded.
fn lds_share(state: &str, polynesian: bool) -> f64 {
    let base = match state {
        "UT" => 0.42,
        "ID" => 0.19,
        "WY" => 0.09,
        "NV" | "AZ" => 0.06,
        "HI" | "AK" => 0.05,
        "MT" | "OR" | "WA" => 0.04,
        "NM" | "CO" => 0.025,
        "CA" | "NE" | "ND" | "SD" | "KS" | "OK" | "TX" | "MO" | "VA" | "AR" => 0.015,
        _ => 0.008,
    };
    if polynesian { (base * 2.0_f64).max(0.33) } else { base }
}

/// Whether a person is a Latter-day Saint: a fixed draw against his home
/// state's share, from his id (never stored; the same answer every time).
pub fn latter_day_saint(p: &Person, state_code: &str, seed: u64) -> bool {
    let poly = p.ethnicity == super::ethnicity::Ethnicity::Polynesian;
    super::season::key_uniform(seed ^ 0x1D5_0000, p.player.id as u64) < lds_share(state_code, poly)
}

/// The chance a Latter-day Saint with a college place serves a mission, by
/// the year he would go (Claude's pick, proposed in the final build): 40%
/// before the age dropped to 18 (October 2012), 45% after it, 30% from the
/// NIL era (2021), when leaving for two years began to cost real money.
/// About a third of the church's young men serve; athletes headed to BYU,
/// Utah and Utah State far more often, top recruits elsewhere less.
pub fn mission_chance(year: i32) -> f64 {
    match year {
        ..=2012 => 0.40,
        2013..=2020 => 0.45,
        _ => 0.30,
    }
}

/// Of those who serve, the share who go straight from high school rather
/// than after a first college year: before October 2012 a young man had
/// to be 19, so most played a season first; after it most left at 18.
pub fn mission_from_high_school(year: i32) -> f64 {
    if year <= 2012 { 0.35 } else { 0.75 }
}

/// Whether a stage holds a person away from football for now.
pub fn is_away(p: &Person) -> bool {
    p.stage == Stage::Away
}

/// Of the unsigned graduates good enough to have played somewhere, the
/// share who enlist each year, and of those the share who come back to
/// walk on after a four-year term (Claude's picks, proposed in the final
/// build): about 3% of young men enlist out of high school (the services'
/// own accession counts against graduating classes), and a few in four of
/// the athletes among them try to play again on the GI Bill.
const ENLIST: f64 = 0.03;
const VETERAN_RETURNS: f64 = 0.25;

/// The summer roads (A3), run on the day signees arrive for summer school:
/// missionaries and veterans come home, Latter-day Saint signees and
/// first-year players leave on missions, and a few unsigned graduates
/// enlist. Each road's chance is drawn from the player's id on its own
/// stream, so nothing else in the world moves.
pub(crate) fn summer_roads(w: &mut super::World) {
    use super::season::key_uniform;
    let year = w.year;
    let seed = w.options.seed as u64 ^ ((year as u64) << 24) ^ 0xA3_5A3;
    let today = w.today;
    // Coming home first: a held place becomes a signing, so enrolment takes him in.
    let mut walkers: Vec<usize> = Vec::new();
    let mut officers: Vec<(usize, Option<Rights>)> = Vec::new();
    for (i, p) in w.people.iter_mut().enumerate() {
        if p.stage != Stage::Away {
            continue;
        }
        let Some(a) = p.roads.away else {
            p.stage = Stage::Done;
            continue;
        };
        if (a.until as i32) > year {
            continue;
        }
        p.roads.away = None;
        // An academy graduate done with his active years goes to the pros
        // (`ncaa::active_first`), not back to college.
        if a.kind == AwayKind::Service {
            officers.push((i, a.rights));
            continue;
        }
        w.log.returned += 1;
        let age = p.row_age();
        match a.program.map(|c| c as usize).filter(|&c| w.programs[c].plays(year)) {
            Some(c) => {
                w.kept.note_day(today, i);
                w.kept.note_signed(i, c);
                p.cal.signed = Some(super::Signed {
                    program: c,
                    walk_on: p.walk_on,
                    date: today,
                    early_enrollee: false,
                    flipped: false,
                    committed: None,
                });
                let name = &w.programs[c].real_name;
                p.note(format!("Home from {} at {age}, he joined {name}, which had held his place.", a.kind.name()));
            }
            None => {
                p.stage = Stage::Done;
                walkers.push(i);
            }
        }
    }
    for (i, rights) in officers {
        service_done(w, i, rights);
    }
    // Home without a place: he walks on at the best program in his home
    // state where he would make the two-deep's back half, as a 21- to
    // 23-year-old freshman.
    for i in walkers {
        let state = w.high_schools[w.people[i].hs].state;
        let ovr = w.people[i].player.overall();
        let mut best: Option<(Division, usize)> = None;
        for (j, prog) in w.programs.iter().enumerate() {
            if prog.state != state || !prog.plays(year) || prog.division == Division::JUCO {
                continue;
            }
            let mut r: Vec<f64> = prog
                .roster
                .iter()
                .filter(|&&k| w.people[k].stage == Stage::College)
                .map(|&k| w.people[k].player.overall())
                .collect();
            if r.is_empty() {
                continue;
            }
            r.sort_by(|a, b| a.same_cmp(b));
            let bar = r[r.len() * 2 / 5];
            if ovr >= bar && best.is_none_or(|(d, _)| (prog.division as usize) < d as usize) {
                best = Some((prog.division, j));
            }
        }
        let p = &mut w.people[i];
        let age = p.row_age();
        match best {
            Some((_, j)) => {
                p.stage = Stage::College;
                p.college = Some(j);
                w.kept.note_college(i, j);
                p.path.push(j);
                p.walk_on = true;
                p.note(format!(
                    "Walked on at {} at {age}, older than every freshman around him.",
                    w.programs[j].real_name
                ));
                w.log.tryouts += 1;
            }
            None => p.note(format!("Back home at {age}, he found no team with a place for him.")),
        }
    }
    // Leaving: missions from signees and first-year players, enlistment
    // from the unsigned graduates near the top of their state.
    let mut top: Vec<Vec<(f64, usize)>> = vec![Vec::new(); w.states.len()];
    for (i, p) in w.people.iter().enumerate() {
        if p.stage == Stage::Done && p.class_of == year && p.path.is_empty() && p.college.is_none() && p.pro.is_none() {
            top[w.high_schools[p.hs].state].push((p.player.overall(), i));
        }
    }
    let mut unsigned: Vec<usize> = Vec::new();
    for list in top.iter_mut() {
        list.sort_by(|a, b| b.0.same_cmp(&a.0));
        unsigned.extend(list.iter().take(40).map(|x| x.1));
    }
    let m = mission_chance(year);
    let h = mission_from_high_school(year);
    for i in 0..w.people.len() {
        let p = &w.people[i];
        let state = w.states[w.high_schools[p.hs].state].code.as_str();
        let u = key_uniform(seed, p.player.id as u64);
        // Top recruits serve less often: the money and the draft clock weigh more.
        let star = if p.stars >= 4 { 0.4 } else { 1.0 };
        let signee = p.stage == Stage::HighSchool && p.class_of == year && p.cal.signed.is_some();
        // A player in the transfer portal is moving schools, not leaving.
        let first_year = p.stage == Stage::College
            && school_year(p, year) == 2
            && p.roads.away_years == 0
            && p.cal.portal.is_none()
            && p.college.is_some_and(|c| w.programs[c].division != Division::JUCO);
        if !(signee || first_year) || !latter_day_saint(p, state, w.options.seed as u64) {
            continue;
        }
        let chance = if signee { m * h } else { m * (1.0 - h) / (1.0 - m * h) } * star;
        if u >= chance {
            continue;
        }
        let program = if signee { p.cal.signed.map(|s| s.program) } else { p.college };
        let p = &mut w.people[i];
        if let Some(s) = p.cal.signed {
            p.walk_on = s.walk_on;
        }
        p.stage = Stage::Away;
        p.cal.signed = None;
        p.college = None;
        p.roads.away_years = p.roads.away_years.saturating_add(2);
        p.roads.away = Some(Away {
            kind: AwayKind::Mission,
            until: (year + 2) as i16,
            program: program.map(|c| c as u16),
            rights: None,
        });
        w.log.missions += 1;
        let age = p.row_age();
        let name = program.map_or("", |c| w.programs[c].real_name.as_str());
        p.note(if signee {
            format!("Left at {age} on a two-year church mission before enrolling; {name} held his place.")
        } else {
            format!("Left {name} at {age} after his first year for a two-year church mission; his place is held.")
        });
    }
    for i in unsigned {
        let p = &w.people[i];
        let u = key_uniform(seed ^ 0x5E_4D1, p.player.id as u64);
        let state = w.states[w.high_schools[p.hs].state].code.as_str();
        let lds = latter_day_saint(p, state, w.options.seed as u64);
        let p = &mut w.people[i];
        let age = p.row_age();
        if lds && u < m {
            // A Latter-day Saint nobody signed can still serve and walk on after.
            p.stage = Stage::Away;
            p.roads.away_years = p.roads.away_years.saturating_add(2);
            p.roads.away =
                Some(Away { kind: AwayKind::Mission, until: (year + 2) as i16, program: None, rights: None });
            w.log.missions += 1;
            p.note(format!("Left at {age} on a two-year church mission, meaning to walk on when he got home."));
        } else if u < ENLIST * VETERAN_RETURNS {
            p.stage = Stage::Away;
            p.roads.away_years = p.roads.away_years.saturating_add(4);
            p.roads.away =
                Some(Away { kind: AwayKind::Military, until: (year + 4) as i16, program: None, rights: None });
            w.log.enlisted += 1;
            p.note(format!("Enlisted at {age} for a four-year term, meaning to play again after it."));
        } else if u < ENLIST {
            p.note(format!("Enlisted in the military at {age}."));
        }
    }
    w.rebuild_rosters();
}

/// The oldest an academy graduate done with his service tries the league
/// as a free agent with no club holding his rights: a man past it has been
/// away from the game too long for a club to look (proposed, not
/// confirmed).
const SERVICE_FA_AGE: u32 = 26;

/// An academy graduate's active duty is done, at the summer roads: a man
/// whose rights a club held signs his rookie deal with it on the reserve
/// route; one nobody drafted tries the league as a free agent if he is
/// young enough, or leaves football.
fn service_done(w: &mut super::World, i: usize, rights: Option<Rights>) {
    let age = w.people[i].row_age();
    match rights {
        Some(r) => {
            super::pro::join_after_service(w, i, r);
            let p = &mut w.people[i];
            p.stage = Stage::Pro;
            w.log.service_returns += 1;
            let note = match p.pro.as_ref().and_then(|c| c.team) {
                Some(t) => format!(
                    "Done with his active duty at {age}, he moved to the reserve and signed his rookie deal with the {}, who had held his rights since {}.",
                    w.nfl[t].name, r.year
                ),
                None => format!(
                    "Done with his active duty at {age}, he moved to the reserve; the club that drafted him was gone, so he came to the league a free agent."
                ),
            };
            w.people[i].note(note);
        }
        None if age <= SERVICE_FA_AGE => {
            super::pro::join_street(w, i);
            let p = &mut w.people[i];
            p.stage = Stage::Pro;
            w.log.service_returns += 1;
            p.note(format!(
                "Done with his active duty at {age}, he moved to the reserve and came to the league a free agent."
            ));
        }
        None => {
            let p = &mut w.people[i];
            p.stage = Stage::Done;
            p.note(format!("Done with his active duty at {age}, he stayed out of football."));
        }
    }
}

/// The morning `season` was counted against everyone's eligibility, once
/// it has been (`college::settle_eligibility`): its eligibility day
/// (`anchors::eligibility_day`), or the first morning of a career that
/// started on January 1, before it (minor bug 426). The Calendar puts its
/// "Class years move up" line on that day.
pub fn counted_on(w: &super::World, season: i32) -> Option<crate::calendar::Date> {
    [w.college.as_ref(), w.college_prev.as_ref()]
        .into_iter()
        .flatten()
        .find(|c| c.year == season)
        .and_then(|c| c.settled)
}
