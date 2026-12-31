//! The calm first month (delegation step 1; the counts, the owners and what
//! is proposed: `docs/design/calm-month.md`). A new college head coach was
//! stopped 55 times in his first two weeks at Arkansas (summer) and 67
//! times in January, because every man who thought of leaving had a meeting
//! of his own and everyone in town wanted the head coach. A real one meets
//! his coordinators, his captains, his team and the men he can lose; his
//! people take the rest and tell him.
//!
//! [`Pace`] is your choice at the start of a career and any day after it in
//! Settings. Calm (the default) changes your first [`MONTH`] days in a
//! college head job, by one rule read in one place ([`owner`]):
//!
//! - what only you can do stays yours and stops the day as it always did;
//! - the men who may leave are one page ([`page`]), and you pick the ones
//!   you see yourself; the rest talk with their position coaches;
//! - everything else is your staff's (`Scene::with_staff`): held on its own
//!   day by the man whose work it is, told to you in one note a day
//!   ([`settled`], the game crate's `lane_core/staff_note.rs`);
//! - nobody holds it against you that you haven't got to him yet
//!   ([`waits`]). What you do say still counts, both ways.
//!
//! Full plays the month as it was before the switch. Neither reads or moves
//! anything about how good a talk is.

use crate::calendar::{Date, date_text};
use crate::world::World;
use crate::world::front_office as fo;

use super::cast::{self, CastRef, Role};
use super::persona::Them;
use super::persona::coming::{Approach, Come};
use super::scene::{self, Kind, Scene};
use super::talks::{self, Subject};
use super::{Team, takeover};

/// How your first month in a new college job plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Pace {
    /// Your people take what is theirs and tell you once a day.
    #[default]
    Calm,
    /// Every meeting, call and letter comes to you.
    Full,
}

impl Pace {
    pub fn name(self) -> &'static str {
        match self {
            Pace::Calm => "calm",
            Pace::Full => "full",
        }
    }
    pub fn from_name(s: &str) -> Option<Pace> {
        [Pace::Calm, Pace::Full].into_iter().find(|p| p.name() == s)
    }
}

/// The days a new job gives you before anyone holds it against you that you
/// haven't got to him (Cain 2026-12-26: a grace month; the length proposed,
/// not confirmed).
pub const MONTH: i32 = 30;

/// How many of the men who may leave your staff would have you see
/// yourself (proposed, not confirmed: a head coach's own week holds four or
/// five).
pub const SEE_YOURSELF: usize = 5;

/// How long the note's lines are kept.
const KEPT_DAYS: i32 = 40;

/// What the calm month keeps with your save.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Calm {
    /// What your staff took off your desk, oldest first.
    pub settled: Vec<Settled>,
}

/// One thing your staff took off your desk.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Settled {
    pub date: Date,
    /// The meeting your staff held (0: it had none).
    pub scene: u32,
    /// In a line, with its links.
    pub line: String,
    /// The day's note that told you.
    pub told: Option<Date>,
}

/// Whose a meeting is in the calm month.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    You,
    /// A man who may leave: on the page, his position coach's unless you
    /// pick him.
    Page,
    Staff,
}

/// The switch as it stands (Calm with no career).
pub fn pace(w: &World) -> Pace {
    w.career.as_ref().map_or(Pace::Calm, |c| c.pace)
}

/// Whether today is in the calm first month of your college head job.
pub fn month(w: &World) -> bool {
    pace(w) == Pace::Calm && last_day(w).is_some_and(|d| w.today <= d)
}

/// The last day of your first month in the college head job you hold.
pub fn last_day(w: &World) -> Option<Date> {
    fo::program(w)?;
    Some(w.folk.mine.since?.add(MONTH - 1))
}

/// Whether nobody holds it against you today that you haven't got to him
/// yet: the costs of a meeting your staff took, an ask you left and a call
/// you didn't return read this.
pub fn waits(w: &World) -> bool {
    month(w)
}

/// The day a calm first month ends, from which someone's wait counts (None
/// in a month played in full).
pub(crate) fn counts_from(w: &World) -> Option<Date> {
    (pace(w) == Pace::Calm).then(|| last_day(w)).flatten()
}

/// A cost of keeping someone waiting: `cost` as it is, or nothing in the
/// calm month.
pub(crate) fn waiting_cost(w: &World, cost: f32) -> f32 {
    if waits(w) { 0.0 } else { cost }
}

/// Whose `s` is, by what it is (the owner table in the design).
pub(crate) fn owner(w: &World, s: &Scene) -> Owner {
    match s.kind {
        // He may leave: never lost, never one meeting a man.
        Kind::OneOnOne if is_leaver(s) => Owner::Page,
        // A family that calls about their son's place has his position
        // coach; one you called back is your call.
        Kind::ParentCall if !matches!(s.c, talks::PARENT_CALL_BACK | talks::PARENT_PAY_BACK) => Owner::Staff,
        _ if !s.stops => Owner::You,
        // The welcome's files and rounds.
        Kind::HireReaction | Kind::Trainer | Kind::Academic | Kind::Tour | Kind::Plan | Kind::Media => Owner::Staff,
        Kind::Recruiting => Owner::Staff,
        // The program's biggest donor sits down with you; the others start
        // with your office.
        Kind::Booster if s.team == Team::seat(w) && s.a < 100 && biggest_donor(w) != Some(s.a) => Owner::Staff,
        // An interim's first day is his staff's and his players': the school
        // reads a statement, and the coordinators have their rooms.
        Kind::PressIntro if interim(w) => Owner::Staff,
        Kind::Holdover if s.a == u64::MAX && interim(w) => Owner::Staff,
        _ => Owner::You,
    }
}

fn interim(w: &World) -> bool {
    w.career.as_ref().is_some_and(|c| crate::world::staff::interim::is_interim(w, c.coach))
}

/// A stay-or-go talk he asked for himself.
fn is_leaver(s: &Scene) -> bool {
    s.b == Subject::Future as u64 && crate::world::portal_day::is_asked(s)
}

/// The booster slot of the program's biggest donor.
fn biggest_donor(w: &World) -> Option<u64> {
    let team = Team::seat(w)?;
    let give = |k: u8| {
        let c = cast::get(w, CastRef::new(team, Role::Booster, k));
        c.booster.as_ref().map_or((false, 0), |b| (b.big, b.yearly as i64))
    };
    (0..cast::slots(w, team, Role::Booster).min(5)).max_by_key(|&k| (give(k), std::cmp::Reverse(k))).map(|k| k as u64)
}

/// A new meeting of yours as the calm month files it, before it is on the
/// calendar: your staff's and the page's don't stop the day and write no
/// letter. Whether it still writes one.
pub(crate) fn file(w: &World, s: &mut Scene, letter: bool) -> bool {
    if !month(w) || s.opened || s.done || s.with_staff {
        return letter && !s.with_staff;
    }
    match owner(w, s) {
        Owner::You => {
            // The welcome's list of who might leave is the first page.
            if s.kind == Kind::FlightRisks && s.b != PAGE {
                s.b = PAGE;
                s.c = WELCOME;
            }
            letter
        }
        Owner::Page | Owner::Staff => {
            s.stops = false;
            s.with_staff = true;
            false
        }
    }
}

/// You take a meeting your staff had: it stops the day again.
pub(crate) fn yours(w: &mut World, id: u32) {
    let Some(s) = w.folk.scenes.iter_mut().find(|s| s.id == id && s.with_staff && !s.done) else { return };
    s.with_staff = false;
    s.stops = true;
    let (date, minute) = (s.date, s.minute);
    scene::reschedule(w, id, date, minute);
}

/// Turns the switch, any day: the meetings still ahead of you are sorted
/// again by it. Turned to Full, what your staff had comes back to you.
pub fn set(w: &mut World, to: Pace) {
    let Some(c) = w.career.as_mut() else { return };
    c.pace = to;
    if month(w) {
        let ahead: Vec<u32> = w
            .folk
            .scenes
            .iter()
            .filter(|s| !s.done && !s.opened && !s.with_staff && s.date >= w.today)
            .map(|s| s.id)
            .collect();
        let mut leavers = false;
        for id in ahead {
            let Some(was) = w.folk.scenes.iter().find(|s| s.id == id).cloned() else { continue };
            let mut s = was.clone();
            file(w, &mut s, false);
            if s.with_staff {
                scene::off_calendar(w, &was);
                leavers |= is_leaver(&s);
            }
            if let Some(slot) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                *slot = s;
            }
        }
        if leavers {
            page(w);
        }
    } else {
        let theirs: Vec<u32> = w.folk.scenes.iter().filter(|s| s.with_staff && !s.done).map(|s| s.id).collect();
        for id in theirs {
            yours(w, id);
        }
        // The welcome's list is the plain meeting again; a page about men
        // who now each have their meeting has nothing left to ask.
        let pages: Vec<(u32, bool)> =
            w.folk.scenes.iter().filter(|s| !s.done && is_page(s)).map(|s| (s.id, s.c == WELCOME)).collect();
        for (id, welcome) in pages {
            if welcome {
                if let Some(s) = w.folk.scenes.iter_mut().find(|s| s.id == id) {
                    s.b = 0;
                    s.c = 0;
                }
            } else {
                scene::leave(w, id, |_, s| s.outcome.push("Each of them has his own talk with you.".into()));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The note's lines.

/// Your staff held a meeting that was theirs: its line for the day's note.
pub(crate) fn held(w: &mut World, s: &Scene) {
    let title = super::plain(&s.title);
    let link = |t: &str| format!("[[s:people_scene?id={}|{t}]]", s.id);
    // It came to nothing before anyone had it (he signed that morning).
    if s.handed.as_deref() == Some("nobody") {
        return;
    }
    let who = s.handed.clone().unwrap_or_else(|| "your staff".into());
    let up = crate::text::upper_first(&who);
    let line = match s.kind {
        Kind::OneOnOne => {
            let him = super::person(w, s.a as u32).map_or_else(|| title.clone(), |i| super::player_link(w, i));
            let day = crate::world::recruiting::intent_days(w, s.a as u32)
                .map(|x| format!(" He decides on {}.", date_text(x.1)))
                .unwrap_or_default();
            let by = super::person(w, s.a as u32)
                .and_then(|i| talks::position_coach_now(w, i))
                .map_or(up, |c| super::coach_link(w, c));
            if s.b == Subject::Future as u64 {
                format!("{by} had {him}'s {}.{day}", link("talk about leaving"))
            } else {
                format!("{by} had {him}'s {}.", link("talk about his snaps"))
            }
        }
        Kind::Booster => {
            let name = title.strip_prefix("Meeting ").unwrap_or(&title).to_string();
            format!("{up} had the {} with {name}.", link("first meeting"))
        }
        Kind::PressIntro => format!("The school read a {} for you.", link("statement")),
        Kind::Holdover => format!("Your coordinators met with {}.", link("the position coaches")),
        Kind::Recruiting => format!("{up} called your {}.", link("commits who wobble")),
        Kind::ParentCall => {
            let him = super::person(w, s.a as u32).map_or_else(|| title.clone(), |i| super::player_link(w, i));
            format!("{him}'s family {}. {up} called them back.", link("called"))
        }
        Kind::RecruitCall => {
            let him = super::person(w, s.a as u32).map_or_else(|| title.clone(), |i| super::player_link(w, i));
            format!("{him} {} about another school's offer. {up} talked to him.", link("called"))
        }
        Kind::HireReaction => format!("{up} has the {} for you.", link("papers on your hire")),
        Kind::Trainer => format!("{up} has {} for you.", link("the trainer's report")),
        Kind::Academic => format!("{up} has {} for you.", link("the grades and conduct report")),
        Kind::Tour => format!("{up} has the {} for you.", link("notes on the building and the town")),
        Kind::Plan => format!("{up} set {}.", link("the first weeks' plan")),
        Kind::Media => format!("{up} met {} for you.", link("the beat reporters")),
        _ => format!("{up} took {}.", link(&crate::text::lower_first(&title))),
    };
    let date = s.date;
    settled(w, date, s.id, line);
}

/// Keeps a line for the day's note.
pub(crate) fn settled(w: &mut World, date: Date, scene: u32, line: String) {
    let today = w.today;
    let v = &mut w.folk.calm.settled;
    v.retain(|x| x.date.days_to(today) <= KEPT_DAYS);
    v.push(Settled { date, scene, line, told: None });
}

/// Who writes the day's note: your chief of staff, or the man who runs the
/// football office. His name and title.
pub fn writer(w: &World) -> (String, String) {
    let Some(team) = Team::seat(w) else { return ("The football office".into(), "Staff".into()) };
    [Role::ChiefOfStaff, Role::Ops]
        .into_iter()
        .find(|&r| cast::has(w, team, r))
        .map(|r| cast::get(w, CastRef::new(team, r, 0)))
        .map_or_else(|| ("The football office".into(), "Staff".into()), |c| (c.name, c.title))
}

// ---------------------------------------------------------------------------
// People who come to you about something your staff can answer.

/// Whether your staff answers this ask in the calm month: his snaps (his
/// position coach), his family about his playing time (the same man), a
/// recruit with a rival's offer whose decision isn't near (the coach who
/// recruits him), money (your front office).
pub(crate) fn takes(w: &World, a: &Approach) -> bool {
    month(w) && !a.urgent && matches!(a.why, Come::Snaps | Come::ParentTime | Come::RivalOffer | Come::Pay)
}

/// Your staff answers an ask that isn't urgent: the meeting it takes, on
/// the calendar for today, or 0 when a word was enough (money waits until
/// you have been through the roster). None: it stays yours.
pub(crate) fn answers(w: &mut World, a: &Approach) -> Option<u32> {
    if !takes(w, a) {
        return None;
    }
    let team = Team::seat(w)?;
    let i = super::person(w, a.about)?;
    let name = w.people[i].name.clone();
    let mut s = match a.why {
        Come::Pay => {
            let who = match a.who {
                Them::Agent(_) => format!("{}'s agent", super::player_link(w, i)),
                Them::Kin(..) => format!("{}'s family", super::player_link(w, i)),
                _ => super::player_link(w, i),
            };
            let by = crate::text::upper_first(&takeover::staff_hand(w, team, Kind::SigneeRelease));
            let line =
                format!("{by} heard from {who} about more money. It keeps until you have been through the roster.");
            let today = w.today;
            settled(w, today, 0, line);
            return Some(0);
        }
        Come::Snaps => {
            let mut s = Scene::new(Kind::OneOnOne, w.today, format!("{name} wants to talk about his snaps"));
            s.b = talks::Topic::Subject(Subject::Role).code();
            s.place = "The position room".into();
            s.his_ask = true;
            s
        }
        Come::ParentTime => {
            let mut s = Scene::new(Kind::ParentCall, w.today, format!("{name}'s family calls"));
            s.place = "On the phone".into();
            s
        }
        Come::RivalOffer => {
            let Team::College(p) = team else { return None };
            super::dialogue::caller(w, i, p).filter(|&c| Some(c) != w.career.as_ref().map(|x| x.coach))?;
            let mut s = Scene::new(Kind::RecruitCall, w.today, format!("{name} calls"));
            s.b = p as u64;
            s
        }
        _ => return None,
    };
    s.a = a.about as u64;
    s.stops = false;
    s.with_staff = true;
    s.who = vec![scene::Who::Player(a.about)];
    Some(scene::add_taken(w, s))
}

// ---------------------------------------------------------------------------
// The page of the men who may leave.

/// `Scene.b` of a "Who might leave" meeting that is the calm month's page.
pub const PAGE: u64 = 1;
/// `Scene.c` of the welcome's page: it holds your staff's list of the men
/// who could leave beside the ones who asked.
pub const WELCOME: i64 = 1;

pub fn is_page(s: &Scene) -> bool {
    s.kind == Kind::FlightRisks && s.b == PAGE
}

/// A man on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct Man {
    pub id: u32,
    /// He asked to see you: the day of his talk and the day he decides.
    /// None: your staff thinks he could leave.
    pub asked: Option<(Date, Date)>,
    /// You see him yourself already.
    pub yours: bool,
    /// Why your staff has him on its list (a man who hasn't asked).
    pub why: String,
    /// Your staff would have you see him yourself.
    pub see: bool,
}

/// The open page takes the men who asked today; without one, today gets
/// one (tomorrow, when today's is done: one page a day). Called as each
/// asks.
pub(crate) fn page(w: &mut World) {
    if w.folk.scenes.iter().any(|s| is_page(s) && !s.done && s.date <= w.today) {
        return;
    }
    let today = w.today;
    let had = w.folk.scenes.iter().any(|s| is_page(s) && s.date == today);
    let day = today.add(had as i32);
    // A page of a later day (the welcome's) that would come in time.
    if w.folk.scenes.iter().any(|s| is_page(s) && !s.done && s.date <= day) {
        return;
    }
    let mut s = Scene::new(Kind::FlightRisks, day, "Who may leave");
    s.b = PAGE;
    s.place = "Your office".into();
    scene::add_listed(w, s);
}

/// The men on a page, the ones who asked first, best first by what they
/// mean to the team.
pub fn men(w: &World, s: &Scene) -> Vec<Man> {
    let mut v: Vec<Man> = Vec::new();
    for i in crate::world::portal_day::asked(w) {
        let id = w.people[i].player.id;
        let Some(talk) = crate::world::portal_day::talk_of(w, id) else { continue };
        if talk.opened {
            continue;
        }
        v.push(Man {
            id,
            asked: crate::world::recruiting::intent_days(w, id),
            yours: !talk.with_staff,
            why: String::new(),
            see: false,
        });
    }
    if s.c == WELCOME
        && let Some(team) = s.team
    {
        for (i, _, why) in takeover::risk_list(w, team) {
            let id = w.people[i].player.id;
            if !v.iter().any(|m| m.id == id) {
                v.push(Man { id, asked: None, yours: false, why, see: false });
            }
        }
    }
    // Your staff would have you see the men who play, the ones who asked
    // first.
    let mut n = v.iter().filter(|m| m.yours).count();
    for m in v.iter_mut().filter(|m| !m.yours) {
        let plays = super::person(w, m.id).is_some_and(|i| crate::world::portal_day::worth(w, i).0 <= 1);
        if plays && n < SEE_YOURSELF {
            m.see = true;
            n += 1;
        }
    }
    v
}

/// Your answer to the page: the men you see yourself (each talk is on your
/// calendar on its day), the men you let go, and every other man his
/// position coach's.
pub fn decide(w: &mut World, id: u32, see: &[u32], go: &[u32]) -> Result<String, String> {
    let s = w.folk.scenes.iter().find(|s| s.id == id && is_page(s)).cloned().ok_or("No such page.")?;
    if s.done {
        return Err("That page is done.".into());
    }
    if s.date > w.today {
        return Err("Your staff has the list ready that morning.".into());
    }
    let list = men(w, &s);
    if let Some(x) = see.iter().chain(go).find(|x| !list.iter().any(|m| m.id == **x)) {
        let name = super::person(w, *x).map_or_else(|| "He".to_string(), |i| w.people[i].name.clone());
        return Err(format!("{name} isn't on the list any more."));
    }
    if go.iter().any(|x| see.contains(x) || list.iter().any(|m| m.id == *x && m.asked.is_none())) {
        return Err("You can only let a man go who asked to leave.".into());
    }
    let team = s.team.or(Team::seat(w)).ok_or("No team.")?;
    let (mut seen, mut gone, mut coaches) = (0, 0, 0);
    let mut booked = 0;
    for m in &list {
        if see.contains(&m.id) {
            seen += 1;
            match crate::world::portal_day::talk_of(w, m.id).map(|t| t.id) {
                Some(t) if m.asked.is_some() => yours(w, t),
                _ => {
                    takeover::risk_talk(w, team, booked, m.id, &m.why);
                    booked += 1;
                }
            }
        } else if go.contains(&m.id) {
            crate::world::portal_day::let_go(w, m.id)?;
            gone += 1;
        } else {
            coaches += 1;
            if m.asked.is_none() {
                if let Some(i) = super::person(w, m.id) {
                    takeover::position_coach_word(w, i);
                }
            } else if m.yours
                && let Some(t) = crate::world::portal_day::talk_of(w, m.id).cloned()
            {
                // You had picked him before and gave him back.
                scene::off_calendar(w, &t);
                if let Some(x) = w.folk.scenes.iter_mut().find(|x| x.id == t.id) {
                    x.stops = false;
                    x.with_staff = true;
                }
            }
        }
    }
    let men_of = |n: usize| if n == 1 { "1 man".to_string() } else { format!("{n} men") };
    let mut say = Vec::new();
    if seen > 0 {
        say.push(format!("You see {} yourself; each talk is on your calendar.", men_of(seen)));
    }
    if coaches > 0 {
        say.push(format!("The position coaches have {}.", men_of(coaches)));
    }
    if gone > 0 {
        say.push(format!("You won't stand in the way of {}.", men_of(gone)));
    }
    if say.is_empty() {
        say.push("Nobody was left on the list.".into());
    }
    let text = say.join(" ");
    let out = text.clone();
    scene::leave(w, id, |_, s| {
        s.opened = true;
        s.outcome.push(out);
    });
    Ok(text)
}
