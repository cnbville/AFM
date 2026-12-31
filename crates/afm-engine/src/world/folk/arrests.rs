//! Arrests and court days come to you (talk facts lane L8, item 14; the
//! design's section 9, "Discipline"): when one of your players is
//! arrested, you rule the next morning, after he has said his piece; when
//! his case is over, the court's outcome comes back to you.
//!
//! What a level really does. A college program suspends a player
//! indefinitely while the case runs, or sits him a game for a DUI, or
//! dismisses him; a high school holds him out under its athletic code (a
//! share of the season) or until the case is settled; an NFL club leaves an
//! arrest to the league's personal conduct policy, or deactivates him, or
//! releases him (the league's own ruling and exempt list are in
//! `world/people.rs`).
//!
//! The ruling lands as a team-rule ruling does (`rules::carry_out`): fair
//! against what the charge and his record call for, consistent with how you
//! ruled on the others. Whether he did it is the case's hidden fact: only he
//! knows it, so a man who didn't do it takes the same ruling harder, and
//! nothing on screen shows it. On the court day the outcome is public, and
//! what you do then is weighed against the games he has already sat.
//!
//! A ruling made while you are away is interim (hands-on J19, Cain
//! 2026-12-06: "agree on all"). An arrest meeting the clock sweeps past
//! (a holiday, a day finished from the live game, a jump) is no longer
//! ruled by your staff's standard: your staff holds him out of games and
//! rules nothing (`hold`), the meeting stays open as the first of
//! your open decisions, and the games he misses while held count toward
//! the ruling you make (`Over::Arrest::held`). One you hand to your staff
//! yourself is theirs to rule, as before. A starter's arrest is a huge
//! moment of yours, so a holiday comes back for it. AI programs' rulings
//! don't change.
//!
//! An indefinite suspension ends the way a real one does: when you say so,
//! or on his court day. `reinstate` takes him back while the case still
//! runs (the Rules tab), the way coaches do once a man has sat long enough.
//! It is a ruling of its own: the games he sat are what the room weighs, and
//! the court day counts them. Until 2026-12-25 the suspension's own words
//! promised it and nothing could do it. The same words said to the press are
//! the same ruling (`podium.rs`), and one for something other than an arrest
//! ends the same way: the games he sat are weighed against the rule he broke.
//!
//! Sizes are Claude's (proposed, not confirmed).

use super::captain::taken;
use super::rules::{self, Over, Response};
use super::scene::{Kind, PickKind, Scene};
use super::talks::{self, Reason};
use super::{Team, player_link};
use crate::calendar::date_text;
use crate::calendar::{Date, Level};
use crate::world::World;

/// `Scene.b` of the morning after an arrest (a team-rule break keeps the
/// rule's index, 0-9).
pub const ARREST: u64 = 1000;
/// `Scene.b` of a case's court day.
pub const COURT: u64 = 1001;
/// An indefinite suspension holds this long at most: the longest case runs
/// about 230 days (`courts::step`), and the court day ends it before then.
pub const INDEFINITE_DAYS: i32 = 400;
/// A cleared man taken back: relief (mood).
pub const CLEARED_RELIEF: f32 = 0.06;
/// The room's trust when a man you dismissed over a charge is cleared: they
/// saw you move first (each teammate).
pub const ROOM_WRONG_DISMISS: f32 = -0.01;
/// How the `folk.out` row of an indefinite suspension begins.
pub const INDEFINITELY: &str = "suspended indefinitely";
/// A man taken back before his court day: relief (mood), as a cleared man's.
pub const BACK_RELIEF: f32 = 0.06;
/// The room's trust when a man you suspended indefinitely is back well short
/// of what the charge calls for: what the suspension had earned (0.006 each,
/// `rules::carry_out`) and the cost of a soft ruling (0.004).
pub const ROOM_SOFT_RETURN: f32 = -0.01;
/// The `folk.out` row of a man your staff holds for your ruling (J19). Its
/// day is the hold's first day plus `INDEFINITE_DAYS`: the hold lasts
/// until you rule, his case is settled or he leaves.
pub const HELD: &str = "held out by your staff until you rule on his arrest";

/// Your ruling on an arrest, or on its court day.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ArrestRuling {
    pub id: u32,
    /// The case's day (the courts' `Case.opened`): its key.
    pub case: Date,
    pub charge: String,
    pub response: Response,
    pub date: Date,
    /// A starter or a star at the time.
    pub star: bool,
    /// On the court day (else the morning after the arrest).
    pub court: bool,
    /// Games he had sat for this case by the time of the ruling: while your
    /// staff held him for it (J19), or suspended until you took him back
    /// (`Response::Reinstate`).
    #[serde(default)]
    pub held: u8,
    /// His captaincy on top of it: 0 none, 1 for a game, 2 for the season
    /// (`captain::taken`).
    #[serde(default)]
    pub captain: u8,
}

/// How a case ended (`Scene.f[0]` of a court day).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Dropped,
    Acquitted,
    Pleaded,
    Convicted,
}

impl Outcome {
    fn code(self) -> f32 {
        self as u8 as f32
    }
    fn of(x: f32) -> Outcome {
        match x as u8 {
            0 => Outcome::Dropped,
            1 => Outcome::Acquitted,
            2 => Outcome::Pleaded,
            _ => Outcome::Convicted,
        }
    }
    pub fn guilty(self) -> bool {
        matches!(self, Outcome::Pleaded | Outcome::Convicted)
    }
    fn words(self) -> &'static str {
        match self {
            Outcome::Dropped => "the charges were dropped",
            Outcome::Acquitted => "he was acquitted",
            Outcome::Pleaded => "he pleaded to a lesser charge",
            Outcome::Convicted => "he was convicted",
        }
    }
}

fn violent(charge: &str) -> bool {
    ["fight", "assault", "domestic", "weapons"].iter().any(|k| charge.contains(k))
}

/// Games a guilty man's charge calls for at a school: a game for a DUI, a
/// drug or a theft case, two for violence, one more for a domestic case,
/// one more for a man who has been in trouble before.
pub fn due_games(charge: &str, again: bool) -> i32 {
    (if violent(charge) { 2 } else { 1 }) + charge.contains("domestic") as i32 + again as i32
}

/// Games on the 0-6 severity scale of a ruling (`Response::severity`): a
/// game is a deactivation or a game sat (3), more is a suspension.
pub(crate) fn games_sev(g: i32) -> i32 {
    match g {
        x if x <= 0 => 0,
        1 => 3,
        x => 3 + x.min(3),
    }
}

/// What an arrest calls for on the 0-6 scale, as the room sees it: at a
/// school the charge's games; at a club the league rules, so the club's
/// own part is nothing, a deactivation for a domestic case, a little for
/// other violence.
pub fn due(level: Level, charge: &str, again: bool) -> i32 {
    match level {
        Level::Nfl if charge.contains("domestic") => 3,
        Level::Nfl if violent(charge) => 1 + again as i32,
        Level::Nfl => 0,
        _ => games_sev(due_games(charge, again)),
    }
}

/// The usual measure for the charge, in your staff's words (J19): the games
/// at a school, the league's part and the club's at a club.
fn usual(level: Level, charge: &str, again: bool) -> String {
    let record = if again { ", with his record" } else { "" };
    match level {
        Level::Nfl => match due(level, charge, again) {
            0 => format!(
                "The usual measure for {charge}{record}: the league rules, and the club adds nothing of its own."
            ),
            3 => format!("The usual measure for {charge}{record}: a game deactivated while the league looks into it."),
            _ => format!(
                "The usual measure for {charge}{record}: a little of the club's own while the league looks into it."
            ),
        },
        _ => {
            let n = due_games(charge, again);
            format!(
                "The usual measure for {charge}{record}: {} once he is found guilty.",
                crate::world::news::count(n as u32, "game")
            )
        }
    }
}

/// The share of the season a high school's athletic code holds a player
/// out for a police matter: a quarter of its games (2 or 3).
pub(crate) fn code_games(w: &World, team: Team) -> u8 {
    (super::facts::team_games(w, team).len() as u8 / 4).clamp(2, 3)
}

/// Your staff's standard: the league at a club; at a school, indefinitely
/// for violence, else the charge's game (the code's share in high school).
fn staff_arrest(w: &World, team: Team, charge: &str) -> Response {
    match team.level() {
        Level::Nfl => Response::Wait,
        _ if violent(charge) => Response::Indefinite,
        Level::HighSchool => Response::Suspend(code_games(w, team)),
        _ => Response::BenchGame,
    }
}

/// Your player's case opened tonight (`courts::amateur`, `courts::mirror`):
/// the ruling waits for you the next morning, and stops the day.
pub(crate) fn opened(w: &mut World, id: u32, case: Date, charge: &str) {
    let Some(team) = Team::seat(w) else { return };
    let Some(i) = super::person(w, id) else { return };
    if !team.roster(w).contains(&i) {
        return;
    }
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::Discipline, w.today.add(1), format!("{name} was arrested"));
    s.a = id as u64;
    s.b = ARREST;
    s.c = case.0 as i64;
    s.team = Some(team);
    s.place = "Your office".into();
    let _ = charge;
    let Some(sid) = file(w, s) else { return };
    // A starter's arrest is a huge moment of yours (J19): a holiday comes
    // back the morning of the ruling.
    if w.people[i].last_role == Some(crate::player::PlayingTime::Starter) {
        super::scene::loud(w, sid, crate::calendar::Loudness::Huge);
    }
}

/// A ruling on an arrest or a court day goes to the man who makes it: on
/// your list when you run the team; an assistant's head coach rules by his
/// program's standard (`hand`), and you hear what he decided. Returns the
/// meeting when it is yours.
fn file(w: &mut World, mut s: Scene) -> Option<u32> {
    if Team::run(w).is_some() {
        return Some(super::scene::add(w, s));
    }
    taken::his_coach(w, &mut s);
    hand(w, &mut s);
    if !s.outcome.is_empty() {
        let hc = super::head_coach(w);
        let hc = crate::text::upper_first(&hc);
        super::note(w, "rules", hc.clone(), format!("{hc} ruled: {}", s.outcome.join(" ")), None);
    }
    None
}

/// An arrest meeting: the ruling the morning after, not the court day.
pub(crate) fn interim(s: &Scene) -> bool {
    s.kind == Kind::Discipline && s.b == ARREST
}

/// The day your staff began to hold him for your ruling (J19), while it
/// holds.
pub fn held_since(w: &World, id: u32) -> Option<Date> {
    w.folk.out.iter().find(|x| x.0 == id && x.2 == HELD).map(|x| x.1.add(-INDEFINITE_DAYS))
}

/// An open arrest meeting whose man your staff holds for your ruling: the
/// clock's sweeps leave it to you, and it is the first of your open
/// decisions.
pub fn is_held(w: &World, s: &Scene) -> bool {
    interim(s) && !s.done && held_since(w, s.a as u32).is_some()
}

/// The games he has sat while held, through today.
fn held_games(w: &World, team: Team, id: u32) -> i32 {
    held_since(w, id).map_or(0, |d| games_since(w, team, d))
}

/// Ends the hold: its row in `out` and in the leaver's file.
pub(super) fn lift(w: &mut World, id: u32) {
    let Some(d) = held_since(w, id) else { return };
    let until = d.add(INDEFINITE_DAYS);
    w.folk.out.retain(|x| !(x.0 == id && x.2 == HELD));
    w.folk.leaving.sat.retain(|x| !(x.id == id && x.until == Some(until)));
}

/// Ends an indefinite suspension: its row in `out` and in the leaver's file.
fn end_indefinite(w: &mut World, id: u32) {
    let ends: Vec<Date> =
        w.folk.out.iter().filter(|x| x.0 == id && x.2.starts_with(INDEFINITELY)).map(|x| x.1).collect();
    w.folk.out.retain(|x| !(x.0 == id && x.2.starts_with(INDEFINITELY)));
    w.folk.leaving.sat.retain(|x| !(x.id == id && x.until.is_some_and(|d| ends.contains(&d))));
}

/// Whether he sits by an indefinite suspension of yours today.
pub fn indefinite(w: &World, id: u32) -> bool {
    w.folk.out.iter().any(|x| x.0 == id && x.1 >= w.today && x.2.starts_with(INDEFINITELY))
}

/// What ends a `folk.out` row of his that has no last day (its date is only a
/// ceiling, `INDEFINITE_DAYS`): your ruling, or your word and, while a case of
/// his runs, his court day. None for a sit that ends on its date.
pub fn open_ended(w: &World, id: u32, why: &str) -> Option<&'static str> {
    let yours = Team::run(w).is_some();
    let case = running(w, id).is_some();
    if why == HELD {
        Some("until you rule on his arrest")
    } else if !why.starts_with(INDEFINITELY) {
        None
    } else {
        Some(match (yours, case) {
            (true, true) => "until you reinstate him or his case is settled",
            (true, false) => "until you reinstate him",
            (false, true) => "until his head coach reinstates him or his case is settled",
            (false, false) => "until his head coach reinstates him",
        })
    }
}

/// A ruling on an arrest goes on file (the newest 120).
pub(crate) fn keep(w: &mut World, r: ArrestRuling) {
    let v = &mut w.folk.rules.arrests;
    v.push(r);
    if v.len() > 120 {
        v.remove(0);
    }
}

/// His police case while it runs.
pub(super) fn running(w: &World, id: u32) -> Option<super::courts::Case> {
    use super::courts::Step;
    let open = |c: &&super::courts::Case| c.id == id && matches!(c.step, Step::Arrest | Step::Charged | Step::Court);
    w.folk.courts.open.iter().find(open).cloned()
}

/// What taking him back today comes to, for the question before it.
#[derive(Clone, Debug)]
pub struct Return {
    /// Games he has sat for it (none when no ruling of yours is on file).
    pub sat: Option<i32>,
    /// What it usually costs, and how his games sit against it (none when no
    /// ruling of yours is on file).
    pub weighed: Option<String>,
    /// Whether his court day still comes to you.
    pub case: bool,
}

/// What an indefinite suspension of his was for: the room weighs the games he
/// sat against it.
struct For {
    over: Over,
    due: i32,
    sat: i32,
}

/// The ruling that has him out, with the games he has sat for it: his arrest
/// while the case runs, or the team rule he broke.
fn out_for(w: &World, team: Team, id: u32) -> Option<For> {
    let i = super::person(w, id)?;
    let last = w.folk.rules.answers_on(id).into_iter().rev().find(|a| a.response == Response::Indefinite)?;
    if let rules::Broke::Rule { kind, .. } = last.over {
        let prior = rules::breaks_before(w, id, last.date);
        let (due, sat) = (rules::rule_due(kind, prior), games_since(w, team, last.date));
        return Some(For { over: Over::Rule(kind, prior), due, sat });
    }
    let c = running(w, id)?;
    let r = last_ruling(w, id, c.opened)?;
    let sat = served(w, team, id, Some(r));
    let held = sat.clamp(0, u8::MAX as i32) as u8;
    let due = due(team.level(), &c.what, again(w, i, c.opened));
    Some(For { over: Over::Arrest { charge: c.what, case: c.opened, court: false, held }, due, sat })
}

/// Whether you can take him back today, and what it comes to: a man of
/// yours you suspended indefinitely whose court day isn't waiting for you.
pub fn can_return(w: &World, id: u32) -> Result<Return, String> {
    let team = Team::to_run(w, "Team discipline")?;
    let i = super::person(w, id).filter(|i| team.roster(w).contains(i)).ok_or("He's not on your team.")?;
    if !indefinite(w, id) {
        return Err(if held_since(w, id).is_some() {
            "Your staff holds him for your ruling on his arrest: rule on it first.".into()
        } else if rules::sitting(w, id, w.today) || w.people[i].pro.as_ref().is_some_and(|c| c.suspended > 0) {
            "He is out for a set time, and that has to run.".into()
        } else {
            "He isn't suspended.".into()
        });
    }
    if court_waiting(w, id) {
        return Err("His case is over: rule on it in his court day meeting.".into());
    }
    let case = running(w, id).is_some();
    let Some(x) = out_for(w, team, id) else { return Ok(Return { sat: None, weighed: None, case }) };
    let fits = rules::fit_words(games_sev(x.sat) - x.due);
    let weighed = match &x.over {
        Over::Arrest { charge, case, .. } => format!("{} {fits}", usual(team.level(), charge, again(w, i, *case))),
        Over::Rule(..) => fits.to_string(),
    };
    Ok(Return { sat: Some(x.sat), weighed: Some(weighed), case })
}

/// Whether you are in the meeting that rules on his arrest or his court day,
/// where "you're back" is one of its answers (`persona::talk::wrap`).
pub fn in_ruling(w: &World, id: u32) -> bool {
    let of = |s: &&Scene| s.kind == Kind::Discipline && (s.b == ARREST || s.b == COURT) && s.a == id as u64;
    w.folk.scenes.iter().filter(of).any(|s| s.opened && !s.done && !s.picks.is_empty())
}

/// Whether his court day waits for your ruling.
pub(super) fn court_waiting(w: &World, id: u32) -> bool {
    w.folk.scenes.iter().any(|s| s.kind == Kind::Discipline && s.b == COURT && !s.done && s.a == id as u64)
}

/// You take back a man you suspended indefinitely. He plays again from today;
/// a court day still ahead of him comes to you and counts the games he sat.
/// The room weighs what it came to: far fewer games than what he did calls
/// for reads as soft, and so does a star back sooner than a backup was.
pub fn reinstate(w: &mut World, id: u32) -> Result<String, String> {
    let back = can_return(w, id)?;
    let team = Team::to_run(w, "Team discipline")?;
    let i = super::person(w, id).ok_or("He's not on your team.")?;
    let name = w.people[i].name.clone();
    let games = match back.sat {
        Some(x) if x > 0 => format!(" after {}", crate::world::news::count(x as u32, "game")),
        Some(_) => " without missing a game".to_string(),
        None => String::new(),
    };
    let ruled = out_for(w, team, id);
    end_indefinite(w, id);
    talks::mood_event(w, id, Reason::Discipline, BACK_RELIEF);
    let mut said = format!("{name} is reinstated{games}.");
    let mut why = crate::world::storylines::decided::Why::Arrest;
    if let Some(x) = ruled {
        let star = rules::is_star(w, i);
        let sev = games_sev(x.sat);
        let soft = sev - x.due < -1;
        let uneven = rules::uneven(w, &x.over, id, star, sev);
        let room = match uneven {
            0 if soft => ROOM_SOFT_RETURN,
            0 => 0.0,
            n => -0.015 * n.min(3) as f32,
        };
        for j in team.roster(w) {
            if j != i {
                w.people[j].trust = (w.people[j].trust + room).clamp(0.0, 1.0);
            }
        }
        if uneven > 0 {
            said.push_str(" The room noticed you didn't treat it the way you treated the last one.");
        } else if soft {
            said.push_str(" The room noticed how soon he was back.");
        }
        let date = w.today;
        let response = Response::Reinstate;
        match x.over {
            Over::Arrest { charge, case, held, .. } => {
                keep(w, ArrestRuling { id, case, charge, response, date, star, court: false, held, captain: 0 });
            }
            Over::Rule(kind, _) => {
                let held = x.sat.clamp(0, u8::MAX as i32) as u8;
                why = crate::world::storylines::decided::Why::Rule(kind);
                rules::keep(w, rules::Ruling { date, id, kind, response, star, held, captain: 0 });
            }
        }
    }
    if !crate::world::storylines::decided::ruled(w, team, id, Response::Reinstate, why, None) {
        let still = if back.case { ", with his case still open" } else { "" };
        let text = format!("{name} is reinstated{games}{still}.");
        super::post_mine(w, w.today, crate::calendar::Loudness::Small, false, "people: discipline", &text);
    }
    super::note(w, "rules", "You".into(), said.clone(), None);
    Ok(said)
}

/// The clock swept past an arrest meeting you didn't hold (J19): you are
/// away. Your staff holds him out of games and rules nothing;
/// the meeting waits for you. The hold goes in his stories (J3) and your
/// staff's morning report (J10). A man no longer yours, or a case no
/// longer on file, is handed as before: nothing is left to rule.
pub(crate) fn hold(w: &mut World, sid: u32) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == sid && !s.done) else { return };
    let s = &w.folk.scenes[k];
    let id = s.a as u32;
    let case = Date(s.c as i32);
    let team = s.team.or(Team::seat(w));
    let mine = super::person(w, id).zip(team).filter(|&(i, t)| t.roster(w).contains(&i));
    let (Some((i, team)), Some(c)) = (mine, case_of(w, id, case)) else {
        let _ = super::scene::hand(w, sid);
        return;
    };
    if held_since(w, id).is_some() {
        return;
    }
    // What was said before you left is gone: it opens afresh on what is
    // true when you are back.
    let s = &mut w.folk.scenes[k];
    if s.opened {
        s.opened = false;
        s.lines.clear();
        s.picks.clear();
        s.who.clear();
    }
    let today = w.today;
    rules::sit(w, id, today.add(INDEFINITE_DAYS), HELD.to_string(), Some(team));
    let name = w.people[i].name.clone();
    let level = team.level();
    let standard = staff_arrest(w, team, &c.what);
    let what = format!("Held {name} out of games after his arrest ({}), with no ruling", c.what);
    let why =
        format!("you were away, and a ruling on an arrest is yours; their recommendation is {}", standard.words(level));
    let door = crate::world::front_office::report::Door::to("people", "Rule on it: first on your open decisions");
    crate::world::front_office::report::players(w, i, what, why, door);
    if !crate::world::storylines::decided::held(w, team, id) {
        let text =
            format!("{name} is held out of team activities following his arrest. A decision on his status is pending.");
        super::post_mine(w, today, crate::calendar::Loudness::Small, false, "people: discipline", &text);
    }
}

/// His case is over (`courts::step`): the outcome comes back to you. A man
/// you dismissed is gone; when he was cleared, the room remembers.
pub(crate) fn settled(w: &mut World, id: u32, case: Date, out: Outcome) {
    let Some(team) = Team::seat(w) else { return };
    let Some(i) = super::person(w, id) else { return };
    let mine = team.roster(w).contains(&i);
    let ruled = last_ruling(w, id, case).map(|r| r.response);
    if !mine {
        if ruled == Some(Response::Dismiss) && !out.guilty() {
            for j in team.roster(w) {
                w.people[j].trust = (w.people[j].trust + ROOM_WRONG_DISMISS).clamp(0.0, 1.0);
            }
            let by = if Team::run(w).is_some() { "You had dismissed him" } else { "He was dismissed" };
            let text = format!(
                "The case against {} is over: {}. {by} over it; the room remembers.",
                player_link(w, i),
                out.words()
            );
            super::note(w, "rules", "The courts".into(), text, None);
        }
        return;
    }
    if !out.guilty() {
        taken::cleared(w, id);
    }
    // The court got there before your ruling on the arrest (J19): that
    // meeting closes, and the hold's games count on the court day.
    let open: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| interim(s) && !s.done && s.a == id as u64 && s.c == case.0 as i64)
        .map(|s| s.id)
        .collect();
    for sid in open {
        super::scene::leave(w, sid, |_, s| {
            s.outcome.push("His case was settled before you ruled on the arrest: the court day is yours.".into());
        });
    }
    // At a club the league rules on a guilty man; a cleared one is simply
    // back to football.
    if team.level() == Level::Nfl && !out.guilty() {
        lift(w, id);
        return;
    }
    let name = w.people[i].name.clone();
    let mut s = Scene::new(Kind::Discipline, w.today.add(1), format!("{name}'s case is over"));
    s.a = id as u64;
    s.b = COURT;
    s.c = case.0 as i64;
    s.f[0] = out.code();
    s.team = Some(team);
    s.place = "Your office".into();
    file(w, s);
}

/// Whether an arrest meeting, or its court day, still waits for your
/// ruling: none is on record for it, and he is still on your roster.
pub(crate) fn unruled(w: &World, s: &Scene) -> bool {
    let id = s.a as u32;
    let (case, court) = (Date(s.c as i32), s.b == COURT);
    let mine = super::person(w, id).zip(s.team.or(Team::seat(w))).is_some_and(|(i, t)| t.roster(w).contains(&i));
    mine && !w.folk.rules.arrests.iter().any(|r| r.id == id && r.case == case && r.court == court)
}

pub(super) fn last_ruling(w: &World, id: u32, case: Date) -> Option<&ArrestRuling> {
    w.folk.rules.arrests.iter().rev().find(|r| r.id == id && r.case == case)
}

/// The case behind a scene: its charge, whether it's his second, and (open
/// or closed) the courts' record.
fn case_of(w: &World, id: u32, case: Date) -> Option<super::courts::Case> {
    let c = &w.folk.courts;
    c.open.iter().chain(c.closed.iter()).rev().find(|c| c.id == id && c.opened == case).cloned()
}

/// Whether trouble found him before this case: an earlier case closed in
/// the courts, or more than one incident on his record.
fn again(w: &World, i: usize, case: Date) -> bool {
    let id = w.people[i].player.id;
    w.folk.courts.closed.iter().any(|c| c.id == id && c.opened < case)
        || w.people[i].notes.iter().filter(|n| n.starts_with("Off-field trouble")).count() > 1
        || w.folk.rules.arrests.iter().any(|r| r.id == id && r.case < case)
}

/// Games your team played since a day, through today.
fn games_since(w: &World, team: Team, d: Date) -> i32 {
    let today = w.today;
    super::facts::team_games(w, team).iter().filter(|g| g.0 >= d && g.0 < today).count() as i32
}

/// Games he has already sat for this case: a game or a suspension served,
/// or every game since an indefinite suspension.
/// With the games he sat while held for your ruling (J19); a man you took
/// back has sat what he had by then; with no ruling yet, the games of the
/// hold so far.
pub(super) fn served(w: &World, team: Team, id: u32, r: Option<&ArrestRuling>) -> i32 {
    let held = r.map_or(0, |r| r.held as i32);
    match r.map(|r| (r.response, r.date)) {
        Some((Response::Indefinite, d)) => held + games_since(w, team, d),
        Some((Response::BenchGame, _)) => held.max(1),
        Some((Response::Suspend(n), _)) => held.max(n as i32),
        Some(_) => held,
        None => held_games(w, team, id),
    }
}

fn mark_final(s: &mut Scene) {
    if let Some(p) = s.picks.last_mut() {
        p.kind = PickKind::Final;
    }
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    let team = s.team.or(Team::seat(w));
    let Some(team) = team.filter(|t| t.roster(w).contains(&i)) else {
        s.narrate("He's no longer on your team.");
        s.end();
        return;
    };
    let case = Date(s.c as i32);
    let Some(c) = case_of(w, id, case) else {
        s.narrate("The case is no longer on file.");
        s.end();
        return;
    };
    s.who.push(super::scene::Who::Player(id));
    if s.b == COURT {
        court_open(w, s, i, team, &c);
    } else {
        arrest_open(w, s, i, team, &c);
    }
}

fn arrest_open(w: &mut World, s: &mut Scene, i: usize, team: Team, c: &super::courts::Case) {
    let level = team.level();
    let again = again(w, i, c.opened);
    let when = super::claims::words::when_words(c.opened, w.today);
    s.narrate(format!(
        "{} was arrested {when}: {}. {}",
        player_link(w, i),
        c.what,
        match c.step {
            super::courts::Step::Arrest => "Charges are pending.",
            super::courts::Step::Charged => "He has been charged.",
            _ => "His case is in court.",
        }
    ));
    s.narrate(if again {
        "It isn't the first time trouble has found him.".to_string()
    } else {
        "It's the first time he's been in trouble with the police.".to_string()
    });
    // The precedent: how you ruled on the last arrest, in this room (one
    // at an earlier job was that room's, `job::this_job`).
    if let Some(r) = w
        .folk
        .rules
        .arrests
        .iter()
        .rev()
        .find(|r| !r.court && r.response != Response::Reinstate && r.id != c.id && super::job::this_job(w, r.date))
        .cloned()
    {
        let who = super::person(w, r.id).map_or_else(|| "a player".into(), |j| player_link(w, j));
        s.narrate(format!(
            "When {who} was arrested ({}), you had him {}.",
            r.charge,
            taken::words(r.response, r.captain, level)
        ));
    }
    if rules::is_star(w, i) {
        s.narrate("He's one of your best players; the room and the town are watching what you do.");
    }
    let standard = staff_arrest(w, team, &c.what);
    // Held while you were away (J19): their recommendation, and the games
    // he has missed, which count toward your ruling.
    let held = held_since(w, c.id);
    let h = held_games(w, team, c.id);
    match held {
        Some(from) => {
            s.narrate(format!(
                "You were away: your staff has held him out of games since {} and ruled nothing. The call is yours.",
                date_text(from)
            ));
            s.narrate(format!("Your staff's standard, and their recommendation: {}.", standard.words(level)));
            if h > 0 {
                s.narrate(format!(
                    "He has missed {} while held; they count toward your ruling.",
                    crate::world::news::count(h as u32, "game")
                ));
            }
        }
        None => s.narrate(format!("Your staff's standard: {}.", standard.words(level))),
    }
    s.narrate(usual(level, &c.what, again));
    rules::speak_first(w, s, i);
    let d = due(level, &c.what, again);
    // What a ruling comes to with the held games in it.
    let sev = move |r: Response| match r {
        Response::Dismiss | Response::Indefinite => r.severity() as i32,
        _ => (r.severity() as i32).max(games_sev(h)),
    };
    let fit = |r: Response, hint: &str| format!("{hint} {}", rules::fit_words(sev(r) - d));
    match level {
        Level::Nfl => {
            s.pick(
                523,
                "Let the league handle it under the personal conduct policy",
                "Wait",
                "calm",
                &fit(Response::Wait, "The usual answer: the league investigates and rules. He plays meanwhile."),
            );
            s.pick(
                521,
                "Deactivate him for the next game",
                "Bench",
                "firm",
                &fit(Response::BenchGame, "The club's own answer while the league looks into it. The union is told."),
            );
            mark_final(s);
            s.pick(524, "Release him", "Dismiss", "fiery", &fit(Response::Dismiss, "Gone, and his cap charge stays."));
            mark_final(s);
        }
        _ => {
            s.pick(
                520,
                "Suspend him indefinitely while the case plays out",
                "Suspend",
                "firm",
                &fit(Response::Indefinite, "He's out until you reinstate him or the court is done with it."),
            );
            mark_final(s);
            if level == Level::HighSchool {
                let n = code_games(w, team);
                s.pick(
                    522,
                    format!("Hold him out {n} games, as the athletic code reads"),
                    "Suspend",
                    "firm",
                    &fit(Response::Suspend(n), "The school's code for a police matter: a share of the season."),
                );
            } else {
                s.pick(
                    521,
                    "Sit him for the next game",
                    "Bench",
                    "firm",
                    &fit(Response::BenchGame, "The common answer to a first DUI or a minor case."),
                );
            }
            mark_final(s);
            s.pick(
                523,
                "He plays. Let the legal process run its course",
                "Wait",
                "calm",
                &fit(Response::Wait, "Innocent until proven otherwise; the press will ask why he's out there."),
            );
            s.pick(
                524,
                if level == Level::College { "Dismiss him from the team" } else { "Remove him from the team" },
                "Dismiss",
                "fiery",
                &fit(
                    Response::Dismiss,
                    if level == Level::College {
                        "He can transfer. If he's cleared, the room remembers you moved first."
                    } else {
                        "He's off the team. His parents will call the principal."
                    },
                ),
            );
            mark_final(s);
        }
    }
}

fn court_open(w: &mut World, s: &mut Scene, i: usize, team: Team, c: &super::courts::Case) {
    let level = team.level();
    let out = Outcome::of(s.f[0]);
    let ruled = last_ruling(w, c.id, c.opened).cloned();
    let served = served(w, team, c.id, ruled.as_ref());
    s.narrate(format!("{}'s case is over ({}): {}.", player_link(w, i), c.what, out.words()));
    // Held for your ruling while you were away, and never ruled on (J19):
    // out the same as an indefinite suspension.
    let held = if ruled.is_none() { held_since(w, c.id) } else { None };
    let out_now = held.is_some() || indefinite(w, c.id);
    let kept_out = out_now && (held.is_some() || ruled.as_ref().is_some_and(|r| r.response == Response::Indefinite));
    let since = |n: i32| {
        if n > 0 {
            format!("He has sat {n} {} since.", super::noun(n as u32, "game"))
        } else {
            "No game has come up since.".to_string()
        }
    };
    s.narrate(match ruled.as_ref().map(|r| (r.response, r.held)) {
        None if held.is_some() => format!(
            "Your staff has held him out since {}, and you never ruled on the arrest. {}",
            held.map_or(String::new(), date_text),
            since(served)
        ),
        Some((Response::Indefinite, _)) if out_now => format!(
            "You suspended him indefinitely on {}. {}",
            ruled.as_ref().map_or(String::new(), |r| date_text(r.date)),
            since(served)
        ),
        Some((Response::Reinstate, h)) => format!(
            "You suspended him indefinitely and took him back on {}. He sat {}, then played while it ran.",
            ruled.as_ref().map_or(String::new(), |r| date_text(r.date)),
            if h > 0 { crate::world::news::count(h, "game") } else { "no games".into() }
        ),
        Some((Response::Wait, h)) if h > 0 => format!(
            "He sat {} while held for your ruling, then played while it ran.",
            crate::world::news::count(h, "game")
        ),
        Some((Response::Wait, _)) | None => "He kept playing while it ran.".to_string(),
        Some((r, _)) => format!("He was {} for it.", r.words(level)),
    });
    if ruled.as_ref().is_some_and(|r| r.captain > 0) {
        s.narrate("You also took his captaincy over it.");
    }
    rules::speak_first(w, s, i);
    let again = again(w, i, c.opened);
    let left = if out.guilty() { due_games(&c.what, again) - served } else { -served };
    let d = games_sev(left);
    let fit = |r: Response, hint: &str| format!("{hint} {}", rules::fit_words(r.severity() as i32 - d));
    let more = left.clamp(1, 3) as u8;
    // The games the suspend pick names, for its answer (`answer`, 535).
    s.f[1] = more as f32;
    if level == Level::Nfl {
        s.pick(537, "Keep him. The league will rule on it", "Wait", "calm", &fit(Response::Wait, "The usual answer."));
        s.pick(536, "Release him", "Dismiss", "fiery", &fit(Response::Dismiss, "Gone, and his cap charge stays."));
        mark_final(s);
        return;
    }
    if !out.guilty() {
        if out_now {
            s.pick(530, "Reinstate him today", "Praise", "warm", &fit(Response::Wait, "He's back with the team."));
            s.pick(
                531,
                "Keep him out one more game for the trouble it brought the team",
                "Suspend",
                "firm",
                &fit(Response::Suspend(1), "Your own rules still count, cleared or not."),
            );
            mark_final(s);
        } else {
            s.pick(
                533,
                "Tell him you're glad it's behind him",
                "Praise",
                "warm",
                &fit(Response::Wait, "The book is closed."),
            );
        }
        return;
    }
    match kept_out {
        true => {
            s.pick(
                534,
                "Reinstate him: the games he's missed are his price",
                "Tell it straight",
                "firm",
                &fit(Response::Wait, "He's back with the team."),
            );
        }
        false => {
            s.pick(
                537,
                "He plays. The court has had its say",
                "Tell it straight",
                "calm",
                &fit(Response::Wait, "No more games."),
            );
        }
    }
    s.pick(
        535,
        format!("Suspend him {more} more {}", super::noun(more as u32, "game")),
        "Suspend",
        "firm",
        &fit(Response::Suspend(more), "The team's price on top of the court's."),
    );
    mark_final(s);
    s.pick(
        536,
        if level == Level::College { "Dismiss him from the team" } else { "Remove him from the team" },
        "Dismiss",
        "fiery",
        &fit(Response::Dismiss, "He's gone."),
    );
    mark_final(s);
}

/// A ruling's answer: what it is, and what he thinks he had coming.
/// What an arrest calls for before his court day, as the room sees it and as
/// he does.
/// hidden: whether he did it, his alone to know: a man who didn't takes the
/// same ruling harder. Never shown.
pub(super) fn dues(w: &World, level: Level, i: usize, c: &super::courts::Case) -> (i32, i32) {
    let d = due(level, &c.what, again(w, i, c.opened));
    (d, d - (!c.guilty) as i32)
}

/// What the charge calls for from a captain, whoever rules on the games: at
/// a club too. Nothing once the court cleared him.
pub(super) fn captain_due(w: &World, s: &Scene) -> i32 {
    let id = s.a as u32;
    let Some((i, c)) = super::person(w, id).zip(case_of(w, id, Date(s.c as i32))) else { return 0 };
    if s.b == COURT && !Outcome::of(s.f[0]).guilty() {
        return 0;
    }
    games_sev(due_games(&c.what, again(w, i, c.opened)))
}

fn rule(w: &mut World, s: &mut Scene, resp: Response, staff: bool) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    let Some(team) = s.team.or(Team::seat(w)) else {
        s.end();
        return;
    };
    let case = Date(s.c as i32);
    let Some(c) = case_of(w, id, case) else {
        s.end();
        return;
    };
    let level = team.level();
    let again = again(w, i, case);
    let court = s.b == COURT;
    // The games he sat while held for this ruling count toward it; the hold
    // ends with it (J19).
    let held = if court { 0 } else { held_games(w, team, id).clamp(0, u8::MAX as i32) as u8 };
    if !court {
        lift(w, id);
    }
    let (d, his) = if court {
        let out = Outcome::of(s.f[0]);
        let ruled = last_ruling(w, id, case).cloned();
        let served = served(w, team, id, ruled.as_ref());
        let left = if out.guilty() { due_games(&c.what, again) - served } else { -served };
        // The indefinite suspension, or the hold for your ruling (J19), ends
        // here, whatever comes next.
        end_indefinite(w, id);
        lift(w, id);
        if !out.guilty() && resp == Response::Wait {
            talks::mood_event(w, id, Reason::Discipline, CLEARED_RELIEF);
        }
        let d = if level == Level::Nfl { due(level, &c.what, again) } else { games_sev(left) };
        (d, d)
    } else {
        dues(w, level, i, &c)
    };
    let over = Over::Arrest { charge: c.what.clone(), case, court, held };
    rules::carry_out(w, s, id, &over, resp, staff, d, his);
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32) {
    let team = s.team.or(Team::seat(w));
    let resp = match code {
        520 => Response::Indefinite,
        521 => Response::BenchGame,
        522 => Response::Suspend(team.map_or(2, |t| code_games(w, t))),
        524 | 536 => Response::Dismiss,
        531 => Response::Suspend(1),
        // The games the pick named (`court_open`).
        535 => Response::Suspend((s.f[1] as u8).clamp(1, 3)),
        _ => Response::Wait,
    };
    rule(w, s, resp, false);
}

/// Your staff rules by your program's standard: the charge's game, the
/// school's code, indefinitely for violence, the league at a club; on the
/// court day they take a cleared man back and add what a guilty one still
/// owes.
pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    s.handed = Some("your staff".into());
    let id = s.a as u32;
    let (Some(team), Some(i)) = (s.team.or(Team::seat(w)), super::person(w, id)) else {
        s.end();
        return;
    };
    let case = Date(s.c as i32);
    let Some(c) = case_of(w, id, case) else {
        s.end();
        return;
    };
    if !team.roster(w).contains(&i) {
        s.end();
        return;
    }
    let resp = staff_ruling(w, s, team, &c, i);
    rule(w, s, resp, true);
}

/// How your staff rules on an arrest or a court day when you leave it to
/// them (read only: hand-off projections show it before you choose).
pub(crate) fn staff_ruling(w: &World, s: &Scene, team: Team, c: &super::courts::Case, i: usize) -> Response {
    let id = s.a as u32;
    let case = Date(s.c as i32);
    if s.b == COURT {
        let out = Outcome::of(s.f[0]);
        let ruled = last_ruling(w, id, case).cloned();
        let left =
            if out.guilty() { due_games(&c.what, again(w, i, case)) - served(w, team, id, ruled.as_ref()) } else { 0 };
        match left {
            _ if team.level() == Level::Nfl => Response::Wait,
            x if x <= 0 => Response::Wait,
            1 => Response::BenchGame,
            x => Response::Suspend(x.min(3) as u8),
        }
    } else {
        staff_arrest(w, team, &c.what)
    }
}

/// What your staff would rule on an arrest or a court day, and the charge
/// (hand-off projections).
pub(crate) fn staff_ruling_for(w: &World, s: &Scene) -> Option<(Response, String)> {
    let team = s.team.or(Team::seat(w))?;
    let i = super::person(w, s.a as u32)?;
    let c = case_of(w, s.a as u32, Date(s.c as i32))?;
    Some((staff_ruling(w, s, team, &c, i), c.what.clone()))
}
