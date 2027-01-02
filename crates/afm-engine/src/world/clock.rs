//! Section 4: the daily clock (T1). The world runs one day at a time, from
//! the day after one Super Bowl to the day after the next (a football year),
//! and every system acts on its own real day under that day's rule book:
//! the NFL offseason and season, the college year (camp, Saturdays, polls,
//! the postseason by era, the portal and the draft deadlines), each state's
//! high school season, recruiting stages and the coaching carousels.
//!
//! The 30 hidden years, the 2026 start and every later year run through
//! this same clock (one code path, build plan rule 1).

use super::college::{self, PollKind};
use super::data::Division;
use super::{CalendarLog, World, hs_year, nfl_year, recruiting, staff};
use crate::calendar::data::MEDIA_DAYS;
use crate::calendar::date_text;
use crate::calendar::rules::TransferRule;
use crate::calendar::zone;
use crate::calendar::{Date, Event, Kind, Level, Loudness, Moment, Weekday, YearDates, junior_spans};
use crate::same::Same;

/// Time spent per step, printed each year with AFM_PROFILE set (tooling).
static PROFILE: std::sync::Mutex<Vec<(&'static str, f64)>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn timed<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    if std::env::var_os("AFM_PROFILE").is_none() {
        return f();
    }
    let t = std::time::Instant::now();
    let out = f();
    let dt = t.elapsed().as_secs_f64();
    let mut v = PROFILE.lock().unwrap();
    match v.iter_mut().find(|x| x.0 == name) {
        Some(x) => x.1 += dt,
        None => v.push((name, dt)),
    }
    out
}

pub(crate) fn print_profile(year: i32) {
    if std::env::var_os("AFM_PROFILE").is_none() {
        return;
    }
    let mut v = std::mem::take(&mut *PROFILE.lock().unwrap());
    v.sort_by(|a, b| b.1.same_cmp(&a.1));
    let parts: Vec<String> = v.iter().take(24).map(|(n, t)| format!("{n} {t:.2}s")).collect();
    eprintln!("PROFILE {year}: {}", parts.join(", "));
}

/// One football year: days until the next one starts.
pub(crate) fn advance_year(w: &mut World) {
    let year = w.year;
    while w.year == year {
        advance_day(w);
    }
}

/// Which day of a portal window it is: the windows by era (T3, T11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum PortalWindow {
    Winter,
    Spring,
    /// After a head coach change (T3): 30 days from five days after the
    /// carousel (seasons 2022-2024), then 15 days from five days after the
    /// new coach's hire (2025 on).
    CoachChange,
    /// After May commencement (part B 36): graduates with a season left,
    /// outside the windows until 2024 (graduate transfers were exempt).
    Graduate,
}

/// The transfer windows of the offseason after `season`: (opens, closes,
/// which). Before 2018 there was no portal: a transfer asked his school for
/// a release after the season (modelled as a January "window"). 2018-2021
/// the portal was open all year; most entered after the season. From the
/// 2022 season: a winter window and a spring window; from the 2025 season
/// one January window (Jan 2-16).
pub(crate) fn portal_windows(season: i32, rule: TransferRule) -> Vec<(Date, Date, PortalWindow)> {
    let s = season;
    match rule {
        TransferRule::Permission | TransferRule::OpenPortal => {
            // No windows: players left after their season (each entrant's
            // day follows his team's last game, part D 21) and again after
            // spring practice, to the end of May (part D 22).
            let spring = Date::nth_weekday(s + 1, 4, Weekday::Sat, 3).add(2);
            vec![
                (Date::ymd(s, 12, 1).on_or_after(Weekday::Mon), Date::ymd(s + 1, 1, 31), PortalWindow::Winter),
                (spring, Date::ymd(s + 1, 5, 31), PortalWindow::Spring),
            ]
        }
        TransferRule::Windows => {
            let (open, close) = match s {
                2022 => (Date::ymd(2022, 12, 5), Date::ymd(2023, 1, 18)),
                2023 => (Date::ymd(2023, 12, 4), Date::ymd(2024, 1, 2)),
                _ => (Date::ymd(s, 12, 9), Date::ymd(s, 12, 28)),
            };
            let spring = if s == 2024 {
                (Date::ymd(2025, 4, 16), Date::ymd(2025, 4, 25))
            } else {
                (Date::ymd(s + 1, 4, 15), Date::ymd(s + 1, 4, 30))
            };
            vec![(open, close, PortalWindow::Winter), (spring.0, spring.1, PortalWindow::Spring)]
        }
        TransferRule::January => {
            let (open, close) = crate::calendar::anchors::january_window(s);
            vec![(open, close, PortalWindow::Winter)]
        }
    }
}

/// The commitment waves of the class signing next (T5.2): after junior
/// days (part D 12), after the spring evaluation period, in mid-June after
/// the camps and junior officials (part D 13), at the end of summer and at
/// the end of October.
pub(crate) const COMMIT_WAVES: [(u32, u32); 5] = [(3, 20), (4, 30), (6, 15), (8, 31), (10, 31)];

/// The recruiting week of the class signing next (thread "Make AI schools
/// offer on real days"): every seventh day from the first wave to the end
/// of November, and each wave's own day (the services' rating days), the
/// staffs' boards and offers move and the recruits whose time has come
/// decide. The window `d` falls in (the last wave on or before it).
/// Cain agreed 2026-11-15: a week, the cadence real staffs set their
/// boards and offers by.
pub(crate) fn recruiting_week(y: &YearDates, d: Date) -> Option<u8> {
    let first = Date::ymd(y.season, COMMIT_WAVES[0].0, COMMIT_WAVES[0].1);
    let last = Date::ymd(y.season, 11, 30);
    if d < first || d > last {
        return None;
    }
    let wave = COMMIT_WAVES.iter().any(|&(m, day)| Date::ymd(y.season, m, day) == d);
    if !wave && first.days_to(d) % 7 != 0 {
        return None;
    }
    COMMIT_WAVES.iter().rposition(|&(m, day)| Date::ymd(y.season, m, day) <= d).map(|k| k as u8)
}

/// The college all-star games of a football year's January, with their dates.
fn all_star_games(y: &YearDates) -> [(Date, &'static str); 4] {
    [
        (y.senior_bowl, "Senior Bowl"),
        (y.shrine_bowl, "East-West Shrine Bowl"),
        (y.hbcu_bowl, "HBCU Legacy Bowl"),
        (y.nflpa_bowl, "NFLPA Collegiate Bowl"),
    ]
}

/// The one day the college all-star games name their rosters (F7): a week
/// before the first game held, but after the FBS and FCS title games, so
/// the finalists' seniors are in the pool, and after the draft withdrawal
/// day when the first game allows it, so the declared underclassmen are
/// all in and none who withdraws holds an invite. A first game before the
/// withdrawal day names them the day before it.
pub(crate) fn all_star_roster_day(y: &YearDates) -> Date {
    let first = all_star_games(y)
        .iter()
        .filter(|g| recruiting::all_star_held(g.1, y.season + 1))
        .map(|g| g.0)
        .min()
        .expect("the Senior Bowl is held every year");
    let fcs_final = y.fcs_rounds.last().copied().unwrap_or(y.title_game);
    first.add(-7).max(y.title_game.add(1)).max(fcs_final.add(1)).max(y.declare_withdraw.min(first.add(-1)))
}

/// The day high school coaching changes are made (January, after the state
/// finals and the college carousel's hires).
pub(crate) fn hs_carousel_day(y: &YearDates) -> Date {
    Date::ymd(y.season + 1, 1, 20)
}

/// The day June transfers happen: each state's transfer season, after the
/// school year ends.
fn hs_transfer_day(y: &YearDates) -> Date {
    hs_year::transfer_day(y.season)
}

/// Bodies grow by the date (update 3, A16): each person's years past his
/// whole-year age today, from his birthday.
fn grow_bodies(w: &mut World, d: Date) {
    use rayon::prelude::*;
    let unknown = crate::calendar::born::unknown();
    // Each person on his own, on all cores (world speed lane).
    w.people.par_iter_mut().with_min_len(4096).for_each(|p| {
        p.player.grow = if p.born == unknown {
            0.0
        } else {
            let years = f64::from(d.0 - p.born.0) / 365.2425;
            (years - f64::from(p.player.age)).clamp(0.0, 2.0) as f32
        };
    });
}

/// The world's steps at their Eastern hours (the six-part day, player
/// immersion I1, `docs/design/day-sections.md`): day minutes after 5:00 AM
/// Eastern (`calendar::zone::et`). The day runs a step at a time in clock
/// order, so a decision made at the 1 PM stop reaches the 4 PM step of the
/// same day. Where real life sets the hour the step keeps it (the 4 PM
/// deadlines, the draft nights, kickoffs); where it sets none the hour is
/// the sender's own day (office hours, the evening's recruiting calls, the
/// overnight stories). The hours without a source are proposed, not
/// confirmed (see `docs/reference/how-it-works/clock.md`).
pub mod hour {
    use crate::calendar::zone::et;
    /// 5:00 AM: the day's bookkeeping and its lines for the whole day.
    pub const DAWN: u16 = et(5, 0);
    /// 6:00 AM: the morning paper ("on this day").
    pub const PAPER: u16 = et(6, 0);
    /// 7:00 AM: staff meetings and the week's training plan.
    pub const PLAN: u16 = et(7, 0);
    /// 8:00 AM: Black Monday's firings.
    pub const EARLY: u16 = et(8, 0);
    /// 10:00 AM: office hours (the books, compliance, the front offices).
    pub const OFFICE: u16 = et(10, 0);
    /// 11:00 AM: the NFL's moves of the day.
    pub const WIRE: u16 = et(11, 0);
    /// Noon: poll and bracket releases, all-star rosters.
    pub const NOON: u16 = et(12, 0);
    /// 1:00 PM: college Sunday's moves, press conferences, trade calls.
    pub const AFTERNOON: u16 = et(13, 0);
    /// 2:00 PM: Sunday's polls.
    pub const POLLS: u16 = et(14, 0);
    /// 3:00 PM: declarations, coaching hires.
    pub const LATER: u16 = et(15, 0);
    /// 4:00 PM: the NFL's deadlines (claims, tags, the league year, cutdown).
    pub const DEADLINE: u16 = et(16, 0);
    /// 5:00 PM: the free agents' agreed deals.
    pub const MARKET: u16 = et(17, 0);
    /// 6:00 PM: award finalists, signing day's class rankings.
    pub const AWARDS: u16 = et(18, 0);
    /// 6:30 PM: after the afternoon's practices.
    pub const PRACTICE: u16 = et(18, 30);
    /// 7:30 PM: the playoff committee's Tuesday rankings.
    pub const CFP: u16 = et(19, 30);
    /// 8:00 PM: recruiting's evening (offers, visits, commitments).
    pub const EVENING: u16 = et(20, 0);
    /// 8:45 PM: the Heisman.
    pub const HEISMAN: u16 = et(20, 45);
    /// 9:00 PM: award shows, the Hall of Fame class.
    pub const SHOW: u16 = et(21, 0);
    /// 10:30 PM: transfers' commitments break online.
    pub const NIGHT: u16 = et(22, 30);
    /// 11:30 PM: the night after the Super Bowl.
    pub const LATE_NIGHT: u16 = et(23, 30);
    /// 1:00 AM: the season's end after a night title game.
    pub const OVERNIGHT: u16 = et(1, 0);
    /// 4:00 AM: the day's stories, after every game is over.
    pub const LATE: u16 = et(4, 0);
    /// 4:30 AM: injuries heal a day.
    pub const HEAL: u16 = et(4, 30);

    /// Every fixed step, in clock order.
    pub const FIXED: [u16; 23] = [
        DAWN, PAPER, PLAN, EARLY, OFFICE, WIRE, NOON, AFTERNOON, POLLS, LATER, DEADLINE, MARKET, AWARDS, PRACTICE, CFP,
        EVENING, HEISMAN, SHOW, NIGHT, LATE_NIGHT, OVERNIGHT, LATE, HEAL,
    ];

    /// How long a game runs, kickoff to final whistle, in minutes: the
    /// NFL about 3 hours, college about 3:15, high school about 2:30
    /// (proposed, not confirmed).
    pub const NFL_GAME: u16 = 185;
    pub const COLLEGE_GAME: u16 = 195;
    pub const HS_GAME: u16 = 150;
}

/// One day on the clock: every step left of today, then the next morning.
/// An open war room lets the staff make the night's picks (the tools and
/// the tests run whole days).
pub(crate) fn advance_day(w: &mut World) {
    play_through(w, zone::DAY - 1);
    for _ in 0..8 {
        if !super::scouting::live::holds(w) {
            break;
        }
        super::scouting::live::finish(w);
        play_through(w, zone::DAY - 1);
    }
    end_day(w);
}

/// A whole day from where the clock stands (the game's Day button and the
/// tests): the rest of today, then on to your next stop. An open war room
/// holds the clock where it opened, as Continue does.
pub(crate) fn next_day(w: &mut World) {
    play_through(w, zone::DAY - 1);
    if super::scouting::live::holds(w) {
        return;
    }
    end_day(w);
    let (d, m) = w.next_stop();
    run_to(w, d, m);
}

/// "Finish the day" after your game (sanity check J22, Cain's pick 1,
/// 2026-12-06): once `next_day` has played the night, on to the morning
/// after at 8 AM on your clock, the second section's first minute, once
/// the trainers' list
/// and the morning papers are in (Sunday in college, Saturday in high
/// school, the day after an NFL game). It plays through the early
/// section's stop, not past a meeting: the staff meeting at 7 AM is held
/// until the office hour (`folk::scene::day`), so it is still yours there.
///
/// Call it after `next_day` once the day just played kept your game: a game
/// played live is booked by the day's own steps at its final whistle, so
/// before the rest of the day plays it is not yet kept.
pub(crate) fn on_to_morning_after(w: &mut World) {
    if super::scouting::live::holds(w) {
        return;
    }
    let m = w.seat_zone().stops(w.today)[MORNING_AFTER];
    if w.played <= m {
        w.calendar.morning_after = true;
        run_to(w, w.today, m);
        w.calendar.morning_after = false;
    }
}

/// The section of your clock the morning after stands at: 8 AM.
const MORNING_AFTER: usize = 1;

/// Where "Finish the day" stands, played from today: tomorrow's first stop,
/// and after a day with your game the morning after (`on_to_morning_after`).
/// What it skips is named as far as this (`decisions::tonight`): out West
/// the office hour that takes a late game's press conference falls between
/// the two.
pub(crate) fn finish_day_stands(w: &World) -> crate::calendar::Moment {
    let next = w.today.add(1);
    let game = w.seat_kept_on(w.today).is_some() || w.seat_kickoff(w.today).is_some();
    let section = if game { MORNING_AFTER } else { 0 };
    crate::calendar::zone::moment(next, w.seat_zone().stops(next)[section])
}

/// Plays today's steps in clock order through day minute `last`
/// (inclusive): a stop at `last` stands at `last + 1`.
pub(crate) fn play_through(w: &mut World, last: u16) {
    play_until(w, last, &mut |_| false);
}

/// `play_through`, standing the clock right after a step for which `stop`
/// says so (the clock then stands at that step's minute + 1). Returns true
/// when `stop` stood it.
fn play_until(w: &mut World, last: u16, stop: &mut dyn FnMut(&World) -> bool) -> bool {
    let d = w.today;
    // Your draft war room holds the clock where it opened.
    if super::scouting::live::holds(w) {
        return false;
    }
    while let Some(t) = next_step(w, d, w.played).filter(|&t| t <= last) {
        run_step(w, t);
        w.played = t + 1;
        // Your draft war room holds the clock where it opened.
        if super::scouting::live::holds(w) {
            return false;
        }
        if stop(w) {
            return true;
        }
    }
    w.played = w.played.max(last + 1);
    false
}

/// The next step of day `d` at or after day minute `from`: a fixed hour or
/// a game's final whistle.
pub(crate) fn next_step(w: &World, d: Date, from: u16) -> Option<u16> {
    let fixed = hour::FIXED.iter().copied().find(|&t| t >= from);
    let more = timed_steps(w, d).into_iter().filter(|&t| t >= from).min();
    [fixed, more].into_iter().flatten().min()
}

/// The day's steps that come with their own minute: each game's final
/// whistle, each draft night's opening, each team's practice.
fn timed_steps(w: &World, d: Date) -> Vec<u16> {
    let mut v = college::final_whistles(w, d);
    v.extend(nfl_year::final_whistles(w, d));
    v.extend(hs_year::final_whistles(w, d));
    v.extend(super::pro::other::final_whistles(w, d));
    v.extend(recruiting::draft_steps(w, d));
    v.extend(crate::training::days::practice_steps(w, d));
    for (due, minute) in w.front_office.trades.shops.iter().filter_map(|s| s.replies_at) {
        if due == d {
            v.push(minute);
        }
    }
    // Your offers lapse at the trade deadline's own minute.
    if !w.front_office.trades.shops.is_empty() && super::front_office::deals::deadline(w).0 == d {
        v.push(super::front_office::deals::deadline(w).1);
    }
    // A coach you sent texts you when he's done.
    v.extend(super::front_office::errands::steps(w, d));
    // Cutdown at its anchor's minute (`pro::step`).
    if d == w.dates.cutdown.date {
        v.push(zone::world_day(w.dates.cutdown).1);
    }
    v
}

/// One step: every system's work at day minute `t`, its lines stamped
/// with the step's moment.
fn run_step(w: &mut World, t: u16) {
    let d = w.today;
    let at = zone::moment(d, t);
    let stamp = if t == hour::DAWN { Moment { date: d, minute: Moment::ALL_DAY } } else { at };
    w.calendar.now = Some((d, stamp));
    let y = w.dates.clone();
    // The games whose final whistle is now: their results come first.
    timed("college games", || college::play_at(w, d, t));
    nfl_year::games_at(w, d, t);
    timed("hs", || hs_year::games_at(w, d, t));
    timed("other leagues", || super::pro::other::games_at(w, d, t));
    recruiting::draft_at(w, d, t);
    crate::training::days::practice_at(w, d, t);
    match t {
        hour::DAWN => {
            // The games a storm moves, before anything reads the day's.
            timed("storms", || super::storms::morning(w, d));
            dawn(w, d, &y);
            // What each college game means, once before any kickoff.
            college::day_stakes(w, d);
        }
        hour::PAPER => anniversaries(w, d),
        hour::PLAN => plan(w, d),
        hour::OFFICE => office(w, d, &y),
        hour::NOON => noon(w, d, &y),
        hour::AFTERNOON => afternoon(w, d, &y),
        hour::POLLS => sunday_polls(w, d, &y),
        hour::LATER => later(w, d, &y),
        hour::DEADLINE => deadline(w, d, &y),
        hour::MARKET => market(w, d, &y),
        hour::AWARDS => awards(w, d, &y),
        hour::PRACTICE => college::bowl_practices(w, d),
        hour::CFP => cfp(w, d, &y),
        hour::EVENING => evening(w, d, &y),
        hour::HEISMAN => {
            if d == y.heisman {
                college::awards(w, "heisman");
            }
        }
        hour::SHOW => show(w, d, &y),
        hour::NIGHT => {
            // Entrants decide on their own days (T3, T9).
            if !w.portal_pending.is_empty() {
                timed("portal day", || recruiting::portal_day(w, false));
            }
        }
        hour::LATE_NIGHT => late_night(w, d, &y),
        hour::OVERNIGHT => {
            // The college season ends with its last title game.
            if d >= y.title_game
                && w.college.as_ref().is_some_and(|c| c.started && !c.finished)
                && college::all_played(w)
            {
                timed("college finish", || college::finish(w));
            }
        }
        hour::LATE => late(w, d),
        _ => {}
    }
    // A window's opening day: your staff's tape comes in through the day.
    super::portal_day::step(w, d, t);
    // The NFL and the people keep their own hours.
    timed("nfl", || nfl_year::step(w, d, t));
    super::front_office::finder::step(w, d, t);
    super::front_office::errands::step_at(w, d, t);
    timed("people", || super::folk::step(w, d, t));
    // What this step put on your calendar while you're out goes to your
    // acting head coach.
    super::folk::scene::cover(w);
    // News written in this step comes out at its moment.
    for n in w.news.iter_mut().rev() {
        if n.date.is_some() {
            break;
        }
        n.date = Some(d);
        n.at = Some(at);
    }
    w.calendar.now = None;
    // The editor's padlocked skills stand where they were put.
    super::editor::keep_locks(w);
}

/// The day is over: the clock moves to the next morning.
fn end_day(w: &mut World) {
    w.today = w.today.add(1);
    w.played = 0;
    if w.today > w.dates.super_bowl {
        rollover(w);
    }
    super::editor::keep_locks(w);
}

/// 5:00 AM: the day's bookkeeping, before anything acts, and the lines for
/// the whole day (windows opening, the week's rhythm).
fn dawn(w: &mut World, d: Date, y: &YearDates) {
    // The world log's snapshots of the key dates, before anything acts.
    super::wlog::day(w, d);
    // Your job market and your own deal are right before you're up: offers
    // that ran out are gone, a deal left lying is signed.
    super::front_office::market::morning(w, d);
    super::front_office::your_deal::morning(w, d);
    // A suspension's stand-in is on the sideline only on the days it holds,
    // read before any kickoff.
    super::infractions::suspension::seat(w);
    // A war room left open (a day passed without finishing the draft): the
    // staff finish it on the board.
    if super::scouting::live::holds(w) {
        super::scouting::live::finish(w);
    }
    grow_bodies(w, d);
    // A new head coach brings his strength coach (realism audit item 10).
    super::people::support_bosses(w);
    // A live game left from a day gone by (called off, or never booked).
    if w.live.as_ref().is_some_and(|l| l.date < d) {
        w.live = None;
    }
    if d == y.start {
        year_start(w);
    }
    // --- Spring: college spring practice and high school spring ball (T4.1) ----------
    if d == y.spring_practice.0 {
        hs_year::spring_notices(w);
        // Staffs install their systems for the year (S3-S5).
        super::systems::spring_install(w);
        super::systems::set_spots(w);
    }
    if junior_spans(Division::FBS, y.season).iter().any(|x| x.0 == d) {
        post(
            w,
            d,
            Level::Recruiting,
            Kind::Window,
            Loudness::Small,
            "Junior days open: programs host juniors on campus.",
        );
    }
    if d == y.official_visits_from && w.rules.junior_officials {
        post(w, d, Level::Recruiting, Kind::Window, Loudness::Small, "Juniors may take official visits from today.");
    }
    if d == y.spring_term_end {
        college::spring_term_check(w);
    }
    if d >= y.media_days.0 && d <= y.media_days.1 && d.weekday() != Weekday::Sat && d.weekday() != Weekday::Sun {
        let k = y.media_days.0.days_to(d) as usize;
        if let Some(conf) = MEDIA_DAYS.get(k) {
            let text = format!("{conf} media days.");
            post(w, d, Level::College, Kind::Date, Loudness::Small, &text);
        }
    }
    // --- Fall: camp, the new high school year ----------------------------------------
    if d == y.fall_camp {
        // Last offseason's coaching changes are done with.
        w.late_windows.clear();
        // Entrants still without a school decide now (minor bug 337).
        recruiting::portal_camp(w);
        w.coach_follows.clear();
        recruiting::camp_walk_ons(w);
        // Head coaches hired since the installs settle who calls the plays.
        staff::calls::yearly(w, false);
        staff::calls::yearly(w, true);
        // An AI program no rule limits trims to the squad it plans for.
        timed("camp trim", || super::folk::roster_call::camp_trim(w));
        w.folk.over.clear();
        // Summer school's grades are in before the season step reads who
        // sits for grades.
        let short = super::grades::summer(w);
        w.log.spring_ineligible += short;
        // The spring's last word on each program's progress rate.
        super::apr::camp_grades(w);
        // Who leaves for grades rather than sit again (`grades::ruled_out`).
        let (juco, done) = super::grades::ruled_out(w);
        w.log.grades_to_juco += juco;
        w.log.grades_left += done;
        timed("college start", || college::start(w));
        super::grades::nine_hour_games(w);
        college::lean_checkpoint(w, college::LeanCheck::FallCamp);
    }
    // The starters each staff expects to lose, for its class plan.
    timed("who leaves", || super::who_leaves::day(w, d));
    if d == y.finals_week.0 {
        college::finals_week(w);
    }
    hs_year::dawn(w, d);
    // The Academic Progress Rate's census dates and the NCAA's May ruling.
    timed("progress rate", || super::apr::day(w, d));
    // Each league's own typical men for its play callers' lean (realism
    // audit, the run lean): worked out before the first game that reads
    // them, and kept with the season.
    league_men(w, d);
    // The commitments lifting a brand exposure grade (GR44).
    super::following::day(w, d);
    // The week's rhythm, for the record and the future screens (T6), and
    // the training blocks of every level (T7).
    timed("rhythm", || rhythm(w, d, y));
    nfl_year::training_blocks(w, d, y);
    // Your seat's ground scenes for the day (lane G5): only the seat plays
    // them, so the world is the same on every seed.
    if w.seat.is_some() {
        super::ground::scenes::dawn(w, d);
        // Capital's donor slots (lane C4), all year.
        super::capital::week::dawn(w, d);
    }
}

/// Each league's own typical men this season (realism audit, the run lean,
/// `roster_fit::LeagueMen`): a college division's at fall camp with the
/// season's teams (`college::start`), a state's when its season starts
/// (`hs_year::start_state`), the NFL's and the other leagues' the day before
/// their first game. A save from before them works out a season under way
/// on its first morning.
fn league_men(w: &mut World, d: Date) {
    college::ensure_men(w);
    hs_year::ensure_men(w);
    super::pro::games::ensure_league(w, d);
    super::pro::other::ensure_men(w, d);
}

/// 7:00 AM: staffs in early, and on Mondays every team's training week
/// (section 6b) and the growth it earned.
fn plan(w: &mut World, d: Date) {
    if d.weekday() == Weekday::Mon {
        timed("training", || crate::training::week::monday(w, d));
        timed("classes", || super::classes::week(w, d));
        // Men who left football keep only what their record reads (memory
        // diet item 6) until the year's cleanup drops them.
        w.leavers_compact();
    }
}

/// 10:00 AM: office hours. The books, compliance (portal names, the
/// enrollments), ceremonies and the front offices.
fn office(w: &mut World, d: Date, y: &YearDates) {
    // Days of last football year that fall after its Super Bowl.
    if let Some(p) = w.prev_dates.clone()
        && d == p.signing_day
        && d > p.super_bowl
    {
        signing_day_and_book(w, p.season);
    }
    // --- The books: every club's money, projects and the dated money days ------------
    timed("money", || super::finance::day(w, d));
    // Capital's donors (lane C1): their store only.
    super::capital::day(w, d);
    // The first of each month: the men who know of a rule broken keep it or
    // tell (infractions lane IF3).
    if d.parts().2 == 1 {
        timed("knowers", || super::infractions::knowers::month(w));
    }
    // The college desks read what reached them and move each case on
    // (infractions lane IF5).
    super::infractions::case::day(w);
    // What a season of hits leaves on a young passer (Gen 2 D07).
    super::battered::day(w, d);
    // Your front office's day: reminders, answers, calls (lane 10).
    super::front_office::day(w, d);
    // The spring portal window (2023-2025).
    for (open, close, which) in portal_windows(w.year - 1, transfer_rule_of(w, w.year - 1)) {
        if which == PortalWindow::Spring && d == open {
            timed("portal open", || recruiting::portal_open(w, which, close));
        }
    }
    // Commencement, the second Saturday of May, and the graduate transfers
    // who move after it (part B 36): exempt from the windows until 2024.
    if d == Date::nth_weekday(w.year, 5, Weekday::Sat, 2) {
        college::may_graduation(w);
        if !matches!(transfer_rule_of(w, w.year - 1), TransferRule::January) {
            timed("portal open", || recruiting::portal_open(w, PortalWindow::Graduate, Date::ymd(w.year, 6, 30)));
        }
    }
    // The late signing days (lane B): the recruits nobody signed in
    // February keep looking until summer enrollment, before it enrolls.
    if w.late_signing.is_some() {
        timed("sign late", || recruiting::late_signing_day(w));
    }
    if d == y.summer_enrollment {
        // Walk-on tryouts and finds at the colleges in their build year (SK68).
        super::new_teams::college::tryouts(w);
        super::eligibility::summer_roads(w);
        recruiting::enroll(w, false);
        // The freshmen are on campus: the entrants still shopping see them.
        recruiting::refresh_market(w);
        // Summer school opened this morning: the new men choose too.
        super::classes::summer_school(w, d);
    }
    // A senior in a state whose school year ends after that Monday (New
    // York, late June) comes the day after his last day of school, and
    // stays on his high school's roster until then.
    // One who took a core course in summer school first comes when it is over.
    let late = hs_year::late_enroll_day(d, y.summer_enrollment)
        || d > y.summer_enrollment && super::classes::summers::back_on(w, d);
    if late && recruiting::enroll(w, false) > 0 {
        recruiting::refresh_market(w);
    }
    if d == hs_transfer_day(y) {
        hs_nil_states(w);
        // The chain reaction (Ground GR21): schools climb or fall on their
        // old players before the families decide.
        timed("hs climb", || super::high_school::climb(w));
        timed("hs transfers", || recruiting::high_school_transfers(w));
        w.rebuild_rosters();
        // High schoolers' NIL deals follow the new rules and the moves (N3).
        super::fame::hs_nil_day(w);
    }
    if d == y.money_year {
        timed("nil", || recruiting::nil_payouts(w));
        college_changes(w);
    }
    timed("hs", || hs_year::office(w, d));
    super::times::day(w, d);
    if d == Date::ymd(y.season + 1, 1, 31) && w.recording {
        staff::diversity_report(w);
    }
    if Some(d) == y.early_signing {
        timed("sign early", || recruiting::signing_stage(w, recruiting::SignStage::Early, w.year));
    }
    if d == Date::ymd(w.year, 12, 15) {
        recruiting::advisory_grades(w);
    }
    if d == y.december_graduation {
        college::december_graduation(w);
    }
    // The college sports law takes hold on the day's money, once signed.
    super::sports_act::day(w);
    // --- The offseason's windows (T3): portal, draft deadlines, enrollment ----------
    let season = w.year;
    let rule = w.rules.transfer;
    // The season's eligibility settles before a window that opens the same
    // day reads it (lane 10: a burned redshirt counted only after).
    if d == crate::calendar::anchors::eligibility_day(season) {
        college::settle_eligibility(w);
    }
    for (open, close, which) in portal_windows(season, rule) {
        if which == PortalWindow::Winter && d == open {
            recruiting::portal_open(w, which, close);
        }
    }
    if let Some((open, close)) = w.coach_window
        && d == open
    {
        w.coach_window = None;
        recruiting::portal_open(w, PortalWindow::CoachChange, close);
    }
    // A head coach who left after that window opened: his players' own
    // window, five days after the new hire (minor bug 88), the day's
    // programs together.
    if w.late_windows.iter().any(|x| x.1.is_some_and(|(open, _)| open == d)) {
        let (today, later): (Vec<_>, Vec<_>) =
            w.late_windows.iter().copied().partition(|x| x.1.is_some_and(|(open, _)| open == d));
        w.late_windows = later;
        let close = today.iter().filter_map(|x| x.1.map(|t| t.1)).max().unwrap_or(d);
        w.window_programs = today.iter().map(|x| x.0).collect();
        recruiting::portal_open(w, PortalWindow::CoachChange, close);
        w.window_programs.clear();
    }
    // The minds' calendar (lane MT2): waits wake, a broken word or a man
    // no longer yours reopens what he decided, before the portal's day
    // reads it.
    super::folk::persona::mind_player::day(w);
    // Your words to donors about a recruit signing, judged (lane MT1).
    super::folk::persona::mind_donor::day(w);
    // Your men who thought of sitting out the bowl give their answer.
    super::bowl_talk::day(w);
    // Your players who talked to you first decide on their day.
    if !w.portal_intents.is_empty() {
        recruiting::intents_day(w);
    }
    if d == y.early_enrollment {
        if y.early_signing.is_none() {
            // Before the early signing period, early enrollees signed aid
            // agreements in January and enrolled at once.
            recruiting::signing_stage(w, recruiting::SignStage::JanuaryEnrollees, w.year);
        }
        recruiting::enroll(w, true);
    }
    // The college all-star games name their rosters together
    // (all_star_roster_day), the Senior Bowl first and the others from what
    // is left: the order of the game dates does not decide the tiers.
    if d == all_star_roster_day(y) {
        for name in recruiting::ALL_STAR_ORDER {
            recruiting::all_star_invites(w, name);
        }
    }
    if d == hs_carousel_day(y) {
        timed("carousel hs", || staff::carousel(w, staff::Scope::HighSchool));
        staff::hs_staff_year(w);
        staff::age_coaches(w);
    }
    if d == y.signing_day && d <= y.super_bowl {
        timed("signing day", || signing_day_and_book(w, y.season));
    }
}

/// Noon: poll and bracket releases and all-star rosters.
fn noon(w: &mut World, d: Date, y: &YearDates) {
    if d == y.coaches_preseason_poll {
        college::release_poll(w, d, PollKind::CoachesPreseason);
    }
    if d == y.ap_preseason_poll {
        college::release_poll(w, d, PollKind::ApPreseason);
    }
    // From 2027 Selection Day is the Sunday after the regular season: the
    // season's book and the champions come first, at noon.
    if d == y.fbs_regular_end.add(1) && d == y.selection_day {
        fbs_regular_end(w);
    }
    if d == y.selection_day {
        // The human polls vote after the title games; the BCS standings
        // read them, the committee ranks on its own.
        college::release_poll(w, d, PollKind::Coaches);
        college::release_poll(w, d, PollKind::Ap);
        if harris_year(w) {
            college::release_poll(w, d, PollKind::Harris);
        }
        match w.rules.cfb_postseason {
            crate::calendar::CfbPostseason::Bcs => college::release_poll(w, d, PollKind::Bcs),
            crate::calendar::CfbPostseason::PollsOnly => {}
            _ => college::release_poll(w, d, PollKind::Cfp),
        }
        timed("selection", || college::selection_day(w));
        college::lean_checkpoint(w, college::LeanCheck::Bowls);
    }
    if d == y.award_finalists() {
        college::awards(w, "position finalists");
    }
    super::honor_teams::day(w, d, y);
    super::prizes::day(w, d, y);
    // The January games name their rosters in the senior fall (part B 35).
    for (date, name) in
        [(Date::ymd(w.year, 10, 15), "All-American Bowl"), (Date::ymd(w.year, 11, 1), "Polynesian Bowl")]
    {
        if d == date {
            hs_year::all_star_rosters(w, name);
        }
    }
}

/// 1:00 PM: college Sunday (firings, the carousel, the staffs' reads).
fn afternoon(w: &mut World, d: Date, y: &YearDates) {
    if y.cfb_weeks.len() > 4 && d == y.cfb_weeks[4].add(1) {
        college::redshirt_trick(w);
    }
    if y.cfb_weeks.len() > 8 && d == y.cfb_weeks[8].add(1) {
        college::lean_checkpoint(w, college::LeanCheck::MidSeason);
        timed("the rooms' word", || super::folk::drift::rooms(w));
    }
    for div in [Division::JUCO, Division::D2, Division::NAIA, Division::D3, Division::FCS] {
        if d == super::schedule::field_day(div, y) {
            college::regular_season_end(w, div);
        }
    }
    // From 2027 the Group of 6 leagues that keep a title game end their
    // regular season a week early and set it on this Sunday.
    if w.rules.cfb_postseason == crate::calendar::CfbPostseason::TwentyFourTeam
        && d == y.conference_championships.add(-6)
    {
        college::regular_season_end(w, Division::FBS);
    }
    // The Sunday after rivalry week: the regular season's book, then the
    // college coaching carousel (firings come before the title games).
    if d == y.fbs_regular_end.add(1) {
        if d != y.selection_day {
            fbs_regular_end(w);
        }
        // Each head coach who leaves moves his players the day he goes
        // (`college::coach_gone`, minor bug 88).
        timed("carousel college", || staff::carousel(w, staff::Scope::College));
        // A head coach change opens its own transfer window five days later
        // (T3): 30 days long in the windows era (2022-2024). From the 2026
        // cycle a hire made now opens none (`staff::hire_window_days`): its
        // players use the January window.
        if let Some(days) = staff::hire_window_days(w) {
            // Counted with its first day (minor bug B15).
            w.coach_window = Some((d.add(5), d.add(4 + days)));
        }
        timed("draft reads", || recruiting::draft_reads(w));
    }
    // Who sits out his bowl: his bowl from noon's draw, his grade and his
    // plan from this December's reads. From 2027 both come this same
    // Sunday, so the choice waits for the reads.
    if d == y.selection_day {
        // The teams answer first: a team that stays home has no bowl to skip.
        super::bowls::answers(w);
        college::opt_outs(w);
    }
    // In-season firings (part B 38): the Sundays from late September to mid-November.
    if d.weekday() == Weekday::Sun && (4..=10).any(|k| y.cfb_weeks.get(k).is_some_and(|s| d == s.add(1))) {
        staff::in_season_firings(w);
    }
    // The NFL's (realism audit items 7 and 8): the Mondays after week 4
    // through the next-to-last week (Kelly, Ryan and Hackett went with one
    // or two games left).
    let last = y.nfl_weeks.len().saturating_sub(2);
    if d.weekday() == Weekday::Mon && (3..=last).any(|k| y.nfl_weeks.get(k).is_some_and(|s| d == s.add(1))) {
        staff::nfl_in_season(w);
    }
    // And the high schools' (item 8): fall Mondays from mid-September.
    if d.weekday() == Weekday::Mon && d >= y.hs_school_start.add(35) && d <= y.thanksgiving.add(-21) {
        staff::hs_in_season(w);
    }
}

/// The Sunday after rivalry week's book: programs dropping football, the
/// regular season's records, the title games or the champions.
fn fbs_regular_end(w: &mut World) {
    // Which colleges stop after this season: the real ones to 2025 in
    // the history file, the world's own boards after.
    if w.year > super::data::HISTORY_LAST {
        super::lower::stops::decide(w, w.year);
    }
    super::lower::stops::farewell(w);
    college::record_regular_season(w);
    college::regular_season_end(w, Division::FBS);
}

/// 2:00 PM Sundays: the weekly polls.
fn sunday_polls(w: &mut World, d: Date, y: &YearDates) {
    if d.weekday() == Weekday::Sun {
        college::release_division_polls(w);
    }
    if d.weekday() == Weekday::Sun && d > y.cfb_weeks[0] && d <= y.selection_day {
        let kind = if d == y.selection_day { None } else { Some(PollKind::Ap) };
        if let Some(k) = kind {
            college::release_poll(w, d, PollKind::Coaches);
            college::release_poll(w, d, k);
            // The Harris poll (2005-2013) from the season's fifth week.
            if harris_year(w) && y.cfb_weeks.len() > 4 && d > y.cfb_weeks[4] {
                college::release_poll(w, d, PollKind::Harris);
            }
            if w.rules.cfb_postseason == crate::calendar::CfbPostseason::Bcs && d >= y.cfb_weeks[0].add(7 * 7 + 1) {
                college::release_poll(w, d, PollKind::Bcs);
            }
        }
    }
}

/// 3:00 PM: early entrants' announcements and coaching searches' hires.
fn later(w: &mut World, d: Date, y: &YearDates) {
    // College coaching searches decide on their own days (part D 18); at
    // fall camp any still open decide at once.
    // Head coaches who leave between spring ball and the season (summer
    // start, lane SS2), before the day's searches.
    if d > y.spring_game && d < y.fall_camp {
        staff::summer_exits(w);
    }
    if !w.searches.is_empty() {
        timed("searches", || staff::college_searches_day(w, d == y.fall_camp));
    }
    // Early entrants announce on their own days (part D 17).
    if d > y.fbs_regular_end && d < y.declare_deadline {
        recruiting::declarations(w, recruiting::Declare::Soft);
    }
    if d == y.declare_deadline {
        recruiting::declarations(w, recruiting::Declare::Deadline);
    }
    if d == y.declare_withdraw {
        recruiting::declarations(w, recruiting::Declare::Withdraw);
    }
    // The playoff teams' players declare once their season is over (T3),
    // and have their own 72 hours to take it back.
    if d == y.title_game.add(4) && y.title_game.add(4) > y.declare_deadline {
        recruiting::declarations(w, recruiting::Declare::Deadline);
    }
    if d == y.title_game.add(4 + 3) && y.title_game.add(4) > y.declare_deadline {
        recruiting::declarations(w, recruiting::Declare::Withdraw);
    }
    if d == class_set(y) {
        recruiting::class_is_set(w);
    }
}

/// The day the last early entrant's time to take it back runs out: the
/// playoff teams' own days come after everyone else's.
fn class_set(y: &YearDates) -> Date {
    let playoff = y.title_game.add(4);
    if playoff > y.declare_deadline { playoff.add(3).max(y.declare_withdraw) } else { y.declare_withdraw }
}

/// 4:00 PM: the All-American Bowl's final (a 1 PM Eastern kickoff).
fn deadline(w: &mut World, d: Date, y: &YearDates) {
    all_star(w, d, y.all_american_bowl, "All-American Bowl", Level::HighSchool);
}

/// 5:00 PM: the Senior Bowl's and HBCU Legacy Bowl's finals (afternoon
/// kickoffs).
fn market(w: &mut World, d: Date, y: &YearDates) {
    // Your planned cuts and releases due today are made.
    super::front_office::planned::land(w, d);
    // Every program under a limit is at it the evening before its first game.
    timed("roster limit", || super::under_limit::deadline_day(w, d));
    all_star(w, d, y.senior_bowl, "Senior Bowl", Level::College);
    all_star(w, d, y.hbcu_bowl, "HBCU Legacy Bowl", Level::College);
}

/// 6:00 PM: award finalists, the early signing day's class rankings, the
/// NFLPA Collegiate Bowl's final.
fn awards(w: &mut World, d: Date, y: &YearDates) {
    if d == y.heisman_finalists {
        college::awards(w, "finalists");
    }
    if Some(d) == y.early_signing {
        recruiting::class_rankings_news(w, w.year + 1, "Early signing period");
        college::lean_checkpoint(w, college::LeanCheck::EarlySigning);
    }
    all_star(w, d, y.nflpa_bowl, "NFLPA Collegiate Bowl", Level::College);
}

/// 7:30 PM Tuesdays: the playoff committee's rankings (2014 on).
fn cfp(w: &mut World, d: Date, y: &YearDates) {
    if d.weekday() == Weekday::Tue
        && d >= y.first_cfp_ranking
        && d < y.selection_day
        && matches!(
            w.rules.cfb_postseason,
            crate::calendar::CfbPostseason::FourTeam
                | crate::calendar::CfbPostseason::TwelveTeam
                | crate::calendar::CfbPostseason::TwentyFourTeam
        )
    {
        college::release_poll(w, d, PollKind::Cfp);
    }
}

/// 8:00 PM: recruiting's evening. Offers, visits, commitments and the
/// summer's commitment waves post in the evening (proposed, not
/// confirmed), and spring games are played.
fn evening(w: &mut World, d: Date, y: &YearDates) {
    timed("recruiting days", || recruiting::recruiting_day(w, d));
    recruiting::announce_commitments(w, d);
    if d == y.spring_game {
        hs_year::spring_game(w);
    }
    // The days put on offers: who answers, who asks for more time and whose
    // place is gone (exploding offers).
    timed("offer dates", || super::deadlines::evening(w, d));
    // Staffs go over the men they offered: injuries and trouble.
    timed("recruit risk", || super::recruit_risk::monday(w, d));
    // The injuries of the last week that end a college career.
    timed("career ends", || super::career_end::monday(w, d));
    // Offers before a class's first wave (part B 34), week by week.
    timed("early offers", || recruiting::early_offer_week(w, d));
    if let Some(wave) = recruiting_week(y, d) {
        timed("sign summer", || recruiting::signing_stage(w, recruiting::SignStage::Summer(wave), w.year));
    }
}

/// 9:00 PM: award shows.
fn show(w: &mut World, d: Date, y: &YearDates) {
    if d == y.awards_show {
        college::awards(w, "show");
    }
}

/// 11:30 PM: the night games' all-star finals (the Shrine Bowl and the
/// Polynesian Bowl kick off at 8 PM Eastern).
fn late_night(w: &mut World, d: Date, y: &YearDates) {
    all_star(w, d, y.shrine_bowl, "East-West Shrine Bowl", Level::College);
    all_star(w, d, y.polynesian_bowl, "Polynesian Bowl", Level::HighSchool);
}

/// An all-star game played on its day, or called off.
fn all_star(w: &mut World, d: Date, date: Date, name: &'static str, level: Level) {
    if d != date {
        return;
    }
    let season = w.dates.season;
    if crate::calendar::anchors::cancelled(name, season) {
        post(w, d, level, Kind::Game, Loudness::Medium, &format!("The {name} is called off."));
    } else if level == Level::HighSchool {
        hs_year::all_star_game(w, name);
    } else {
        recruiting::all_star_game(w, name);
        if d > class_set(&w.dates) {
            recruiting::class_is_set(w);
        }
    }
}

/// 4:00 AM: the day's stories and everything that reads its games, once
/// the night games are over.
fn late(w: &mut World, d: Date) {
    // The stories around the day's football (final build lane 8).
    timed("stories", || super::stories::day(w, d));
    // The storyline engine (update 2): stories that last.
    timed("storylines", || super::storylines::day(w, d));
    // What the week behind you taught you as a coach (the ten).
    if d.weekday() == crate::calendar::Weekday::Mon {
        super::ten::growth::week(w, d);
        super::ten::headhunter::day(w, d);
    }
    // A starter back from injury whose staff stays with the other man.
    super::fill_in::day(w);
    // The systems to chase (update 2, lane 2) and the world's halls.
    timed("legacy", || super::legacy::day(w, d));
    // Lane G9: every other staff works its ground (before your own road).
    timed("ground ai", || super::ground::ai::day(w, d));
    timed("scouting", || super::scouting::day(w, d));
    // The hunts (SK67): yours, the AI's, the generational prospect.
    timed("hunt", || super::hunt::day(w, d));
    // Update 2, lane 5: the call sheet drafted on plan day, the week's
    // keys, and the call words.
    timed("plans", || super::plans::day(w, d));
    // Lane J6: where you stand in each race you are in as the day closes,
    // after the evening's recruiting and the night's portal decisions.
    timed("places", || super::front_office::places::close_day(w, d));
    // Lane J7: what moved the class's places as the day closes.
    timed("class places", || super::front_office::class_places::close_day(w, d));
}

/// The regular portal windows of `season`'s offseason under its rule (the
/// winter window, and the spring one in the eras that had it), for the
/// screens: each window's first and last day.
pub fn portal_windows_for(w: &World, season: i32) -> Vec<(Date, Date)> {
    portal_windows(season, transfer_rule_of(w, season)).into_iter().map(|(open, close, _)| (open, close)).collect()
}

pub(crate) fn transfer_rule_of(w: &World, season: i32) -> TransferRule {
    w.changes.rules(season).transfer
}

/// A new football year begins (the day after the Super Bowl).
fn year_start(w: &mut World) {
    let year = w.year;
    super::scouting::dept::prune(w);
    w.rules = w.changes.rules(year);
    // Your team's season as its schedule page showed it (update 2, lane 6),
    // kept before any conference moves.
    super::season_page::keep_seat_season(w);
    // Conference moves announced last year take effect.
    super::finance::college::switch(w);
    // The real moves of the season (college history, through 2026).
    super::program::apply_history(w);
    // Colleges start football and districts open schools (SK68).
    super::new_teams::year_start(w);
    w.college_prev = w.college.take();
    w.college = Some(college::new_season(w));
    if let Some(prev) = w.college_prev.as_mut() {
        w.prev_polls = std::mem::take(&mut prev.polls);
        college::keep_for_next_year(prev);
    }
    // The athletic directors fill their open dates for the seasons ahead.
    super::deals::top_up(w);
    // States realign for a two-year cycle (update 2, lane 6).
    if year == super::hs_year::cycle_start(year) || w.hs_season.is_none() {
        super::hs_playoffs::reclassify(w);
    }
    super::voters::year_start(w);
    w.hs_season = Some(hs_year::new_season(w));
    super::marks::hs_new_season(w);
    let nfl = nfl_year::new_season(w);
    super::units::book_nfl(w);
    w.nfl_prev = w.nfl_season.replace(nfl);
    super::franchise::year_start(w);
    let y = w.dates.clone();
    // The year's fixed dates on the calendar (T1.3).
    let sb = format!("Super Bowl ({}).", date_text(y.super_bowl));
    let draft = format!("The NFL draft opens {}.", date_text(y.draft[0].date));
    let signing = format!("National signing day, {}.", date_text(y.signing_day));
    for (date, level, kind, loud, text) in [
        (y.start, Level::Nfl, Kind::Date, Loudness::Small, "The football year begins.".to_string()),
        (y.draft[0].date, Level::Nfl, Kind::Date, Loudness::Huge, draft),
        (y.super_bowl, Level::Nfl, Kind::Game, Loudness::Huge, sb),
    ] {
        w.calendar.post(Event::new(date, level, kind, loud, text));
    }
    // A signing day after the Super Bowl falls in the next football year but
    // stays on the calendar and belongs to this class's season (part C 1).
    let mut e = Event::new(y.signing_day, Level::Recruiting, Kind::Date, Loudness::Big, signing);
    if y.signing_day > y.super_bowl {
        e.season = Some(y.season);
    }
    w.calendar.post(e);
    if let Some(esp) = y.early_signing {
        let text = format!("The early signing period opens {}.", date_text(esp));
        w.calendar
            .post(Event::new(esp, Level::Recruiting, Kind::Window, Loudness::Big, text).rule("NCAA: early signing"));
    }
    let _ = hs_transfer_day(&y);
    // The new schedules are out: your film room keeps your coming
    // opponents, last season's tapes of them included.
    w.prune_tapes();
}

/// Recorded years whose small events the game log keeps (part D 40).
const SMALL_EVENT_YEARS: i32 = 5;

/// The last day of a football year has passed: the next one starts.
fn rollover(w: &mut World) {
    // Every pro's role is the one his season gave him (code oddity 29),
    // before the world log takes the year.
    super::pro::role::write_all(w);
    // The world log takes the year before the calendar drops it.
    super::wlog::year_end(w);
    // The Data section's tallies close the season (lane NB1).
    w.tally_close();
    if w.options.keep_game_log {
        // News that belongs to last season (its signing day fell after the
        // Super Bowl) joins that season's record.
        // Small events too (part D 40: visits, 4-star news, weekly polls,
        // the Pro Bowl), for the last five recorded years only, to bound
        // the memory a 30-year world keeps (proposed, not confirmed).
        let mut kept: Vec<Event> = Vec::new();
        let small = w.recording;
        for e in w.calendar.all().filter(|e| (small || e.loud >= Loudness::Medium) && e.when.world_date() < w.today) {
            let past = e.season.filter(|&s| s != w.year).and_then(|s| w.event_history.iter().rposition(|h| h.0 == s));
            match past {
                Some(k) => w.event_history[k].1.push(e.clone()),
                None => kept.push(e.clone()),
            }
        }
        w.event_history.push((w.year, kept));
        for (y, events) in w.event_history.iter_mut() {
            if *y <= w.year - SMALL_EVENT_YEARS {
                events.retain(|e| e.loud >= Loudness::Medium);
            }
        }
    }
    w.calendar.close_year(w.today);
    let next = w.year + 1;
    let log = std::mem::replace(&mut w.log, CalendarLog { year: next, ..CalendarLog::default() });
    w.log_history.push(log);
    let weeks = |y: i32| w.changes.rules(y).nfl_weeks as usize;
    let dates = YearDates::with_weeks(next, weeks(next), weeks(next - 1));
    w.prev_dates = Some(std::mem::replace(&mut w.dates, dates));
    print_profile(w.year);
    w.year = next;
    // Growth from results: a ledger two seasons old belongs to a player
    // who left football.
    w.results.sweep(w.year);
}

/// February signing day, then the year-end book for `season`: program
/// prestige, grades and NIL, life events, and everyone who left is archived.
fn signing_day_and_book(w: &mut World, season: i32) {
    // Portal entrants still weighing their options keep shopping past
    // signing day (minor bug 337): real entrants have no deadline.
    recruiting::signing_stage(w, recruiting::SignStage::Final, season);
    recruiting::class_rankings_news(w, season + 1, "National signing day");
    let keep = w.year;
    w.year = season;
    let results = match (&w.college, &w.college_prev) {
        (Some(c), _) if c.year == season => c.results.clone(),
        (_, Some(c)) if c.year == season => c.results.clone(),
        _ => vec![Default::default(); w.programs.len()],
    };
    staff::update_programs(w, &results);
    let movers = w.life_events();
    // A family that moved puts him at the zone school of its new home (HS3).
    super::hs_transfer::family_moves(w, &movers, season);
    super::people::year_book(w);
    super::fame::year_book(w);
    // The world log's yearly rows and exits, before leavers are dropped.
    super::wlog::book(w, season);
    // The graded classes keep what their leavers did (lane DL10).
    super::scouting::grades::refresh(w);
    w.compact();
    w.rebuild_rosters();
    // The entrants still shopping see the rosters as the book left them.
    recruiting::refresh_market(w);
    w.year = keep;
    // The first class under the House limit is planned from tomorrow: each
    // program names its designated walk-ons today.
    if season + 2 == super::ncaa::HOUSE_START {
        super::counts::designate(w);
    }
}

/// The states whose high school players may earn NIL money from this
/// season on, by the real year each allowed it (minor bug B19): none
/// before California in 2021. The news goes out in its first season.
fn hs_nil_states(w: &mut World) {
    let season = w.year;
    for s in 0..w.states.len() {
        if w.states[s].hs_nil {
            continue;
        }
        let Some(from) = super::data::hs_nil_from(&w.states[s].code) else { continue };
        if from > season {
            continue;
        }
        w.states[s].hs_nil = true;
        if from == season {
            let text = format!("{} lets high school athletes earn NIL money.", w.states[s].code);
            w.log.rule_changes.push(text.clone());
            w.calendar.post(Event::new(w.today, Level::HighSchool, Kind::RuleChange, Loudness::Medium, text));
        }
    }
}

/// College off-field changes from the agreed list (T11): rolled each summer
/// from 2027, with the state-by-state high school rules.
fn college_changes(w: &mut World) {
    let season = w.year;
    let mut rng = w.rng.fork();
    for (_, text) in w.changes.college_year(season, &mut rng) {
        w.log.rule_changes.push(text.clone());
        w.calendar.post(Event::new(w.today, Level::College, Kind::RuleChange, Loudness::Big, text));
    }
    // The pending changes 14 and 15 (infractions lane IF2), on keyed draws
    // so the roll above is untouched.
    super::infractions::acts::votes(w);
    if season >= 2027 {
        let odds = crate::calendar::rules::CHANGE_ODDS;
        for s in 0..w.states.len() {
            if !w.states[s].hs_nil && rng.chance(odds.hs_nil_per_state) {
                w.states[s].hs_nil = true;
                let text = format!("{} lets high school athletes earn NIL money.", w.states[s].code);
                w.log.rule_changes.push(text.clone());
                w.changes.applied.push(crate::calendar::rules::AppliedChange {
                    change: crate::calendar::Change::HsNil,
                    season,
                    detail: w.states[s].code.clone(),
                });
                w.calendar.post(Event::new(w.today, Level::HighSchool, Kind::RuleChange, Loudness::Small, text));
            }
            if rng.chance(odds.hs_transfer_per_state) {
                let loosen = rng.chance(0.5);
                let rule = &mut w.states[s].transfer;
                rule.sit_out = if loosen { (rule.sit_out - 0.5).max(0.0) } else { (rule.sit_out + 0.5).min(1.0) };
                let dir = if loosen { "loosens" } else { "tightens" };
                let text = format!("{} {dir} its high school transfer rule.", w.states[s].code);
                w.log.rule_changes.push(text.clone());
                w.changes.applied.push(crate::calendar::rules::AppliedChange {
                    change: crate::calendar::Change::HsTransferRules,
                    season,
                    detail: format!("{} {dir}", w.states[s].code),
                });
                w.calendar.post(Event::new(w.today, Level::HighSchool, Kind::RuleChange, Loudness::Small, text));
            }
        }
    }
}

fn post(w: &mut World, d: Date, level: Level, kind: Kind, loud: Loudness, text: &str) {
    w.calendar.post(Event::new(d, level, kind, loud, text));
}

/// The week's rhythm at each level (T6), posted as quiet steps for the record
/// and the future screens: the NFL week in season, the college game week, the
/// high school week. Each decision step is a hook the screens and staff
/// hand-offs (T10) will fill.
fn rhythm(w: &mut World, d: Date, y: &YearDates) {
    let in_nfl = d > y.nfl_kickoff.add(-4) && d <= *y.nfl_weeks.last().unwrap_or(&y.nfl_kickoff);
    if in_nfl {
        let step: Option<(u16, &str)> = match d.weekday() {
            Weekday::Mon => {
                Some((9, "NFL Monday: film of Sunday's game, injury exams, the head coach's press conference."))
            }
            Weekday::Tue => Some((16, "NFL Tuesday: players off; the game plan is built; waiver claims at 4pm ET.")),
            Weekday::Wed => Some((15, "NFL Wednesday: the plan is installed; first injury report.")),
            Weekday::Thu => Some((15, "NFL Thursday: third downs and the red zone.")),
            Weekday::Fri => Some((15, "NFL Friday: situations; final injury statuses.")),
            Weekday::Sat => Some((16, "NFL Saturday: walkthrough and travel; practice squad call-ups by 4pm ET.")),
            Weekday::Sun => Some((11, "NFL Sunday: inactives 90 minutes before kickoff.")),
        };
        if let Some((h, text)) = step {
            w.calendar.post(
                Event::new(d, Level::Nfl, Kind::Rhythm, Loudness::Small, text)
                    .at(Moment::at(d, h, 0))
                    .rule("CBA: in-season week"),
            );
        }
    }
    let in_college = d >= y.cfb_weeks[0].add(-5) && d <= y.fbs_regular_end;
    if in_college && d.weekday() == Weekday::Mon {
        w.calendar.post(
            Event::new(d, Level::College, Kind::Rhythm, Loudness::Small, "College game week: 20 countable hours, one day off; Tuesday to Thursday practice, Friday travel, Saturday games; staffs at high school games on Fridays.")
                .rule("NCAA: 20-hour rule"),
        );
    }
    let hs_fall = d >= y.hs_school_start && d <= y.thanksgiving;
    if hs_fall && d.weekday() == Weekday::Mon {
        w.calendar.post(Event::new(
            d,
            Level::HighSchool,
            Kind::Rhythm,
            Loudness::Small,
            "High school week: film Monday, practice Tuesday to Thursday, JV and freshman games Thursday, varsity Friday, film Saturday.",
        ));
    }
}

/// "On this day" (A42): title games, Heismans and first picks from five,
/// ten, fifteen... years ago, as news lines only (never a stakes factor).
fn anniversaries(w: &mut World, d: Date) {
    let (y, m, day) = d.parts();
    let found: Vec<(i32, Level, String, Vec<crate::calendar::Ref>)> = w
        .calendar
        .history
        .iter()
        .filter(|e| e.memorable)
        .filter_map(|e| {
            let (ey, em, ed) = e.when.date.parts();
            let ago = y - ey;
            (em == m && ed == day && ago > 0 && ago % 5 == 0).then(|| (ago, e.level, e.text.clone(), e.refs.clone()))
        })
        .collect();
    for (ago, level, text, refs) in found {
        let words = match ago {
            5 => "Five".to_string(),
            10 => "Ten".to_string(),
            15 => "Fifteen".to_string(),
            20 => "Twenty".to_string(),
            25 => "Twenty-five".to_string(),
            30 => "Thirty".to_string(),
            35 => "Thirty-five".to_string(),
            n => n.to_string(),
        };
        let line = format!("{words} years ago today: {text}");
        // The old line's links move with its words (L2).
        let shift = (line.len() - text.len()) as u16;
        let mut e = Event::new(d, level, Kind::Anniversary, Loudness::Small, line);
        e.refs = refs.into_iter().map(|r| crate::calendar::Ref { at: r.at + shift, ..r }).collect();
        w.calendar.post(e);
    }
}

/// Plays on to world day `d`, through day minute `m` (inclusive): the
/// days before it whole, then `d` to that minute. Holds where your draft
/// war room opens.
pub(crate) fn run_to(w: &mut World, d: Date, m: u16) {
    run_until(w, d, m, &mut |_| false);
}

/// `run_to`, standing the clock right after any step for which `stop`
/// says so. Returns true when `stop` stood it.
fn run_until(w: &mut World, d: Date, m: u16, stop: &mut dyn FnMut(&World) -> bool) -> bool {
    while w.today < d {
        if play_until(w, zone::DAY - 1, stop) {
            return true;
        }
        if super::scouting::live::holds(w) {
            return false;
        }
        end_day(w);
    }
    play_until(w, m, stop)
}

/// Continue (the six-part day, topic 1 and 2): plays to your next stop,
/// the first minute of your next section or a live moment inside it, and
/// stands there. What you decide at a stop happens at that hour. Returns
/// the world day it stopped on.
///
/// The stop is worked out again after every step: a meeting or a call
/// made on the way (the desk's family call, a recruit ringing in the
/// evening) stops the clock the moment it rings, or at its own hour when
/// that comes before the stop. Without this the days played on past it
/// and the end-of-day sweep (`folk::scene::day`, `overnight`) handed it to
/// your staff before you ever saw it.
pub fn continue_until_needed(w: &mut World) -> Date {
    // The draft is live in your war room: nothing moves until it's done.
    if super::scouting::live::holds(w) {
        return w.today;
    }
    // A check-in lasts only its stop (mentoring day lane CD2).
    super::folk::check_in::leave(w);
    // What already holds the clock (the tools play on past it) doesn't
    // stop the run: the open-decisions list's meetings.
    let before: Vec<u32> = super::decisions::holding(w);
    let texts: Vec<u32> = super::front_office::errands::waiting(w).iter().map(|e| e.id).collect();
    let mut target = w.next_stop();
    loop {
        let mut sooner = None;
        let stood = run_until(w, target.0, target.1, &mut |w| {
            if super::folk::scene::rings_now(w, &before) {
                return true;
            }
            // A coach you sent has texted you: it pops up now.
            if super::front_office::errands::waiting(w).iter().any(|e| !texts.contains(&e.id)) {
                return true;
            }
            let n = w.next_stop();
            if n < target {
                sooner = Some(n);
                return true;
            }
            false
        });
        match sooner {
            Some(n) if stood => target = n,
            _ => break,
        }
    }
    w.today
}

/// A huge moment that is yours (N58, then the seed 402 sanity check, T3):
/// the draft, cutdown day and the deadlines at your own level, your own
/// team's playoff and title games and its games with the season on them.
/// Another team's or level's big days (the NFL playoffs, the Super Bowl and
/// the draft for a college coach, a conference title game between two other
/// schools) are not: they come in the recap of what you missed
/// (`big_days::yours`).
fn huge_for(seat: Option<super::Seat>, e: &Event) -> bool {
    e.loud == Loudness::Huge && super::big_days::yours(seat, e)
}

/// Sandbox mode's jump to a date (a test tool): every day to `until`
/// plays exactly as Continue plays it, your staff running what you leave
/// (a live draft on the way included, as a whole day finishes it), with no
/// stop for huge moments; then the clock stands at the first stop of
/// `until`. Returns the day it stopped on.
pub fn jump_to(w: &mut World, until: Date) -> Date {
    super::folk::check_in::leave(w);
    while w.today < until {
        advance_day(w);
    }
    if super::scouting::live::holds(w) {
        return w.today;
    }
    let (d, m) = w.next_stop();
    run_to(w, d, m);
    w.today
}

/// Why a holiday ended, and on which day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Back {
    pub day: Date,
    /// What brought you back, in words; empty when it is the day you
    /// picked.
    pub why: Vec<String>,
}

/// T10: holiday mode to a chosen date. Staff run things and the sections
/// pass without stopping (topic 9); it comes back early for a huge moment of
/// yours, on its morning when the day is known by then (`big_days::morning`)
/// and at the section stop after it when it isn't, and for a decision of
/// yours that comes due on the way (the open-decisions list), at the first stop of its day.
/// Returns the day it stopped on: the first section of `until`, or the day
/// it came back.
pub fn holiday_to(w: &mut World, until: Date) -> Date {
    holiday_to_with(w, until, &mut |_| {}).day
}

/// `holiday_to`, calling `each_day` at the first section of every new day it
/// passes (the game files its inbox there: what the day's people did can be
/// gone from the world a few days on). It only reads; the world plays the
/// same days either way.
///
/// No decision of yours that costs something lapses silently on the way
/// (the seed 402 sanity check, T1 and Y2): one that comes due inside the
/// stretch brings you back at the first stop of its day (or the last stop
/// before it lapses, when that comes first), with the reason.
/// One that lapses before tomorrow's first stop was on your pinned row as
/// you left, so it doesn't bring you straight back.
pub fn holiday_to_with(w: &mut World, until: Date, each_day: &mut dyn FnMut(&mut World)) -> Back {
    holiday_plan(w, until, &[], each_day)
}

/// `holiday_to_with`, passing the huge moments of yours on `pass` (days you
/// switched off in the holiday dialog): a moment on one of them doesn't
/// bring you back. The days you switched on are the caller's: it cuts
/// `until` at the earliest one, so you are back the morning it falls.
pub fn holiday_plan(w: &mut World, until: Date, pass: &[Date], each_day: &mut dyn FnMut(&mut World)) -> Back {
    let mut h = Holiday::new(w, until, pass);
    loop {
        if let Some(back) = h.step(w, each_day) {
            return back;
        }
    }
}

/// A holiday under way: what `holiday_plan` plays through in one go, one
/// section stop at a time, so the game can show the day it has reached and
/// let you end it early. The world is the same either way.
pub struct Holiday {
    seat: Option<super::Seat>,
    /// On your pinned row as you left: what lapses before tomorrow's first
    /// stop doesn't bring you straight back.
    seen: Vec<super::decisions::Source>,
    until: Date,
    pass: Vec<Date>,
    /// Where the clock stood after the last stop: a clock moved by anything
    /// else ends the holiday.
    at: Moment,
}

impl Holiday {
    pub fn new(w: &mut World, until: Date, pass: &[Date]) -> Holiday {
        super::folk::check_in::leave(w);
        let next = w.today.add(1);
        let end = crate::calendar::zone::moment(next, w.seat_zone().stops(next)[0]);
        let seen = super::decisions::open(w)
            .into_iter()
            .filter(|d| d.by.is_some_and(|b| b <= end))
            .map(|d| d.source)
            .collect();
        Holiday { seat: w.seat, seen, until, pass: pass.to_vec(), at: w.now() }
    }

    /// Whether the clock still stands where the holiday left it.
    pub fn holds(&self, w: &World) -> bool {
        w.now() == self.at
    }

    /// Plays to the next section stop. Some once you are back, and why.
    pub fn step(&mut self, w: &mut World, each_day: &mut dyn FnMut(&mut World)) -> Option<Back> {
        let back = self.play(w, each_day);
        self.at = w.now();
        back
    }

    fn play(&self, w: &mut World, each_day: &mut dyn FnMut(&mut World)) -> Option<Back> {
        use super::decisions;
        let back = |w: &World, why: Vec<String>| Some(Back { day: w.today, why });
        let due = |w: &World, x: decisions::Decision| {
            let when = x.by.map_or(String::new(), |b| format!(", due {}", w.when_text(b)));
            back(w, vec![format!("{}{when}. If you don't: {}", x.what, x.if_not)])
        };
        if super::scouting::live::holds(w) {
            return back(w, vec!["The draft is live in your war room.".to_string()]);
        }
        // What a coach found out about offers is on the man's file, and in
        // your inbox.
        super::front_office::asking::read_all(w);
        // A coach you sent waits for your answer: nobody gives it for you.
        let text =
            |w: &World| super::front_office::errands::waiting(w).iter().map(|e| e.headline(w)).collect::<Vec<String>>();
        if !text(w).is_empty() {
            return back(w, text(w));
        }
        let (d, m) = w.next_section_stop();
        // One that would lapse before the next stop: back at this one.
        if let Some(x) = decisions::lapsing(w, &self.seen, crate::calendar::zone::moment(d, m)) {
            return due(w, x);
        }
        let from = w.now();
        let day = w.today;
        run_to(w, d, m);
        let new_day = w.today != day;
        if new_day {
            each_day(w);
        }
        super::front_office::asking::read_all(w);
        if !text(w).is_empty() {
            return back(w, text(w));
        }
        // News big enough to stop for (`world::yours`), told on the way.
        let told = super::yours::stops(w, from, w.now());
        if !told.is_empty() {
            return back(w, told);
        }
        let huge: Vec<String> = w
            .calendar
            .between(from, w.now())
            .into_iter()
            .filter(|e| huge_for(self.seat, e) && !self.pass.contains(&e.when.date))
            .map(|e| e.text.clone())
            .collect();
        if !huge.is_empty() {
            return back(w, huge);
        }
        // A day of yours that starts now: back before it happens.
        if new_day && !self.pass.contains(&w.today) {
            let mine = super::big_days::morning(w);
            if !mine.is_empty() {
                return back(w, mine);
            }
        }
        // Its day has come: back at the day's first stop, with the day to
        // make it.
        if new_day
            && let Some(x) = decisions::lapsing(
                w,
                &self.seen,
                crate::calendar::zone::moment(w.today, crate::calendar::zone::DAY - 1),
            )
        {
            return due(w, x);
        }
        (w.today >= self.until).then(|| Back { day: w.today, why: Vec::new() })
    }
}

/// The BCS read the Harris poll as its human poll from 2005 to 2013.
fn harris_year(w: &World) -> bool {
    w.rules.cfb_postseason == crate::calendar::CfbPostseason::Bcs && (2005..=2013).contains(&w.year)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::Zone;

    fn small() -> World {
        World::empty(super::super::WorldOptions {
            scale: 0.002,
            history_years: 0,
            seed: 68,
            names: super::super::names::NameMode::Fictional,
            ..Default::default()
        })
    }

    /// From 2027 the bowls are drawn and the draft reads come on the same
    /// Sunday: who sits out his bowl goes by this December's grade, never
    /// last year's (recruiting gap 11).
    #[test]
    fn opt_outs_go_by_this_years_grades() {
        let mut w = small();
        w.year = 2027;
        w.rules = w.changes.rules(2027);
        w.dates = YearDates::new(2027);
        let y = w.dates.clone();
        assert_eq!(y.selection_day, y.fbs_regular_end.add(1), "one Sunday for both");
        w.add_class_aged(17);
        let fbs: Vec<usize> = w
            .programs
            .iter()
            .filter(|p| p.division == super::Division::FBS && !crate::world::ncaa::service_academy(p))
            .map(|p| p.id)
            .collect();
        // Seniors in their last season, spread over the FBS, the better half
        // read as undrafted last December and the other half in round 1.
        let mut men: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == super::super::Stage::HighSchool).collect();
        men.sort_by(|&a, &b| {
            let o = |i: usize| w.people[i].player.overall();
            o(b).same_cmp(&o(a)).then(a.cmp(&b))
        });
        men.truncate(2 * fbs.len());
        let half = men.len() / 2;
        for (k, &i) in men.iter().enumerate() {
            let p = &mut w.people[i];
            p.stage = super::super::Stage::College;
            p.college = Some(fbs[k % fbs.len()]);
            p.class_of = 2022;
            p.college_seasons = 9;
            let round = if k < half { 8 } else { 1 };
            let score = if round == 1 { 1.0 } else { 0.0 };
            p.cal.draft_read = Some(super::super::DraftRead { grade: 60.0, score, round });
        }
        w.rebuild_rosters();
        let mut cs = college::new_season(&w);
        cs.games.clear();
        cs.started = true;
        for &t in &fbs {
            let r = &mut cs.results[t];
            r.conf_wins = 3 + (t * 7919 % 97) as u32 % 6;
            r.conf_losses = 8 - r.conf_wins;
            r.wins = r.conf_wins + 3;
            r.losses = 12 - r.wins;
        }
        w.college = Some(cs);
        w.today = y.selection_day;
        // A draft with about 64 places in it, so 27 men read in rounds 1-3.
        w.options.scale = 0.25;
        noon(&mut w, y.selection_day, &y);
        assert!(w.people.iter().all(|p| !p.cal.opted_out), "nobody decides before the reads");
        afternoon(&mut w, y.selection_day, &y);
        let outs: Vec<&super::super::Person> = w.people.iter().filter(|p| p.cal.opted_out).collect();
        assert!(!outs.is_empty(), "somebody sits out");
        for p in &outs {
            let r = p.cal.draft_read.unwrap();
            assert!(r.round <= 8, "{} sits out read in round {} this December", p.name, r.round);
        }
        // The share of each part of the board that sits out.
        let share = |rounds: std::ops::RangeInclusive<u32>| {
            let read = |p: &&super::super::Person| p.cal.draft_read.is_some_and(|r| rounds.contains(&r.round));
            let all = w.people.iter().filter(read).count();
            outs.iter().filter(|p| read(p)).count() as f64 / all.max(1) as f64
        };
        let (high, late, none) = (share(1..=3), share(4..=7), share(8..=8));
        assert!(high > late && late > none, "by the board: {high:.2}, {late:.2}, {none:.2}");
        assert_eq!(w.log.opt_outs as usize, outs.len());
    }

    /// Juniors who stay in school don't push the seniors behind them down
    /// the board their opt-outs go by.
    #[test]
    fn men_who_stay_push_nobody_down_a_round() {
        let mut w = small();
        w.add_class_aged(17);
        w.options.scale = 0.25;
        let c = w.programs.iter().find(|p| p.division == super::Division::FBS).unwrap().id;
        let men: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == super::super::Stage::HighSchool).take(160).collect();
        // Every other man, from the best read down, is a junior who stays.
        for (k, &i) in men.iter().enumerate() {
            let p = &mut w.people[i];
            p.stage = super::super::Stage::College;
            p.college = Some(c);
            p.class_of = if k % 2 == 0 { w.year } else { w.year - 5 };
            p.college_seasons = if k % 2 == 0 { 1 } else { 9 };
            p.cal.declare_plan = Some(false);
            p.cal.draft_read = Some(super::super::DraftRead { grade: 60.0, score: -(k as f64), round: 8 });
        }
        let year = w.year;
        let rounds = college::leaving_rounds(&w, year);
        assert_eq!(rounds.len(), 80, "only the seniors leave");
        let slots = super::super::recruiting::read_slots(&w);
        for (place, &i) in men.iter().skip(1).step_by(2).enumerate() {
            let want = if place < slots { crate::career::draft_round(place as u32 + 1, slots as u32) } else { 8 };
            assert_eq!(rounds.get(&i), Some(&want), "senior {place}");
        }
        // One of the juniors plans to go: he takes his place on the board.
        w.people[men[0]].cal.declare_plan = Some(true);
        assert_eq!(college::leaving_rounds(&w, year).get(&men[0]), Some(&1));
    }

    /// A seat at `level` whose town is in `zone`.
    fn seat_in(w: &World, level: Level, zone: Zone) -> super::super::Seat {
        let n = match level {
            Level::Nfl => w.clubs.len(),
            Level::College => w.programs.len(),
            _ => w.high_schools.len(),
        };
        let t = (0..n)
            .find(|&t| w.team_zone(level, t) == zone)
            .unwrap_or_else(|| panic!("no {level:?} team in {}", zone.name()));
        match level {
            Level::Nfl => super::super::Seat { level, nfl_team: Some(t), program: None, other: None },
            _ => super::super::Seat { level, nfl_team: None, program: Some(t), other: None },
        }
    }

    /// Holiday mode hands back at the first section of every new day it
    /// passes (the game files its inbox there) and plays the same days.
    #[test]
    fn holiday_hands_back_at_every_new_day() {
        let mut a = small();
        let mut b = small();
        let start = a.today;
        let until = start.add(5);
        let ended = holiday_to(&mut a, until);
        let mut days = Vec::new();
        let ended_b = holiday_to_with(&mut b, until, &mut |w| days.push(w.today));
        assert_eq!(ended, ended_b.day);
        assert_eq!((a.today, a.played), (b.today, b.played), "the same days are played");
        let want: Vec<Date> = (1..=(a.today.0 - start.0)).map(|n| start.add(n)).collect();
        assert_eq!(days, want, "once for each new day");
        assert!(!days.is_empty());
    }

    /// A college coach's world with three huge lines on the way: the NFL's
    /// draft, another school's title and his own school's title (T3).
    fn big_days_world() -> (World, [Date; 3]) {
        let mut w = small();
        w.seat = Some(seat_in(&w, Level::College, Zone::Eastern));
        let me = w.seat.unwrap().program.unwrap();
        let other = (me + 1) % w.programs.len();
        let d = w.today;
        let days = [d.add(1), d.add(2), d.add(4)];
        let line = |at: Date, level, kind, text: &str| Event::new(at, level, kind, Loudness::Huge, text);
        w.calendar.post(line(days[0], Level::Nfl, Kind::Date, "The NFL draft opens."));
        w.calendar.post(line(days[1], Level::College, Kind::Game, "Another school wins its title.").program(other));
        w.calendar.post(line(days[2], Level::College, Kind::Game, "Your school wins its title.").program(me));
        (w, days)
    }

    /// T3: a holiday comes back for a huge moment that is yours and passes
    /// the ones that are not (the NFL's draft and another school's title
    /// game used to bring a college coach back at once, with no reason).
    #[test]
    fn a_holiday_comes_back_for_your_huge_moments_only() {
        let (mut w, days) = big_days_world();
        let until = w.today.add(8);
        let back = holiday_to_with(&mut w, until, &mut |_| {});
        assert!(
            back.day >= days[2],
            "it ran past the draft and the other school's title: back on {}",
            date_text(back.day)
        );
        assert!(back.day <= days[2].add(1), "and came back for the one that is yours");
        assert_eq!(back.why, ["Your school wins its title."], "naming it");
    }

    /// T3: switched off in the dialog, a moment of yours passes too.
    #[test]
    fn a_huge_moment_of_yours_passes_when_you_switch_it_off() {
        let (mut w, days) = big_days_world();
        let until = w.today.add(8);
        let back = holiday_plan(&mut w, until, &[days[2]], &mut |_| {});
        assert_eq!(back.day, until, "nothing brought it back before its length");
        assert!(back.why.is_empty());
    }

    /// T3: the dialog lists every huge date inside the span, the college
    /// coach's own switched on and the rest off, and nothing outside it.
    #[test]
    fn the_dialog_lists_every_huge_date_in_the_span() {
        let (w, days) = big_days_world();
        let list = super::super::big_days::ahead(&w, w.today.add(3));
        let got: Vec<(Date, bool)> = list.iter().map(|b| (b.date, b.mine)).collect();
        assert_eq!(got, [(days[0], false), (days[1], false)], "{list:?}");
        let list = super::super::big_days::ahead(&w, w.today.add(8));
        assert!(list.iter().any(|b| b.date == days[2] && b.mine && b.text == "Your school wins its title."));
        assert!(list.iter().filter(|b| b.mine).all(|b| b.date == days[2]), "only his own school's is switched on");
    }

    /// Proof 1: Continue stops six times on a quiet day, at 5:00, 8:00,
    /// 1:00, 4:00, 7:00 and 10:00 local, at all three levels, in an
    /// Eastern, a Pacific and an Arizona seat; a stop between them is a
    /// meeting that rings.
    #[test]
    fn continue_stops_at_every_section() {
        let mut w = small();
        for level in [Level::Nfl, Level::College, Level::HighSchool] {
            for zone in [Zone::Eastern, Zone::Pacific, Zone::Arizona] {
                if w.played > 0 {
                    advance_day(&mut w);
                }
                w.seat = Some(seat_in(&w, level, zone));
                let d = w.today;
                assert!(w.live_moments(d).is_empty(), "{} is not quiet: {:?}", date_text(d), w.live_moments(d));
                let mut got = Vec::new();
                loop {
                    let before = crate::world::decisions::holding(&w);
                    continue_until_needed(&mut w);
                    let now = w.local_now();
                    let day = if now.minute < 5 * 60 { now.date.add(-1) } else { now.date };
                    if w.today != d {
                        assert_eq!(day, d.add(1), "{level:?} {}: the night ran past the next morning", zone.name());
                        assert_eq!(now.minute, 5 * 60);
                        break;
                    }
                    // A man who asks for a word stops you at his own hour,
                    // besides the sections (his news from home, on a roll).
                    let word = crate::world::folk::scene::rings_now(&w, &before);
                    if !word || [5, 8, 13, 16, 19, 22].map(|h| h * 60).contains(&now.minute) {
                        got.push(now.minute / 60);
                    }
                }
                assert_eq!(got, [5, 8, 13, 16, 19, 22], "{level:?} in {} on {}", zone.name(), date_text(d));
            }
        }
    }

    /// Proof 6: stopping at every section with no choices gives the same
    /// world, seed for seed, as playing the days straight through.
    #[test]
    fn sections_play_the_same_world() {
        let prints = |w: &World| {
            use crate::world::wlog::fp::of;
            [of(&w.rng), of(&w.people), of(&w.programs), of(&w.clubs), of(&w.news), of(&w.calendar.events)]
        };
        let (mut a, mut b) = (small(), small());
        let seat = seat_in(&a, Level::College, Zone::Pacific);
        a.seat = Some(seat);
        b.seat = Some(seat);
        let end = a.today.add(10);
        while b.today < end {
            continue_until_needed(&mut b);
        }
        run_to(&mut a, b.today, b.played - 1);
        assert_eq!(a.played, b.played);
        assert_eq!(prints(&a), prints(&b), "stopping at the sections changed the world");
    }

    /// Proof 2: a choice made at a stop reaches that day's later hours (the
    /// world runs a section at a time, in clock order).
    #[test]
    fn a_stop_comes_before_the_hours_after_it() {
        let mut w = small();
        w.seat = Some(seat_in(&w, Level::Nfl, Zone::Eastern));
        // Stand at 1 PM Eastern.
        continue_until_needed(&mut w);
        continue_until_needed(&mut w);
        continue_until_needed(&mut w);
        assert_eq!(w.local_now().minute, 13 * 60);
        assert!(w.played <= hour::DEADLINE, "the 4 PM step ran before the 1 PM stop");
        continue_until_needed(&mut w);
        assert_eq!(w.local_now().minute, 16 * 60);
        assert_eq!(w.played, hour::DEADLINE + 1, "the 4 PM stop opens after the 4 PM step");
        // A Pacific seat stands at 8 AM local at 11 AM Eastern, before the
        // 4 PM Eastern step too.
        advance_day(&mut w);
        w.seat = Some(seat_in(&w, Level::Nfl, Zone::Pacific));
        continue_until_needed(&mut w);
        continue_until_needed(&mut w);
        assert_eq!(w.local_now().minute, 8 * 60);
        assert!(w.played <= hour::DEADLINE);
    }

    /// Proofs 3, 4 and 5 on one world (seed 68): no draft pick before its
    /// minute and the draft's nights on their own days; a 3:30 PM college
    /// result first shows at the 7 PM stop; your 7:30 PM game plays in S5
    /// with game morning before it; and no line keeps the old 9:00 AM
    /// default.
    #[test]
    fn everything_at_its_hour() {
        let mut w = small();
        w.seat = Some(seat_in(&w, Level::College, Zone::Eastern));
        let y = w.dates.clone();
        // The draft: play to its first night, then stop by stop.
        while w.today < y.draft[0].date {
            advance_day(&mut w);
        }
        // A world with no history has no college class to draft: the oldest
        // high schoolers declare, and the draft runs at a size with picks in
        // every round (this world's own scale holds a single pick). Their
        // school is a scholarship one: an academy's drafted men serve first.
        let c = w
            .programs
            .iter()
            .position(|p| p.division == super::Division::FBS && !crate::world::ncaa::service_academy(p))
            .unwrap();
        w.add_class_aged(17);
        let mut kids: Vec<usize> =
            (0..w.people.len()).filter(|&i| w.people[i].stage == super::super::Stage::HighSchool).collect();
        kids.sort_by_key(|&i| std::cmp::Reverse(w.people[i].player.age));
        for (k, &i) in kids.iter().take(120).enumerate() {
            let p = &mut w.people[i];
            p.stage = super::super::Stage::Declared;
            p.college = Some(c);
            p.college_seasons = 4;
            p.cal.draft_read = Some(super::super::DraftRead { grade: 80.0 - k as f64 * 0.3, score: 0.0, round: 1 });
        }
        w.rebuild_rosters();
        let scale = w.options.scale;
        w.options.scale = 0.1;
        let picks = |w: &World| -> Vec<(Moment, bool)> {
            w.calendar
                .events
                .values()
                .flatten()
                .filter(|e| e.kind == Kind::DraftPick)
                .map(|e| (e.when, w.has_come(e.when)))
                .collect()
        };
        let drafted = |w: &World, round: u32| {
            w.people
                .iter()
                .filter(|p| p.pro.as_ref().and_then(|c| c.draft).is_some_and(|x| x.0 == w.year && x.1 >= round))
                .count()
        };
        while w.today <= y.draft[2].date {
            continue_until_needed(&mut w);
            let now = w.now();
            // Every pick on the books has its minute, and has come: a pick
            // is made at its minute, so the drafted are the picks shown.
            let shown = picks(&w);
            for &(at, come) in &shown {
                assert!(at.timed(), "a pick without its minute");
                assert!(come, "a pick on the books before its minute: {at:?} at {now:?}");
            }
            assert_eq!(shown.len(), drafted(&w, 1), "the drafted are the picks shown at {now:?}");
            if now < y.draft[1] {
                assert_eq!(drafted(&w, 2), 0, "a round 2 pick before the second night");
            }
            if now < y.draft[2] {
                assert_eq!(drafted(&w, 4), 0, "a round 4 pick before the last day");
            }
        }
        assert!(drafted(&w, 1) > 0 && drafted(&w, 4) > 0, "the draft ran");
        assert!(w.draft_run.is_none(), "the draft closed");
        w.options.scale = scale;
        // Play to the first Saturday with a 3:30 PM and a 7:30 PM kickoff in
        // the East.
        let east = |w: &World, t: usize| w.team_zone(Level::College, t) == Zone::Eastern;
        let find = |w: &World, kick: (u16, u16)| {
            w.college.as_ref().filter(|c| c.started).and_then(|c| {
                c.games
                    .iter()
                    .position(|g| g.date == w.today && g.kickoff == kick && g.played.is_none() && east(w, g.home))
            })
        };
        let mut n = 0;
        while find(&w, (15, 30)).is_none() || find(&w, (19, 30)).is_none() {
            advance_day(&mut w);
            n += 1;
            assert!(n < 300, "no Saturday with both kickoffs");
        }
        let d = w.today;
        let early = find(&w, (15, 30)).unwrap();
        let night = find(&w, (19, 30)).unwrap();
        let home = w.college.as_ref().unwrap().games[night].home;
        w.seat = Some(super::super::Seat { level: Level::College, nfl_team: None, program: Some(home), other: None });
        let played = |w: &World, k: usize| w.college.as_ref().unwrap().games[k].played.is_some();
        let mut stops = Vec::new();
        while w.today == d {
            continue_until_needed(&mut w);
            if w.today != d {
                break;
            }
            let m = w.local_now().minute;
            stops.push(m);
            match m {
                // Game morning: the day's first stop says so.
                300 => assert!(w.morning_stop(d).is_some_and(|x| x.starts_with("Game day"))),
                960 => assert!(!played(&w, early), "the 3:30 PM result showed at the 4 PM stop"),
                1140 => assert!(played(&w, early), "the 3:30 PM result is not in at the 7 PM stop"),
                1170 => {
                    assert_eq!(w.section(), 4, "your 7:30 PM game is not in S5");
                    assert!(!played(&w, night));
                    assert_eq!(w.live_moment_now().map(|x| x.what), Some("Kickoff".to_string()));
                }
                _ => {}
            }
        }
        assert!(played(&w, night));
        assert_eq!(stops, [300, 480, 780, 960, 1140, 1170, 1365], "the day's stops");
        // Proof 4: every line has its hour or the whole day, and none keeps
        // the old 9:00 AM default (nothing in the world runs at 9:00).
        for e in w.calendar.events.values().flatten() {
            assert_ne!(e.when.minute, Moment::UNSET, "{}", e.text);
            assert_ne!(e.when.minute, 9 * 60, "at the old default: {}", e.text);
        }
    }

    /// Each seat's days, read without playing them: the college and high
    /// school calendars' training blocks and signing days.
    #[test]
    fn each_seat_has_its_days() {
        let options = super::super::WorldOptions {
            scale: 0.002,
            history_years: 0,
            names: super::super::names::NameMode::Fictional,
            ..Default::default()
        };
        let mut w = World::empty(options);
        let y = w.dates.clone();
        let fbs = w.programs.iter().position(|p| p.division == super::super::data::Division::FBS).unwrap();
        w.seat = Some(super::super::Seat { level: Level::College, nfl_team: None, program: Some(fbs), other: None });
        // Signing day can fall after the Super Bowl.
        let end = y.super_bowl.max(y.signing_day);
        let days = w.your_days(y.start, end);
        let names: Vec<&str> = days.iter().map(|x| x.1.as_str()).collect();
        for name in ["Spring practice", "Summer program", "Fall camp", "The portal opens", "National signing day"] {
            assert!(names.contains(&name), "college: no {name} in {names:?}");
        }
        assert!(days.iter().any(|x| x.0 == y.fall_camp && x.1 == "Fall camp"), "college: fall camp not on its day");
        let h = w.high_schools.iter().position(|h| h.state < w.states.len()).unwrap();
        w.seat = Some(super::super::Seat { level: Level::HighSchool, nfl_team: None, program: Some(h), other: None });
        let names: Vec<String> = w.your_days(y.start, end).into_iter().map(|x| x.1).collect();
        for name in ["Summer workouts", "Preseason practice"] {
            assert!(names.iter().any(|n| n == name), "high school: no {name} in {names:?}");
        }
    }

    /// N58: a manager's Continue passes Big moments at other levels, but a
    /// college moment about his own program still matters to him.
    #[test]
    fn a_seat_cares_about_its_level_and_team() {
        let seat = super::super::Seat { level: Level::Nfl, nfl_team: Some(3), program: None, other: None };
        let d = Date::ymd(2026, 9, 5);
        assert!(!seat.cares(&Event::new(d, Level::College, Kind::Game, Loudness::Big, "A college game.")));
        assert!(seat.cares(&Event::new(d, Level::Nfl, Kind::Game, Loudness::Big, "An NFL game.")));
        let coach = super::super::Seat { level: Level::College, nfl_team: None, program: Some(7), other: None };
        let nfl = Event::new(d, Level::Nfl, Kind::Transfer, Loudness::Big, "His player is drafted.").program(7);
        assert!(coach.cares(&nfl));
    }

    /// F4: the news of a signing day that falls after the Super Bowl shows
    /// on its day, in the new football year, but is filed under the class's
    /// season, like the day's counters.
    #[test]
    fn late_signing_news_is_filed_under_its_season() {
        let options = super::super::WorldOptions {
            scale: 0.002,
            history_years: 0,
            names: super::super::names::NameMode::Fictional,
            keep_game_log: true,
            ..Default::default()
        };
        let mut w = World::empty(options);
        let season = w.year;
        let news = |d: Date, text: &str| Event::new(d, Level::Recruiting, Kind::Signing, Loudness::Medium, text);
        w.calendar.post(news(w.today, "a summer commitment"));
        // The year turns over the day after its last day: news dated today
        // or later belongs to the new year.
        w.today = w.today.add(1);
        rollover(&mut w);
        let day = w.prev_dates.as_ref().unwrap().signing_day;
        w.calendar.filing = Some(season);
        w.calendar.post(news(day, "a February signing"));
        w.calendar.filing = None;
        w.calendar.post(news(day, "next year's news"));
        assert_eq!(w.calendar.on(day).len(), 2, "both show on the day");
        w.today = day.add(1);
        rollover(&mut w);
        let texts = |k: usize| w.event_history[k].1.iter().map(|e| e.text.as_str()).collect::<Vec<_>>();
        assert_eq!(w.event_history[0].0, season);
        assert_eq!(texts(0), ["a summer commitment", "a February signing"]);
        assert_eq!(w.event_history[1].0, season + 1);
        assert_eq!(texts(1), ["next year's news"]);
    }
}
