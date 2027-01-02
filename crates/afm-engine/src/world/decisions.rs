//! What needs you: one list of every open decision at your seat (the
//! seed 402 sanity check, lane T1). Each entry says what it is, by when,
//! and what happens if you don't make it.
//!
//! Before this list, four places each kept their own "needs you": the
//! meetings that wait (`folk::scene::waiting`, the only one Continue read),
//! the letters with an answer-by day (the game crate's inbox, which the
//! clock never saw), the calendar's lines that wait on your call (the
//! pinned row) and the stories you decide (This week's badge). Holiday
//! mode read none of them, so a deadline of yours could pass while you
//! were away and only show afterwards (July 1's NIL payday with players
//! who had no deal). Every reader now reads this list: Continue's hold,
//! holiday mode's return, the pinned row, the inbox's "Needs you" and
//! Home.
//!
//! It is read, never stored: each entry is worked out from the store that
//! owns it (a scene, a letter, a calendar line, a story, your NIL desk), so
//! an entry closes the moment its store does.

use super::World;
use super::clock::hour;
use super::desk::{self, Mail};
use super::folk::scene::{self, Kind as SceneKind, Scene};
use crate::calendar::{Date, Event, Moment, zone};

/// Where a decision lives, so a screen can open it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// A meeting or call (scene id).
    Meeting(u32),
    /// A letter on your desk (mail id).
    Mail(u64),
    /// A calendar line that waits on your call: its day and its place in
    /// that day's list.
    Posted(Date, u16),
    /// A story you decide (story id).
    Story(u32),
    /// July 1's NIL payday with players on your roster who have no deal.
    NilPayday,
    /// A recruit whose yes waits for a place in your class (player id).
    ClassPlace(u32),
    /// Your class over its places: the commitments it has no place for
    /// (hands-on J16), one entry for all of them.
    ClassOver,
    /// Your roster over the limit it must meet before your first game
    /// (`under_limit::over`).
    RosterOver,
    /// The deal your own team has put in front of you
    /// (`front_office::your_deal`, `Mine::home`).
    YourDeal,
    /// A job offered to you, by its team (`folk::Team::key`).
    JobOffer(u64),
    /// A coach you sent has texted you (`front_office::errands`, its id).
    Errand(u32),
}

/// One open decision.
#[derive(Clone, Debug)]
pub struct Decision {
    pub source: Source,
    /// The kind in a word or two, for a row's small line.
    pub kind: &'static str,
    /// What it is, in plain words (no link markup).
    pub what: String,
    /// The day it opened (it came in, was set, was posted).
    pub since: Date,
    /// The Eastern moment it lapses. None: nothing ends it but you (or the
    /// letter clearing from the inbox).
    pub by: Option<Moment>,
    /// What happens if you don't make it, in words.
    pub if_not: String,
    /// What leaving it costs you, in words, when the cost is fixed: the
    /// bars of a meeting's standard or skip ("Each beat writer's trust
    /// drops."); empty when a man on your staff takes it, whose result his
    /// rating sizes, and when `if_not` already says it.
    pub cost: String,
    /// Continue can't play past it: a meeting whose hour has come, until
    /// you hold it or hand it on.
    pub holds: bool,
    /// Letting it lapse changes something and nobody makes it for you:
    /// holiday mode comes back for it on its day.
    pub costs: bool,
}

/// How long before July 1 the NIL payday goes on the list when players
/// have no deal (Claude's pick, Cain's to change: a month, so the June
/// holiday comes back for it and the desk has time).
pub const NIL_AHEAD: i32 = 30;

/// The kind of an arrest your staff holds the man for while your ruling
/// waits (hands-on J19): the first of your open decisions.
pub const RULING_WAITS: &str = "A ruling waits for you";

/// How far back a calendar line with no day of its own stays open: the
/// pinned row's two weeks.
const POSTED_BACK: i32 = 14;

/// How far back a calendar line with a day of its own is looked for.
const DUE_BACK: i32 = 60;

/// Every open decision at your seat: an arrest ruling your staff holds the
/// man for first (J19), then the meetings that hold Continue, then by the
/// moment each lapses (soonest first), then the ones
/// with no day, newest first. Empty without a career.
pub fn open(w: &World) -> Vec<Decision> {
    if w.career.is_none() {
        return Vec::new();
    }
    let mut v = Vec::new();
    meetings(w, &mut v);
    install_ahead(w, &mut v);
    letters(w, &mut v);
    posted(w, &mut v);
    stories(w, &mut v);
    nil_payday(w, &mut v);
    class_places(w, &mut v);
    class_over(w, &mut v);
    roster_over(w, &mut v);
    your_deals(w, &mut v);
    texts(w, &mut v);
    if let Some(c) = &w.career
        && !c.dismissed.is_empty()
    {
        v.retain(|d| dismissed_key(d).is_none_or(|k| !c.dismissed.contains(&k)));
    }
    v.sort_by(|a, b| {
        let held = |d: &Decision| d.kind == RULING_WAITS;
        held(b).cmp(&held(a)).then_with(|| b.holds.cmp(&a.holds)).then_with(|| match (a.by, b.by) {
            // Two due together: the one that costs you something first.
            (Some(x), Some(y)) => x.cmp(&y).then_with(|| b.costs.cmp(&a.costs)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => b.since.cmp(&a.since),
        })
    });
    v
}

/// How long a dismissed entry is kept (`dismiss`): past it, its kind and id
/// have long since closed or opened again under a new day.
const DISMISSED_KEPT: i32 = 400;

/// The key a dismissed entry is kept under: its kind, its id and the day it
/// opened. None for the three kinds whose own store closes them (a meeting,
/// handed on; a calendar line, which stops waiting; a coach's text, a No).
fn dismissed_key(d: &Decision) -> Option<(u8, u64, Date)> {
    let (k, id) = match d.source {
        Source::Meeting(_) | Source::Posted(..) | Source::Errand(_) => return None,
        Source::Mail(id) => (1, id),
        Source::Story(id) => (2, id as u64),
        Source::NilPayday => (3, 0),
        Source::ClassPlace(id) => (4, id as u64),
        Source::ClassOver => (5, 0),
        Source::RosterOver => (6, 0),
        Source::YourDeal => (7, 0),
        Source::JobOffer(team) => (8, team),
    };
    Some((k, id, d.since))
}

/// Takes one entry off what needs you (thread "Clear stale after-talk
/// markers", 2026-12-16, Cain: "i want a ability to remove markers"; "i
/// want to be able to dismiss every meeting"). What leaving it does is
/// what its row already says (`if_not`), now rather than later:
///
/// - a meeting is handed on, as Continue's hand-off would, and the man
///   who takes it plays it his way (`scene::hand_with`);
/// - a calendar line that waits on your call (a "still your call" after a
///   talk) stops waiting and stays on the calendar as what happened;
/// - a letter, a story, the NIL payday or your class's places leave the
///   list and lapse as their rows say, with nobody bringing them back to
///   you (holiday mode included). A new one of the same kind comes back.
///
/// Returns what happened, in words. Proposed, not confirmed.
pub fn dismiss(w: &mut World, source: Source) -> Result<String, String> {
    let d = open(w).into_iter().find(|d| d.source == source).ok_or("That no longer waits on you.")?;
    match source {
        Source::Meeting(id) => {
            scene::hand_with(w, id, None)?;
            Ok(format!("Handed on: {}.", d.what))
        }
        Source::Posted(day, k) => {
            let e = w.calendar.events.get_mut(&day).and_then(|evs| evs.get_mut(k as usize)).ok_or("No such line.")?;
            e.needs_decision = false;
            Ok(format!("Dismissed: {}.", d.what))
        }
        // A No, and he comes home.
        Source::Errand(id) => super::front_office::errands::bring_home(w, id),
        _ => {
            let key = dismissed_key(&d).ok_or("That can't be dismissed.")?;
            let today = w.today;
            let c = w.career.as_mut().ok_or("No career.")?;
            c.dismissed.retain(|&(_, _, since)| since.days_to(today) <= DISMISSED_KEPT);
            c.dismissed.push(key);
            Ok(format!("Dismissed: {}.", d.what))
        }
    }
}

/// The meetings Continue can't play past, in the order they came (their
/// scene ids): the list's `holds` entries.
pub fn holding(w: &World) -> Vec<u32> {
    scene::waiting(w).iter().map(|s| s.id).collect()
}

/// The first decision that costs something and lapses after now and by
/// `before`, among the ones not in `seen`: holiday mode comes back for it
/// (`clock::holiday_to_with`).
pub fn lapsing(w: &World, seen: &[Source], before: Moment) -> Option<Decision> {
    let now = w.now();
    open(w).into_iter().find(|d| d.costs && !seen.contains(&d.source) && d.by.is_some_and(|b| b > now && b <= before))
}

/// The open decisions "Finish the day" passes: each one that lapses after
/// now and by where it stands (`clock::finish_day_stands`: tomorrow's first
/// stop, or the morning after your game). The live game's button plays that
/// far, so it names these first (the big-actions confirm, lane T5) and the
/// final whistle's screen lists them: the postgame press conference, a
/// meeting of tonight, a letter or a calendar call due today. Each lapses
/// as its `if_not` says.
pub fn tonight(w: &World) -> Vec<Decision> {
    let now = w.now();
    let end = super::clock::finish_day_stands(w);
    open(w).into_iter().filter(|d| d.by.is_some_and(|b| b > now && b <= end)).collect()
}

/// Whether a letter waits on you (the inbox's "Needs you"): unanswered,
/// and either a letter about a meeting of today or before that is still
/// open (one set for a later day waits on you from its day), or one with
/// answers whose day to answer by has not passed, or, with no such day,
/// one with an answer that does something to people (a call, a note, a
/// vote). An answer that only files the reply or adds names to your list
/// is not a need. Once its day has passed, what happens without you has
/// happened, so it no longer waits (before, a letter with an acting
/// answer stayed "Needs you" after its day: the lesson letter still open a
/// week on).
pub fn mail_open(w: &World, m: &Mail) -> bool {
    // A letter filed under a job you left is there to read, not to answer
    // (`Mail::job`).
    if m.answered.is_some() || m.job.is_some() {
        return false;
    }
    if let Some(id) = scene_of(m) {
        return w.folk.scenes.iter().any(|s| s.id == id && meeting_open(s) && s.date <= w.today);
    }
    !m.answers.is_empty()
        && match m.answer_by {
            Some(d) => d >= w.today,
            None => m.answers.iter().any(|a| !desk::act::files_only(a.act)),
        }
}

/// The meeting a letter was written for, when it is one (it carries no
/// answers of its own: the meeting is the answer).
fn scene_of(m: &Mail) -> Option<u32> {
    let id = m.id ^ super::folk::letters::SCENE_LETTER;
    (m.answers.is_empty() && id <= u64::from(u32::MAX)).then_some(id as u32)
}

/// A meeting that waits on you: not over, and one of yours (`is_meeting`).
fn meeting_open(s: &Scene) -> bool {
    !s.done && is_meeting(s)
}

/// A meeting the list holds while it is open: one held at its hour or not
/// at all (one that stops the clock, the postgame press conference:
/// `scene::on_its_day`) or a call to rule on (a rule broken, a second
/// opinion). Home's first week reads the same rule for the meetings set
/// ahead and the ones already held (`afm-game`, `lane_core/first_week.rs`).
pub fn is_meeting(s: &Scene) -> bool {
    scene::on_its_day(s) || matches!(s.kind, SceneKind::Discipline | SceneKind::SecondOpinion)
}

/// The moment the clock's sweeps hand a meeting that rang at `at` on day
/// `d` to your staff: the office hour's (`scene::day`) when it rang before
/// it, else the overnight one (`scene::overnight`). A sweep already past
/// moves on to the next.
fn swept(w: &World, at: Moment, d: Date) -> Moment {
    let now = w.now();
    let d = d.max(w.today);
    let office = zone::moment(d, hour::OFFICE);
    let night = zone::moment(d, hour::OVERNIGHT);
    if at < office && office > now {
        office
    } else if at < night && night > now {
        // One whose hour is after the night's sweep (a podium after a late
        // game) waits for the next morning's.
        night
    } else {
        zone::moment(d.add(1), hour::OFFICE)
    }
}

fn meetings(w: &World, v: &mut Vec<Decision>) {
    let waiting = holding(w);
    // Today's and any left from before: one set for a later day is on the
    // list from its day (the takeover's two weeks set dozens at once).
    for s in w.folk.scenes.iter().filter(|s| meeting_open(s) && s.date <= w.today) {
        // One that stops the clock holds it once its hour has come; before
        // that it is on the list with its hour.
        let holds = waiting.contains(&s.id);
        // An arrest your staff holds the man for while you were away: it
        // waits for you and nothing lapses (J19).
        if super::folk::arrests::is_held(w, s) {
            v.push(Decision {
                source: Source::Meeting(s.id),
                kind: RULING_WAITS,
                what: super::folk::plain(&s.title),
                since: s.date,
                by: None,
                if_not: "Your staff keeps him out of games until you rule.".to_string(),
                cost: String::new(),
                holds,
                costs: false,
            });
            continue;
        }
        // One held at its hour or not at all lapses at the sweep after its
        // hour (the postgame press conference too, the night of the game).
        let by = if scene::on_its_day(s) {
            swept(w, scene::rings(w, s), s.date)
        } else {
            // A call to rule on lapses a week on (`scene::day`).
            zone::moment(s.date.add(7), hour::OFFICE)
        };
        v.push(Decision {
            source: Source::Meeting(s.id),
            kind: if s.kind == SceneKind::Story {
                "A story you decide"
            } else if super::folk::press::postgame(s) {
                "A press conference"
            } else if !s.stops {
                "A call to rule on"
            } else if holds {
                "A meeting waits for you"
            } else {
                "A meeting today"
            },
            what: super::folk::plain(&s.title),
            since: s.date,
            by: Some(by),
            if_not: super::folk::handoff::if_not(w, s),
            cost: super::folk::handoff::costs(w, s).join(" "),
            holds,
            costs: false,
        });
    }
}

/// The install meeting from the day it is set (hands-on J18): its date is
/// on the list three weeks ahead, before its own day puts it with today's
/// meetings (`meetings`).
fn install_ahead(w: &World, v: &mut Vec<Decision>) {
    for s in w.folk.scenes.iter().filter(|s| meeting_open(s) && s.date > w.today) {
        if !super::folk::install_meet::is_install(s) {
            continue;
        }
        v.push(Decision {
            source: Source::Meeting(s.id),
            kind: "A meeting set",
            what: format!("{} ({})", super::folk::plain(&s.title), crate::calendar::date_text(s.date)),
            since: s.born.map_or(w.today, |b| b.date),
            by: Some(swept(w, scene::rings(w, s), s.date)),
            if_not: super::folk::handoff::if_not(w, s),
            cost: super::folk::handoff::costs(w, s).join(" "),
            holds: false,
            costs: false,
        });
    }
}

fn letters(w: &World, v: &mut Vec<Decision>) {
    let Some(c) = &w.career else { return };
    for m in c.desk.mails.iter().filter(|m| scene_of(m).is_none() && desk::arrived(w, m) && mail_open(w, m)) {
        let acts = m.answers.iter().any(|a| !desk::act::files_only(a.act));
        let if_not = if !m.if_not.is_empty() {
            m.if_not.clone()
        } else if !acts {
            "Nothing changes: the answers only file your reply.".to_string()
        } else if m.answer_by.is_some() {
            "No answer by then: nothing is done for you.".to_string()
        } else {
            "No day on it: the chance passes when the letter clears.".to_string()
        };
        v.push(Decision {
            source: Source::Mail(m.id),
            kind: "A letter to answer",
            what: super::folk::plain(&m.subject),
            since: m.date,
            by: m.answer_by.map(|d| zone::moment(d, zone::DAY - 1)),
            if_not,
            cost: String::new(),
            holds: false,
            costs: m.answer_by.is_some() && acts,
        });
    }
}

/// Whether a calendar line is on screen yet (the six-part day: nothing
/// shows before its hour, except the dated kinds that are known ahead).
fn posted_shown(w: &World, d: Date, e: &Event) -> bool {
    use crate::calendar::Kind;
    let shown = w.has_come(e.when)
        || matches!(e.kind, Kind::Date | Kind::Window | Kind::Deadline | Kind::Slot | Kind::Practice | Kind::Rhythm);
    shown && (d <= w.today || (e.when.timed() && w.has_come(e.when)))
}

fn posted(w: &World, v: &mut Vec<Decision>) {
    let seat = w.seat;
    let now = w.now();
    let from = w.today.add(-DUE_BACK);
    for (d, evs) in w.calendar.events.range(from..=w.today.add(1)) {
        for (k, e) in evs.iter().enumerate() {
            if !e.needs_decision
                // Meetings and the stories' asks have their own entries
                // (the meeting, the letter).
                || e.rule == scene::CAL_RULE
                || e.rule == super::stories::ASK_RULE
                || !(seat.is_some_and(|s| s.cares(e)) || matches!(e.rule, "Your school" | "Your career"))
                || !posted_shown(w, *d, e)
            {
                continue;
            }
            let (by, if_not) = match &e.due {
                Some(due) if due.by <= now => continue,
                Some(due) => (Some(due.by), due.if_not.clone()),
                None if *d < w.today.add(-POSTED_BACK) => continue,
                None => (None, "No day on it: it waits for your call.".to_string()),
            };
            v.push(Decision {
                source: Source::Posted(*d, k as u16),
                kind: if e.rule.is_empty() { "Your call" } else { posted_kind(e) },
                what: super::folk::plain(&e.text),
                since: *d,
                costs: by.is_some(),
                by,
                if_not,
                cost: String::new(),
                holds: false,
            });
        }
    }
}

/// A calendar line's rule in a row's words.
fn posted_kind(e: &Event) -> &'static str {
    match e.rule {
        r if r == super::folk::CALL_RULE => "Your call",
        r => r,
    }
}

fn stories(w: &World, v: &mut Vec<Decision>) {
    use super::storylines::view;
    let mut all = view::mine(w);
    all.extend(view::private(w));
    for s in all {
        // A story with its meeting open is that meeting's entry.
        let met = w.folk.scenes.iter().any(|x| x.kind == SceneKind::Story && !x.done && x.a == s.id as u64);
        if met || !view::needs_you(w, s) {
            continue;
        }
        let (next, due) = view::next(w, s);
        let if_not = match due {
            Some(d) => format!("It plays on without your word; {next} comes {}.", crate::calendar::date_text(d)),
            None => format!("It plays on without your word until {next}."),
        };
        v.push(Decision {
            source: Source::Story(s.id),
            kind: "A story you decide",
            what: super::folk::plain(&view::question(w, s)),
            since: s.last_beat,
            by: due.map(|d| zone::moment(d, 0)),
            if_not,
            cost: String::new(),
            holds: false,
            costs: false,
        });
    }
}

/// July 1's NIL payday at your program, when players on your roster have
/// no deal: each of them is paid nothing that money year, and one paid
/// under half of what the roster split gives a man in his role leans
/// toward the portal (`recruiting::nil_payouts`). On the list from
/// `NIL_AHEAD` days before.
fn nil_payday(w: &World, v: &mut Vec<Decision>) {
    let Some(j) = super::front_office::college::paying(w) else { return };
    let by = super::front_office::college::payday(w);
    let day = by.date;
    if w.today.days_to(day) > NIL_AHEAD {
        return;
    }
    let (here, coming) = super::front_office::college::without_deal(w, j);
    let n = here + coming;
    if n == 0 {
        return;
    }
    let who = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let who = match (here, coming) {
        (_, 0) => format!("{here} of your scholarship players"),
        (0, _) => who(coming, "signee", "signees"),
        _ => format!("{here} of your scholarship players and {}", who(coming, "signee", "signees")),
    };
    v.push(Decision {
        source: Source::NilPayday,
        kind: "NIL payday",
        what: format!(
            "NIL payday on {}: {who} {} no deal",
            crate::calendar::date_text(day),
            if n == 1 { "has" } else { "have" }
        ),
        since: day.add(-NIL_AHEAD),
        by: Some(by),
        if_not: format!(
            "{} paid nothing this money year, and a player paid under half his worth leans toward the portal.",
            if n == 1 { "He is" } else { "Each is" }
        ),
        cost: String::new(),
        holds: false,
        costs: true,
    });
}

/// A recruit ready to say yes whose yes your staff doesn't take without you
/// (lane J7, `class_places`): the commitments you hold fill the class, or
/// your staff's plan at his position while the class has places (then it is
/// your call; Cain 2026-12-23). One entry for each man, from the day he
/// began to wait, with the reason of today. Force Sign takes his yes either
/// way (`college::take_yes`). Nothing lapses with it, so it holds no day.
fn class_places(w: &World, v: &mut Vec<Decision>) {
    use super::front_office::college::{NoPlace, PlacesToday, class_room};
    let waiting = super::front_office::class_places::waiting(w);
    if waiting.is_empty() {
        return;
    }
    let Some(j) = super::front_office::program(w) else { return };
    let places = PlacesToday::read(w, j);
    let room = class_room(w, j);
    let ids: Vec<u32> = waiting.iter().map(|x| x.0).collect();
    let at = super::front_office::indices(w, &ids);
    for (id, since) in waiting {
        let Some(&i) = at.get(&id) else { continue };
        let p = &w.people[i];
        let pos = p.player.position;
        let who = format!("{} ({}) would say yes", p.name, pos.name());
        let why = places.why(w, id).filter(|_| room.get(&id) != Some(&true));
        let words = || places.words(w, id).unwrap_or_default();
        let (kind, what, if_not) = match why {
            Some(NoPlace::Held) => (
                "A yes waits on your date",
                format!("{who}, but {}", words()),
                "His offer stands, and he can still choose another school. The place is his if the other man lets your date pass. Force Sign, in his menu under More, takes his yes today and leaves the held place as it is.",
            ),
            Some(NoPlace::Class) => (
                "A yes waits for a place",
                format!("{who}, but {}", words()),
                "His offer stands, and he can still choose another school. Your staff takes no yes past the class's places: one opens when a commitment you hold leaves, you pull one's offer, or your staff's estimate moves as men decide to leave. Force Sign, in his menu under More, takes his yes today and opens a place for him.",
            ),
            Some(NoPlace::Position) => (
                "A yes needs your word",
                format!("{who}, but {}", words()),
                "His offer stands, and he can still choose another school. Your staff goes past its plan only for a man above everyone still open on your board. Force Sign, in his menu under More, takes his yes today.",
            ),
            None => (
                "A yes comes in the morning",
                format!("{who}, and a place opened today: your staff takes his yes in the morning"),
                "Your staff takes his yes in the morning. Force Sign, in his menu under More, takes it today.",
            ),
        };
        v.push(Decision {
            source: Source::ClassPlace(id),
            kind,
            what,
            since,
            by: None,
            if_not: if_not.to_string(),
            cost: String::new(),
            holds: false,
            costs: false,
        });
    }
}

/// Your class over its places (hands-on J16): the commitments it has no
/// place for, named in one entry from the day it went over until you settle
/// it, by making room (a man leaves the class, or you pull another offer)
/// or by telling a man there is no place (pulling his offer). Left to
/// signing day, your recruiting coordinator tells the last of your
/// commitments on your board that morning (`recruiting::run_signing_stage`).
fn class_over(w: &World, v: &mut Vec<Decision>) {
    let over = super::front_office::class_places::over(w);
    if over.is_empty() {
        return;
    }
    let at = super::front_office::indices(w, &over);
    let names: Vec<String> = over
        .iter()
        .filter_map(|id| at.get(id).map(|&i| &w.people[i]))
        .map(|p| format!("{} ({})", p.name, p.player.position.name()))
        .collect();
    let n = names.len();
    let list = match names.as_slice() {
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => return,
    };
    let book = &w.front_office.college.class_places;
    let since = book.over_since.unwrap_or(w.today);
    // It lapses as signing day begins: the stage runs that morning.
    let by = super::front_office::college::next_signing(w).map(|(d, _)| zone::moment(d, 0));
    v.push(Decision {
        source: Source::ClassOver,
        kind: "Your class is over its places",
        what: format!(
            "Your class is {n} over its places: {list} {} no place",
            if n == 1 { "has" } else { "have" }
        ),
        since,
        by,
        if_not: format!(
            "On signing day your recruiting coordinator tells {} there is no place, and {} free to sign elsewhere. Hearing it that late costs you more with {} families and high school coaches than hearing it from you now.",
            if n == 1 { "him" } else { "them" },
            if n == 1 { "he is" } else { "they are" },
            if n == 1 { "his" } else { "their" },
        ),
        cost: String::new(),
        holds: false,
        costs: true,
    });
}

/// Your roster over its limit (`under_limit`), from the week before fall
/// camp until the evening before your first game, when your staff cuts it to
/// the limit by its own list.
fn roster_over(w: &World, v: &mut Vec<Decision>) {
    let Some((n, since, by)) = super::under_limit::over(w) else { return };
    v.push(Decision {
        source: Source::RosterOver,
        kind: "Your roster is over its limit",
        what: format!("{n} {} to go before your first game", if n == 1 { "player has" } else { "players have" }),
        since,
        by: Some(by),
        if_not: format!(
            "Your staff cuts {} by its list the evening before your first game.",
            if n == 1 { "him" } else { "them" }
        ),
        cost: String::new(),
        holds: false,
        costs: true,
    });
}

/// The texts of the coaches you sent (`front_office::errands`): each holds
/// Continue until you answer it.
fn texts(w: &World, v: &mut Vec<Decision>) {
    use super::front_office::errands;
    for e in errands::waiting(w) {
        let Some(t) = &e.text else { continue };
        v.push(Decision {
            source: Source::Errand(e.id),
            kind: "A text from your coach",
            what: e.headline(w),
            since: t.since,
            by: Some(zone::moment(t.since.add(errands::TEXT_DAYS), super::clock::hour::OFFICE)),
            if_not: if t.kind == errands::Kind::Heard {
                "It goes on his file.".into()
            } else {
                "He comes home with nothing.".into()
            },
            cost: String::new(),
            holds: true,
            costs: true,
        });
    }
}

/// The deals on a table for you: a new one at your own job, and every job
/// offered to you, each until the last day it can be signed.
fn your_deals(w: &World, v: &mut Vec<Decision>) {
    use super::front_office::{market, your_deal};
    let Some(c) = &w.career else { return };
    let by = |until: Date| Some(zone::moment(until, zone::DAY - 1));
    if let Some(t) = &c.deal.home {
        v.push(Decision {
            source: Source::YourDeal,
            kind: "Your contract",
            what: format!("{} offers you a new deal", market::employer_name(w, t.employer)),
            since: t.opened,
            by: by(t.until),
            if_not: match your_deal::home::signs_itself(&t.why) {
                true => "It's signed as it lies.".into(),
                false => "It's gone, and your old deal runs on.".to_string(),
            },
            cost: String::new(),
            holds: false,
            costs: true,
        });
    }
    for o in &c.market.offers {
        v.push(Decision {
            source: Source::JobOffer(super::folk::Team::from_employer(o.employer).key()),
            kind: "A job offer",
            what: format!(
                "{} offers you the {} job",
                market::employer_name(w, o.employer),
                crate::text::lower(o.role.name())
            ),
            since: o.made,
            by: by(o.until),
            if_not: "They call the next name on their list.".into(),
            cost: String::new(),
            holds: false,
            // One you'd pass over for another on the table is no loss.
            costs: market::leads(w, o.employer),
        });
    }
}
