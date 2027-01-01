//! Taking over a job (`docs/final-build/taking-over.md`, T1-T23 and T-B):
//! your first two weeks are dated meetings. Continue stops on each one; each
//! is a scene with the person, the place, what he says and your answers as
//! picked moves, and any of them can be handed to your staff. Everything the
//! meetings tell you goes into the takeover file with who said it, his angle
//! and, after spring ball, how it held up.
//!
//! The order follows a real first fortnight (builder's notes, proposed, not
//! confirmed): at a college the team meeting the first evening, the
//! introductory press conference and the athletic director the next day,
//! the holdover staff, the state of the team, the trainer and the academic
//! advisor, the flight risks and the one-on-ones, the recruiting
//! coordinator's calls, the boosters, the beat reporters, the tour and the
//! plan. An NFL club starts with the owner and the general manager; a high
//! school with the principal and the athletic director, and ends with the
//! parents' meeting and the feeder tour. The arrival runs when a career
//! starts; a later job hands the people side over (`job`) without it
//! (`GAPS.md`, "A later job has no arrival").

use super::cast::{self, Cast, CastRef, Role, Want};
use super::facts;
use super::scene::{self, Doc, DocRow, Kind, Pick, Scene, Who};
use super::voice::{Facts, Pen, Speaker};
use super::{Team, coach_link, player_link};
use crate::calendar::clock;
use crate::calendar::date_text;
use crate::calendar::{Date, Level, Weekday};
use crate::player::Trait;
use crate::same::Same;
use crate::text::upper_first;
use crate::world::pronoun::Pro;
use crate::world::{PlayingTime, Stage, World};

/// The takeover: your new team, the day you took it and the man you replaced.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Takeover {
    pub team: Option<Team>,
    pub started: Option<Date>,
    pub old_coach: Option<usize>,
    /// How your name read against the job on day one, -1 to 1 (item 4).
    pub fit: f32,
    /// The scenes of the first two weeks, in order.
    pub scenes: Vec<u32>,
    /// Players your staff flagged as flight risks (item 7), by id, with the
    /// main reason.
    pub risks: Vec<(u32, String)>,
    /// Holdover assistants you let go, and kept.
    pub let_go: Vec<usize>,
    pub kept: Vec<usize>,
    /// Claims to check after spring ball (item 3): who made it, the player,
    /// and +1 oversold or -1 undersold.
    pub claims: Vec<(String, u32, i8)>,
    pub checked: bool,
    /// The winter rush (Jan 1 start, Cain 2026-11-08): a job taken between
    /// rivalry week and national signing day packs the welcome meetings
    /// into your first two days, the staff calls first.
    pub rush: bool,
    /// An NFL club still playing when you took it: the coordinator who
    /// coaches its last games, and its record the day you took it (the
    /// man you replaced keeps those games, the interim the rest).
    pub interim: Option<usize>,
    pub nfl_at: Option<(u32, u32, u32)>,
    /// December signees who asked to be let out, and the ones you held to
    /// their signing (they lean toward the portal from their first fall).
    pub asked_out: Vec<u32>,
    pub held: Vec<u32>,
}

/// The day the arrival's scenes are scheduled from: offsets skip Sundays.
fn day_at(d0: Date, k: i32) -> Date {
    let mut d = d0;
    let mut left = k;
    while left > 0 {
        d = d.add(1);
        if d.weekday() != Weekday::Sun {
            left -= 1;
        }
    }
    d
}

/// Begins the arrival at your new job: first impressions, the coaching-change
/// window (T-B) and the first two weeks' meetings. Only a head coach's: a
/// career that starts as a coordinator or position coach joins a staff
/// under its head coach, and his players, his boss, his window and his
/// meetings stay his (`GAPS.md`, "An assistant's career start runs a head
/// coach's arrival").
pub fn begin(w: &mut World) {
    let Some(team) = Team::seat(w) else { return };
    let Some((you, role)) = w.career.as_ref().map(|c| (c.coach, c.role)) else { return };
    // The people side is the job's from today (`job::start`, the same
    // hand-over as every later move): the meetings of anything before
    // stay in the log, closed, and your names travel (the promises design,
    // section 4), so the new room starts from what it has heard of you.
    super::job::start(w);
    if let Some(role) = role {
        // An assistant's hire changes nothing of the head coach's: no
        // window for his players, no push on their portal lean, their trust
        // stays in him, no interim and no signees asking out. You start as
        // a later assistant's job does (`job::changed`).
        let text = format!("You joined the staff at {} as the {}.", team.link(w), role.name());
        super::note(w, "you", "You".into(), text, None);
        return;
    }
    let d0 = w.today;
    let old = facts::predecessor(w, team, you).map(|x| x.0);
    let fit = facts::fit(w, team) as f32;
    let rush = rush_due(w, team, d0);
    w.folk.takeover =
        Some(Takeover { team: Some(team), started: Some(d0), old_coach: old, fit, rush, ..Default::default() });
    first_impressions(w, team, old, fit);
    if let Team::College(p) = team {
        coach_change_window(w, p, d0, old);
    }
    if let Team::Nfl(t) = team {
        nfl_interim(w, t);
    }
    // The rush's first day is today when its first meeting (7 AM your
    // time) is still ahead, else tomorrow.
    let now = w.local_now();
    let first = if now.date < d0 || (now.date == d0 && now.minute < 7 * 60) { d0 } else { d0.add(1) };
    let plan: Vec<(Date, Option<u16>, Kind, u64, String, String)> = if rush {
        rush_schedule(w, team, first)
            .into_iter()
            .map(|(k, m, kind, a, t, pl)| (first.add(k), Some(m), kind, a, t, pl))
            .collect()
    } else {
        schedule(w, team, d0).into_iter().map(|(k, kind, a, t, pl)| (day_at(d0, k), None, kind, a, t, pl)).collect()
    };
    let mut ids = Vec::new();
    w.folk.hush = true;
    for (day, minute, kind, a, title, place) in plan {
        let mut s = Scene::new(kind, day, title);
        s.place = place;
        s.a = a;
        s.team = Some(team);
        s.minute = minute;
        if matches!(kind, Kind::Booster)
            && let Some(c) = booster_of(w, &s, team)
        {
            booster_label(&mut s, team, &c);
        }
        ids.push(scene::add(w, s));
    }
    w.folk.hush = false;
    if let Some(t) = w.folk.takeover.as_mut() {
        t.scenes = ids;
    }
    // December signees whose head coach is gone may ask to be let out.
    if let Team::College(p) = team {
        signee_calls(w, p, first.add(1));
    }
    let text = if rush {
        format!(
            "You took the job at {}. The welcome meetings fill your first two days: the staff first, then the roster before the portal.",
            team.link(w)
        )
    } else if let Some(text) = interim_note(w, team, old) {
        text
    } else {
        format!("You took the job at {}. The first two weeks are meetings.", team.link(w))
    };
    let text = match open_seats(w, team) {
        Some(list) => format!("{text} Open on your staff, held for you to fill: {list}. Hire from the staff screen."),
        None => text,
    };
    super::note(w, "you", "You".into(), text, None);
}

/// Your first day's note as the interim head coach of a summer takeover
/// (summer start, question 2): why the job opened, the season it runs, the
/// athletic director's call after it, and the meetings to report day.
fn interim_note(w: &World, team: Team, old: Option<usize>) -> Option<String> {
    let you = w.career.as_ref()?.coach;
    if !crate::world::staff::interim::is_interim(w, you) {
        return None;
    }
    let season = w.coaches[you].job?.first_season();
    let why = old
        .and_then(|o| w.coaches[o].history.last().map(|s| (o, s.ended)))
        .map(|(o, why)| format!(" {} {}.", w.coaches[o].name, crate::world::staff::interim::why_words(why)))
        .unwrap_or_default();
    Some(format!(
        "You took over at {} as the interim head coach for the {season} season.{why} The athletic director decides on the job after the regular season. Your welcome meetings run until the players report for fall camp on {}.",
        team.link(w),
        date_text(w.dates.fall_camp)
    ))
}

/// The staff jobs open the day you start, in words ("the offensive
/// coordinator and the quarterbacks coach"): the ones the team held for you
/// (`staff::held_for_you`) and any other empty seat.
fn open_seats(w: &World, team: Team) -> Option<String> {
    use crate::world::coach::{Employer, Role};
    let e = team.employer();
    let roles: Vec<Role> = match e {
        Employer::College(_) => crate::world::staff::college_roles().skip(1).collect(),
        Employer::Nfl(_) => vec![Role::OffensiveCoordinator, Role::DefensiveCoordinator],
        _ => return None,
    };
    let names: Vec<String> = roles
        .into_iter()
        .filter(|&r| crate::world::staff::open_slot(w, e, r))
        .map(|r| format!("the {}", r.name()))
        .collect();
    (!names.is_empty()).then(|| crate::world::legacy::and_list(&names))
}

/// The winter rush (Jan 1 start, Cain 2026-11-08: "stuff all the welcome
/// meetings into the day", Jan 1 and Jan 2 busy): a college, NFL or high
/// school job taken between rivalry week and national signing day, while
/// the portal, the signees and the hiring all wait on you. Other times the
/// arrival keeps its two weeks (proposed, not confirmed).
pub fn rush_due(w: &World, team: Team, d0: Date) -> bool {
    !matches!(team, Team::Other(_)) && d0 >= w.dates.rivalry_week && d0 <= w.dates.signing_day
}

/// Whether the arrival is the winter rush and still in its first week:
/// the week's people time is the arrival's own (40 hours, proposed, not
/// confirmed), from its first day.
pub(crate) fn rush_week(w: &World) -> Option<Date> {
    let t = w.folk.takeover.as_ref().filter(|t| t.rush)?;
    let d = t.started?;
    (w.today >= d && w.today < d.add(7)).then_some(d)
}

/// T-B: your hire opens the coaching-change transfer window for your
/// players by the rule in force on the day you're hired (summer start gap
/// 2): 30 days in the 2022-24 windows era, which a hire in July 2025 still
/// falls under; from the 2026 cycle 15 days, and only for a hire between 2
/// January and 30 June (a 1 January hire's players use the January window
/// that opens the next day). Five days after the hire. It also pushes the
/// "his head coach is gone" lean.
fn coach_change_window(w: &mut World, p: usize, d0: Date, old: Option<usize>) {
    let days = crate::world::staff::hire_window_days(w);
    // Your window replaces the late one your predecessor's exit scheduled
    // before the career was set (minor bug 88).
    w.late_windows.retain(|x| x.0 != p);
    for i in 0..w.people.len() {
        let pp = &w.people[i];
        // The man you replaced already moved them the day he left
        // (`college::coach_gone`): once a cycle. Otherwise the push goes by
        // each player's tie to him (playtest bug 15, Cain's item 7): a man
        // who never coached a game with them moves them least.
        if pp.stage == Stage::College
            && pp.college == Some(p)
            && pp.cal.lean > 0.0
            && !pp.cal.lean_events.iter().any(|e| e.1 == crate::world::college::COACH_GONE)
        {
            let factor = crate::world::college::coach_gone_factor(tie_to_old(w, i, old));
            crate::world::college::lean_push(&mut w.people[i], d0, crate::world::college::COACH_GONE, factor);
        }
    }
    if let Some(days) = days {
        let open = d0.add(5);
        // The window's days counted with its first (minor bug B15).
        let close = open.add(days - 1);
        your_window(w, (p, open, close));
    }
}

/// A later job's window (sanity check Y1's people side): a program whose
/// head coach left after its cycle's window opened gives his players a
/// window of their own five days after the next hire (minor bug 88), and
/// when that hire is you the window is yours, as your first job's is
/// (`staff::hire`, once your seat has moved). Before, your hire dropped the
/// program's late window for one of yours that only a career's first job
/// opened, so a later job's players never had theirs.
pub(crate) fn later_window(w: &mut World, window: (usize, Date, Date)) {
    your_window(w, window);
}

/// Your players' coaching-change window: kept for its day (`window_day`),
/// on your calendar from today.
fn your_window(w: &mut World, (p, open, close): (usize, Date, Date)) {
    w.folk.window = Some((p, open, close));
    super::post_mine(
        w,
        open,
        crate::calendar::Loudness::Medium,
        false,
        "NCAA: coaching-change window",
        &format!(
            "The coaching-change transfer window opens for your players today and runs until {}.",
            date_text(close)
        ),
    );
}

/// Opens the coaching-change window on its day (called from the people's
/// day): the portal's own machinery runs for your program alone.
pub(crate) fn window_day(w: &mut World, d: Date) {
    let Some((p, open, close)) = w.folk.window else { return };
    if d == open {
        w.folk.window_only = Some(p);
        crate::world::recruiting::portal_open(w, crate::world::clock::PortalWindow::CoachChange, close);
        w.folk.window_only = None;
    }
    if d >= close {
        w.folk.window = None;
    }
}

/// Item 4: everyone's trust in you starts from your name against the job and
/// his ties to the man you replaced.
fn first_impressions(w: &mut World, team: Team, old: Option<usize>, fit: f32) {
    let you = w.career.as_ref().map_or(0, |c| c.coach) as u32;
    // Players: trust in their new head coach.
    let roster = team.roster(w);
    for &i in &roster {
        let tie = tie_to_old(w, i, old);
        let p = &mut w.people[i];
        let loyal = p.player.personality.traits.get(Trait::Loyalty) as f32;
        let ego = p.player.personality.traits.get(Trait::Ego) as f32;
        p.trust_in = you;
        // Most of a room waits to see; the old coach's loyal men and the
        // big egos start further back, a big name a little ahead.
        p.trust = (0.5 + 0.05 * fit - tie * (0.1 + 0.01 * (loyal - 10.0)) - 0.004 * (ego - 10.0)).clamp(0.15, 0.85);
    }
    // The people around the team. The boss who hired you backs his hire
    // at the start (a reach of a hire leaves him waiting to see).
    let hirer = super::boss::boss(w, team).key();
    for role in roles_around(team) {
        for c in cast::all(w, team, role) {
            let loyal = c.booster.as_ref().map_or(0.3, |b| b.loyal_old) as f32;
            let warm = Cast::z(c.warmth) as f32;
            let t = if c.key() == hirer {
                0.56 + 0.08 * fit + 0.04 * warm
            } else {
                0.5 + 0.15 * fit - 0.18 * loyal * old.is_some() as u8 as f32 + 0.06 * warm
            };
            w.folk.mine.set_trust(c.key(), t);
        }
    }
    // Holdover assistants: men the old coach hired start cooler.
    for (c, _) in facts::assistants(w, team) {
        let mentor = old.is_some_and(|o| w.coaches[c].mentor == Some(o));
        let t = 0.5 + 0.1 * fit - if mentor { 0.15 } else { 0.04 };
        w.folk.mine.set_trust(super::coach_key(c), t);
    }
}

/// A man this close to the man you replaced sits with the others like him
/// at your first team meeting (its opening; the room list, group meetings
/// GM1).
pub const CLOSE_TO_OLD: f32 = 0.45;

/// How close a player is to the man you replaced, 0-1: years under him and
/// whether he recruited him (half of it), and his bond with him.
pub fn tie_to_old(w: &World, i: usize, old: Option<usize>) -> f32 {
    let Some(o) = old else { return 0.0 };
    let p = &w.people[i];
    let years = p.college_staff.iter().filter(|x| x.2 == Some(o)).count() as f32;
    let recruited = p.college_staff.first().is_some_and(|x| x.2 == Some(o));
    let pro = p.pro.as_ref().is_some_and(|c| c.seasons.len() >= 2) as u8 as f32;
    let built = ((0.18 * years + if recruited { 0.3 } else { 0.0 } + 0.2 * pro)
        * (0.6 + 0.04 * p.player.personality.traits.get(Trait::Loyalty) as f32))
        .clamp(0.0, 1.0);
    // Coach and player bonds (section 7, "Following"): half the years'
    // tie with his closeness to the man.
    super::bonds::follow_tie(w, p.player.id, o, built)
}

/// The roles you meet in your first weeks, by level.
pub fn roles_around(team: Team) -> Vec<Role> {
    match team {
        Team::College(_) => vec![
            Role::AthleticDirector,
            Role::President,
            Role::Booster,
            Role::Reporter,
            Role::Comms,
            Role::Ops,
            Role::Academic,
            Role::Trainer,
            Role::Strength,
            Role::Personnel,
            Role::ChiefOfStaff,
        ],
        Team::Nfl(_) => vec![
            Role::Owner,
            Role::OwnerKin,
            Role::TeamPresident,
            Role::Gm,
            Role::Reporter,
            Role::Comms,
            Role::Trainer,
            Role::Strength,
            Role::CapManager,
            Role::Personnel,
            Role::ChiefOfStaff,
        ],
        Team::Other(_) => vec![Role::Owner, Role::Gm, Role::Reporter, Role::Comms, Role::Trainer, Role::Strength],
        Team::High(_) => vec![
            Role::Principal,
            Role::SchoolAd,
            Role::Superintendent,
            Role::Booster,
            Role::ClubPresident,
            Role::Reporter,
            Role::Academic,
            Role::Trainer,
            Role::Feeder,
            Role::Youth,
        ],
    }
}

/// The two weeks' meetings: (day offset, kind, its subject, title, place).
fn schedule(w: &World, team: Team, d0: Date) -> Vec<(i32, Kind, u64, String, String)> {
    let mut v: Vec<(i32, Kind, u64, String, String)> = Vec::new();
    let name = team.name(w);
    let town = team.town(w);
    match team {
        Team::College(p) => {
            let building = football_building(w, p);
            // A summer takeover's first team meeting is on report day, as
            // the players come in for fall camp (summer start, question 3).
            let summer = crate::world::staff::interim::summer_takeover(w, team.employer());
            let meet = if summer { offset_to(d0, w.dates.fall_camp) } else { 0 };
            v.push((
                meet,
                Kind::TeamMeeting,
                0,
                format!("Your first team meeting at {name}"),
                if summer {
                    format!("{building}, the team room, report day, {}", clock(19 * 60 + 30))
                } else {
                    format!("{building}, the team room, {}", clock(19 * 60 + 30))
                },
            ));
            v.push((
                1,
                Kind::HireReaction,
                0,
                "How the world took your hire".into(),
                "Your new office, before the press conference".into(),
            ));
            v.push((
                1,
                Kind::PressIntro,
                0,
                if summer {
                    format!("Introduced as {name}'s interim head coach")
                } else {
                    format!("Introduced as {name}'s head coach")
                },
                format!("{building}, the media room, {}", clock(11 * 60)),
            ));
            v.push((
                1,
                Kind::BossFirst,
                0,
                "The athletic director's goals".into(),
                format!("The athletic director's office, {}", clock(15 * 60)),
            ));
            let staff = facts::assistants(w, team);
            for (c, role) in staff.iter().filter(|x| {
                matches!(
                    x.1,
                    crate::world::coach::Role::OffensiveCoordinator | crate::world::coach::Role::DefensiveCoordinator
                )
            }) {
                v.push((
                    2,
                    Kind::Holdover,
                    *c as u64,
                    format!("Meeting the {}", role.name()),
                    format!("{building}, your office"),
                ));
            }
            v.push((
                3,
                Kind::Holdover,
                u64::MAX,
                "The holdover position coaches and juniors".into(),
                format!("{building}, the staff room"),
            ));
            v.push((
                3,
                Kind::StaffReport,
                0,
                "The state of the team".into(),
                format!("{building}, the staff room, film on"),
            ));
            // The captains come by one at a time (talk direction TD15), a
            // few a day over the days from the fourth, as the winter rush
            // spreads them (summer start gap 9).
            let caps = one_by_one(w, team, false);
            let days = (caps.len() as i32).min(CAPTAIN_DAYS);
            let a_day = (caps.len() as i32 + days - 1) / days.max(1);
            for (k, (a, title)) in caps.into_iter().enumerate() {
                v.push((4 + k as i32 / a_day.max(1), Kind::Leaders, a, title, "Your office, one at a time".into()));
            }
            v.push((4, Kind::Trainer, 0, "The trainer's report".into(), "The training room".into()));
            v.push((5, Kind::Academic, 0, "The academic and conduct report".into(), "The academic center".into()));
            v.push((5, Kind::FlightRisks, 0, "Who might leave".into(), "Your office".into()));
            v.push((6, Kind::Recruiting, 0, "Commits who wobble".into(), "The recruiting office, phones out".into()));
            let n = cast::slots(w, team, Role::Booster);
            for k in 0..n.min(5) {
                v.push((7 + k as i32, Kind::Booster, k as u64, String::new(), String::new()));
            }
            v.push((9, Kind::Media, 0, "The beat reporters".into(), "The communications office".into()));
            v.push((10, Kind::Tour, 0, format!("The tour of {name}"), format!("Around {town}")));
            v.push((11, Kind::Plan, 0, "The first weeks' plan".into(), "Your office, the operations director".into()));
        }
        Team::Nfl(_) => {
            v.push((0, Kind::BossFirst, 0, "The owner's goals".into(), "The owner's suite at the facility".into()));
            v.push((0, Kind::HireReaction, 0, "How the world took your hire".into(), "Your new office".into()));
            v.push((
                1,
                Kind::PressIntro,
                0,
                format!("Introduced as the {name}' head coach"),
                "The facility's auditorium, noon".into(),
            ));
            v.push((
                1,
                Kind::Gm,
                0,
                "Sitting down with the general manager".into(),
                "The general manager's office".into(),
            ));
            let staff = facts::assistants(w, team);
            for (c, role) in &staff {
                v.push((2, Kind::Holdover, *c as u64, format!("Meeting the {}", role.name()), "Your office".into()));
            }
            if !facts::juniors(w, team).is_empty() {
                v.push((
                    2,
                    Kind::Holdover,
                    u64::MAX,
                    "The holdover quality-control coaches".into(),
                    "Your office".into(),
                ));
            }
            v.push((
                3,
                Kind::StaffReport,
                0,
                "The roster review with the pro scouts".into(),
                "The draft room, film on".into(),
            ));
            v.push((4, Kind::Trainer, 0, "The trainer's report".into(), "The training room".into()));
            v.push((4, Kind::Academic, 0, "The conduct report".into(), "The security director's office".into()));
            for (a, title) in one_by_one(w, team, true) {
                v.push((5, Kind::Leaders, a, title, "Your office, on the phone".into()));
            }
            v.push((5, Kind::FlightRisks, 0, "Who might want out".into(), "The general manager's office".into()));
            v.push((6, Kind::Booster, 0, String::new(), String::new()));
            v.push((7, Kind::Media, 0, "The beat reporters".into(), "The communications office".into()));
            v.push((8, Kind::Tour, 0, format!("The {name} up close"), "The facility and the stadium".into()));
            v.push((
                8,
                Kind::Plan,
                0,
                "The calendar to the draft".into(),
                "The general manager and the cap manager".into(),
            ));
            // The first full team meeting waits for the offseason program.
            let days = w.today.days_to(w.dates.offseason_new_coach).max(9);
            v.push((
                days,
                Kind::TeamMeeting,
                0,
                "Your first team meeting".into(),
                "The team auditorium, the first day of the offseason program".into(),
            ));
        }
        // An other-league club: the owner, the press, the holdovers and the
        // team at camp.
        Team::Other(_) => {
            v.push((0, Kind::BossFirst, 0, "The owner's goals".into(), "The owner's office at the stadium".into()));
            v.push((
                1,
                Kind::PressIntro,
                0,
                format!("Introduced as the {name}' head coach"),
                format!("{town}, the stadium club"),
            ));
            for (c, role) in &facts::assistants(w, team) {
                v.push((2, Kind::Holdover, *c as u64, format!("Meeting the {}", role.name()), "Your office".into()));
            }
            v.push((3, Kind::Trainer, 0, "The trainer's report".into(), "The training room".into()));
            v.push((4, Kind::Media, 0, "The beat reporters".into(), "The media room".into()));
            v.push((5, Kind::TeamMeeting, 0, "Your first team meeting".into(), "The team room at camp".into()));
        }
        Team::High(h) => {
            let school = name.clone();
            v.push((
                0,
                Kind::BossFirst,
                0,
                "The principal and the athletic director".into(),
                format!("{school}, the principal's office, {}", clock(7 * 60 + 15)),
            ));
            v.push((0, Kind::HireReaction, 0, "How the town took your hire".into(), "The front office".into()));
            v.push((
                1,
                Kind::PressIntro,
                0,
                "The local paper's interview".into(),
                format!("{school}, the field house"),
            ));
            v.push((
                1,
                Kind::TeamMeeting,
                0,
                "Your first athletics period".into(),
                format!("{school}, the field house, sixth period"),
            ));
            v.push((
                2,
                Kind::Holdover,
                u64::MAX,
                "The holdover staff".into(),
                format!("{school}, the coaches' office"),
            ));
            v.push((
                2,
                Kind::OldCoach,
                0,
                "The old coach, down the hall".into(),
                format!("{school}, his classroom after school"),
            ));
            v.push((
                3,
                Kind::StaffReport,
                0,
                "The state of the team".into(),
                "The coaches' office, last fall's film on".into(),
            ));
            v.push((3, Kind::Leaders, 0, "The seniors who lead".into(), "The weight room".into()));
            v.push((4, Kind::Academic, 0, "Grades and eligibility".into(), "The counselor's office".into()));
            v.push((4, Kind::Trainer, 0, "Who's hurt".into(), "The training room".into()));
            v.push((5, Kind::FlightRisks, 0, "Who might transfer".into(), "The coaches' office".into()));
            let n = cast::slots(w, team, Role::Booster);
            v.push((6, Kind::Booster, 100, String::new(), String::new()));
            for k in 0..n.min(2) {
                v.push((6, Kind::Booster, k as u64, String::new(), String::new()));
            }
            v.push((
                7,
                Kind::Parents,
                0,
                "The parents' meeting".into(),
                format!("{school}, the cafeteria, {}", clock(19 * 60)),
            ));
            v.push((
                8,
                Kind::Feeder,
                0,
                "The feeder tour".into(),
                format!("The middle schools and the youth league around {town}"),
            ));
            v.push((9, Kind::Media, 0, "Who covers you".into(), "The front office".into()));
            v.push((9, Kind::Plan, 0, "The plan to the season".into(), "The athletic director's office".into()));
            let _ = h;
        }
    }
    v
}

/// The arrival's day offset of `d` from `d0` (`day_at` counts days that
/// aren't Sundays): the last such day on or before `d`.
fn offset_to(d0: Date, d: Date) -> i32 {
    let mut k = 0;
    let mut x = d0;
    while x < d {
        x = x.add(1);
        if x.weekday() != Weekday::Sun {
            k += 1;
        }
    }
    k
}

/// Whether your team plays on world day `d` (its game is the interim's).
fn plays_on(w: &World, team: Team, d: Date) -> bool {
    match team {
        Team::College(p) => {
            w.college_fixtures(Some(p)).into_iter().any(|f| f.date == d && f.score.is_none() && !f.cancelled)
        }
        Team::Nfl(t) => crate::world::nfl_year::seat_fixture_on(w, t, d).is_some(),
        _ => false,
    }
}

/// The college winter rush's spread (spread out, Cain 2026-12-18; each
/// proposed, not confirmed): the captains come over this many mornings from
/// the second day, the boosters one a day from this day, and the press, the
/// tour and the plan fall on these days. Day 0 stays the staff's and the
/// hiring's, the second day the roster's reports.
const CAPTAIN_DAYS: i32 = 3;
const BOOSTERS_FROM: i32 = 2;
const MEDIA_DAY: i32 = 3;
const TOUR_DAY: i32 = 4;
const PLAN_DAY: i32 = 5;

/// The winter rush's meetings (Cain 2026-11-08): (day from the first,
/// your local minute, kind, subject, title, place). Day one is your staff
/// and the room: the athletic director's goals, then each holdover
/// coordinator and the position coaches, keep or let go, before the press
/// conference, the state of the team and the first team meeting; the
/// gaps are yours for interviews. Day two is the roster before the window:
/// the trainer, who might leave, the leaders, the commits, the collective,
/// the rest of the reports and the plan. The hours are proposed, not
/// confirmed.
fn rush_schedule(w: &World, team: Team, first: Date) -> Vec<(i32, u16, Kind, u64, String, String)> {
    let mut v: Vec<(i32, u16, Kind, u64, String, String)> = Vec::new();
    let h = |hh: u16, mm: u16| hh * 60 + mm;
    let name = team.name(w);
    let town = team.town(w);
    match team {
        Team::College(p) => {
            let building = football_building(w, p);
            v.push((
                0,
                h(7, 0),
                Kind::HireReaction,
                0,
                "How the world took your hire".into(),
                "Your new office".into(),
            ));
            v.push((
                0,
                h(8, 0),
                Kind::BossFirst,
                0,
                "The athletic director's goals".into(),
                "The athletic director's office".into(),
            ));
            let mut at = h(9, 0);
            for (c, role) in facts::assistants(w, team).iter().filter(|x| {
                matches!(
                    x.1,
                    crate::world::coach::Role::OffensiveCoordinator | crate::world::coach::Role::DefensiveCoordinator
                )
            }) {
                v.push((
                    0,
                    at,
                    Kind::Holdover,
                    *c as u64,
                    format!("Meeting the {}", role.name()),
                    format!("{building}, your office"),
                ));
                at += 60;
            }
            v.push((
                0,
                at,
                Kind::Holdover,
                u64::MAX,
                "The holdover position coaches and juniors".into(),
                format!("{building}, the staff room"),
            ));
            v.push((
                0,
                h(14, 0),
                Kind::PressIntro,
                0,
                format!("Introduced as {name}'s head coach"),
                format!("{building}, the media room"),
            ));
            v.push((
                0,
                h(15, 30),
                Kind::StaffReport,
                0,
                "The state of the team".into(),
                format!("{building}, the staff room, film on"),
            ));
            // A team that plays today meets you the evening after its game.
            let (k, m) = if plays_on(w, team, first) { (1, h(18, 0)) } else { (0, h(19, 30)) };
            v.push((
                k,
                m,
                Kind::TeamMeeting,
                0,
                format!("Your first team meeting at {name}"),
                format!("{building}, the team room"),
            ));
            v.push((1, h(7, 0), Kind::Trainer, 0, "The trainer's report".into(), "The training room".into()));
            v.push((1, h(8, 0), Kind::FlightRisks, 0, "Who might leave".into(), "Your office".into()));
            // The captains come by one at a time, a few a morning over the
            // roster days (spread out, Cain 2026-12-18), 9:30 on, half an
            // hour apart.
            let caps = one_by_one(w, team, false);
            let mornings = (caps.len() as i32).min(CAPTAIN_DAYS);
            let a_day = (caps.len() as i32 + mornings - 1) / mornings.max(1);
            for (k, (a, title)) in caps.into_iter().enumerate() {
                let (day, nth) = (1 + k as i32 / a_day, k as i32 % a_day);
                v.push((day, h(9, 30) + 30 * nth as u16, Kind::Leaders, a, title, "Your office, one at a time".into()));
            }
            v.push((
                1,
                h(11, 0),
                Kind::Recruiting,
                0,
                "Commits who wobble".into(),
                "The recruiting office, phones out".into(),
            ));
            // One booster a day from the third day, the first over lunch and
            // the rest at dinner, never two in an evening (spread out, Cain
            // 2026-12-18).
            let n = cast::slots(w, team, Role::Booster).min(5);
            for k in 0..n {
                let m = if k == 0 { h(12, 30) } else { h(19, 0) };
                v.push((BOOSTERS_FROM + k as i32, m, Kind::Booster, k as u64, String::new(), String::new()));
            }
            v.push((
                1,
                h(14, 0),
                Kind::Academic,
                0,
                "The academic and conduct report".into(),
                "The academic center".into(),
            ));
            // The press, the tour and the plan come after the roster's days.
            v.push((
                MEDIA_DAY,
                h(15, 0),
                Kind::Media,
                0,
                "The beat reporters".into(),
                "The communications office".into(),
            ));
            v.push((TOUR_DAY, h(16, 0), Kind::Tour, 0, format!("The tour of {name}"), format!("Around {town}")));
            v.push((
                PLAN_DAY,
                h(17, 0),
                Kind::Plan,
                0,
                "The first weeks' plan".into(),
                "Your office, the operations director".into(),
            ));
        }
        Team::Nfl(_) => {
            v.push((
                0,
                h(7, 0),
                Kind::HireReaction,
                0,
                "How the world took your hire".into(),
                "Your new office".into(),
            ));
            v.push((
                0,
                h(8, 0),
                Kind::BossFirst,
                0,
                "The owner's goals".into(),
                "The owner's suite at the facility".into(),
            ));
            v.push((
                0,
                h(9, 0),
                Kind::Gm,
                0,
                "Sitting down with the general manager".into(),
                "The general manager's office".into(),
            ));
            let mut at = h(10, 0);
            for (c, role) in &facts::assistants(w, team) {
                v.push((
                    0,
                    at,
                    Kind::Holdover,
                    *c as u64,
                    format!("Meeting the {}", role.name()),
                    "Your office".into(),
                ));
                at += 60;
            }
            if !facts::juniors(w, team).is_empty() {
                v.push((
                    0,
                    at,
                    Kind::Holdover,
                    u64::MAX,
                    "The holdover quality-control coaches".into(),
                    "Your office".into(),
                ));
            }
            v.push((
                0,
                h(14, 0),
                Kind::PressIntro,
                0,
                format!("Introduced as the {name}' head coach"),
                "The facility's auditorium".into(),
            ));
            v.push((
                0,
                h(15, 30),
                Kind::StaffReport,
                0,
                "The roster review with the pro scouts".into(),
                "The draft room, film on".into(),
            ));
            v.push((1, h(7, 0), Kind::Trainer, 0, "The trainer's report".into(), "The training room".into()));
            v.push((
                1,
                h(8, 0),
                Kind::Academic,
                0,
                "The conduct report".into(),
                "The security director's office".into(),
            ));
            let caps = one_by_one(w, team, true);
            let step = slot(caps.len());
            for (k, (a, title)) in caps.into_iter().enumerate() {
                v.push((1, h(9, 30) + step * k as u16, Kind::Leaders, a, title, "Your office, on the phone".into()));
            }
            v.push((
                1,
                h(11, 0),
                Kind::FlightRisks,
                0,
                "Who might want out".into(),
                "The general manager's office".into(),
            ));
            v.push((1, h(12, 30), Kind::Booster, 0, String::new(), String::new()));
            v.push((1, h(15, 0), Kind::Media, 0, "The beat reporters".into(), "The communications office".into()));
            v.push((1, h(16, 0), Kind::Tour, 0, format!("The {name} up close"), "The facility and the stadium".into()));
            v.push((
                1,
                h(17, 0),
                Kind::Plan,
                0,
                "The calendar to the draft".into(),
                "The general manager and the cap manager".into(),
            ));
            // The first full team meeting waits for the offseason program
            // (the interim has the room while the season lasts).
            let next = if first > w.dates.offseason_new_coach {
                crate::calendar::anchors::YearDates::new(w.dates.season + 1).offseason_new_coach
            } else {
                w.dates.offseason_new_coach
            };
            v.push((
                first.days_to(next).max(9),
                h(9, 0),
                Kind::TeamMeeting,
                0,
                "Your first team meeting".into(),
                "The team auditorium, the first day of the offseason program".into(),
            ));
        }
        Team::High(_) => {
            let school = name.clone();
            v.push((
                0,
                h(7, 0),
                Kind::HireReaction,
                0,
                "How the town took your hire".into(),
                "The front office".into(),
            ));
            v.push((
                0,
                h(8, 0),
                Kind::BossFirst,
                0,
                "The principal and the athletic director".into(),
                format!("{school}, the principal's office"),
            ));
            v.push((
                0,
                h(9, 30),
                Kind::Holdover,
                u64::MAX,
                "The holdover staff".into(),
                format!("{school}, the coaches' office"),
            ));
            v.push((
                0,
                h(11, 0),
                Kind::OldCoach,
                0,
                "The old coach, down the hall".into(),
                format!("{school}, his classroom"),
            ));
            v.push((
                0,
                h(14, 0),
                Kind::StaffReport,
                0,
                "The state of the team".into(),
                "The coaches' office, last fall's film on".into(),
            ));
            v.push((
                0,
                h(15, 30),
                Kind::PressIntro,
                0,
                "The local paper's interview".into(),
                format!("{school}, the field house"),
            ));
            v.push((1, h(8, 0), Kind::Leaders, 0, "The seniors who lead".into(), "The weight room".into()));
            v.push((1, h(9, 30), Kind::Academic, 0, "Grades and eligibility".into(), "The counselor's office".into()));
            v.push((1, h(11, 0), Kind::Trainer, 0, "Who's hurt".into(), "The training room".into()));
            v.push((1, h(13, 0), Kind::FlightRisks, 0, "Who might transfer".into(), "The coaches' office".into()));
            v.push((1, h(15, 0), Kind::Booster, 100, String::new(), String::new()));
            let n = cast::slots(w, team, Role::Booster).min(2);
            for k in 0..n {
                v.push((1, h(16, 0) + 60 * k as u16, Kind::Booster, k as u64, String::new(), String::new()));
            }
            v.push((1, h(18, 0), Kind::Media, 0, "Who covers you".into(), "The front office".into()));
            v.push((
                1,
                h(18, 30),
                Kind::Plan,
                0,
                "The plan to the season".into(),
                "The athletic director's office".into(),
            ));
            // The players and their parents wait for the first school day.
            let mut back = first.add(2);
            while matches!(back.weekday(), Weekday::Sat | Weekday::Sun) {
                back = back.add(1);
            }
            let k = first.days_to(back);
            v.push((
                k,
                h(13, 30),
                Kind::TeamMeeting,
                0,
                "Your first athletics period".into(),
                format!("{school}, the field house, sixth period"),
            ));
            v.push((k, h(19, 0), Kind::Parents, 0, "The parents' meeting".into(), format!("{school}, the cafeteria")));
            v.push((
                k + 1,
                h(15, 30),
                Kind::Feeder,
                0,
                "The feeder tour".into(),
                format!("The middle schools and the youth league around {town}"),
            ));
        }
        Team::Other(_) => {}
    }
    v.sort_by_key(|x| (x.0, x.1));
    v
}

/// An NFL club you took with games still to play (the Jan 1 start): its
/// best-regarded coordinator coaches them as the interim, as Odell Haggins
/// and every in-season interim did; you take the rest. The man you
/// replaced keeps the games already played (credited the day he left).
/// Its record the day you took it is kept either way. Only a head coach's
/// arrival runs it (`begin`): an assistant joins under the head coach who
/// has the games.
fn nfl_interim(w: &mut World, t: usize) {
    let Some(s) = w.nfl_season.as_ref() else { return };
    let alive = s.started
        && s.champion.is_none()
        && s.active.get(t).copied().unwrap_or(false)
        && (!s.booked || s.alive.iter().any(|a| a.contains(&t)));
    if !alive {
        return;
    }
    let at = (s.wins[t], s.losses[t], s.ties[t]);
    let best = nfl_coordinator(w, t);
    // The interim has this season's games: your first season is the next
    // one (`hire` read a man who joined with games left as coaching them).
    if best.is_some()
        && let Some(you) = w.career.as_ref().map(|c| c.coach)
        && let Some(j) = w.coaches[you].job.as_mut()
        && j.employer == crate::world::coach::Employer::Nfl(t)
        && j.first == j.since
    {
        j.first = j.since + 1;
    }
    if let Some(tk) = w.folk.takeover.as_mut() {
        tk.interim = best;
        tk.nfl_at = Some(at);
    }
}

/// The club's best-regarded coordinator, the interim's job.
pub(crate) fn nfl_coordinator(w: &World, t: usize) -> Option<usize> {
    let team = &w.nfl[t];
    [team.oc, team.dc]
        .into_iter()
        .flatten()
        // Never a man out on his doctor's orders (coach life CL7).
        .filter(|&c| !super::you::away(w, c))
        .max_by(|&a, &b| w.coaches[a].reputation.same_cmp(&w.coaches[b].reputation))
}

fn football_building(w: &World, p: usize) -> String {
    let prog = &w.programs[p];
    if prog.facilities > 0.6 { "The football building".into() } else { "The football offices".into() }
}

/// The scene is opened: its first lines and picks.
pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let team = s.team.or(Team::seat(w));
    let Some(team) = team else {
        s.narrate("The meeting never happened.");
        s.end();
        return;
    };
    match s.kind {
        Kind::TeamMeeting => team_meeting_open(w, s, team),
        Kind::HireReaction => hire_reaction(w, s, team),
        Kind::Holdover => holdover_open(w, s, team),
        Kind::StaffReport if s.a & super::roster_call::ROSTER != 0 => super::roster_call::open(w, s, team),
        Kind::StaffReport => staff_report(w, s, team),
        Kind::Leaders => leaders(w, s, team),
        Kind::Trainer => trainer(w, s, team),
        Kind::Academic => academic(w, s, team),
        Kind::FlightRisks if super::calm::is_page(s) => page_open(w, s, team),
        Kind::FlightRisks => flight_risks(w, s, team),
        Kind::Recruiting => recruiting(w, s, team),
        Kind::Booster => booster_open(w, s, team),
        Kind::Media => media_open(w, s, team),
        Kind::Tour => tour(w, s, team),
        Kind::Plan => plan(w, s, team),
        Kind::Parents => parents_open(w, s, team),
        Kind::Feeder => feeder(w, s, team),
        Kind::OldCoach => old_coach_open(w, s, team),
        Kind::Gm => gm_open(w, s, team),
        Kind::SigneeRelease => signee_open(w, s, team),
        _ => {
            s.narrate("Nothing on the agenda.");
            s.end();
        }
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &Pick) {
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    match s.kind {
        Kind::TeamMeeting => team_meeting_answer(w, s, team, code, picked),
        Kind::Holdover => holdover_answer(w, s, team, code),
        Kind::Booster => booster_answer(w, s, team, code),
        Kind::Media => media_answer(w, s, team, code),
        Kind::Parents => parents_answer(w, s, team, code),
        Kind::OldCoach => old_coach_answer(w, s, team, code),
        Kind::FlightRisks => flight_answer(w, s, team, code),
        Kind::Recruiting => recruiting_answer(w, s, team, code),
        Kind::Gm => gm_answer(w, s, team, code),
        Kind::SigneeRelease => signee_answer(w, s, team, code),
        Kind::StaffReport if s.a & super::roster_call::ROSTER != 0 => super::roster_call::answer(w, s, team, code),
        Kind::Leaders | Kind::Academic | Kind::Trainer | Kind::StaffReport => report_answer(w, s, team, code),
        _ => {
            // Reports: reading them is the whole meeting.
            s.outcome.push("Read and filed in the takeover file.".into());
            s.end();
        }
    }
}

/// Your staff takes it (calendar topic 10): the plain, safe version.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else { return };
    let who = staff_hand(w, team, s.kind);
    s.handed = Some(who.clone());
    match s.kind {
        Kind::TeamMeeting => {
            // Nobody else can hold your first team meeting: it waits as a
            // short, plain word at the next practice.
            team_effect(w, team, Message::Compete, Tone::Calm, 0.5, None);
            s.outcome.push("You said a few plain words at the end of a workout instead. The room shrugged: no first impression either way.".into());
        }
        Kind::PressIntro => {}
        Kind::Booster if super::backers::is_pass_test(s) => {
            // Nobody else can pull his pass: it stands, and the room saw it.
            if let Some(c) = booster_of(w, s, team) {
                super::backers::pass_answer(w, s, team, &c, 142);
            }
        }
        Kind::Booster => {
            if let Some(c) = booster_of(w, s, team) {
                // What it does is the man's you sent (`talk_worth`).
                let x = staff_share(w, team, s.kind);
                w.folk.mine.nudge(c.key(), x * super::talk_worth::BOOSTER_TRUST);
                s.outcome.push(format!("{who} had the meeting with {}{}.", c.name, super::talk_worth::landed_words(x)));
            }
        }
        Kind::Holdover => {
            s.outcome.push("You kept the holdover staff through spring for now; you can still let anyone go from the staff screen.".into());
        }
        // The calm month's page (`calm`): the men who asked have their talk
        // with their position coach on its day.
        Kind::FlightRisks if super::calm::is_page(s) => {
            if s.c == super::calm::WELCOME {
                for m in super::calm::men(w, s).into_iter().filter(|m| m.asked.is_none()) {
                    if let Some(i) = super::person(w, m.id) {
                        position_coach_word(w, i);
                    }
                }
            }
            s.outcome.push("Their position coaches talk to them.".into());
        }
        Kind::FlightRisks => {
            let n = w.folk.takeover.as_ref().map_or(0, |t| t.risks.len());
            for id in
                w.folk.takeover.as_ref().map(|t| t.risks.iter().map(|r| r.0).collect::<Vec<_>>()).unwrap_or_default()
            {
                if let Some(i) = super::person(w, id) {
                    position_coach_word(w, i);
                }
            }
            s.outcome.push(format!("Your position coaches talked to the {n} flight risks. What it did is how good each of them is with his own man."));
        }
        Kind::Recruiting => {
            recruiting_calls(w, team, false);
            s.outcome.push(format!("{who} made the calls. The commits heard from the staff, not from you."));
        }
        Kind::Parents => {
            let x = staff_share(w, team, s.kind);
            s.outcome.push(format!("{who} ran the parents' meeting{}.", super::talk_worth::landed_words(x)));
            let d = x * super::talk_worth::WORD_TRUST;
            for &i in &team.roster(w) {
                if w.people[i].family.parent_style == crate::world::background::ParentStyle::LoudAtGames {
                    w.people[i].trust = (w.people[i].trust + d).clamp(0.0, 1.0);
                }
            }
        }
        Kind::OldCoach => {
            s.outcome.push("You never found the time to stop by his classroom. He noticed, and so did the people who still call him Coach.".into());
            if let Some(o) = w.folk.takeover.as_ref().and_then(|t| t.old_coach) {
                let cost = super::calm::waiting_cost(w, 0.1);
                w.folk.mine.nudge(super::coach_key(o), -cost);
            }
        }
        Kind::Gm => {
            s.outcome.push("The general manager ran the meeting on his own terms and left you his notes.".into());
        }
        Kind::SigneeRelease => signee_hand(w, s, team, &who),
        Kind::Trainer => {
            // The trainers run their own plan: nobody is pushed.
            rehab_holds(w, team, false);
            if s.outcome.is_empty() {
                s.outcome.push(format!("{who} took it and left you the notes."));
            }
        }
        _ => {
            if s.outcome.is_empty() {
                s.outcome.push(format!("{who} took it and left you the notes."));
            }
        }
    }
}

/// A meeting you held and wrapped up by talking, with its picks left
/// (live talks, `persona::talk::wrap`): the staff's own routine runs as it
/// would have, with no cost for leaving. The recruiting coordinator calls
/// the commits, the position coaches talk to the flight risks, the
/// trainers run their own plan.
pub(crate) fn settle(w: &mut World, s: &mut Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else { return };
    match s.kind {
        Kind::Recruiting => {
            recruiting_calls(w, team, false);
            s.outcome.push("The recruiting staff made the calls to the commits.".into());
        }
        Kind::FlightRisks => {
            let risks: Vec<u32> =
                w.folk.takeover.as_ref().map(|t| t.risks.iter().map(|r| r.0).collect()).unwrap_or_default();
            for id in risks {
                if let Some(i) = super::person(w, id) {
                    position_coach_word(w, i);
                }
            }
            s.outcome.push("Their position coaches talked to the flight risks.".into());
        }
        Kind::Trainer => {
            rehab_holds(w, team, false);
            s.outcome.push("The trainers run their own plan: nobody is pushed.".into());
        }
        _ => {}
    }
}

/// Who in the building takes a meeting you hand off.
fn staff_man(w: &World, team: Team, kind: Kind) -> Option<cast::Cast> {
    let get = |r: Role| cast::has(w, team, r).then(|| cast::get(w, CastRef::new(team, r, 0)));
    match (team, kind) {
        (Team::College(_), Kind::Booster | Kind::Media | Kind::Tour) => get(Role::ChiefOfStaff).or(get(Role::Ops)),
        (Team::College(_), Kind::Recruiting | Kind::SigneeRelease) => get(Role::Personnel).or(get(Role::Ops)),
        (Team::Nfl(_), _) => get(Role::ChiefOfStaff).or(get(Role::Gm)),
        (Team::High(_), _) => get(Role::SchoolAd),
        _ => get(Role::Ops),
    }
}

/// What his meeting is worth beside an ordinary one of yours, by how he is
/// with people (`talk_worth`); an assistant coach's by his Relationships.
/// Nobody holds your absence against you in a calm first month.
pub(crate) fn staff_share(w: &World, team: Team, kind: Kind) -> f32 {
    let x = match staff_man(w, team, kind) {
        Some(c) => super::talk_worth::by_person(&c),
        None => facts::assistants(w, team).first().map_or(0.0, |&(a, _)| {
            super::talk_worth::by_rating(w.coaches[a].measured().relationships, super::talk_worth::CLOSE_BARELY)
        }),
    };
    if super::calm::waits(w) { x.max(0.0) } else { x }
}

/// Who on your staff takes a meeting you hand off, by name and title.
pub(crate) fn staff_hand(w: &World, team: Team, kind: Kind) -> String {
    match staff_man(w, team, kind) {
        Some(c) => format!("{} ({})", c.name, crate::text::lower(&c.title)),
        None => match facts::assistants(w, team).first() {
            Some(&(a, r)) => format!("{} ({})", w.coaches[a].name, r.name()),
            None => "your staff".into(),
        },
    }
}

// ---------------------------------------------------------------------------
// Item 16: the first team meeting.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    /// Every job is open: the depth chart starts over.
    Compete,
    /// Honour the past and the men who built it.
    Honour,
    /// We win now; the standard is a title.
    WinNow,
    /// Deion's: some of you won't be here. Find out if you want this.
    Purge,
    /// Short: who you are, how you work, then practice.
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Calm,
    Warm,
    Firm,
    Fiery,
}

impl Tone {
    pub fn from(code: u32) -> Tone {
        match code % 4 {
            0 => Tone::Calm,
            1 => Tone::Warm,
            2 => Tone::Firm,
            _ => Tone::Fiery,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Tone::Calm => "calm",
            Tone::Warm => "warm",
            Tone::Firm => "firm",
            Tone::Fiery => "fiery",
        }
    }
}

fn team_meeting_open(w: &mut World, s: &mut Scene, team: Team) {
    let roster = team.roster(w);
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    // The men in the room, as the talk's room counts them (not the ones
    // gone for the draft), and the men on the roster whose college football
    // is over, so the room's number and the Squad's say why they differ
    // (`counts::roster_count`).
    let n = super::persona::gameday::group::in_room(w, team).len();
    let done = crate::world::counts::roster_count(w, team).done;
    let close: Vec<usize> = roster.iter().copied().filter(|&i| tie_to_old(w, i, old) > CLOSE_TO_OLD).collect();
    let captains = captains_of(w, team);
    // What the room knows on your first day (talk facts lane L9): the
    // season before you, the man you replaced and why he left, what's next.
    let arr = super::claims::team_rooms::arrival(w, team);
    s.who.push(Who::Group(format!("The team ({n} players)")));
    let mut pen = scene::pen(w, s, 1);
    let you = Speaker::you(w);
    let mut f = base_facts(w, team);
    f.set("count", n.to_string());
    arr.fill(&mut f);
    let room = match team {
        Team::High(_) => "the field house bleachers",
        Team::Nfl(_) => "the auditorium",
        _ => "the team room",
    };
    let gone = match done {
        0 => String::new(),
        1 => " The one man whose college football is over isn't among them.".to_string(),
        k => format!(" The {k} whose college football is over aren't among them."),
    };
    s.narrate(format!(
        "{n} players in {room}.{gone} {} The room is quiet in the way rooms are when nobody knows yet what you are.",
        match (old, close.len()) {
            (Some(o), k) if k >= 6 => format!(
                "A lot of them came here for {}: you can pick out the ones who are still wearing his last bowl gear.",
                coach_link(w, o)
            ),
            (Some(o), k) if k > 0 =>
                format!("Some of them were close to {}, and they sit together near the back.", coach_link(w, o)),
            _ => "Nobody here owes the last staff much.".to_string(),
        }
    ));
    let mut known: Vec<String> = Vec::new();
    if let (Some(y), Some(r)) = (arr.year, &arr.record) {
        known.push(format!(
            "The {y} team went {r}{}.",
            arr.finish.as_ref().map(|x| format!(", {x}")).unwrap_or_default()
        ));
    }
    if let Some((o, why)) = arr.old {
        known.push(format!("As for {}, {why}.", coach_link(w, o)));
    }
    if !known.is_empty() {
        s.narrate(format!("They all know the story. {}", known.join(" ")));
    }
    // The captain as the room sees him before you say a word (group
    // meetings GM3): his own body language, the same the room list shows.
    // Before it every first meeting's captain sat "arms folded", whatever
    // he thought of you.
    let room =
        super::persona::gameday::group::room(w, s).unwrap_or_else(|| super::persona::talk::channels::room_for(w, s));
    let leads = super::persona::crowd::leaders(w, Some(s), &room);
    let signs = super::persona::crowd::signs(w, &room, s.id, 0, &[], &[], &[], &leads);
    let first = captains.iter().find_map(|&c| {
        let x = super::persona::Them::Player(w.people[c].player.id);
        signs.iter().find(|y| y.who == x).map(|y| (c, y.sign))
    });
    if let Some((c, sign)) = first {
        use super::persona::crowd::Sign;
        let sits = match sign {
            Sign::ArmsFolded => "sits in the front row, arms folded",
            Sign::EyesDown => "sits in the front row, eyes on the floor",
            Sign::HoodUp => "sits in the front row with his hood up",
            Sign::PhoneOut => "sits in the front row, thumbing through his phone",
            Sign::LeaningIn => "sits in the front row, leaning forward",
            Sign::Nodding => "sits in the front row and gives you a nod as you come in",
            Sign::Nothing => "sits in the front row. You can't read him",
            Sign::Amped => "sits in the front row, on the edge of his seat",
            Sign::JawSet => "sits in the front row, jaw set",
            Sign::Grinning => "sits in the front row, grinning",
            Sign::Still | Sign::Captain => "sits in the front row, still, waiting on you",
        };
        s.narrate(format!("{} {sits}. Everyone else watches him as much as you.", player_link(w, c)));
    }
    let open = pen.line(&["takeover.meeting.you_open"], &you, &f);
    if !open.is_empty() {
        s.you(&scene::your_name(w), open);
    }
    pen.put(w);
    s.narrate("What do you tell them?");
    add_message_picks(w, s, &arr);
}

/// The five messages, worded for what the room knows (lane L9): the
/// codes and what each does are the same as they always were.
fn add_message_picks(w: &World, s: &mut Scene, arr: &super::claims::team_rooms::Arrival) {
    let what = arr.ahead.as_ref().and_then(|p| Some((p.get("what")?.to_string(), p.get("when")?.to_string())));
    s.pick(
        10,
        match &what {
            Some((x, _)) => format!("Every job is open. The depth chart starts over at {x}."),
            None => "Every job is open. The depth chart starts over today.".into(),
        },
        "Challenge",
        "firm",
        "Competitors and backups lift; entrenched starters bristle.",
    );
    let old_last = arr.old.map(|(o, _)| {
        let n = &w.coaches[o].name;
        format!("Coach {}", crate::world::names::surname_of(n))
    });
    s.pick(
        11,
        match (&old_last, &arr.record, arr.season_was) {
            (Some(o), Some(r), Some("good")) => {
                format!("{o} built something here: {r}. I'm not here to erase it. I'm here to finish it.")
            }
            (Some(o), Some(_), Some("bad")) => {
                format!("I'm not here to erase what {o} built. I'm building on the men who stuck it out.")
            }
            _ => "I'm not here to erase what was built. I'm here to finish it.".into(),
        },
        "Praise",
        "warm",
        "Loyal players and the old coach's people warm to you; ambitious ones hear nothing new.",
    );
    s.pick(
        12,
        match (&arr.record, arr.season_was) {
            (Some(r), Some("good")) => {
                format!("{r} was a start. The standard here is a championship, starting this year.")
            }
            (Some(r), Some(_)) => format!("{r} is behind us. The standard here is a championship, starting this year."),
            _ => "We win now. The standard here is a championship, starting this year.".into(),
        },
        "Promise",
        "fiery",
        "Lifts the room for now and raises the bar you'll be judged by.",
    );
    s.pick(
        13,
        "Some of you won't be here when we play. Find out tonight if you want this.",
        "Warn",
        "fiery",
        "Clears out players who won't buy in. Some leave; the rest know where they stand.",
    );
    s.pick(
        14,
        match &what {
            Some((x, when)) => format!("Who I am, how we'll work, and {x} {when}. That's it."),
            None => "Who I am, how we'll work, and when practice starts. That's it.".into(),
        },
        "Tell it straight",
        "calm",
        "Little lift and little risk: they judge you by the first workout.",
    );
}

fn team_meeting_answer(w: &mut World, s: &mut Scene, team: Team, code: u32, picked: &Pick) {
    let (msg, tone) = match code {
        10 => (Message::Compete, Tone::Firm),
        11 => (Message::Honour, Tone::Warm),
        12 => (Message::WinNow, Tone::Fiery),
        13 => (Message::Purge, Tone::Fiery),
        _ => (Message::Plain, Tone::Calm),
    };
    s.you(&scene::your_name(w), picked.label.clone());
    let before: Vec<(usize, f32)> =
        super::persona::gameday::group::in_room(w, team).into_iter().map(|i| (i, w.people[i].trust)).collect();
    let (up, down, gone) = team_effect(w, team, msg, tone, 1.0, Some(super::talks::Reason::FirstMeeting));
    let mut pen = scene::pen(w, s, 2);
    let mut f = base_facts(w, team);
    super::claims::team_rooms::arrival(w, team).fill(&mut f);
    // A voice from the room: a leader's reaction.
    if let Some(&c) = captains_of(w, team).first() {
        let spk = Speaker::player(w, c);
        let key = match msg {
            Message::Compete => "takeover.meeting.react_compete",
            Message::Honour => "takeover.meeting.react_honour",
            Message::WinNow => "takeover.meeting.react_winnow",
            Message::Purge => "takeover.meeting.react_purge",
            Message::Plain => "takeover.meeting.react_plain",
        };
        let line = pen.line(&[key], &spk, &f);
        if !line.is_empty() {
            let name = w.people[c].name.clone();
            s.them(&name, line, Some(tell_for_leader(w, c, msg)));
        }
    }
    pen.put(w);
    s.narrate(match msg {
        Message::Purge => "The meeting ends with nobody talking. By the time you reach the parking lot, the first player has asked the compliance office about the portal.".to_string(),
        Message::WinNow => "The room gets loud for the first time. The seniors like it. You can tell the writers will like it more.".to_string(),
        Message::Honour => "Some of the older players nod along. One or two look at each other like they've heard this before.".to_string(),
        Message::Compete => "The backups sit up. A couple of starters don't.".to_string(),
        Message::Plain => "Nobody cheers and nobody walks out. They'll decide about you in the weight room.".to_string(),
    });
    // Who it really moved (lane L9): the biggest rise and fall in trust.
    let (best, worst) = super::talks::movers(w, &before);
    match (best, worst) {
        (Some(a), Some(b)) => {
            s.narrate(format!("{} is with you already. {} isn't.", player_link(w, a), player_link(w, b)))
        }
        (Some(a), None) => s.narrate(format!("{} is with you already.", player_link(w, a))),
        (None, Some(b)) => s.narrate(format!("{} has heard enough.", player_link(w, b))),
        (None, None) => {}
    }
    s.outcome.push(format!(
        "Your first team meeting: {} player{} warmed to you, {} cooled{}.",
        up,
        if up == 1 { "" } else { "s" },
        down,
        if gone > 0 { format!(", and {gone} started looking at the portal") } else { String::new() }
    ));
    // What the room carries out of it (group meetings GM4): the men who
    // weren't there hear it, the word gets out, and "we win now" raises
    // your boss's bar once it's public.
    let takes = super::persona::after_meeting::takes(w, &before);
    let after = super::persona::after_meeting::picked(w, s, team, takes, msg == Message::Purge, msg == Message::WinNow);
    s.outcome.extend(after);
    if msg == Message::Purge {
        w.folk.mine.hard = (w.folk.mine.hard + 0.3).min(1.0);
    }
    s.end();
}

/// How a message lands on each player (item 16): by his personality and his
/// ties to the old coach. Returns (warmed, cooled, leaning to leave). The
/// mood it moves is one dated reason a man, `why` (your first team meeting,
/// your team talk; `talks::room_mood`, as the typed meeting's lines land);
/// none for the staff's stand-in, which leaves no first impression.
pub(crate) fn team_effect(
    w: &mut World,
    team: Team,
    msg: Message,
    tone: Tone,
    weight: f32,
    why: Option<super::talks::Reason>,
) -> (u32, u32, u32) {
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    // The men in the room: a man who isn't there hears it secondhand
    // (group meetings GM4, item 9; `after_meeting`).
    let roster = super::persona::gameday::group::in_room(w, team);
    let (mut up, mut down, mut gone) = (0, 0, 0);
    let today = w.today;
    for i in roster {
        let tie = tie_to_old(w, i, old) as f64;
        let p = &w.people[i];
        let t = &p.player.personality.traits;
        let z = |tr: Trait| (t.get(tr) - 10.0) / 10.0;
        let comp = (p.player.personality.competitiveness - 10.0) / 10.0;
        let starter = p.last_role == Some(PlayingTime::Starter);
        let mut d = match msg {
            Message::Compete => {
                0.05 * comp + if starter { -0.04 - 0.04 * z(Trait::Ego) } else { 0.06 + 0.03 * z(Trait::Ambition) }
            }
            Message::Honour => 0.05 * tie + 0.03 * z(Trait::Loyalty) - 0.02 * z(Trait::Ambition),
            Message::WinNow => 0.05 + 0.03 * comp + 0.02 * z(Trait::Ego),
            Message::Purge => {
                0.03 * comp - 0.06 * tie - 0.04 * z(Trait::Ego) - 0.03 * (1.0 - z(Trait::Professionalism))
            }
            Message::Plain => 0.01 + 0.02 * z(Trait::Professionalism),
        };
        d += match tone {
            Tone::Fiery => 0.02 * comp - 0.02 * z(Trait::Temper).max(0.0),
            Tone::Warm => 0.015 * (1.0 - z(Trait::Ego)),
            Tone::Firm => 0.015 * z(Trait::Professionalism),
            Tone::Calm => 0.0,
        };
        // A player who wants a reason to stay hears one; the room's mood leans.
        let noise = (super::roll(w, 0x7E4E, p.player.id as u64 ^ today.0 as u64) as f32 - 0.5) * 0.04;
        let dt = (d as f32 + noise) * weight;
        let lean_f = if msg == Message::Purge && (tie > 0.35 || z(Trait::Professionalism) < -0.2) {
            1.25 + 0.4 * tie
        } else if dt > 0.03 {
            0.95
        } else if dt < -0.03 {
            1.08
        } else {
            1.0
        };
        let id = p.player.id;
        let won = crate::world::ten::trust_won(w, dt);
        let p = &mut w.people[i];
        p.trust = (p.trust + won).clamp(0.0, 1.0);
        match why {
            Some(why) if (0.6 * dt).abs() >= 0.005 => super::talks::room_mood(w, id, why, 0.6 * dt),
            _ => {
                let p = &mut w.people[i];
                p.mood = (p.mood + 0.6 * dt).clamp(-1.0, 1.0);
            }
        }
        let p = &mut w.people[i];
        if dt > 0.02 {
            up += 1;
        } else if dt < -0.02 {
            down += 1;
        }
        if p.stage == Stage::College && p.cal.lean > 0.0 && lean_f != 1.0 {
            let why: &'static str = match msg {
                Message::Purge => "the new coach told him to find out if he wants this",
                _ if lean_f < 1.0 => "liked what the new coach told the team",
                _ => "didn't like what the new coach told the team",
            };
            p.cal.lean *= lean_f;
            p.cal.lean_events.push((today, why, lean_f));
            if lean_f > 1.2 {
                gone += 1;
            }
        }
    }
    (up, down, gone)
}

fn tell_for_leader(w: &World, i: usize, msg: Message) -> String {
    let t = &w.people[i].player.personality.traits;
    let ego = t.get(Trait::Ego);
    match msg {
        Message::Compete if ego >= 13.0 => "He looks at the backup at his position, then back at you.".into(),
        Message::Purge => "His jaw sets. He doesn't look at anyone.".into(),
        Message::WinNow => "He nods, slowly, then once more.".into(),
        Message::Honour => "He glances toward the back row, where the old coach's guys sit.".into(),
        _ => "He gives you nothing either way.".into(),
    }
}

/// A leaders' meeting with one man (talk direction TD15, item 28): the
/// captains come by your office, or take your call, one at a time, so each
/// has his own talk and hears only what you say to him. The scene's `a`
/// carries this flag and his player id. A meeting without it (the high
/// school seniors in the weight room) is the room together.
pub const ONE_LEADER: u64 = 1 << 40;

/// The player a one-at-a-time leaders' meeting is with.
pub fn one_leader(s: &Scene) -> Option<u32> {
    (s.kind == Kind::Leaders && s.a & ONE_LEADER != 0).then_some((s.a & 0xFFFF_FFFF) as u32)
}

/// The leaders' meetings one at a time: each captain's subject and title,
/// in the order they come by (or you call them).
fn one_by_one(w: &World, team: Team, phone: bool) -> Vec<(u64, String)> {
    let voted: Vec<usize> = match team {
        Team::College(p) => w.programs[p].captains.clone(),
        Team::Nfl(t) => w.clubs.get(t).map(|c| c.captains.clone()).unwrap_or_default(),
        Team::High(_) | Team::Other(_) => Vec::new(),
    };
    captains_of(w, team)
        .into_iter()
        .map(|i| {
            let p = &w.people[i];
            let what = match (voted.contains(&i), super::captain::named_this_year(w, team)) {
                (true, true) => "a captain",
                (true, false) => "a captain last season",
                _ => "a leader in the room",
            };
            let title = if phone { format!("Calling {}, {what}", p.name) } else { format!("{}, {what}", p.name) };
            (ONE_LEADER | p.player.id as u64, title)
        })
        .collect()
}

/// Minutes between one captain and the next in the winter rush: the hour
/// and a half before the commits' meeting shared out, 15 to 30 each.
/// Proposed, not confirmed.
fn slot(n: usize) -> u16 {
    (90 / n.max(1) as u16).clamp(15, 30)
}

/// The captains (or, before any vote, the room's leaders by standing).
pub fn captains_of(w: &World, team: Team) -> Vec<usize> {
    let ids: Vec<usize> = match team {
        Team::College(p) => w.programs[p].captains.clone(),
        Team::Nfl(t) => w.clubs.get(t).map(|c| c.captains.clone()).unwrap_or_default(),
        Team::High(_) | Team::Other(_) => Vec::new(),
    };
    let roster = team.roster(w);
    let mut out: Vec<usize> = ids.into_iter().filter(|i| roster.contains(i)).collect();
    if out.len() < 3 {
        let mut by: Vec<(usize, f64)> = roster
            .iter()
            .copied()
            .filter(|i| !out.contains(i) && !facts::leaving_now(w, *i))
            .map(|i| {
                let p = &w.people[i];
                let lead = p.player.personality.traits.get(Trait::Leadership);
                let st = if p.last_role == Some(PlayingTime::Starter) { 4.0 } else { 0.0 };
                let age = p.player.age as f64 * 0.3;
                (i, lead + st + age)
            })
            .collect();
        by.sort_by(|a, b| b.1.same_cmp(&a.1));
        out.extend(by.into_iter().take(3 - out.len()).map(|x| x.0));
    }
    out
}

/// The facts every takeover line can use.
pub fn base_facts(w: &World, team: Team) -> Facts {
    let mut f = Facts::new();
    f.set("team", team.name(w));
    f.set("town", team.town(w));
    f.set("you", scene::your_last(w));
    f.set("coach", format!("Coach {}", scene::your_last(w)));
    f.set("year", w.year.to_string());
    if let Some(o) = w.folk.takeover.as_ref().and_then(|t| t.old_coach) {
        let n = &w.coaches[o].name;
        f.set("old", n.clone());
        f.set("old_last", crate::world::names::surname_of(n).to_string());
    }
    if let Some((r, game, a, b)) = facts::rival(w, team) {
        f.set("rival", r.name(w));
        f.set("rivalry", game);
        if a + b > 0 {
            f.set("series", format!("{a}-{b}"));
        }
    }
    if let Some(last) = facts::seasons(w, team, 1).last() {
        f.set("last_record", format!("{}-{}", last.wins, last.losses));
    }
    f
}

// ---------------------------------------------------------------------------
// Item 18: how the world took your hire.

fn hire_reaction(w: &mut World, s: &mut Scene, team: Team) {
    let fit = facts::fit(w, team);
    let grade = facts::hire_grade(fit);
    let rep = facts::your_rep(w);
    let name = team.name(w);
    let road = w.career.as_ref().map_or(String::new(), |c| c.you.road.clone());
    let you = scene::your_name(w);
    let fans = match team {
        Team::College(p) => w.programs[p].fans,
        Team::Nfl(t) => w.clubs.get(t).map_or(0.5, |c| (c.office.fans + 1.0) / 2.0),
        Team::Other(f) => crate::world::pro::other::prestige(f),
        Team::High(h) => w.high_schools[h].prestige,
    };
    s.who.push(Who::Group("The press and the fans".into()));
    let national = match team {
        Team::High(_) => format!("The {} ran your hire on page one of the sports section", local_paper(w, team)),
        _ => "The national writers handed out their grades by noon".to_string(),
    };
    s.narrate(format!("{national}. Yours: {grade}."));
    let why = match fit {
        f if f > 0.4 => format!("\"{name} landed a coach above its weight. The question is how long it keeps him.\""),
        f if f > 0.1 => format!("\"A strong hire. {you} fits what {name} needs.\""),
        f if f > -0.2 => format!("\"Solid if unspectacular. {name} went with a known quantity.\""),
        f if f > -0.5 => format!("\"A reach. {name} wanted a bigger name and couldn't get one.\""),
        _ => format!("\"A head-scratcher. Nobody on the shortlists had {you} on theirs.\""),
    };
    s.other("A national writer", why);
    let road_line = if road.is_empty() {
        String::new()
    } else {
        format!(" They wrote about your road: {}.", crate::text::lower_first(&road))
    };
    let fan_words = match (fit, fans) {
        (f, x) if f > 0.2 && x > 0.6 => "The message boards are giddy: season ticket renewals jumped by lunchtime.",
        (f, _) if f > 0.2 => "Fans are pleased, if a little surprised.",
        (f, x) if f < -0.3 && x > 0.6 => {
            "The fan base is split, and the loudest voices are angry: \"We're supposed to be a destination job.\""
        }
        (f, _) if f < -0.3 => "Fans don't know much about you. They'll wait and see.",
        _ => "Fans are cautiously in: most want to see the first season.",
    };
    s.narrate(format!("{fan_words}{road_line}"));
    let recruits = match team {
        Team::Nfl(_) => match fit {
            f if f > 0.2 => {
                "Agents called the general manager to ask what you run. Free agents talk to each other about new coaches."
            }
            _ => "Agents are waiting to see your coordinators before they tell clients anything.",
        },
        Team::High(_) => {
            "Parents of next year's freshmen are asking the middle school coaches what kind of coach you are."
        }
        _ => match fit {
            f if f > 0.2 => "Recruits posted about you within hours. Two uncommitted ones followed your new account.",
            f if f > -0.2 => "Recruits are waiting for your first calls before they say anything public.",
            _ => "A few recruits stopped answering their texts from the last staff. Your staff will have work to do.",
        },
    };
    s.narrate(recruits.to_string());
    super::note(w, "media", "The press".into(), format!("Hire grade: {grade}. {fan_words}"), None);
    if let Team::College(p) = team {
        // Fans' first read of you moves the money a little (people topic 15).
        let c = &mut w.programs[p].collective;
        c.base *= 1.0 + 0.02 * fit;
    }
    let _ = rep;
    s.pick(1, "Read it and close the laptop.", "Listen", "calm", "Nothing changes; it's filed.");
    s.stops = true;
}

fn local_paper(w: &World, team: Team) -> String {
    cast::all(w, team, Role::Reporter)
        .first()
        .and_then(|c| c.reporter.as_ref().map(|r| r.outlet.clone()))
        .unwrap_or_else(|| "local paper".into())
}

// ---------------------------------------------------------------------------
// Items 3 and 15: the holdover staff.

fn holdover_open(w: &mut World, s: &mut Scene, team: Team) {
    if s.a == u64::MAX {
        return holdover_room(w, s, team);
    }
    let c = s.a as usize;
    let Some(coach) = w.coaches.get(c) else {
        s.narrate("He'd already cleaned out his office.");
        s.end();
        return;
    };
    if facts::team_of_coach(w, c) != Some(team) {
        s.narrate(format!("{} took another job before you could meet him.", coach.name));
        s.end();
        return;
    }
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    let role = facts::coach_role(w, c);
    // The seasons he has coached here, from the games (`rooms::unit`): a
    // man hired after the last season has none, whatever the calendar says.
    let years = super::claims::rooms::unit(w, c).map_or(0, |u| u.years);
    let mentor_old = old.is_some_and(|o| coach.mentor == Some(o));
    let name = coach.name.clone();
    s.who.push(Who::Coach(c));
    let spk = Speaker::coach(w, c);
    let mut f = base_facts(w, team);
    f.set("name", name.split_whitespace().next().unwrap_or("").to_string());
    f.set("role", role.clone());
    f.set("years", years.to_string());
    s.narrate(format!(
        "{} has been the {role} here {}. {}",
        coach_link(w, c),
        match years {
            0 => "less than a year, hired after the last season, and he hasn't coached a game here yet".to_string(),
            1 => "one season".to_string(),
            n => format!("{n} seasons"),
        },
        if mentor_old {
            "He came up under the man you replaced, and everyone knows it."
        } else {
            "He wasn't the old coach's hire from his own tree, which may help him."
        }
    ));
    // His real record with the program and his unit's year (talk facts item
    // 23): in the narration, and for the pitch to name.
    if let Some(u) = super::claims::rooms::unit(w, c) {
        let mut about = String::new();
        if let Some(r) = u.record_words() {
            about += &format!(" The team is {r} since he took the job.");
        }
        if let Some(y) = u.year_words() {
            about += &format!(" {y}");
        }
        if !about.is_empty() {
            s.narrate(about.trim_start().to_string());
        }
        u.fill(&mut f);
    }
    // Whether other jobs are calling him (leverage lane LV1): "I've had a
    // couple of calls" only when they are.
    if let Some(m) = super::persona::talk::leverage::market(w, c) {
        f.set("market", m);
    }
    holdover_facts(w, team, c, years, &mut f);
    let mut pen = scene::pen(w, s, 1);
    let pitch =
        pen.line(&["takeover.holdover.pitch", "?takeover.holdover.detail", "takeover.holdover.record"], &spk, &f);
    pen.put(w);
    let from = s.lines.len();
    s.them(
        &name,
        if pitch.is_empty() {
            "I know these kids, Coach. I'd like the chance to keep coaching them.".to_string()
        } else {
            pitch
        },
        Some(holdover_tell(w, c)),
    );
    // His angle on his own players (item 3): he oversells them.
    let claim = oversell(w, team, c);
    if let Some((i, text)) = claim {
        let name = w.coaches[c].name.clone();
        s.them(&name, text, None);
        let id = w.people[i].player.id;
        if let Some(t) = w.folk.takeover.as_mut() {
            t.claims.push((name.clone(), id, 1));
        }
        super::note(
            w,
            "staff",
            format!("{}, {role}", coach_link(w, c)),
            format!("Says {} is ready to be a big part of it.", player_link(w, i)),
            Some("He wants to keep his job: he sells his own players.".into()),
        );
    }
    // You called him in, so you speak first (talk direction lane TD1): in
    // a talk you can type in, his case and his sell wait for his first
    // answer.
    scene::hold_first(w, s, from);
    s.pick(
        20,
        "Keep him. Tell him he's coaching for his job this spring.",
        "Tell it straight",
        "firm",
        "He stays, knows where he stands, and works.",
    );
    s.pick(
        21,
        "Keep him, and say you want his read on the roster every week.",
        "Give something",
        "warm",
        "He stays and starts to trust you; his players notice.",
    );
    s.pick(
        22,
        "Thank him and let him go. You're bringing your own man.",
        "Tell it straight",
        "calm",
        "He's gone; you owe his contract, and his players feel it.",
    );
}

fn holdover_tell(w: &World, c: usize) -> String {
    let co = &w.coaches[c];
    // Calls about other jobs only when the market truly wants him
    // (leverage lane LV1); an ambitious man nobody calls talks about his
    // career instead.
    let wanted = super::persona::talk::leverage::market(w, c) == Some("wanted");
    if co.personality.ambition >= 14.0 && wanted {
        "He mentions twice that he's had calls about other jobs.".into()
    } else if co.personality.ambition >= 14.0 {
        "He talks about where his career is going more than about his players.".into()
    } else if co.personality.loyalty >= 14.0 {
        "He talks about the players by their first names, and about the town like it's home.".into()
    } else if co.personality.temper >= 14.0 {
        "There's an edge in his voice when the old staff comes up.".into()
    } else {
        "He keeps it professional and doesn't oversell himself.".into()
    }
}

/// What a holdover can point to in his detail, only when the world backs
/// it (Cain 2026-11-17: "I've been recruiting the best kid in the state"
/// had nobody behind it, and he couldn't name him): the best recruit he's
/// working, a two-star he signed who starts now, this class's signings
/// through him, the best young player on the roster when he's in his
/// room, the states he recruits, his network when it is strong, and two
/// drafts in the building. Sizes are Claude's (proposed, not confirmed):
/// a four-star or better on his board, three signings or more, network 14
/// and up.
fn holdover_facts(w: &World, team: Team, c: usize, years: i32, f: &mut Facts) {
    use crate::world::folk::persona::coaching;
    let co = &w.coaches[c];
    if let Some(&i) = coaching::board(w, c).first() {
        let x = &w.people[i];
        let elsewhere = x.cal.commit.is_some_and(|k| Team::College(k.0) != team);
        if x.stars >= 4 && !elsewhere {
            f.set(
                "hold_recruit",
                format!(
                    "{}, the {}-star {} at {}",
                    x.name,
                    x.stars,
                    super::claims::words::spot(x.player.position),
                    w.school_name(x.hs)
                ),
            );
        }
    }
    if co.contacts >= 14.0 {
        f.set("hold_network", "yes");
    }
    if years >= 2 {
        f.set("hold_draft", "yes");
    }
    let signed = coaching::signed_through(w, c);
    if let Some(&i) = signed.iter().find(|&&i| {
        let x = &w.people[i];
        x.stars <= 2 && x.last_role == Some(PlayingTime::Starter) && team.roster(w).contains(&i)
    }) {
        f.set("hold_two_star", w.people[i].name.clone());
    }
    let class = crate::world::front_office::college::next_class(w);
    let now = signed.iter().filter(|&&i| w.people[i].class_of == class).count();
    if now >= 3 {
        f.set("hold_class", ["Three", "Four", "Five", "Six"].get(now - 3).copied().unwrap_or("Half a dozen"));
    }
    // The best young player: the best man on the roster with a season or
    // less of college, when he plays in this coach's room.
    let groups: Vec<crate::world::coach::Group> = match co.job.map(|j| j.role) {
        Some(crate::world::coach::Role::PositionCoach(g)) => vec![g],
        Some(crate::world::coach::Role::OffensiveCoordinator) => {
            crate::world::coach::Group::ALL.iter().copied().filter(|g| g.offense()).collect()
        }
        Some(crate::world::coach::Role::DefensiveCoordinator) => crate::world::coach::Group::ALL
            .iter()
            .copied()
            .filter(|g| !g.offense() && *g != crate::world::coach::Group::Specialists)
            .collect(),
        _ => Vec::new(),
    };
    let young = team
        .roster(w)
        .into_iter()
        .filter(|&i| w.people[i].college_seasons <= 1)
        .max_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()));
    if let Some(i) = young
        && groups.contains(&crate::world::coach::Group::of(w.people[i].player.position))
    {
        f.set("hold_young", w.people[i].name.clone());
    }
    let states: Vec<&str> =
        coaching::area(w, c).into_iter().filter_map(|s| w.states.get(s).map(|x| facts::state_name(&x.code))).collect();
    if years >= 3 && !states.is_empty() {
        let words = match states.len() {
            1 => states[0].to_string(),
            2 => format!("{} and {}", states[0], states[1]),
            _ => format!("{}, {} and the rest of my area", states[0], states[1]),
        };
        f.set("hold_area", words);
    }
}

/// A holdover coach's pitch for one of his players: the backup he says is
/// ready, an angle the takeover file keeps for later.
fn oversell(w: &World, team: Team, c: usize) -> Option<(usize, String)> {
    let co = &w.coaches[c];
    let job = co.job?;
    let groups: Vec<crate::world::coach::Group> = match job.role {
        crate::world::coach::Role::OffensiveCoordinator => {
            crate::world::coach::Group::ALL.iter().copied().filter(|g| g.offense()).collect()
        }
        crate::world::coach::Role::DefensiveCoordinator => crate::world::coach::Group::ALL
            .iter()
            .copied()
            .filter(|g| !g.offense() && *g != crate::world::coach::Group::Specialists)
            .collect(),
        crate::world::coach::Role::PositionCoach(g) => vec![g],
        _ => return None,
    };
    let roster = team.roster(w);
    let best = roster
        .iter()
        .copied()
        .filter(|&i| groups.contains(&crate::world::coach::Group::of(w.people[i].player.position)))
        .filter(|&i| {
            matches!(w.people[i].last_role, Some(PlayingTime::Backup | PlayingTime::Redshirt | PlayingTime::Rotation))
        })
        .max_by(|&a, &b| {
            let fa = w.people[a].stars as f64 + super::roll(w, c as u64, w.people[a].player.id as u64);
            let fb = w.people[b].stars as f64 + super::roll(w, c as u64, w.people[b].player.id as u64);
            fa.same_cmp(&fb)
        })?;
    let p = &w.people[best];
    // The real player: his class and last year's role, and no bowl practice
    // he may not have had (talk facts item 23).
    // A redshirt's class already says he sat last year: "a redshirt
    // freshman and was a redshirt last year" said it twice (Cain
    // 2026-11-17).
    let last = if crate::world::eligibility::label_role(w, p) == Some(PlayingTime::Redshirt) {
        String::new()
    } else {
        format!(" and was {} last year", facts::role_words(crate::world::eligibility::label_role(w, p)))
    };
    let text = format!(
        "And {} is ready. {} is {}{last}, but you watch him in practice and he's a starter. He's going to surprise people.",
        player_link(w, best),
        p.name.split_whitespace().next().unwrap_or(""),
        super::claims::rooms::class_phrase(w, best),
    );
    Some((best, text))
}

fn holdover_room(w: &mut World, s: &mut Scene, team: Team) {
    let staff = facts::assistants(w, team);
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    let mut doc = Doc {
        title: "The holdover staff".into(),
        note: "Who's still here from the last staff, and what the building says about each.".into(),
        cols: vec![
            "Coach".into(),
            "Job".into(),
            "Here since".into(),
            "Reputation".into(),
            "His tree".into(),
            "The word".into(),
        ],
        rows: Vec::new(),
    };
    if let Team::High(_) = team {
        // The men who came with the job, the same ones the talk seats
        // (`coaching::holdover_room`).
        let mut staff = w.career.as_ref().map(|c| c.hs_staff.clone()).unwrap_or_default();
        staff.retain(|a| !a.hired);
        s.who.push(Who::Group("The holdover staff".into()));
        s.narrate(format!(
            "{} assistants from the last staff, most of them teachers here. They coach for a stipend on top of their teaching contracts; letting one go takes his stipend, not his classroom.",
            staff.len()
        ));
        for a in &staff {
            doc.rows.push(DocRow {
                pid: None,
                cells: vec![
                    a.name.clone(),
                    match a.coordinator {
                        Some(true) => "offensive coordinator".into(),
                        Some(false) => "defensive coordinator".into(),
                        None => crate::world::coach::Group::ALL[a.group as usize].coach_title().into(),
                    },
                    a.since.to_string(),
                    a.subject.clone().map_or("walk-on coach".into(), |x| format!("teaches {x}")),
                    String::new(),
                    format!("{} stipend", crate::numbers::money(a.stipend as f64)),
                ],
            });
        }
        s.docs.push(doc);
        s.pick(
            30,
            "Keep them all through spring ball and see who works.",
            "Listen",
            "calm",
            "Nobody's stipend changes; you learn who's good by doing.",
        );
        s.pick(
            31,
            "Tell them every stipend is open again in May.",
            "Warn",
            "firm",
            "They work harder this spring, and two of them stop smiling at you in the hallway.",
        );
        return;
    }
    let nfl = matches!(team, Team::Nfl(_));
    let juniors = facts::juniors(w, team);
    let position: Vec<(usize, crate::world::coach::Role)> =
        staff.iter().copied().filter(|x| matches!(x.1, crate::world::coach::Role::PositionCoach(_))).collect();
    s.who.push(Who::Group(
        if nfl { "The holdover quality-control coaches" } else { "The holdover position coaches and juniors" }.into(),
    ));
    s.narrate(if nfl {
        format!(
            "{} quality-control coaches are still on staff from the last one. A new head coach usually brings his own: they break down film for him and carry his scheme, so he wants men he trusts.",
            juniors.len()
        )
    } else {
        format!(
            "{} position coaches and {} graduate assistants and analysts are still on staff. A new head coach usually keeps one or two position coaches who know the roster and the recruits, and brings his own for the rest, graduate assistants and analysts above all: they are the men he trusts with his film and his scheme.",
            position.len(),
            juniors.len()
        )
    });
    // Each man's standing words by his place, as your seat reads him.
    let mut places = crate::world::staff::place::Places::yours(w);
    for (c, role) in &position {
        let co = &w.coaches[*c];
        let since = co.job.map_or(w.year, |j| j.first_season());
        let tree = if old.is_some_and(|o| co.mentor == Some(o)) { "the old coach's" } else { "his own" };
        let word = staff_word(w, *c);
        doc.rows.push(DocRow {
            pid: None,
            cells: vec![coach_link(w, *c), role.name().into(), since.to_string(), places.line(*c), tree.into(), word],
        });
    }
    for &c in &juniors {
        let co = &w.coaches[c];
        let Some(j) = co.junior_now() else { continue };
        let tree = if old.is_some_and(|o| co.mentor == Some(o)) { "the old coach's" } else { "his own" };
        doc.rows.push(DocRow {
            pid: None,
            cells: vec![
                coach_link(w, c),
                format!("{}, {}", j.post.name(), j.group.name()),
                j.since.to_string(),
                places.line(c),
                tree.into(),
                staff_word(w, c),
            ],
        });
    }
    s.docs.push(doc);
    s.pick(
        32,
        if nfl {
            "Keep them through the offseason. Decide after."
        } else {
            "Keep the whole room through spring. Decide after."
        },
        "Listen",
        "calm",
        "Continuity for the players and recruits; you can still make changes from the staff screen.",
    );
    s.pick(
        33,
        if nfl {
            "Keep the ones the players trust; let the rest go."
        } else {
            "Keep the recruiters and the ones the players trust; let the rest go. A junior stays with his room's coach."
        },
        "Tell it straight",
        "firm",
        "The weakest go; you owe the position coaches' contracts, the juniors' posts open for your own picks, and you hire to fill.",
    );
    s.pick(
        34,
        if nfl { "Clean house. You're bringing your own men." } else { "Clean house. You're bringing your own staff." },
        "Tell it straight",
        "fiery",
        "Every holdover goes. The players close to them take it hard, and their recruits wobble.",
    );
}

/// What the building says about an assistant, from what anyone can see:
/// how his players grew, how he recruits, how long he lasts.
fn staff_word(w: &World, c: usize) -> String {
    let co = &w.coaches[c];
    let teach = co.units.iter().map(|u| u.growth_read()).sum::<f64>();
    let recruit_ties = co.ties.values().filter(|&&v| v > 0.4).count();
    let mut words: Vec<&str> = Vec::new();
    if teach > 1.5 {
        words.push("his players get better");
    } else if teach < -1.0 {
        words.push("his room hasn't improved");
    }
    if recruit_ties >= 3 {
        words.push("knows the high school coaches in the area");
    }
    if co.personality.loyalty >= 14.0 {
        words.push("wants to stay");
    }
    if co.personality.ambition >= 14.0 {
        words.push("wants to be a coordinator");
    }
    if words.is_empty() {
        words.push("does his job, no more talk than that");
    }
    upper_first(&words.join("; "))
}

fn holdover_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    match code {
        20 | 21 => {
            let c = s.a as usize;
            w.folk.mine.nudge(super::coach_key(c), if code == 21 { 0.12 } else { 0.05 });
            if let Some(t) = w.folk.takeover.as_mut() {
                t.kept.push(c);
            }
            s.you(
                &scene::your_name(w),
                if code == 21 {
                    "You stay. And I want your read on the roster every week."
                } else {
                    "You stay. This spring is your interview."
                },
            );
            let name = w.coaches[c].name.clone();
            s.them(
                &name,
                if code == 21 { "You'll get it. Every week." } else { "That's fair. That's all I'm asking for." },
                None,
            );
            s.outcome.push(format!("You kept {} on.", coach_link(w, c)));
        }
        22 => {
            let c = s.a as usize;
            let name = w.coaches[c].name.clone();
            s.you(
                &scene::your_name(w),
                "I'm bringing my own man. I'll make sure you're paid and I'll make calls for you.",
            );
            s.them(&name, "I figured. Thanks for telling me to my face.", None);
            let out = super::staffing::fire(w, c, "let go by the new head coach");
            s.outcome.push(out);
            if let Some(t) = w.folk.takeover.as_mut() {
                t.let_go.push(c);
            }
        }
        30 | 32 => {
            s.outcome.push("You kept the holdover staff through spring.".into());
        }
        31 => {
            for a in w.career.as_mut().map(|c| &mut c.hs_staff).into_iter().flatten() {
                a.teaching = (a.teaching + 0.2).min(20.0);
            }
            w.folk.mine.hard = (w.folk.mine.hard + 0.1).min(1.0);
            s.outcome.push("You told the staff every stipend is open again in May.".into());
        }
        33 | 34 => {
            let staff: Vec<usize> = facts::assistants(w, team)
                .into_iter()
                .filter(|x| matches!(x.1, crate::world::coach::Role::PositionCoach(_)))
                .map(|x| x.0)
                .collect();
            // The test a man passes to stay: recruiting ties or a room that
            // grew under him.
            let earns = |w: &World, c: usize| {
                let co = &w.coaches[c];
                co.ties.values().filter(|&&v| v > 0.4).count() >= 3
                    || co.units.iter().map(|u| u.growth_read()).sum::<f64>() > 1.0
            };
            let mut gone = Vec::new();
            for c in staff {
                if !(code == 33 && earns(w, c)) {
                    gone.push(w.coaches[c].name.clone());
                    super::staffing::fire(w, c, "let go by the new head coach");
                    if let Some(t) = w.folk.takeover.as_mut() {
                        t.let_go.push(c);
                    }
                }
            }
            // The graduate assistants, analysts and quality-control coaches
            // the old staff left: a new head coach brings his own. A junior
            // stays with his room's coach when that coach stays, or when he
            // earns it himself.
            let mut juniors_gone = 0;
            for c in facts::juniors(w, team) {
                let Some(j) = w.coaches[c].junior_now() else { continue };
                let boss_stays = match team {
                    Team::College(p) => w.programs[p].position_coaches[j.group as usize].is_some(),
                    _ => false,
                };
                if code == 33 && (boss_stays || earns(w, c)) {
                    continue;
                }
                super::staffing::fire(w, c, "let go by the new head coach");
                if let Some(t) = w.folk.takeover.as_mut() {
                    t.let_go.push(c);
                }
                juniors_gone += 1;
            }
            s.outcome.push(if gone.is_empty() && juniors_gone == 0 {
                "Everyone you looked at stays.".into()
            } else {
                let mut text = String::new();
                if !gone.is_empty() {
                    text += &format!("You let go {}. Hire their replacements from the staff screen.", gone.join(", "));
                }
                if juniors_gone > 0 {
                    if !text.is_empty() {
                        text += " ";
                    }
                    text += &format!(
                        "{juniors_gone} of the graduate assistants, analysts and quality-control coaches went too, and their posts are open for your own picks."
                    );
                }
                text
            });
        }
        _ => {}
    }
    s.end();
}

// ---------------------------------------------------------------------------
// Item 5: the state of the team.

fn staff_report(w: &mut World, s: &mut Scene, team: Team) {
    let roster = team.roster(w);
    let source = report_source(w, team);
    s.who.push(source.0.clone());
    s.narrate(format!(
        "{} puts last season's film on and walks you through the roster, position by position. {}",
        source.1,
        match team {
            Team::Nfl(_) =>
                "The pro scouts sit in: in the NFL the new staff grades the roster with them, before the combine.",
            Team::Other(_) =>
                "The general manager sits in: half the roster turns over every year, so the board is mostly names to sign.",
            Team::College(_) =>
                "Your read is wide on day one: film and what the holdovers say. Spring ball will sharpen it.",
            Team::High(_) => "Most of it is last fall's film and what the old staff wrote on the board.",
        }
    ));
    let mut by_pos: Vec<(crate::positions::Position, Vec<usize>)> = Vec::new();
    for pos in crate::positions::Position::ALL {
        let mut v: Vec<usize> = roster.iter().copied().filter(|&i| w.people[i].player.position == pos).collect();
        if v.is_empty() {
            continue;
        }
        v.sort_by(|&a, &b| standing(w, b).same_cmp(&standing(w, a)));
        by_pos.push((pos, v));
    }
    let mut doc = Doc {
        title: "Key players".into(),
        note:
            "The best one or two at each position as your staff reads them now. Your read sharpens after spring ball."
                .into(),
        cols: vec![
            "Pos".into(),
            "Player".into(),
            "Class".into(),
            "Last year".into(),
            "Leaves after this season".into(),
        ],
        rows: Vec::new(),
    };
    let mut holes: Vec<String> = Vec::new();
    for (pos, v) in &by_pos {
        let take = if v.len() >= 4 { 2 } else { 1 };
        for &i in v.iter().take(take) {
            let p = &w.people[i];
            doc.rows.push(DocRow {
                pid: Some(p.player.id),
                cells: vec![
                    pos.name().into(),
                    player_link(w, i),
                    facts::class_words(w, i),
                    facts::role_words(crate::world::eligibility::label_role(w, p)).into(),
                    if facts::leaving(w, i) { "yes".into() } else { String::new() },
                ],
            });
        }
        let starters_leaving = v.iter().take(take).filter(|&&i| facts::leaving(w, i)).count();
        let next = v.iter().filter(|&&i| !facts::leaving(w, i)).count();
        if starters_leaving > 0 && next <= starters_leaving {
            holes.push(pos.name().to_string());
        }
    }
    s.docs.push(doc);
    // Each coordinator's and position coach's calls on his men (staff
    // urgency: "the first meetings").
    let calls = super::roster_call::meeting_calls(w);
    let on = calls.iter().filter(|c| c.mv == super::roster_call::Move::MoveOn).count();
    if on > 0 {
        s.narrate(format!(
            "Each coach has his list. They'd move on from {on} before the next window; the calls are beside the film."
        ));
    }
    s.docs.push(super::roster_call::list_doc(w, team, &calls));
    if holes.is_empty() {
        s.narrate(
            "No position empties out when the seniors leave. The depth is the old staff's best work.".to_string(),
        );
    } else {
        s.narrate(format!(
            "The holes once this year's seniors leave: {}. That's where recruiting {} starts.",
            holes.join(", "),
            if matches!(team, Team::Nfl(_)) { "becomes free agency and the draft, and it" } else { "" }
        ));
    }
    super::note(
        w,
        "roster",
        source.1.clone(),
        format!("Holes after this season: {}.", if holes.is_empty() { "none".into() } else { holes.join(", ") }),
        None,
    );
    s.pick(
        40,
        "Start the film study yourself tonight.",
        "Ask",
        "calm",
        "Your own eyes on the roster: your read starts sharper.",
    );
    s.pick(
        41,
        "Have the staff grade every player by Friday.",
        "Give something",
        "firm",
        "The staff's grades come in; your read leans on their eyes.",
    );
}

fn report_source(w: &World, team: Team) -> (Who, String) {
    match team {
        // At a club the general manager runs the roster review, his pro
        // scouts beside him.
        Team::Nfl(_) => {
            let c = cast::get(w, CastRef::new(team, Role::Gm, 0));
            (Who::Cast(c.r.token()), format!("{}, the {}", c.link(), crate::text::lower(&c.title)))
        }
        _ => match facts::assistants(w, team).first() {
            Some(&(c, r)) => (Who::Coach(c), format!("{}, the {}", coach_link(w, c), r.name())),
            None => (Who::Group("Your staff".into()), "Your staff".into()),
        },
    }
}

/// How the staff ranks a player in his room: what anyone saw of him (his
/// role, his play, his stars), never a hidden number.
pub fn standing(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    let role = match p.last_role {
        Some(PlayingTime::Starter) => 30.0,
        Some(PlayingTime::Rotation) => 18.0,
        Some(PlayingTime::Backup) => 8.0,
        _ => 4.0,
    };
    role + p.last_performance.get().unwrap_or(40.0) * 0.5 + p.stars as f64 * 3.0 + p.player.age as f64 * 0.3
}

fn report_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    match code {
        40 => {
            s.outcome.push("You watched the film yourself into the night.".into());
            if let Some(c) = w.career.as_ref().map(|c| c.coach) {
                w.coaches[c].stat_buzz += 0.0;
            }
        }
        41 => s.outcome.push("The staff will grade every player by Friday.".into()),
        50 if one_leader(s).is_some() => {
            if let Some(i) = one_leader(s).and_then(|id| super::person(w, id)) {
                let p = &mut w.people[i];
                p.trust = (p.trust + 0.04).min(1.0);
            }
            s.outcome.push("He'll carry your message to the room, if he believes it.".into());
        }
        51 if one_leader(s).is_some() => {
            if let Some(i) = one_leader(s).and_then(|id| super::person(w, id)) {
                let p = &mut w.people[i];
                p.trust = (p.trust + 0.07).min(1.0);
            }
            super::talks::charge(w, 1.0);
            s.outcome.push("You took your time with him. It cost an hour and he noticed.".into());
        }
        50 => {
            // Leaders: meet the captains together.
            for c in captains_of(w, team) {
                let p = &mut w.people[c];
                p.trust = (p.trust + 0.04).min(1.0);
            }
            s.outcome.push("You met the leaders as a group. They'll carry your message, if they believe it.".into());
        }
        51 => {
            for c in captains_of(w, team) {
                let p = &mut w.people[c];
                p.trust = (p.trust + 0.07).min(1.0);
            }
            super::talks::charge(w, 3.0);
            s.outcome.push("You met each leader alone. It took an afternoon and they noticed.".into());
        }
        60 => {
            // Academic: mandatory study hall.
            w.folk.rules.add(super::rules::RuleKind::StudyHall, 2);
            s.outcome.push("Study hall is now a team rule for anyone under a 2.5.".into());
        }
        61 => s.outcome.push("The academic staff handles it as they did.".into()),
        63 => {
            // Academic support decides who sits (talk direction TD13).
            super::grades_rule::set(w, 1, false);
            super::grades_rule::check(w, w.today, false);
            let n = w.folk.rules.held.len();
            s.outcome.push(match n {
                0 => "Grades and practice is a team rule: academic support pulls anyone behind at the weekly grade check.".into(),
                1 => "Grades and practice is a team rule: one player behind in class sits practice from today.".into(),
                n => format!("Grades and practice is a team rule: {n} players behind in class sit practice from today."),
            });
        }
        70 => {
            w.folk.mine.hard = (w.folk.mine.hard - 0.05).max(-1.0);
            rehab_holds(w, team, false);
            s.outcome.push("Nobody rushes back. The trainers heard you say it.".into());
            if let Some(c) =
                cast::has(w, team, Role::Trainer).then(|| cast::get(w, CastRef::new(team, Role::Trainer, 0)))
            {
                w.folk.mine.nudge(c.key(), 0.1);
            }
        }
        71 => {
            s.outcome.push("You told the trainers you want your starters back for spring ball.".into());
            if let Some(c) =
                cast::has(w, team, Role::Trainer).then(|| cast::get(w, CastRef::new(team, Role::Trainer, 0)))
            {
                w.folk.mine.nudge(c.key(), -0.08);
            }
            w.folk.pushed_rehab = true;
            let n = rehab_holds(w, team, true);
            if n > 0 {
                s.outcome.push(format!(
                    "{n} {} back sooner than the trainers' plan, at a higher risk of getting hurt again.",
                    if n == 1 { "player is" } else { "players are" }
                ));
            }
        }
        _ => s.outcome.push("Filed in the takeover file.".into()),
    }
    s.end();
}

// ---------------------------------------------------------------------------
// Item 6: the leaders and how they took the change.

fn leaders(w: &mut World, s: &mut Scene, team: Team) {
    if let Some(id) = one_leader(s) {
        return leader_one(w, s, team, id);
    }
    let caps = captains_of(w, team);
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    s.who.push(Who::Group("The team's leaders".into()));
    s.narrate(match team {
        Team::Nfl(_) => {
            "You call the captains one by one. Most are home for the offseason; one picks up from a golf course."
                .to_string()
        }
        Team::High(_) => "The seniors who lead the room are in the weight room before school.".to_string(),
        _ => "The captains and the voices of the room come by one at a time.".to_string(),
    });
    let mut doc = Doc {
        title: "The room's voices".into(),
        note: "How each took the change, in his own words and in what your staff saw.".into(),
        cols: vec!["Player".into(), "Pos".into(), "First reaction".into()],
        rows: Vec::new(),
    };
    let mut pen = scene::pen(w, s, 1);
    let mut f = base_facts(w, team);
    for &i in &caps {
        reaction(w, &mut pen, &mut f, &mut doc, i, old);
    }
    pen.put(w);
    s.docs.push(doc);
    s.pick(
        50,
        "Meet them together and ask them to carry the message.",
        "Give something",
        "warm",
        "Their trust in you rises a little.",
    );
    s.pick(51, "Spend an afternoon with each one alone.", "Ask", "warm", "More trust, at the cost of an afternoon.");
}

/// One leader's first reaction: his line, his row on the sheet and the
/// room's note.
fn reaction(w: &mut World, pen: &mut Pen, f: &mut Facts, doc: &mut Doc, i: usize, old: Option<usize>) {
    let p = &w.people[i];
    let tie = tie_to_old(w, i, old);
    let t = &p.player.personality.traits;
    let spk = Speaker::player(w, i);
    f.set("name", p.name.split_whitespace().next().unwrap_or("").to_string());
    let key = if tie > 0.5 {
        "takeover.leader.close_to_old"
    } else if t.get(Trait::Ego) >= 14.0 {
        "takeover.leader.ego"
    } else if t.get(Trait::Leadership) >= 14.0 {
        "takeover.leader.steady"
    } else {
        "takeover.leader.waiting"
    };
    let line = pen.line(&[key], &spk, f);
    let words = if line.is_empty() {
        leader_fallback(tie, t.get(Trait::Ego), t.get(Trait::Leadership))
    } else {
        format!("\"{line}\"")
    };
    doc.rows.push(DocRow {
        pid: Some(p.player.id),
        cells: vec![player_link(w, i), p.player.position.name().into(), words.clone()],
    });
    super::note(
        w,
        "room",
        player_link(w, i),
        words,
        if tie > 0.5 { Some("Close to the old coach.".into()) } else { None },
    );
}

/// One captain at your door, or on the phone (talk direction TD15): him
/// alone, his first reaction, and what you give him. The trust sizes are
/// the old room's per man: a word to carry the message, or real time.
fn leader_one(w: &mut World, s: &mut Scene, team: Team, id: u32) {
    let Some(i) = super::person(w, id).filter(|i| team.roster(w).contains(i)) else {
        s.narrate("He isn't on the roster any more. The meeting comes off your calendar.");
        s.end();
        return;
    };
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    s.who.push(Who::Player(id));
    let first = w.people[i].name.split_whitespace().next().unwrap_or("He").to_string();
    s.narrate(match team {
        Team::Nfl(_) => format!("You call {}. He's home for the offseason, and he picks up.", player_link(w, i)),
        _ => format!("{} knocks and comes in. {first} sits across from you, alone.", player_link(w, i)),
    });
    let mut doc = Doc {
        title: "His first reaction".into(),
        note: "How he took the change, in his own words and in what your staff saw.".into(),
        cols: vec!["Player".into(), "Pos".into(), "First reaction".into()],
        rows: Vec::new(),
    };
    let mut pen = scene::pen(w, s, 1);
    let mut f = base_facts(w, team);
    reaction(w, &mut pen, &mut f, &mut doc, i, old);
    pen.put(w);
    s.docs.push(doc);
    s.pick(
        50,
        "Ask him to carry your message to the room.",
        "Give something",
        "warm",
        "His trust in you rises a little.",
    );
    s.pick(51, "Take your time with him.", "Ask", "warm", "More trust, at the cost of an hour.");
}

fn leader_fallback(tie: f32, ego: f64, lead: f64) -> String {
    if tie > 0.5 {
        "\"He recruited me. I'll give you everything, Coach, but I won't pretend I'm not hurting.\"".into()
    } else if ego >= 14.0 {
        "\"Just want to know what my role is. That's it.\"".into()
    } else if lead >= 14.0 {
        "\"Whatever you need from the guys, tell me. I'll handle the room.\"".into()
    } else {
        "\"We'll see. Guys are waiting to see what you're about.\"".into()
    }
}

// ---------------------------------------------------------------------------
// Item 11: the trainer's report.

fn trainer(w: &mut World, s: &mut Scene, team: Team) {
    let has = cast::has(w, team, Role::Trainer);
    let roster = team.roster(w);
    if has {
        let c = cast::get(w, CastRef::new(team, Role::Trainer, 0));
        s.who.push(Who::Cast(c.r.token()));
        s.narrate(format!("{}, the {}, has the injury list printed out.", c.link(), crate::text::lower(&c.title)));
    } else {
        s.who.push(Who::Group("The team".into()));
        s.narrate(
            "There's no athletic trainer at this school. You ask the players who's hurt, and the honest ones tell you."
                .to_string(),
        );
    }
    let mut doc = Doc {
        title: "Who's hurt".into(),
        note: "Who is out, who is rehabbing, and when each is expected back.".into(),
        cols: vec!["Player".into(), "Pos".into(), "What".into(), "Back".into()],
        rows: Vec::new(),
    };
    // Each row reads the training room's own record (`doctor::chart`): what
    // he has and the day he is due back, or the rehab hold still ahead of
    // him from last season's injury (`rehab_of`, `rehab_back`, the days
    // `rehab_holds` keeps). It used to print one fixed sentence a rehab
    // tier, so a summer report sent men to "spring ball, limited" who were
    // already practising, and left off a man hurt this summer.
    let today = w.today;
    let out = |d: u32| crate::game::sim::out_for(d as i32);
    for &i in &roster {
        let p = &w.people[i];
        let chart = super::persona::office::doctor::chart(w, i);
        let (what, back) = if let Some(c) = &p.pro {
            if !chart.hurt() && !c.pup {
                continue;
            }
            (
                if c.pup {
                    "rehab, on the PUP list".to_string()
                } else {
                    chart.kind.map_or("injured".to_string(), |k| k.name().to_string())
                },
                if chart.hurt() {
                    format!("{}, about {}", out(chart.days), crate::calendar::date_text(today.add(chart.days as i32)))
                } else {
                    "by camp".into()
                },
            )
        } else if let (true, Some(k)) = (chart.hurt(), chart.kind) {
            (
                k.name().to_string(),
                format!("{}, about {}", out(chart.days), crate::calendar::date_text(today.add(chart.days as i32))),
            )
        } else {
            let Some(tier) = rehab_of(w, i) else { continue };
            let Some(on) = rehab_back(w, tier, false).filter(|d| *d > today) else { continue };
            let when = match tier {
                2 => "fall camp",
                1 => "the spring game",
                _ => "two weeks into spring ball",
            };
            (
                match tier {
                    2 => "a major injury; surgery still to come".into(),
                    1 => "rehab from a major injury".into(),
                    _ => "rehab, finishing up".into(),
                },
                format!("{when}, {}", crate::calendar::date_text(on)),
            )
        };
        doc.rows.push(DocRow {
            pid: Some(p.player.id),
            cells: vec![player_link(w, i), p.player.position.name().into(), what, back],
        });
    }
    let n = doc.rows.len();
    if n == 0 {
        s.narrate("Nobody is hurt badly. A clean list is rare.".to_string());
    }
    s.docs.push(doc);
    let spring = today < w.dates.spring_practice.0;
    s.pick(
        70,
        if spring {
            "Nobody rushes back. Healthy for fall is the only goal."
        } else {
            "Nobody rushes back. Healthy for the season is the only goal."
        },
        "Nobody rushes back",
        "calm",
        "Everyone keeps the day on the list. The trainers trust you.",
    );
    s.pick(
        71,
        if spring {
            "I want my starters back for spring ball if there's any way."
        } else {
            "I want my starters back for camp if there's any way."
        },
        "Push their rehab",
        "firm",
        "Some come back sooner, on a part that goes again more easily. The trainers notice.",
    );
}

/// Where a school player's rehab stands at the trainer's report, from his
/// last season's injury: 2 a major one with surgery still to come, 1 rehab
/// from a major one, 0 a moderate one finishing up; None healthy.
fn rehab_of(w: &World, i: usize) -> Option<u8> {
    use crate::player::DevelopmentEvent as Ev;
    let p = &w.people[i];
    let h = p.player.history.last()?;
    if h.events.has(Ev::MajorInjury) {
        Some(if super::roll(w, 0x5E6, p.player.id as u64) < 0.4 { 2 } else { 1 })
    } else if h.events.has(Ev::ModerateInjury) && h.games_missed > 2 {
        Some(0)
    } else {
        None
    }
}

/// The days a rehab really ends, as the trainer's report says (talk facts
/// lane L8, item 27: pushing rehab had no effect, and the report's dates
/// held nobody out): surgery to come is back for fall camp, rehab from a
/// major injury by the spring game, a moderate one two weeks into spring
/// ball. Pushed, each comes back a step sooner: by the spring game, at the
/// start of spring ball, and with no hold.
fn rehab_back(w: &World, tier: u8, pushed: bool) -> Option<Date> {
    let (start, game) = (w.dates.spring_practice.0, w.dates.spring_game);
    match (tier, pushed) {
        (2, false) => Some(w.dates.fall_camp),
        (2, true) | (1, false) => Some(game),
        (1, true) => Some(start),
        (_, false) => Some(start.add(14)),
        _ => None,
    }
}

/// The report's holds become real (`training.hurt`): each player in rehab
/// is off the practice field until his day. Pushed, he is back sooner on a
/// part not yet healed, which goes again more easily in practice and games
/// (engine gaps item 17, `sim::Weak`; `Folk.rushed` keeps the story). At a
/// club, pushed players' time out is cut by a quarter, as a second
/// opinion's rush (`life.rs`). Returns how many came back sooner.
pub(crate) fn rehab_holds(w: &mut World, team: Team, pushed: bool) -> usize {
    let today = w.today;
    let mut sooner = 0;
    for i in team.roster(w) {
        let id = w.people[i].player.id;
        if let Some(c) = w.people[i].pro.as_mut() {
            if pushed && c.out_weeks > 0 && !c.pup {
                c.out_for((c.out_days * 3 / 4).max(1));
                w.folk.rushed.push((id, today));
                sooner += 1;
            }
            continue;
        }
        let Some(tier) = rehab_of(w, i) else { continue };
        let normal = rehab_back(w, tier, false).filter(|d| *d > today);
        let back = rehab_back(w, tier, pushed).filter(|d| *d > today);
        if let Some(until) = back {
            w.training.hurt.retain(|h| !(h.id == id && h.how == REHAB));
            w.training.hurt.push(crate::training::seat::Hurt { id, kind: None, from: today, until, how: REHAB.into() });
        }
        if pushed && normal.is_some() && back != normal {
            w.folk.rushed.push((id, back.unwrap_or(today)));
            sooner += 1;
        }
    }
    sooner
}

/// What a rehab hold says it is (`training.hurt`).
const REHAB: &str = "rehab from last season's injury";

// ---------------------------------------------------------------------------
// Item 10: the academic and conduct report.

fn academic(w: &mut World, s: &mut Scene, team: Team) {
    let roster = team.roster(w);
    let c = cast::has(w, team, Role::Academic).then(|| cast::get(w, CastRef::new(team, Role::Academic, 0)));
    match (&c, team) {
        (_, Team::Nfl(_)) => {
            s.who.push(Who::Group("The security director".into()));
            s.narrate("The club's security director keeps the conduct file: open cases, players on the league's radar and the ones he keeps an eye on.".to_string());
        }
        (Some(c), _) => {
            s.who.push(Who::Cast(c.r.token()));
            s.narrate(format!(
                "{}, the {}, brings the grade reports and the conduct file.",
                c.link(),
                crate::text::lower(&c.title)
            ));
        }
        _ => {}
    }
    let mut doc = Doc {
        title: if matches!(team, Team::Nfl(_)) { "Conduct".into() } else { "Grades and conduct".into() },
        note: "Who's at risk of being ineligible, and the cases still open.".into(),
        cols: vec!["Player".into(), "Pos".into(), "What".into()],
        rows: Vec::new(),
    };
    let mut behind = false;
    for &i in &roster {
        let p = &w.people[i];
        let mut what: Vec<String> = Vec::new();
        // His grades as they stand: out and why, or at risk, from his term
        // grades and the line he needs by next fall.
        if let Some(line) = crate::world::grades::report_line(w, p) {
            what.push(line);
            behind = true;
        }
        if let Some(line) = super::offfield::handover(w, p.player.id) {
            what.push(line);
        } else if let Some(line) = super::offfield::status(w, p.player.id) {
            what.push(line.to_lowercase());
        } else if p.on_notice {
            what.push("on notice after an earlier incident".into());
        }
        if let Some(case) = w.folk.courts.open_case(p.player.id) {
            what.push(case);
        }
        if !what.is_empty() {
            doc.rows.push(DocRow {
                pid: Some(p.player.id),
                cells: vec![player_link(w, i), p.player.position.name().into(), what.join("; ")],
            });
        }
    }
    if doc.rows.is_empty() {
        s.narrate("A clean file. Nobody's grades are a problem and no case is open.".to_string());
    }
    // Her ask, from the game (talk direction TD13): with no grades rule,
    // academic support is the one chasing players who are behind, and
    // wants a say on who sits practice until they catch up.
    if !matches!(team, Team::Nfl(_)) && super::grades_rule::setting(w) == 0 && behind && c.is_some() {
        s.narrate(
            "Academic support has no say on practice: nothing ties a player's grades to his practice time, so the staff chase the ones behind on their own. What they want from you is a say on who's pulled from practice when the grades are behind.".to_string(),
        );
    }
    s.docs.push(doc);
    if !matches!(team, Team::Nfl(_)) {
        s.pick(
            60,
            "Mandatory study hall for anyone under a 2.5, starting Monday.",
            "Tell it straight",
            "firm",
            "A team rule: fewer players lose eligibility; some resent the hours.",
        );
        if super::grades_rule::setting(w) == 0 {
            s.pick(
                63,
                "Anyone behind in class sits practice until you clear him. Your call on who.",
                "Tell it straight",
                "firm",
                "A team rule: academic support pulls whoever is behind at the weekly grade check, and his practice time goes to class and tutoring.",
            );
        }
        s.pick(61, "Leave it with the academic staff.", "Listen", "calm", "Nothing changes.");
    } else {
        s.pick(62, "Noted. Keep me told before the league is.", "Listen", "calm", "You hear about trouble sooner.");
    }
}

// ---------------------------------------------------------------------------
// Items 7 and 8: who might leave, and the one-on-ones.

/// Your staff's list of the men who could leave, the likeliest first: his
/// place, how likely, and why.
pub(crate) fn risk_list(w: &World, team: Team) -> Vec<(usize, f64, String)> {
    let roster = team.roster(w);
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    let mut risks: Vec<(usize, f64, String)> = Vec::new();
    for &i in &roster {
        let p = &w.people[i];
        if facts::leaving_now(w, i) {
            continue;
        }
        let tie = tie_to_old(w, i, old) as f64;
        let t = &p.player.personality.traits;
        let unhappy_role =
            matches!(p.last_role, Some(PlayingTime::Backup | PlayingTime::Rotation)) && t.get(Trait::Ambition) >= 12.0;
        let courted = p.stars >= 4 || p.last_performance.get().unwrap_or(0.0) > 70.0;
        let lean = p.cal.lean;
        let mut score = 0.0;
        let mut why = Vec::new();
        if tie > 0.4 {
            score += tie;
            why.push("close to the old coach");
        }
        if unhappy_role {
            score += 0.5;
            why.push("unhappy with his role");
        }
        if courted && p.stage == Stage::College {
            score += 0.3;
            why.push("other programs are already calling");
        }
        // His agent's word, and only once the rules let anyone talk about
        // one (`pro::reopen`).
        if let Some(c) = &p.pro
            && c.contract.as_ref().is_some_and(|k| {
                k.years.last().is_some_and(|y| y.year <= w.year + 1)
                    && crate::world::pro::reopen::barred(w, k).is_none()
            })
            && t.get(Trait::Greed) >= 13.0
        {
            score += 0.5;
            why.push("his agent wants a new deal");
        }
        if p.mood < -0.3 {
            score += 0.3;
            why.push("hasn't been happy for a while");
        }
        score += 3.0 * lean;
        if score > 0.55 && !why.is_empty() {
            risks.push((i, score, why.join(", ")));
        }
    }
    risks.sort_by(|a, b| b.1.same_cmp(&a.1));
    risks.truncate(8);
    risks
}

/// Files the list in your people log and the takeover file.
fn keep_risks(w: &mut World, risks: &[(usize, f64, String)], srcname: &str) {
    let list: Vec<(u32, String)> = risks.iter().map(|(i, _, why)| (w.people[*i].player.id, why.clone())).collect();
    for (i, _, why) in risks {
        super::note(w, "flight", srcname.to_string(), format!("{} could leave: {why}.", player_link(w, *i)), None);
    }
    if let Some(t) = w.folk.takeover.as_mut() {
        t.risks = list;
    }
}

/// The calm month's page of the men who may leave (`calm::men` draws it).
fn page_open(w: &mut World, s: &mut Scene, team: Team) {
    let (src, srcname) = report_source(w, team);
    s.who.push(src);
    if s.c == super::calm::WELCOME {
        let risks = risk_list(w, team);
        keep_risks(w, &risks, &srcname);
    }
    s.narrate(format!("{srcname} has the list ready."));
}

fn flight_risks(w: &mut World, s: &mut Scene, team: Team) {
    let risks = risk_list(w, team);
    let (src, srcname) = report_source(w, team);
    s.who.push(src);
    s.narrate(format!(
        "{srcname} has the list ready. {}",
        match team {
            Team::College(_) => {
                let win = w.folk.window.map(|x| date_text(x.1));
                match win {
                    Some(d) => format!("The coaching-change window opens {d}: fifteen days when any of your players can enter the portal and play next fall."),
                    None => "There's no coaching-change window in this era, but the next regular window comes all the same.".into(),
                }
            }
            Team::Nfl(_) | Team::Other(_) => "In the league it means trade requests, holdouts and veterans who'd rather be released than rebuild.".into(),
            Team::High(_) => "A coaching change is when families shop for another school, where the state's transfer rules allow it.".into(),
        }
    ));
    let mut doc = Doc {
        title: "Flight risks".into(),
        note: "Who your staff thinks could leave, and why.".into(),
        cols: vec!["Player".into(), "Pos".into(), "Last year".into(), "Why".into()],
        rows: Vec::new(),
    };
    for (i, _, why) in &risks {
        let p = &w.people[*i];
        doc.rows.push(DocRow {
            pid: Some(p.player.id),
            cells: vec![
                player_link(w, *i),
                p.player.position.name().into(),
                facts::role_words(crate::world::eligibility::label_role(w, p)).into(),
                why.clone(),
            ],
        });
    }
    keep_risks(w, &risks, &srcname);
    s.docs.push(doc);
    if risks.is_empty() {
        s.narrate(
            "Nobody stands out. Every coaching change costs somebody, but your staff can't name him.".to_string(),
        );
        s.pick(80, "Good. Keep your ears open.", "Listen", "calm", "Filed.");
    } else {
        s.pick(
            81,
            format!("I'll meet each of them myself this week ({}).", risks.len().min(5)),
            "Ask",
            "warm",
            "One-on-ones on your calendar, before the window: what you say there moves each one.",
        );
        s.pick(
            82,
            "Have their position coaches talk to them.",
            "Give something",
            "calm",
            "A smaller push to stay, and no time from your week.",
        );
    }
}

/// A one-on-one with a man on your staff's list, the `k`th you set: two a
/// day from tomorrow.
pub(crate) fn risk_talk(w: &mut World, team: Team, k: usize, id: u32, why: &str) -> bool {
    let Some(i) = super::person(w, id) else { return false };
    let d = day_at(w.today, 1 + k as i32 / 2);
    let title = format!("One-on-one with {}", w.people[i].name);
    let mut sc = Scene::new(Kind::OneOnOne, d, title);
    sc.a = id as u64;
    sc.place = "Your office".into();
    sc.team = Some(team);
    // The reason on your staff's list carries into the talk (talk facts
    // lane L9, item 21).
    super::talks::exit_reason(w, &mut sc, i, Some(why));
    scene::add(w, sc);
    true
}

fn flight_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let risks = w.folk.takeover.as_ref().map(|t| t.risks.clone()).unwrap_or_default();
    match code {
        81 => {
            let mut n = 0;
            for (k, (id, why)) in risks.iter().take(5).enumerate() {
                n += risk_talk(w, team, k, *id, why) as usize;
            }
            s.outcome.push(format!("{n} one-on-ones are on your calendar this week."));
        }
        82 => {
            for (id, _) in &risks {
                if let Some(i) = super::person(w, *id) {
                    position_coach_word(w, i);
                }
            }
            s.outcome.push("The position coaches will talk to them.".into());
        }
        _ => {}
    }
    s.end();
}

/// His position coach's word with a player who may leave: the man over his
/// room today (`talk_worth::coach_of`) asks him to stay.
pub(crate) fn position_coach_word(w: &mut World, i: usize) {
    let c = super::talk_worth::coach_of(w, i);
    let x = super::talk_worth::share(w, i, c);
    coach_asks_to_stay(w, i, c, x);
    let d = x * super::talk_worth::WORD_TRUST;
    w.people[i].trust = (w.people[i].trust + d).clamp(0.0, 1.0);
}

/// The ask itself: his lean to leave eases by what the coach's talk is worth
/// to him (`x`, `talk_worth::share`). An ask he doesn't warm to makes it
/// grow.
pub(crate) fn coach_asks_to_stay(w: &mut World, i: usize, c: Option<usize>, x: f32) {
    let why = match super::talks::covering(w, c) {
        Some(crate::world::coach::Role::OffensiveCoordinator) => "his offensive coordinator asked him to stay",
        Some(crate::world::coach::Role::DefensiveCoordinator) => "his defensive coordinator asked him to stay",
        Some(_) => "his head coach asked him to stay",
        None => "his position coach asked him to stay",
    };
    let f = super::talk_worth::lean_kept(x);
    let today = w.today;
    let p = &mut w.people[i];
    if p.stage == Stage::College && p.cal.lean > 0.0 {
        p.cal.lean *= f;
        p.cal.lean_events.push((today, why, f));
    }
}

// ---------------------------------------------------------------------------
// Item 9: commits who wobble.

fn recruiting(w: &mut World, s: &mut Scene, team: Team) {
    let Team::College(p) = team else {
        s.end();
        return;
    };
    let c = cast::has(w, team, Role::Personnel).then(|| cast::get(w, CastRef::new(team, Role::Personnel, 0)));
    match &c {
        Some(c) => {
            s.who.push(Who::Cast(c.r.token()));
            s.narrate(format!(
                "{}, the {}, has the board up: next year's commits and the top targets.",
                c.link(),
                crate::text::lower(&c.title)
            ));
        }
        None => {
            s.who.push(Who::Group("The recruiting coordinator".into()));
            s.narrate(
                "The recruiting coordinator has the board up: next year's commits and the top targets.".to_string(),
            );
        }
    }
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    let mut doc = Doc {
        title: "Commits and targets".into(),
        note: "Who's committed, who's wavering and why.".into(),
        cols: vec!["Recruit".into(), "Pos".into(), "Stars".into(), "Status".into(), "Why".into()],
        rows: Vec::new(),
    };
    let mut wobbling = 0;
    for (i, pp) in w.people.iter().enumerate() {
        if !matches!(pp.stage, Stage::HighSchool | Stage::PrepSchool) {
            continue;
        }
        let commit = pp.cal.commit.filter(|c| c.0 == p).is_some() && pp.cal.signed.is_none();
        let target =
            !commit && pp.cal.offers.first() == Some(&p) && pp.cal.signed.is_none() && pp.class_of == w.year + 1;
        if !commit && !target {
            continue;
        }
        let loyal = pp.player.personality.traits.get(Trait::Loyalty);
        let recruited_by_old = old.is_some();
        let shaky = commit && (loyal < 11.0 || pp.stars >= 4) && recruited_by_old;
        if shaky {
            wobbling += 1;
        }
        doc.rows.push(DocRow {
            pid: Some(pp.player.id),
            cells: vec![
                player_link(w, i),
                pp.player.position.name().into(),
                "★".repeat(pp.stars as usize),
                if commit {
                    if shaky { "committed, wavering".into() } else { "committed".into() }
                } else {
                    "top target".into()
                },
                if shaky {
                    "the staff that recruited him is gone; other schools are calling his parents".into()
                } else if commit {
                    "solid for now".into()
                } else {
                    "waiting to hear from the new staff".into()
                },
            ],
        });
    }
    doc.rows.sort_by(|a, b| b.cells[2].len().cmp(&a.cells[2].len()));
    doc.rows.truncate(20);
    s.docs.push(doc);
    s.narrate(if wobbling > 0 {
        format!("{wobbling} commits are wavering. In real coaching changes, commits who hear from the new head coach in the first week mostly stay.")
    } else {
        "Nobody's wavering yet. The calls still matter: a commit who doesn't hear from you starts listening to others.".to_string()
    });
    s.pick(
        90,
        "Call every commit yourself tonight, the wavering ones first.",
        "Praise",
        "warm",
        "Most of them stay solid; it costs your evening.",
    );
    s.pick(
        91,
        "Have the recruiting coordinator call; you'll call the top three.",
        "Give something",
        "calm",
        "The top names hear from you; the rest from staff.",
    );
}

fn recruiting_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let n = recruiting_calls(w, team, code == 90);
    super::talks::charge(w, if code == 90 { 4.0 } else { 1.5 });
    s.outcome.push(format!(
        "{n} commits heard from {}.",
        if code == 90 { "you" } else { "your staff, the top three from you" }
    ));
    s.end();
}

/// The first calls to commits: each one's hold on his commitment, by who
/// called and how you are with people. Returns how many were called.
fn recruiting_calls(w: &mut World, team: Team, all_you: bool) -> usize {
    let Team::College(p) = team else { return 0 };
    let rec = w.your_measured().map_or(10.0, |a| a.relationships);
    let today = w.today;
    let mut n = 0;
    let mut list: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let pp = &w.people[i];
            matches!(pp.stage, Stage::HighSchool | Stage::PrepSchool)
                && pp.cal.commit.is_some_and(|c| c.0 == p)
                && pp.cal.signed.is_none()
        })
        .collect();
    list.sort_by(|&a, &b| w.people[b].stars.cmp(&w.people[a].stars));
    w.folk.commits_heard.clear();
    for (k, i) in list.into_iter().enumerate() {
        let you_called = all_you || k < 3;
        w.folk.commits_heard.push((w.people[i].player.id, you_called));
        let pp = &mut w.people[i];
        pp.trust_in = w.career.as_ref().map_or(0, |c| c.coach) as u32;
        pp.trust = (0.45 + if you_called { 0.08 + 0.006 * (rec - 10.0) as f32 } else { 0.03 }).clamp(0.0, 1.0);
        let _ = today;
        n += 1;
    }
    w.folk.commit_calls = Some((p, today, all_you));
    n
}

// ---------------------------------------------------------------------------
// The Jan 1 start: December signees who ask out once their head coach is
// gone. Since the NLI ended a school usually lets such a signee go; you can
// let him go, make your pitch on a visit, or hold him to his signing
// (proposed, not confirmed).

/// Calls from signees who ask out a night (spread out, Cain 2026-12-18:
/// four a night before; proposed, not confirmed).
const SIGNEE_CALLS_A_NIGHT: usize = 2;

/// Files a call from each of your signees who asks out, from the evening of
/// `day` ([`SIGNEE_CALLS_A_NIGHT`] a night, from 8:30), and keeps their
/// names in the takeover.
fn signee_calls(w: &mut World, p: usize, day: Date) {
    let d = w.today;
    // Only a head coach's arrival runs it (`begin`), with this cycle's
    // class signed and signing day still ahead.
    if !crate::world::recruiting::signees_waiting(w, d) {
        return;
    }
    let seed = w.options.seed as u64 ^ (d.0 as u64) << 16 ^ 0xDEC0;
    let mut asks: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let pp = &w.people[i];
            matches!(pp.stage, Stage::HighSchool | Stage::PrepSchool)
                && pp.cal.signed.is_some_and(|x| x.program == p && !x.walk_on)
                && crate::world::recruiting::signee_asks(pp, p, d, seed)
        })
        .collect();
    asks.sort_by(|&a, &b| w.people[b].stars.cmp(&w.people[a].stars));
    let mut ids = Vec::new();
    let mut who = Vec::new();
    w.folk.hush = true;
    // Two calls a night, the rest on the nights after; what is left at the
    // last night before signing day all rings that night.
    let last = w.dates.signing_day.add(-1).max(day);
    let (mut night, mut on_night) = (day, 0usize);
    for &i in asks.iter() {
        if on_night == SIGNEE_CALLS_A_NIGHT && night < last {
            night = night.add(1);
            on_night = 0;
        }
        let id = w.people[i].player.id;
        let mut s =
            Scene::new(Kind::SigneeRelease, night, format!("{} asks to be let out of his signing", w.people[i].name));
        s.place = "A call, his family on the line".into();
        s.a = id as u64;
        s.team = Some(Team::College(p));
        s.minute = Some(20 * 60 + 30 + 30 * on_night as u16);
        on_night += 1;
        s.who.push(Who::Player(id));
        ids.push(scene::add(w, s));
        who.push(id);
    }
    w.folk.hush = false;
    // The calls go in among the meetings, by their hour.
    let Some(mut list) = w.folk.takeover.as_ref().map(|t| t.scenes.clone()) else { return };
    list.extend(ids);
    list.sort_by_key(|id| w.folk.scenes.iter().find(|s| s.id == *id).map(|s| (s.date, s.minute.unwrap_or(0))));
    if let Some(t) = w.folk.takeover.as_mut() {
        t.scenes = list;
        t.asked_out = who;
    }
}

/// Your December class as it stands: signed, asked out, signed to enroll
/// in January, and the commits still to sign. The class is the one
/// signing next, counted as every screen counts it (`counts::class`).
pub fn class_counts(w: &World, p: usize) -> (usize, usize, usize, usize) {
    let asked = w.folk.takeover.as_ref().map_or(0, |t| t.asked_out.len());
    let c = crate::world::counts::class(w, p, crate::world::recruiting::next_class(w));
    (c.signed() + c.enrolled(), asked, c.early, c.committed())
}

fn signee_of(w: &World, s: &Scene, p: usize) -> Option<usize> {
    let i = super::person(w, s.a as u32)?;
    w.people[i].cal.signed.is_some_and(|x| x.program == p).then_some(i)
}

fn signee_open(w: &mut World, s: &mut Scene, team: Team) {
    let Team::College(p) = team else {
        s.end();
        return;
    };
    let Some(i) = signee_of(w, s, p) else {
        s.narrate("By the time you called back, his signing was settled.");
        s.end();
        return;
    };
    let tie = crate::world::recruiting::signee_tie(&w.people[i], p, w.today);
    let pp = &w.people[i];
    let name = pp.name.clone();
    let first = name.split_whitespace().next().unwrap_or("He").to_string();
    let stars = crate::world::recruiting::recruiting_stars(pp);
    let signed = pp.cal.signed.map(|x| date_text(x.date)).unwrap_or_default();
    let others: Vec<String> =
        pp.cal.offers.iter().filter(|&&o| o != p).take(2).map(|&o| w.program_name(o).to_string()).collect();
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach).map(|o| {
        let n = &w.coaches[o].name;
        crate::world::names::surname_of(n).to_string()
    });
    s.narrate(format!(
        "{} calls with his family on the line: {}, {}, signed {} with the last staff.",
        player_link(w, i),
        pp.player.position.name(),
        "★".repeat(stars as usize),
        signed
    ));
    let line = match &old {
        Some(o) if tie >= 0.45 => format!(
            "Coach, nothing against you. I signed with Coach {o} and his staff, and they're gone. We want to look around again before February."
        ),
        Some(o) => format!(
            "Coach, I just want to be sure. Coach {o} is gone and everybody who recruited me with him. Can I look around before February?"
        ),
        None => "Coach, everybody who recruited me is gone. We want to look around again before February.".to_string(),
    };
    s.them(&first, line, None);
    let read = if tie >= 0.6 {
        "he means it; a plan might not be enough"
    } else if tie >= 0.35 {
        "he means it, but he'd listen to a plan"
    } else {
        "he's nervous more than gone; the right plan keeps him"
    };
    let tie_word = if tie >= 0.6 {
        "strong"
    } else if tie >= 0.35 {
        "real"
    } else {
        "thin"
    };
    s.narrate(format!(
        "His tie to the last staff: {tie_word}. {} Your staff's read: {read}.",
        if others.is_empty() {
            "Nobody else has called yet.".to_string()
        } else {
            format!("Who else is calling: {}.", others.join(", "))
        }
    ));
    s.pick(
        70,
        "Let him go, and wish him well.",
        "Respect",
        "warm",
        "His signing ends today; he can sign anywhere on signing day. Families talk: other signees hear you were fair.",
    );
    s.pick(
        71,
        "Ask him to visit before he decides.",
        "Pitch",
        "calm",
        "Your name, the plan for his position and the coach you hire for it, against his reasons. He may stay.",
    );
    s.pick(
        72,
        "Hold him to his signing.",
        "Hard line",
        "firm",
        "He enrolls, but he arrives trusting you little and leans toward the portal from his first fall.",
    );
}

fn signee_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let Team::College(p) = team else {
        s.end();
        return;
    };
    let Some(i) = signee_of(w, s, p) else {
        s.end();
        return;
    };
    let you = w.career.as_ref().map_or(0, |c| c.coach) as u32;
    let school = w.program_name(p).to_string();
    let name = w.people[i].name.clone();
    match code {
        70 => {
            crate::world::recruiting::release_signee(w, i, &school);
            classmates_hear(w, p, 0.03);
            s.outcome.push(format!("You let {name} out of his signing. The other families heard you were fair."));
        }
        71 => {
            super::talks::charge(w, 3.0);
            let tie = crate::world::recruiting::signee_tie(&w.people[i], p, w.today) as f32;
            let fit = w.folk.takeover.as_ref().map_or(0.0, |t| t.fit);
            let rec = w.your_measured().map_or(10.0, |a| a.relationships) as f32;
            let stars = crate::world::recruiting::recruiting_stars(&w.people[i]) as f32;
            let stay =
                (0.42 + 0.2 * fit + 0.02 * (rec - 10.0) - 0.35 * tie - 0.05 * (stars - 3.0)).clamp(0.08, 0.8) as f64;
            let roll = crate::world::season::key_uniform(w.options.seed as u64 ^ 0x5197, w.people[i].player.id as u64);
            if roll < stay {
                let pp = &mut w.people[i];
                pp.trust_in = you;
                pp.trust = 0.5;
                s.outcome.push(format!(
                    "{name} came in, heard the plan and stayed signed. His chance was about {:.0} in 100.",
                    stay * 100.0
                ));
            } else {
                crate::world::recruiting::release_signee(w, i, &school);
                classmates_hear(w, p, 0.02);
                s.outcome.push(format!(
                    "{name} visited, listened and still asked out; you let him go. His chance of staying was about {:.0} in 100.",
                    stay * 100.0
                ));
            }
        }
        _ => {
            let id = w.people[i].player.id;
            let pp = &mut w.people[i];
            pp.trust_in = you;
            pp.trust = 0.15;
            if let Some(t) = w.folk.takeover.as_mut() {
                t.held.push(id);
            }
            classmates_hear(w, p, -0.03);
            s.outcome.push(format!(
                "You held {name} to his signing. He'll enroll, but he doesn't trust you, and the other families noticed."
            ));
        }
    }
    s.end();
}

fn signee_hand(w: &mut World, s: &mut Scene, team: Team, who: &str) {
    let Team::College(p) = team else { return };
    let Some(i) = signee_of(w, s, p) else { return };
    let school = w.program_name(p).to_string();
    let name = w.people[i].name.clone();
    crate::world::recruiting::release_signee(w, i, &school);
    s.outcome.push(format!("{who} took the call and let {name} out of his signing, as schools usually do."));
}

/// The other signees hear how you handled one of theirs.
fn classmates_hear(w: &mut World, p: usize, by: f32) {
    let you = w.career.as_ref().map_or(0, |c| c.coach) as u32;
    for pp in w.people.iter_mut() {
        if matches!(pp.stage, Stage::HighSchool | Stage::PrepSchool) && pp.cal.signed.is_some_and(|x| x.program == p) {
            if pp.trust_in != you {
                pp.trust_in = you;
                pp.trust = 0.5;
            }
            pp.trust = (pp.trust + by).clamp(0.0, 1.0);
        }
    }
}

// ---------------------------------------------------------------------------
// Items 13-15: the boosters (the owner's family in the NFL).

fn booster_of(w: &World, s: &Scene, team: Team) -> Option<Cast> {
    let role = match (team, s.a) {
        (Team::Nfl(_), _) => Role::OwnerKin,
        (Team::High(_), 100) => Role::ClubPresident,
        _ => Role::Booster,
    };
    let slot = if s.a == 100 { 0 } else { s.a as u8 };
    cast::has(w, team, role).then(|| cast::get(w, CastRef::new(team, role, slot)))
}

/// A booster's meeting by his name, where you meet and who is there (set
/// when the meeting is filed, so the schedule names him).
fn booster_label(s: &mut Scene, team: Team, c: &cast::Cast) {
    if s.title.is_empty() {
        s.title = format!("Meeting {}", c.name);
    }
    if s.place.is_empty() {
        s.place = match team {
            Team::Nfl(_) => "The owner's box".into(),
            Team::High(_) if c.r.role == Role::ClubPresident => "The concession stand office".into(),
            Team::High(_) => {
                let p = Pro::of_she(c.she);
                format!(
                    "{} business, {}",
                    p.his_cap(),
                    p.say(c.booster.as_ref().map_or("in town", |b| b.business.as_str()))
                )
            }
            _ => format!("{}'s office downtown", c.last()),
        };
    }
    let who = Who::Cast(c.r.token());
    if !s.who.contains(&who) {
        s.who.push(who);
    }
}

fn booster_open(w: &mut World, s: &mut Scene, team: Team) {
    let Some(c) = booster_of(w, s, team) else {
        s.narrate("The meeting is off. An assistant calls to say it's travel.");
        s.end();
        return;
    };
    // The booster's own words: a woman reads she and her.
    let p = Pro::of_she(c.she);
    // His pass put to the test (talk facts lane L8).
    if super::backers::is_pass_test(s) {
        super::backers::pass_open(w, s, team, &c);
        return;
    }
    let Some(b) = c.booster.clone() else {
        s.end();
        return;
    };
    booster_label(s, team, &c);
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    let intro = match team {
        Team::Nfl(_) => format!(
            "{}, the {}. {}",
            c.link(),
            crate::text::lower(&c.title),
            "In the NFL there are no boosters: the owner listens to family and business partners."
        ),
        _ => {
            let given =
                if b.yearly > 0.0 { format!(" and gives about {} a year", money(b.yearly)) } else { String::new() };
            format!(
                "{} made {} money in {}. {} gave {}{given}. {} is close to {}.",
                c.link(),
                p.his(),
                p.say(&b.business),
                p.he_cap(),
                b.gift,
                upper_first(c.he()),
                b.close_to
            )
        }
    };
    s.narrate(intro);
    if b.loyal_old > 0.6
        && let Some(o) = old
    {
        s.narrate(format!(
            "{} was one of {}'s people. {}'ll judge you against him.",
            p.he_cap(),
            coach_link(w, o),
            p.he_cap()
        ));
    }
    let mut pen = scene::pen(w, s, 1);
    let spk = Speaker::cast(w, &c);
    let mut f = base_facts(w, team);
    f.set("name", c.first().to_string());
    let greet = pen.line(&["booster.greet", "?booster.small"], &spk, &f);
    if !greet.is_empty() {
        s.them(&c.name, greet, Some(booster_tell(&c)));
    }
    // His wants, one by one (item 14).
    let want = b.wants.first().copied();
    if let Some(wt) = want {
        f.set("want", wt.words());
        if let Some(h) = b.old_school {
            f.set("old_school", w.school_name(h).to_string());
        }
        // The coach he has followed for years, by name (Cain 2026-12-16: a
        // line pushed "a coach I've followed for years" with no man behind
        // it). A line that names his man reads these facts; with no man
        // that fits, only the lines that name nobody are said.
        let his = (wt == Want::SayInHires).then(|| super::backers::his_coach(w, &c)).flatten();
        if let Some((k, t)) = his {
            f.set("his_coach", w.coaches[k].name.clone());
            f.set(
                "coach_tie",
                match t {
                    super::backers::Tie::Coached(..) => "coached",
                    super::backers::Tie::Played => "played",
                    super::backers::Tie::State => "state",
                },
            );
            let hs =
                w.coaches[k].job.is_some_and(|j| matches!(j.employer, crate::world::coach::Employer::HighSchool(_)));
            f.set("coach_level", if hs { "hs" } else { "up" });
        }
        let line = pen.line(&[want_key(wt)], &spk, &f);
        let said = if line.is_empty() { want_fallback(w, wt, &b) } else { line };
        s.them(&c.name, said.clone(), None);
        s.c = 0;
        // The local kid he means, by name (talk facts lane L8: the promise
        // is held to his games).
        if wt == Want::SayOnPlayer
            && let Some(k) = super::backers::kid(w, team)
        {
            s.narrate(format!(
                "{} means {}, a {} from {} who hasn't been starting.",
                p.he_cap(),
                player_link(w, k),
                crate::text::lower(w.people[k].player.position.name()),
                facts::state_name(w.states.get(w.people[k].home_state).map_or("", |x| x.code.as_str()))
            ));
            s.c = w.people[k].player.id as i64 + 1;
        }
        // His man stays his (the card names him when you ask); the scene
        // says who he is when the line named him.
        if let Some((k, t)) = his {
            if said.contains(&w.coaches[k].name) {
                let (who, why) = super::backers::coach_words(w, k, t);
                let who = who.replacen(&w.coaches[k].name, &coach_link(w, k), 1);
                s.narrate(format!("{} means {who}: {}.", p.he_cap(), why.replace("in this state", "in the state")));
            }
            super::backers::named_coach(w, c.key(), k);
        }
        super::note(
            w,
            "boosters",
            format!("{}, booster", c.link()),
            format!("Wants {}.", wt.words()),
            Some(format!(
                "Gives {}; close to {}.",
                if b.yearly > 0.0 { money(b.yearly) + " a year" } else { format!("{} time", p.his()) },
                b.close_to
            )),
        );
    }
    pen.put(w);
    if let Some(wt) = want {
        add_want_picks(s, wt, p);
        if wt == Want::SayOnPlayer
            && let Some(k) = super::person(w, (s.c - 1).max(0) as u32).filter(|_| s.c > 0)
            && let Some(p) = s.picks.iter_mut().find(|p| p.code == 100)
        {
            let first = w.people[k].name.split_whitespace().next().unwrap_or("").to_string();
            p.label = format!("{first} will get a real look this season. You have my word.");
            p.hint = "Logged: he plays real snaps by the season's end, or it's broken.".into();
        }
    } else {
        s.pick(
            103,
            format!("Thank {} for everything {} {} for the program.", p.him(), p.he(), p.does()),
            "Praise",
            "warm",
            "Goodwill.",
        );
    }
}

fn booster_tell(c: &Cast) -> String {
    let tell = if c.meddling >= 14.0 {
        "He has a list in his jacket pocket. He doesn't take it out, but you can see it."
    } else if c.warmth >= 13.0 {
        "He laughs easily and asks about your family before football."
    } else if c.ego >= 14.0 {
        "His name is on two things you passed on the way in. He mentions both."
    } else {
        "He listens more than he talks."
    };
    Pro::of_she(c.she).say(tell)
}

fn want_key(wt: Want) -> &'static str {
    match wt {
        Want::BeatRival => "booster.want.rival",
        Want::Access => "booster.want.access",
        Want::SayInHires => "booster.want.hires",
        Want::SayOnPlayer => "booster.want.player",
        Want::NilDeals => "booster.want.nil",
        Want::Clean => "booster.want.clean",
        Want::Building => "booster.want.building",
        Want::OldSchool => "booster.want.oldschool",
        Want::WinNow => "booster.want.winnow",
    }
}

fn want_fallback(w: &World, wt: Want, b: &cast::BoosterInfo) -> String {
    match wt {
        Want::BeatRival => "I don't care what else happens. Beat them. Every year.".into(),
        Want::Access => "I've stood on that sideline for twenty years. I'd like to keep doing it.".into(),
        Want::SayInHires => "When you hire your coordinators, I'd like to meet them first.".into(),
        Want::SayOnPlayer => "There's a local kid I've watched since he was nine. He deserves a real look.".into(),
        Want::NilDeals => "My company wants players in its ads. That's real money, and it stays in the program.".into(),
        Want::Clean => "Win, sure. But I won't read about this program in the police blotter.".into(),
        Want::Building => "The next building has a name on it. I'd like it to be mine.".into(),
        Want::OldSchool => format!(
            "I went to {}. Their best kids deserve to hear from you before anybody else.",
            b.old_school.map_or("the high school down the road".to_string(), |h| w.school_name(h).to_string())
        ),
        Want::WinNow => "I'm not getting younger. I want to see us win while I can still enjoy it.".into(),
    }
}

fn add_want_picks(s: &mut Scene, wt: Want, p: Pro) {
    let from = s.picks.len();
    match wt {
        Want::Access => {
            s.pick(
                100,
                "You'll have your sideline pass, as long as I'm here.",
                "Promise",
                "warm",
                "He's happy; a promise logged. Keep it.",
            );
            s.pick(
                101,
                "The sideline is for the team. I'll find you a better seat.",
                "Tell it straight",
                "firm",
                "He respects it or he doesn't.",
            );
        }
        Want::SayInHires | Want::SayOnPlayer => {
            s.pick(
                100,
                "I'll keep you in the loop. You'll hear it from me first.",
                "Promise",
                "warm",
                "He feels heard; a promise you'll be asked to keep.",
            );
            s.pick(
                101,
                "Football decisions stay with me. That's not personal.",
                "Tell it straight",
                "firm",
                "Clean lines; a meddler takes it badly.",
            );
        }
        Want::NilDeals => {
            s.pick(
                100,
                "Let's set it up through the collective, properly.",
                "Promise",
                "warm",
                "NIL money for your players through his company.",
            );
            s.pick(
                101,
                "I'll send you the players who fit. Their call, not mine.",
                "Listen",
                "calm",
                "He'll take it, maybe.",
            );
        }
        Want::Clean => {
            s.pick(
                100,
                "Nobody here embarrasses this school. You have my word.",
                "Promise",
                "firm",
                "He's with you. Every arrest is now a broken promise.",
            );
            s.pick(
                101,
                "Kids make mistakes. I'll handle them right, not hide them.",
                "Tell it straight",
                "calm",
                "An honest answer; he decides what he thinks of it.",
            );
        }
        Want::Building => {
            s.pick(
                100,
                "When the new building comes, I'll tell the AD where my vote is.",
                "Promise",
                "warm",
                "He opens his checkbook a little wider.",
            );
            s.pick(
                101,
                "Buildings are the AD's call. I'll be glad to show you the plans.",
                "Listen",
                "calm",
                "Polite; no promise.",
            );
        }
        _ => {
            s.pick(
                100,
                "That's the plan. You'll see it this fall.",
                "Promise",
                "fiery",
                "He leaves fired up, and holds you to it.",
            );
            s.pick(
                101,
                "It's a process. Give us two years and judge us then.",
                "Tell it straight",
                "calm",
                "Some boosters respect patience; others hear excuses.",
            );
        }
    }
    s.pick(
        102,
        "Change the subject: ask about his business.",
        "Ask",
        "warm",
        "No promise either way; he likes being asked.",
    );
    // Every hint and label here is about the booster.
    if p != Pro::HE {
        for k in s.picks.iter_mut().skip(from) {
            k.label = p.say(&k.label);
            k.mv = p.say(&k.mv);
            k.hint = p.say(&k.hint);
        }
    }
}

fn booster_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let Some(c) = booster_of(w, s, team) else {
        s.end();
        return;
    };
    if super::backers::is_pass_test(s) {
        super::backers::pass_answer(w, s, team, &c, code);
        return;
    }
    let b = c.booster.clone().unwrap_or_default();
    let want = b.wants.first().copied();
    let meddler = Cast::z(c.meddling) as f32;
    let (dt, line, outcome) = match code {
        100 => {
            if let Some(wt) = want {
                super::talks::promise(
                    w,
                    super::talks::PromiseTo::Cast(c.r, c.term),
                    super::talks::PromiseKind::Booster(wt),
                    2,
                );
                if wt == Want::SayOnPlayer && s.c > 0 {
                    super::backers::promised_kid(w, c.key(), (s.c - 1) as u32);
                }
            }
            (
                0.15,
                "That's what I wanted to hear. You and I are going to get along.",
                format!("You promised {} {}.", c.name, want.map_or("your attention", |x| x.short())),
            )
        }
        101 => (
            -0.05 - 0.1 * meddler.max(0.0),
            "Fair enough. We'll see how it goes.",
            format!("You told {} no, politely.", c.name),
        ),
        102 => (
            0.04,
            "Thirty years of it. Let me tell you how I started.",
            format!("You let {} talk about {} business.", c.name, Pro::of_she(c.she).his()),
        ),
        _ => (0.06, "Glad to do it. Glad you're here.", format!("You thanked {}.", c.name)),
    };
    w.folk.mine.nudge(c.key(), dt);
    // His reply is who he is (talk facts item 16): his age, his temper and
    // his weight in the room, and what he asked for. The bank has the words;
    // today's fixed line stands until a part has a version he can say.
    let mut f = base_facts(w, team);
    f.set("name", c.first().to_string());
    f.set(
        "giver",
        if b.big {
            "big"
        } else if b.yearly > 0.0 {
            "small"
        } else {
            "none"
        },
    );
    if let Some(wt) = want {
        f.set("want", wt.words());
    }
    let key = match code {
        100 => "booster.reply.promise",
        101 => "booster.reply.straight",
        102 => "booster.reply.business",
        _ => "booster.reply.thanks",
    };
    let line = scene::bank_line(w, s, 2, key, &Speaker::cast(w, &c), &f, line);
    s.them(&c.name, line, None);
    if code == 100
        && want == Some(Want::NilDeals)
        && let Team::College(p) = team
    {
        w.programs[p].collective.budget += b.yearly * 0.15;
        crate::world::sports_act::gift(w, p);
    }
    s.outcome.push(outcome);
    s.end();
}

// ---------------------------------------------------------------------------
// Item 19: the beat reporters.

fn media_open(w: &mut World, s: &mut Scene, team: Team) {
    let comms =
        if cast::has(w, team, Role::Comms) { Some(cast::get(w, CastRef::new(team, Role::Comms, 0))) } else { None };
    let reporters = cast::all(w, team, Role::Reporter);
    match &comms {
        Some(c) => {
            s.who.push(Who::Cast(c.r.token()));
            s.narrate(format!(
                "{}, the {}, walks you through who covers the team.",
                c.link(),
                crate::text::lower(&c.title)
            ));
        }
        None => s.narrate("The athletic director tells you who covers the team.".to_string()),
    }
    let mut doc = Doc {
        title: "Who covers you".into(),
        note: "The reporters on your team, with what your communications people say about each.".into(),
        cols: vec![
            "Reporter".into(),
            "Outlet".into(),
            "Beat".into(),
            "Leaning".into(),
            "Sources".into(),
            "The word".into(),
        ],
        rows: Vec::new(),
    };
    for r in &reporters {
        let Some(info) = &r.reporter else { continue };
        let lean = match info.lean {
            l if l > 0.5 => "friendly",
            l if l > 0.1 => "fair",
            l if l > -0.3 => "tough",
            _ => "a critic",
        };
        // In the reporter's own words: "Careful: when she reports it".
        let word = Pro::of_she(r.she).say(if info.leaks {
            "Gets things from inside the building. Assume what you tell your staff reaches him."
        } else if info.accuracy > 0.85 {
            "Careful: when he reports it, it's true."
        } else if info.accuracy < 0.55 {
            "Runs with rumors. Half of it holds up."
        } else if info.national {
            "National: he calls when it's big."
        } else {
            "Straight shooter. Treat him fairly and he will too."
        });
        doc.rows.push(DocRow {
            pid: None,
            cells: vec![
                r.link(),
                info.outlet.clone(),
                r.title.split(',').next().unwrap_or("").to_string(),
                lean.into(),
                info.sources.join(", "),
                word.clone(),
            ],
        });
        super::note(w, "media", r.link(), format!("{}: {}", info.outlet, word), None);
    }
    s.docs.push(doc);
    s.pick(
        110,
        "Open door: practices open for twenty minutes, I return calls.",
        "Praise",
        "warm",
        "Reporters treat you softer; more gets out.",
    );
    s.pick(
        111,
        "Closed practices, injuries on the report only, nothing off the record.",
        "Tell it straight",
        "firm",
        "Less leaks; the coverage is harder on you.",
    );
    s.pick(
        112,
        "Fair to all, a little more for the beat writer who's straight with us.",
        "Give something",
        "calm",
        "The beat writer gets the scoops; the rest notice.",
    );
}

fn media_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    w.folk.media_policy = code as u8 - 110;
    w.folk.media_chosen = true;
    let reporters = cast::all(w, team, Role::Reporter);
    for r in &reporters {
        let d = match code {
            110 => 0.1,
            111 => -0.08,
            _ => {
                if r.r.slot == 0 {
                    0.12
                } else {
                    -0.02
                }
            }
        };
        w.folk.mine.nudge(r.key(), d);
    }
    s.outcome.push(
        match code {
            110 => "An open door with the press.",
            111 => "A closed shop with the press.",
            _ => "Fair to all, with the beat writer first.",
        }
        .into(),
    );
    s.end();
}

// ---------------------------------------------------------------------------
// Item 20: the program tour.

fn tour(w: &mut World, s: &mut Scene, team: Team) {
    let host = match team {
        Team::College(_) => cast::get(w, CastRef::new(team, Role::AthleticDirector, 0)),
        Team::Nfl(_) => cast::get(w, CastRef::new(team, Role::TeamPresident, 0)),
        Team::Other(_) => cast::get(w, CastRef::new(team, Role::Gm, 0)),
        Team::High(_) => cast::get(w, CastRef::new(team, Role::SchoolAd, 0)),
    };
    s.who.push(Who::Cast(host.r.token()));
    s.narrate(format!("{} gives you the tour, and the history with it.", host.link()));
    let seasons = facts::seasons(w, team, 5);
    let mut doc = Doc {
        title: "The last five seasons".into(),
        note: String::new(),
        cols: vec!["Season".into(), "Record".into(), "Head coach".into(), "".into()],
        rows: Vec::new(),
    };
    for se in &seasons {
        doc.rows.push(DocRow {
            pid: None,
            cells: vec![
                se.year.to_string(),
                format!("{}-{}", se.wins, se.losses),
                se.coach.map_or(String::new(), |c| coach_link(w, c)),
                se.note.clone(),
            ],
        });
    }
    s.docs.push(doc);
    let you = w.career.as_ref().map_or(0, |c| c.coach);
    if let Some((o, why, from, to)) = facts::predecessor(w, team, you) {
        let (wins, losses) = w.coaches[o]
            .history
            .iter()
            .rev()
            .find(|x| x.employer == team.employer())
            .map_or((0, 0), |x| (x.wins, x.losses));
        s.narrate(format!(
            "Your predecessor, {}, coached here from {from} to {to} and went {wins}-{losses}. {}.",
            coach_link(w, o),
            upper_first(facts::why_left(&why))
        ));
    }
    if let Some((r, game, a, b)) = facts::rival(w, team) {
        if a + b > 0 {
            s.narrate(format!(
                "The rival is {}: {game}. {} leads the series {}-{}.",
                r.link(w),
                if a >= b { team.name(w) } else { r.name(w) },
                a.max(b),
                a.min(b)
            ));
        } else {
            s.narrate(format!("The game people here care about most is against {}.", r.link(w)));
        }
    }
    s.narrate(facts::facilities_words(w, team));
    let mut money =
        Doc { title: "The money".into(), note: String::new(), cols: vec!["".into(), "".into()], rows: Vec::new() };
    for (k, v) in facts::money_words(w, team) {
        money.rows.push(DocRow { pid: None, cells: vec![k, v] });
    }
    s.docs.push(money);
    let fixtures = match team {
        Team::College(p) => w
            .college_fixtures(Some(p))
            .into_iter()
            .take(12)
            .map(|f| {
                let opp = if f.home == p { f.away } else { f.home };
                (f.date, format!("{} {}", f.versus(p), crate::world::folk::Team::College(opp).link(w)))
            })
            .collect::<Vec<_>>(),
        Team::Nfl(t) => w
            .nfl_fixtures(Some(t))
            .into_iter()
            .take(17)
            .filter_map(|f| {
                let opp = if f.home == t { f.away } else { f.home };
                Some((f.when?, format!("{} {}", f.versus(t), Team::Nfl(opp).link(w))))
            })
            .collect(),
        Team::High(h) => w
            .hs_fixtures(h)
            .into_iter()
            .take(10)
            .map(|f| {
                let opp = if f.home == h { f.away } else { f.home };
                (f.date, format!("{} {}", if f.home == h { "vs" } else { "at" }, Team::High(opp).link(w)))
            })
            .collect(),
        Team::Other(f) => crate::world::pro::other::fixtures(w, f)
            .into_iter()
            .map(|(d, o, home)| (d, format!("{} {}", if home { "vs" } else { "at" }, Team::Other(o).link(w))))
            .collect(),
    };
    if !fixtures.is_empty() {
        s.docs.push(Doc {
            title: "The schedule already set".into(),
            note: "Signed years ago; yours to play.".into(),
            cols: vec!["Date".into(), "Game".into()],
            rows: fixtures.into_iter().map(|(d, t)| DocRow { pid: None, cells: vec![date_text(d), t] }).collect(),
        });
    }
    s.pick(120, "Thank him for the tour.", "Praise", "warm", "Filed in the takeover file.");
}

// ---------------------------------------------------------------------------
// Item 21: the first weeks' plan.

fn plan(w: &mut World, s: &mut Scene, team: Team) {
    let host = match team {
        Team::College(_) if cast::has(w, team, Role::Ops) => Some(cast::get(w, CastRef::new(team, Role::Ops, 0))),
        Team::Nfl(_) => Some(cast::get(w, CastRef::new(team, Role::CapManager, 0))),
        Team::High(_) => Some(cast::get(w, CastRef::new(team, Role::SchoolAd, 0))),
        _ => None,
    };
    if let Some(h) = &host {
        s.who.push(Who::Cast(h.r.token()));
        s.narrate(format!("{} has the calendar up on the wall.", h.link()));
    }
    let due = facts::due(w, team);
    s.docs.push(Doc {
        title: "What's due".into(),
        note: "From now to fall camp.".into(),
        cols: vec!["Date".into(), "What".into()],
        rows: due.iter().map(|(d, t)| DocRow { pid: None, cells: vec![date_text(*d), t.clone()] }).collect(),
    });
    for (d, t) in due.iter().take(6) {
        super::note(
            w,
            "plan",
            host.as_ref().map_or("Your staff".into(), |h| h.link()),
            format!("{}: {t}", date_text(*d)),
            None,
        );
    }
    s.pick(130, "Put it on my calendar.", "Listen", "calm", "Your calendar has the dates.");
}

// ---------------------------------------------------------------------------
// Items 22 and 23: high school only.

fn parents_open(w: &mut World, s: &mut Scene, team: Team) {
    let roster = team.roster(w);
    let loud: Vec<usize> = roster
        .iter()
        .copied()
        .filter(|&i| w.people[i].family.parent_style == crate::world::background::ParentStyle::LoudAtGames)
        .collect();
    s.who.push(Who::Group("The parents".into()));
    s.narrate(format!(
        "About {} parents in the cafeteria, more than the team has players on some nights. The booster club set out cookies.",
        (roster.len() as f64 * 1.1).round()
    ));
    let mut pen = scene::pen(w, s, 1);
    let f = base_facts(w, team);
    // Your words answer the question he asks (`parents.a.playing_time`,
    // `data/lines/asked.txt`); his part's own questions keep the plain ones.
    let mut mine: [Option<String>; 3] = [None, None, None];
    if let Some(&i) = loud.first() {
        let spk = Speaker::parent(w, i);
        let asked = pen.ask("parents.playing_time", "parents.a.playing_time", &spk, &f);
        let you = Speaker::you(w);
        let angle = asked.as_ref().and_then(|x| x.1.clone());
        for (k, p) in ["0", "1", "2"].into_iter().enumerate() {
            mine[k] = pen.answer("parents.a.playing_time", angle.as_deref(), p, &you, &f);
        }
        let kid = w.people[i].name.split_whitespace().next().unwrap_or("").to_string();
        s.them(
            &format!("{}'s {}", kid, crate::world::pronoun::one_parent(w, i).0),
            asked.map_or_else(
                || "My son started two years for the last coach. Is that going to change?".to_string(),
                |x| x.0,
            ),
            Some("A few parents nod. They've been talking about this in the parking lot.".into()),
        );
    }
    pen.put(w);
    let [straight, praise, warn] = mine;
    s.pick(
        140,
        straight.unwrap_or_else(|| "Every position is open. The best player plays, and I'll tell your son why.".into()),
        "Tell them straight",
        "firm",
        "Fair-minded parents like it; the ones with starters worry.",
    );
    s.pick(
        141,
        praise.unwrap_or_else(|| "Your sons are in good hands. My door is open, any time.".into()),
        "Praise",
        "warm",
        "Parents warm to you; they'll use that door.",
    );
    s.pick(
        142,
        warn.unwrap_or_else(|| "Playing time is between me and the player. Not the parents.".into()),
        "Warn",
        "firm",
        "A line drawn; the loud ones go to the principal.",
    );
}

fn parents_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let roster = team.roster(w);
    let principal = cast::get(w, CastRef::new(team, Role::Principal, 0));
    let mut complaints = 0;
    for i in roster {
        let style = w.people[i].family.parent_style;
        let loud = style == crate::world::background::ParentStyle::LoudAtGames
            || style == crate::world::background::ParentStyle::SocialMedia;
        let d: f32 = match code {
            140 => {
                if loud {
                    -0.01
                } else {
                    0.03
                }
            }
            141 => 0.03,
            _ => {
                if loud {
                    -0.04
                } else {
                    0.0
                }
            }
        };
        let d = crate::world::ten::trust_won(w, d);
        let p = &mut w.people[i];
        p.trust = (p.trust + d).clamp(0.0, 1.0);
        if code == 142 && loud {
            complaints += 1;
        }
    }
    if complaints > 0 {
        w.folk.mine.nudge(principal.key(), -0.03 * (complaints as f32).min(4.0));
    }
    s.outcome.push(match code {
        140 => "You told the parents the best player plays.".to_string(),
        141 => "You opened your door to the parents.".to_string(),
        _ => format!("You drew a line with the parents. {complaints} of them called the principal by Friday."),
    });
    s.end();
}

fn feeder(w: &mut World, s: &mut Scene, team: Team) {
    let feeders = cast::all(w, team, Role::Feeder);
    let youth = cast::get(w, CastRef::new(team, Role::Youth, 0));
    s.who.push(Who::Group("The feeder coaches".into()));
    s.narrate(format!(
        "You drive the feeder schools with {}. {}",
        feeders.first().map_or("the athletic director".into(), |c| c.link()),
        "Middle school coaches know who's coming before anyone else does."
    ));
    // Who's coming up: the best eighth graders, by what the feeder coaches see.
    let Team::High(h) = team else {
        s.end();
        return;
    };
    let class = w.year + 4;
    let mut kids: Vec<usize> = w.high_schools[h].roster.clone();
    kids.retain(|&i| w.people[i].class_of >= class);
    let mut doc = Doc {
        title: "Who's coming up".into(),
        note: "What the middle school and youth league coaches told you.".into(),
        cols: vec!["Kid".into(), "Plays".into(), "What they say".into()],
        rows: Vec::new(),
    };
    for c in &feeders {
        let f = format!("{} of {}", c.title, c.r.slot + 1);
        let _ = f;
    }
    for &i in kids.iter().take(6) {
        let p = &w.people[i];
        let say = match p.player.body.height {
            ht if ht > 74.0 => "big already, and still growing",
            _ if p.player.personality.competitiveness >= 14.0 => "the toughest kid in the league",
            _ => "a good athlete who loves it",
        };
        doc.rows.push(DocRow {
            pid: Some(p.player.id),
            cells: vec![player_link(w, i), p.player.position.name().into(), say.into()],
        });
    }
    if doc.rows.is_empty() {
        s.narrate(format!(
            "{} runs the youth league; {} says next year's group is thin, and the one after it better.",
            youth.link(),
            Pro::of_she(youth.she).he()
        ));
    } else {
        s.docs.push(doc);
    }
    for c in &feeders {
        w.folk.mine.nudge(c.key(), 0.05);
    }
    w.folk.mine.nudge(youth.key(), 0.05);
    s.pick(
        150,
        "Offer to run a clinic for the youth coaches this summer.",
        "Give something",
        "warm",
        "Ties with the feeder coaches; a day of your summer.",
    );
    s.pick(151, "Thank them and ask for their film.", "Ask", "calm", "Filed.");
}

fn old_coach_open(w: &mut World, s: &mut Scene, team: Team) {
    let Some(o) = w.folk.takeover.as_ref().and_then(|t| t.old_coach) else {
        s.narrate("The old coach moved away. Nobody's teaching down the hall.");
        s.end();
        return;
    };
    s.who.push(Who::Coach(o));
    let name = w.coaches[o].name.clone();
    let temper = w.coaches[o].personality.temper;
    s.narrate(format!(
        "{} still teaches here. His coaching stipend wasn't renewed; his classroom is twenty steps from your office. Half the town still calls him Coach.",
        coach_link(w, o)
    ));
    let mut pen = scene::pen(w, s, 1);
    let spk = Speaker::coach(w, o);
    let f = base_facts(w, team);
    let line = pen.line(&["takeover.oldcoach.greet"], &spk, &f);
    pen.put(w);
    s.them(
        &name,
        if line.is_empty() { "Come on in. I figured you'd stop by eventually.".to_string() } else { line },
        Some(if temper >= 13.0 {
            "He doesn't get up from his desk.".into()
        } else {
            "He shakes your hand like he means it.".into()
        }),
    );
    s.pick(
        160,
        "Ask him to help with the program, any way he wants.",
        "Give something",
        "warm",
        "His people warm to you; he's around the program.",
    );
    s.pick(161, "Tell him you respect what he built and leave it there.", "Praise", "calm", "Polite distance.");
    s.pick(
        162,
        "Make clear it's your program now.",
        "Tell it straight",
        "firm",
        "A line drawn; his loyalists hear about it by dinner.",
    );
}

fn old_coach_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let Some(o) = w.folk.takeover.as_ref().and_then(|t| t.old_coach) else {
        s.end();
        return;
    };
    let d = match code {
        160 => 0.2,
        161 => 0.05,
        _ => -0.2,
    };
    w.folk.mine.nudge(super::coach_key(o), d);
    // His loyalists follow his lead (item 15).
    for role in [Role::Booster, Role::ClubPresident] {
        for c in cast::all(w, team, role) {
            if c.booster.as_ref().is_some_and(|b| b.loyal_old > 0.5) {
                w.folk.mine.nudge(c.key(), d * 0.5);
            }
        }
    }
    let name = w.coaches[o].name.clone();
    // He answers as the man he is (talk facts item 16): his age and his
    // temper. Today's fixed line stands until a part has a version he can say.
    let (key, line) = match code {
        160 => ("takeover.oldcoach.reply.help", "I'd like that. These kids matter to me."),
        161 => ("takeover.oldcoach.reply.respect", "Appreciate it. Good luck, Coach."),
        _ => ("takeover.oldcoach.reply.mine", "Understood. It's yours."),
    };
    let f = base_facts(w, team);
    let line = scene::bank_line(w, s, 2, key, &Speaker::coach(w, o), &f, line);
    s.them(&name, line, None);
    s.outcome.push(match code {
        160 => format!("You asked {name} to stay around the program."),
        161 => format!("You paid your respects to {name}."),
        _ => format!("You told {name} it's your program now."),
    });
    s.end();
}

// ---------------------------------------------------------------------------
// The NFL: the general manager.

fn gm_open(w: &mut World, s: &mut Scene, team: Team) {
    let gm = cast::get(w, CastRef::new(team, Role::Gm, 0));
    s.who.push(Who::Cast(gm.r.token()));
    let Team::Nfl(t) = team else {
        s.end();
        return;
    };
    let power = w.clubs.get(t).map(|c| c.office.power);
    let mode = w.clubs.get(t).map(|c| c.office.mode);
    s.narrate(format!(
        "{} has been the general manager since {}. {}",
        gm.link(),
        gm.since,
        match power {
            Some(crate::world::pro::office::Power::Coach) =>
                "Here the head coach has the final say on the roster, and he knows it came with your hire.",
            Some(crate::world::pro::office::Power::Owner) =>
                "The owner has the final say here, and both of you know it.",
            _ => "He has the final say on the roster; your say is your voice in the room.",
        }
    ));
    s.narrate(format!(
        "His read on the year: {}.",
        match mode {
            Some(crate::world::pro::office::Mode::Contend) => "the window is open; the owner wants to win now",
            Some(crate::world::pro::office::Mode::Rebuild) => "a rebuild: draft picks, young players and cap room",
            _ => "somewhere in between: compete and get younger",
        }
    ));
    // What you can say to him rests on who has the final say (talk facts
    // item 16): you can't ask for a say you already hold.
    let (say, need) = match power {
        Some(crate::world::pro::office::Power::Coach) => (
            "Tell him the final call on the 53 is yours, and you want him in the room.",
            "Tell him you'll lean on his board, and tell him what you need.",
        ),
        Some(crate::world::pro::office::Power::Owner) => (
            "Ask him to carry your view into the owner's room on every 53-man decision.",
            "Tell him you'll coach who the owner and he give you, and tell him what you need.",
        ),
        _ => (
            "Tell him you want a say on every 53-man decision.",
            "Tell him you'll coach who he gives you, and tell him what you need.",
        ),
    };
    s.pick(170, say, "Challenge", "firm", "He gives a little and remembers it.");
    s.pick(171, need, "Praise", "warm", "He trusts you; you live with his roster.");
    s.pick(172, "Ask him which three players he'd never trade.", "Ask", "calm", "You learn who he believes in.");
}

/// Who holds the final say on the roster at an NFL club, as the bank checks
/// it (`power=gm`).
fn power_key(p: Option<crate::world::pro::office::Power>) -> &'static str {
    match p {
        Some(crate::world::pro::office::Power::Coach) => "coach",
        Some(crate::world::pro::office::Power::Owner) => "owner",
        _ => "gm",
    }
}

fn gm_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let gm = cast::get(w, CastRef::new(team, Role::Gm, 0));
    let d = match code {
        170 => -0.08 + 0.1 * (1.0 - Cast::z(gm.ego).max(0.0) as f32),
        171 => 0.12,
        _ => 0.05,
    };
    w.folk.mine.nudge(gm.key(), d);
    // His reply fits the scene (talk facts item 16): it says who holds the
    // final say as the scene did, never the other way. Today's fixed line
    // stands only where it can't contradict that.
    let (power, mode) = match team {
        Team::Nfl(t) => w.clubs.get(t).map(|c| (c.office.power, c.office.mode)).unzip(),
        _ => (None, None),
    };
    let mut f = base_facts(w, team);
    f.set("power", power_key(power));
    f.set(
        "mode",
        match mode {
            Some(crate::world::pro::office::Mode::Contend) => "contend",
            Some(crate::world::pro::office::Mode::Rebuild) => "rebuild",
            _ => "middle",
        },
    );
    let (key, line) = match code {
        170 if power.is_none_or(|p| p == crate::world::pro::office::Power::Gm) => {
            ("gm.reply.say", "You'll be in the room. The decisions are mine; that's how the owner set it up.")
        }
        170 => ("gm.reply.say", "I'll be in the room, and I'll make my case."),
        171 => ("gm.reply.need", "That's how this works best. Tell me what you need and I'll go get it."),
        _ => ("gm.reply.never", "Ask me again after the draft. But you can guess the first one."),
    };
    let line = scene::bank_line(w, s, 2, key, &Speaker::cast(w, &gm), &f, line);
    s.them(&gm.name, line, None);
    s.outcome.push("You sat down with your general manager.".into());
    s.end();
}

// ---------------------------------------------------------------------------
// The takeover file and its check (items 2 and 3).

/// After spring ball, the takeover file's claims are checked against what
/// your own staff has now seen.
pub(crate) fn check_claims(w: &mut World) {
    let Some(t) = w.folk.takeover.as_ref() else { return };
    if t.checked {
        return;
    }
    let claims = t.claims.clone();
    for (who, id, sign) in claims {
        let Some(i) = super::person(w, id) else { continue };
        let p = &w.people[i];
        let held = matches!(p.last_role, Some(PlayingTime::Starter)) || p.cal.spring_notice;
        let text = if held == (sign > 0) {
            "It held up: he played like it this spring."
        } else {
            "It didn't hold up: he still looks like a backup."
        };
        let name = player_link(w, i);
        if let Some(e) = w.folk.log.iter_mut().find(|e| e.source.contains(&who) && e.text.contains(&name)) {
            e.check = Some(text.to_string());
        }
    }
    if let Some(t) = w.folk.takeover.as_mut() {
        t.checked = true;
    }
}

fn money(v: f64) -> String {
    crate::numbers::money_said(v)
}

/// The takeover's day: the spring check.
pub(crate) fn day(w: &mut World, d: Date) {
    window_day(w, d);
    if w.folk.takeover.as_ref().is_some_and(|t| !t.checked) && d == w.dates.spring_game.add(2) {
        check_claims(w);
    }
    let _ = Level::College;
    let _ = Pen::loose;
}
