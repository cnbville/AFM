//! A captaincy taken away for misconduct (2026-12-31).
//!
//! What real coaches do. It is a measure for an arrest or a public
//! embarrassment, alone or beside another one: Virginia Tech took it from
//! Caleb Woodson a week after naming him, on his DWI arrest, "with the
//! opportunity to earn it back" (August 2025); Washington took it from
//! Dwayne Haskins with a fine (December 2020); Oklahoma took it from Baker
//! Mayfield for one game, with the start (November 2017); Jabrill Peppers
//! came back to the Patriots without it after his arrest (2024). It lasts a
//! game or the season, the captains who are left carry on, and hardly
//! anyone has it back that season. It isn't automatic: Ithaca sat four
//! captains a game for a broken rule and all four stayed captains (2010).
//!
//! - **The measure** is offered where you rule on a captain of yours: a team
//!   rule, an arrest, a court day (`offer`). Picking it tells you what it
//!   comes to and changes nothing; the pick after it does (`answer`), alone
//!   or with any other ruling. On the 0-6 severity scale of a ruling a game
//!   without it is 2 and the season is 3, one more beside a benching or
//!   worse (`with`), so what is fair for the offense is read the same way as
//!   for every ruling (`rules::carry_out`).
//! - **He** takes it by who he is and what he did (`take`): it means more to
//!   a proud man, a leader and a loyal one; a professional who had it coming
//!   owns it. **The room** takes it by how high it has him in its own vote
//!   and by his friends on the team: past what he did, it costs you.
//! - **After**: for a game he has it back the morning after it. For the
//!   season nobody votes him in until he has earned it (`earned`: four clean
//!   weeks, or cleared by the court); then a captain asks you to give it
//!   back, or you do it yourself (`give_back`), sooner at a price.
//! - **A promise** of a captaincy he lost over what he did is off
//!   (`captain::verdict`); one you kept in August and took back for
//!   something small is broken.
//! - **Other head coaches** do it by the same rules, rarely (`ai`).
//!
//! Every size here is Claude's (proposed, not confirmed).

use super::{Kind, Scene, Team, Who, full, games_left, is_captain, list, list_mut, plays, season, season_end};
use crate::calendar::{self, Date, Event, Loudness};
use crate::player::Trait;
use crate::same::Same;
use crate::world::folk::rules::{self, Response, RuleKind};
use crate::world::folk::scene::PickKind;
use crate::world::folk::talks::{self, PromiseKind, PromiseTo, Reason};
use crate::world::folk::{Name, arrests, offfield, person, player_link, ties};
use crate::world::people::{self, Trouble};
use crate::world::stories::team_in_text;
use crate::world::storylines::{self, decided};
use crate::world::{World, folk};

/// The measure's answers in a discipline meeting: for the next game, for
/// the season (both only say what it comes to), then that alone, or leave
/// him his captaincy.
pub const GAME: u32 = 541;
pub const SEASON: u32 = 542;
pub const ALONE: u32 = 543;
pub const LEAVE: u32 = 544;

/// `Scene.b` of a captains' meeting that asks for a man's captaincy back
/// (`Scene.a` is the man).
pub const ASKS: u64 = 1;
/// That meeting's answers.
pub const BACK: u32 = 92;
pub const NOT_YET: u32 = 93;
pub const NOT_THIS_SEASON: u32 = 94;

/// `Ruling.captain`: his captaincy for a game, or for the season.
pub const FOR_A_GAME: u8 = 1;
pub const FOR_THE_SEASON: u8 = 2;

/// Clean days before the room would have him back as a captain.
pub const EARN_DAYS: i32 = 28;
/// Days before the captains ask again after "not yet".
const ASK_AGAIN: i32 = 21;
/// A man's file closes this long after (the next year's vote is past).
const KEEP_DAYS: i32 = 300;

/// What it does to his mood: for a man it means an ordinary lot to.
const HURT: f32 = -0.06;
/// Your name with the room for each step past what he did, by how high the
/// room has him (0.5 to 1.5 of it); and with a fair one.
const ROOM_PAST: f32 = 0.015;
const ROOM_FAIR: f32 = 0.01;
/// Each teammate's trust, and his friends' trust and mood, a step past.
const MATES_PAST: f32 = 0.004;
const FRIENDS_PAST: f32 = 0.01;
const FRIENDS_MOOD: f32 = -0.02;
/// Your name with the room when he has it back before he earned it, and his
/// trust when he has earned it.
const ROOM_SOON: f32 = 0.02;
const BACK_TRUST: f32 = 0.02;

/// One captaincy taken away, until he has it back or the next year's vote
/// is past.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Taken {
    pub id: u32,
    pub team: Team,
    pub on: Date,
    /// For the next game only.
    pub game: bool,
    /// How far past what he did it was, as the room saw it.
    pub past: i32,
    /// The court cleared him since.
    #[serde(default)]
    pub cleared: bool,
    /// The day the captains may ask for it back again.
    #[serde(default)]
    pub ask: Option<Date>,
    /// It won't come back this season.
    #[serde(default)]
    pub never: bool,
}

/// His captaincy, taken away and not back.
pub fn find(w: &World, id: u32) -> Option<&Taken> {
    w.folk.taken.iter().find(|t| t.id == id)
}

/// Whether he has earned it back: cleared by the court, or `EARN_DAYS` with
/// no new ruling, no open case and no suspension.
pub fn earned(w: &World, t: &Taken) -> bool {
    let id = t.id;
    let case = |i: usize| w.market.cases.iter().any(|c| c.person == i);
    if rules::sitting(w, id, w.today)
        || w.folk.cases.iter().any(|v| v.id == id)
        || arrests::running(w, id).is_some()
        || arrests::court_waiting(w, id)
        || person(w, id).is_none_or(case)
    {
        return false;
    }
    let again = w.folk.rules.answers_on(id).iter().any(|a| a.date > t.on && a.response != Response::Reinstate);
    !again && (t.cleared || t.on.days_to(w.today) >= EARN_DAYS)
}

/// Whether the room (or a coach picking) passes over him today: his
/// captaincy was taken away and he hasn't earned it back.
pub(super) fn barred(w: &World, i: usize) -> bool {
    !w.folk.taken.is_empty() && find(w, w.people[i].player.id).is_some_and(|t| t.game || t.never || !earned(w, t))
}

/// Whether what he did cost him the captaincy (never a man who lost it over
/// something small): a promise of one is off.
pub fn fair(w: &World, id: u32) -> bool {
    find(w, id).is_some_and(|t| !t.game && t.past <= 1)
}

/// The places of `team`'s that aren't open: a man who is without it for one
/// game.
pub(super) fn held(w: &World, team: Team) -> usize {
    w.folk.taken.iter().filter(|t| t.team == team && t.game).count()
}

/// The places another team plays on without: real teams rarely name a man
/// for one who lost it.
pub(super) fn quiet(w: &World, team: Team) -> usize {
    w.folk.taken.iter().filter(|t| t.team == team && !t.game).count()
}

/// A ruling's severity with his captaincy on it, on the same 0-6 scale.
pub(crate) fn with(captain: u8, sev: i32) -> i32 {
    let own = match captain {
        0 => return sev,
        FOR_A_GAME => 2,
        _ => 3,
    };
    if sev >= 2 { (sev.max(own) + 1).min(6) } else { own }
}

/// A ruling in words, with his captaincy on it.
pub fn words(r: Response, captain: u8, level: crate::calendar::Level) -> String {
    let own = match captain {
        0 => return r.words(level),
        FOR_A_GAME => "stripped of his captaincy for a game",
        _ => "stripped of his captaincy",
    };
    match r {
        Response::Talk | Response::Wait | Response::Council | Response::Reinstate => own.into(),
        _ => format!("{} and {own}", r.words(level)),
    }
}

// --- The measure in a discipline meeting ----------------------------------------------------

/// The captain of yours this meeting rules on.
fn yours(w: &World, s: &Scene) -> Option<(Team, usize)> {
    let team = s.team.or(Team::seat(w)).filter(|&t| Team::run(w) == Some(t))?;
    let i = person(w, s.a as u32)?;
    (matches!(team, Team::College(_) | Team::Nfl(_)) && is_captain(w, team, i)).then_some((team, i))
}

/// What the offense and his record call for, as the captaincy is weighed: a
/// rule as every ruling, an arrest by the charge at every level (a club
/// leaves the games to the league, never who wears the C).
fn due(w: &World, s: &Scene) -> i32 {
    if s.b >= arrests::ARREST {
        arrests::captain_due(w, s)
    } else {
        rules::rule_due(RuleKind::ALL[s.b as usize % RuleKind::ALL.len()], s.c.max(0) as u8)
    }
}

/// `due` and what he thinks he had coming (`his`), with his captaincy in
/// the ruling: a man who didn't do it still has less coming.
pub(crate) fn dues(w: &World, s: &Scene, captain: u8, d: i32, his: i32) -> (i32, i32) {
    if captain == 0 {
        return (d, his);
    }
    let up = due(w, s).max(d);
    (up, up - (d - his).max(0))
}

/// Puts the measure on the meeting when it is about a captain of yours.
pub(crate) fn offer(w: &World, s: &mut Scene) {
    s.f[2] = 0.0;
    if let Some((team, _)) = yours(w, s).filter(|_| !s.picks.is_empty()) {
        lay(w, s, team);
    }
}

fn lay(w: &World, s: &mut Scene, team: Team) {
    let d = due(w, s);
    let next = !games_left(w, team).is_empty() && super::named_this_year(w, team) && offfield::near(w, team);
    if next {
        s.pick(
            GAME,
            "Take his captaincy for the next game",
            "Captaincy",
            "firm",
            &format!("He has it back after it. {} You confirm it first.", rules::fit_words(with(FOR_A_GAME, 0) - d)),
        );
    }
    s.pick(
        SEASON,
        "Take his captaincy away",
        "Captaincy",
        "fiery",
        &format!("He can earn it back. {} You confirm it first.", rules::fit_words(with(FOR_THE_SEASON, 0) - d)),
    );
}

/// On every other ruling's hint while his captaincy goes with it.
const GOES_TOO: &str = " His captaincy goes with it.";

/// Whether a ruling picked now takes his captaincy too, so a typed one asks
/// first (`scene::asks_first`).
pub(crate) fn armed(s: &Scene, code: u32) -> bool {
    s.kind == Kind::Discipline && s.f[2] > 0.0 && code != LEAVE
}

fn own(code: u32) -> bool {
    (GAME..=LEAVE).contains(&code)
}

/// Your answer about his captaincy. None when it is dealt with here; else
/// the ruling's own code to carry out.
pub(crate) fn answer(w: &World, s: &mut Scene, code: u32) -> Option<u32> {
    let rest: Vec<_> = s.table.iter().filter(|p| !own(p.code)).cloned().collect();
    match code {
        GAME | SEASON => {
            let Some((team, i)) = yours(w, s) else {
                s.f[2] = 0.0;
                s.narrate("He isn't a captain any more.");
                s.picks = rest;
                return None;
            };
            let captain = if code == GAME { FOR_A_GAME } else { FOR_THE_SEASON };
            s.f[2] = captain as f32;
            s.narrate(comes_to(w, s, team, i, captain));
            s.pick(
                ALONE,
                "Take it, and leave it at that",
                "Captaincy",
                "firm",
                "His captaincy is the punishment. This can't be taken back today.",
            );
            if let Some(p) = s.picks.last_mut() {
                p.kind = PickKind::Final;
            }
            // The rest of the table stays: any of it goes with it.
            s.picks.extend(rest.into_iter().map(|mut p| {
                p.hint.push_str(GOES_TOO);
                p
            }));
            s.pick(LEAVE, "Leave him his captaincy", "Captaincy", "calm", "Nothing is taken. Rule on it as you like.");
            None
        }
        LEAVE => {
            s.f[2] = 0.0;
            s.picks = rest
                .into_iter()
                .map(|mut p| {
                    p.hint = p.hint.trim_end_matches(GOES_TOO).to_string();
                    p
                })
                .collect();
            offer(w, s);
            None
        }
        ALONE if s.b >= arrests::ARREST => Some(523),
        ALONE => Some(500),
        _ => Some(code),
    }
}

/// What taking it comes to, before you confirm: how it fits what he did, how
/// the room has him, his friends on the team and what happens to his place.
fn comes_to(w: &World, s: &Scene, team: Team, i: usize, captain: u8) -> String {
    let past = with(captain, 0) - due(w, s);
    let id = w.people[i].player.id;
    let place = match people::room_vote(w, team, false, false).iter().position(|&j| j == i) {
        Some(0) => "The room looks to him before anyone else.",
        Some(k) if k < full(team) => "He is one of the men the room looks to first.",
        _ => "The room has other men it looks to first.",
    };
    let n = friends(w, team, id).len();
    let near = match n {
        0 => String::new(),
        n => format!(" He has {} close {} on the team.", folk::count_words(n), folk::noun(n, "friend")),
    };
    let cost = if past >= 2 { " The room and his friends will hold it against you." } else { "" };
    let then = if captain == FOR_A_GAME {
        "He'd have it back after the next game, and nobody takes his place."
    } else {
        "The other captains carry on or another man steps in, and he can earn it back."
    };
    format!("{} {place}{near}{cost} {then}", rules::fit_words(past))
}

/// His captaincy as this ruling takes it: 0, for a game or for the season.
/// A man who leaves the team loses it anyway.
pub(crate) fn pending(w: &World, s: &Scene, i: usize, r: Response) -> u8 {
    let c = s.f[2] as u8;
    if s.kind != Kind::Discipline || c == 0 || r == Response::Dismiss {
        return 0;
    }
    let team = s.team.or(Team::seat(w));
    if team.is_some_and(|t| is_captain(w, t, i)) { c.min(FOR_THE_SEASON) } else { 0 }
}

/// His friends on the team, closest first.
fn friends(w: &World, team: Team, id: u32) -> Vec<usize> {
    let roster = team.roster(w);
    ties::friends(w, id).into_iter().filter_map(|x| person(w, x)).filter(|j| roster.contains(j)).collect()
}

/// How high the room has him: 1 the man it looks to first, 0 outside its
/// first dozen.
fn esteem(w: &World, team: Team, i: usize) -> f32 {
    let at = people::room_vote(w, team, false, false).iter().position(|&j| j == i);
    at.map_or(0.0, |k| (1.0 - k as f32 / 12.0).max(0.0))
}

/// How much it means to him: a proud man, a leader and a loyal one most.
fn means(w: &World, i: usize) -> f32 {
    let t = &w.people[i].player.personality.traits;
    let z = 0.3 * t.z(Trait::Ego) + 0.3 * t.z(Trait::Leadership) + 0.15 * t.z(Trait::Loyalty);
    (1.0 + z as f32).clamp(0.4, 1.8)
}

/// Whether he owns it: a professional or loyal man who had it coming.
fn owns(w: &World, i: usize, past: i32) -> bool {
    let t = &w.people[i].player.personality.traits;
    past <= 1 && t.z(Trait::Professionalism) + 0.5 * t.z(Trait::Loyalty) > 0.3
}

/// What he says to it: the bank's key and the words when it has none.
pub(crate) fn says(w: &World, i: usize, past: i32) -> (&'static str, &'static str) {
    let ego = w.people[i].player.personality.traits.z(Trait::Ego);
    if owns(w, i, past) {
        ("rules.captain.owns", "I let the guys down, Coach. I'd have handed it to you myself.")
    } else if past >= 2 || ego > 0.8 {
        ("rules.captain.angry", "They made me a captain, Coach. Not you.")
    } else {
        ("rules.captain.hurt", "That one hurts, Coach. The guys gave me that.")
    }
}

/// How a captaincy is taken: how far past what he did (as he and as the room
/// see it) and what for, in words after his name.
pub(crate) struct Take {
    pub captain: u8,
    pub his: i32,
    pub room: i32,
    pub why: &'static str,
}

/// Takes `i`'s captaincy of `team` today: off the list, how he and the room
/// take it, the news and his story. Returns what you see of it.
pub(crate) fn take(w: &mut World, team: Team, i: usize, t: &Take) -> Vec<String> {
    let mine = Team::run(w) == Some(team);
    let game = t.captain == FOR_A_GAME;
    let id = w.people[i].player.id;
    let high = esteem(w, team, i);
    let mates = friends(w, team, id);
    let Some(v) = list_mut(w, team) else { return Vec::new() };
    v.retain(|&j| j != i);
    w.folk.taken.retain(|x| x.id != id);
    let entry = Taken { id, team, on: w.today, game, past: t.room, cleared: false, ask: None, never: false };
    w.folk.taken.push(entry);
    // Him.
    let past = (t.his - 1).max(0) as f32;
    let m = means(w, i) * if game { 0.5 } else { 1.0 };
    let dm = HURT * m * (1.0 + 0.5 * past) * if owns(w, i, t.his) { 0.5 } else { 1.0 };
    talks::mood_event(w, id, Reason::Discipline, dm);
    let mut out = vec![if game {
        "He isn't a captain for the next game.".to_string()
    } else {
        "He is no longer a captain.".to_string()
    }];
    // The room.
    if mine {
        let over = (t.room - 1).max(0) as f32;
        let q = &mut w.people[i];
        q.trust = (q.trust - 0.02 * m * past).clamp(0.0, 1.0);
        if over > 0.0 {
            let size = over * (0.5 + high);
            w.folk.mine.word(Name::Room, -ROOM_PAST * size);
            for j in team.roster(w).into_iter().filter(|&j| j != i) {
                let by = MATES_PAST * size + if mates.contains(&j) { FRIENDS_PAST * over } else { 0.0 };
                w.people[j].trust = (w.people[j].trust - by).clamp(0.0, 1.0);
            }
            for &j in &mates {
                let friend = w.people[j].player.id;
                talks::mood_event(w, friend, Reason::Discipline, FRIENDS_MOOD * over);
            }
            let first = mates.first().map(|&j| player_link(w, j));
            out.push(match first {
                Some(f) if high >= 0.5 => {
                    format!("The room looks to him and thinks it's far too much. {f} takes it hardest.")
                }
                Some(f) => format!("The room thinks it's too much for what he did. {f} takes it hardest."),
                None if high >= 0.5 => "The room looks to him and thinks it's far too much for what he did.".into(),
                None => "The room thinks it's too much for what he did.".into(),
            });
        } else {
            w.folk.mine.word(Name::Room, ROOM_FAIR);
            out.push("The room sees a captain held to the rules like everyone else.".into());
        }
        if !game && season(w, team).is_some() {
            let x = (player_link(w, i), "lost his captaincy".to_string());
            w.folk.captains.gone.push(x);
        }
        if !game && t.room >= 2 {
            broken(w, id);
        }
    }
    folk::season_mood::reread(w, team);
    // His record, the news and his story.
    let p = &mut w.people[i];
    let age = p.row_age();
    if !game {
        p.note_again(format!("Stripped of his captaincy at {age} {}.", t.why), || {
            format!("Stripped of his captaincy again at {age} {}.", t.why)
        });
    }
    let here = crate::text::upper_first(&team_in_text(w, storylines::team_key(team)));
    let name = w.people[i].name.clone();
    let text =
        format!("{here} took {name}'s captaincy away{} {}.", if game { " for the next game" } else { "" }, t.why);
    tell(w, team, i, &text);
    out
}

/// A fact about his captaincy: in the stories he leads, or in the news on
/// its own.
fn tell(w: &mut World, team: Team, i: usize, text: &str) {
    let id = w.people[i].player.id;
    if decided::captaincy(w, team, id, text) {
        return;
    }
    let loud = if rules::is_star(w, i) { Loudness::Medium } else { Loudness::Small };
    let name = folk::plain(&w.people[i].name);
    let mut e = Event::new(w.today, team.level(), calendar::Kind::News, loud, folk::plain(text))
        .rule("people: captaincy")
        .person(id, &name);
    e = match team {
        Team::College(p) => e.program(p),
        Team::Nfl(t) => e.team(t),
        _ => e,
    };
    w.calendar.post(e);
}

/// A captaincy you promised him and kept this season, taken back for
/// something small: the promise is broken.
fn broken(w: &mut World, id: u32) {
    let from = w.dates.fall_camp.add(-60);
    let kept: Vec<usize> = (0..w.folk.promises.len())
        .filter(|&k| {
            let p = &w.folk.promises[k];
            p.to == PromiseTo::Player(id)
                && p.kind == PromiseKind::Captain
                && p.kept == Some(true)
                && !p.released
                && p.due >= from
                && p.due <= w.today
        })
        .collect();
    for &k in &kept {
        w.folk.promises[k].kept = None;
    }
    super::judge(w, kept);
}

// --- Getting it back ------------------------------------------------------------------------

/// The court cleared him: he needn't earn it.
pub(crate) fn cleared(w: &mut World, id: u32) {
    for t in w.folk.taken.iter_mut().filter(|t| t.id == id) {
        t.cleared = true;
    }
}

/// Every morning: a man without it for a game has it back once his team has
/// played, the files of men who left close, another team gives it back now
/// and then, and at your team a captain asks for a man who has earned it.
pub(super) fn day(w: &mut World, d: Date) {
    if w.folk.taken.is_empty() {
        return;
    }
    let all = std::mem::take(&mut w.folk.taken);
    let (stay, _): (Vec<_>, Vec<_>) = all.into_iter().partition(|t| {
        t.on.days_to(d) <= KEEP_DAYS
            && person(w, t.id).is_some_and(|i| !super::left(w, t.team, i) && !list(w, t.team).contains(&i))
    });
    w.folk.taken = stay;
    let served = |t: &Taken| {
        let games = folk::facts::team_games(w, t.team);
        games.iter().any(|g| g.0 >= t.on && g.0 < d) || !games.iter().any(|g| g.0 >= d)
    };
    let back: Vec<Taken> = w.folk.taken.iter().filter(|t| t.game && served(t)).cloned().collect();
    for t in back {
        w.folk.taken.retain(|x| x.id != t.id);
        let Some(i) = person(w, t.id) else { continue };
        if let Some(v) = list_mut(w, t.team) {
            v.push(i);
        }
        if Team::seat(w) == Some(t.team) {
            let text = format!("{} is a captain again after his game without it.", player_link(w, i));
            folk::note(w, "rules", "The captains".into(), text, None);
        }
    }
    // Another head coach decides once, the first day the man has earned it.
    let due: Vec<Taken> = w
        .folk
        .taken
        .iter()
        .filter(|t| Team::run(w) != Some(t.team) && t.ask.is_none() && !t.never && earned(w, t))
        .cloned()
        .collect();
    for t in due {
        for x in w.folk.taken.iter_mut().filter(|x| x.id == t.id) {
            x.ask = Some(d);
        }
        let Some(i) = person(w, t.id) else { continue };
        if season(w, t.team).is_none() || super::strict(w, t.team) || !plays(w, t.team, i, season_end(w, t.team)) {
            continue;
        }
        let p = if t.cleared { 0.6 } else { 0.25 * esteem(w, t.team, i) as f64 };
        if folk::roll(w, 0xCA97_0B0C ^ d.0 as u64, t.id as u64) < p {
            put_back(w, t.team, i);
        }
    }
}

/// He is a captain again: on the list, off this one, and the news.
fn put_back(w: &mut World, team: Team, i: usize) {
    let id = w.people[i].player.id;
    w.folk.taken.retain(|x| x.id != id);
    super::seat_one(w, team, i);
    let here = crate::text::upper_first(&team_in_text(w, storylines::team_key(team)));
    let text = format!("{here} gave {} his captaincy back.", w.people[i].name);
    tell(w, team, i, &text);
}

/// Your man who has earned it back and whom the room still looks to: his
/// captains ask you for him. Called on the day of the week's team meeting.
pub(super) fn asks(w: &mut World, team: Team, d: Date) {
    let Some(last) = season(w, team) else { return };
    let vote = people::room_vote(w, team, false, false);
    let high = |i: usize| vote.iter().position(|&j| j == i).is_some_and(|k| k < full(team) + 4);
    let man = w
        .folk
        .taken
        .iter()
        .filter(|t| t.team == team && !t.game && !t.never && t.ask.is_none_or(|a| a <= d) && earned(w, t))
        .find(|t| person(w, t.id).is_some_and(|i| high(i) && plays(w, team, i, last)));
    let Some(id) = man.map(|t| t.id) else { return };
    if speaker(w, team, last).is_none() {
        return;
    }
    for t in w.folk.taken.iter_mut().filter(|t| t.id == id) {
        t.ask = Some(d.add(ASK_AGAIN));
    }
    let name = person(w, id).map_or_else(String::new, |i| folk::plain(&w.people[i].name));
    let mut s = Scene::new(Kind::Captains, d, format!("The captains ask about {name}"));
    s.place = "Your office".into();
    s.team = Some(team);
    s.his_ask = true;
    s.a = id as u64;
    s.b = ASKS;
    folk::scene::add(w, s);
}

/// The captain who speaks for the room: the one with the most say.
fn speaker(w: &World, team: Team, last: Date) -> Option<usize> {
    let lead = |i: &usize| w.people[*i].player.personality.traits.get(Trait::Leadership);
    let here = list(w, team).iter().copied().filter(|&i| super::lost(w, i, last).is_none());
    here.max_by(|a, b| lead(a).same_cmp(&lead(b)))
}

/// The man of an `ASKS` meeting while it is still yours to answer.
fn asked(w: &World, s: &Scene) -> Option<(Team, usize)> {
    let team = s.team.filter(|&t| Team::run(w) == Some(t))?;
    let t = find(w, s.a as u32).filter(|t| t.team == team)?;
    person(w, t.id).map(|i| (team, i))
}

pub(super) fn meet(w: &mut World, s: &mut Scene) {
    let from = asked(w, s).and_then(|(team, i)| Some((team, i, speaker(w, team, season_end(w, team))?)));
    let Some((_, i, from)) = from else {
        s.outcome.push("There is nothing left to settle.".into());
        s.end();
        return;
    };
    s.who = vec![Who::Player(w.people[from].player.id), Who::Player(s.a as u32)];
    let t = find(w, s.a as u32).cloned();
    let weeks = t.as_ref().map_or(0, |t| t.on.days_to(w.today) / 7).max(1) as usize;
    let clean = if t.is_some_and(|t| t.cleared) {
        "His case ended without a conviction".to_string()
    } else {
        format!("He hasn't broken a rule in the {} {} since", folk::count_words(weeks), folk::noun(weeks, "week"))
    };
    let him = player_link(w, i);
    s.narrate(format!("You took {him}'s captaincy away. {clean}."));
    let name = folk::plain(&w.people[i].name);
    let speaks = w.people[from].name.clone();
    s.them(&speaks, format!("Coach, {name} has done it right since. The guys want him back as a captain."), None);
    s.pick(
        BACK,
        "Give it back to him",
        "Praise",
        "warm",
        "He has earned it, and the room asked. He's a captain today.",
    );
    s.pick(NOT_YET, "Not yet", "Tell it straight", "firm", "They can ask again in three weeks.");
    s.pick(
        NOT_THIS_SEASON,
        "Not this season",
        "Tell it straight",
        "firm",
        "It's settled until next year's vote. He takes it hard.",
    );
}

pub(super) fn answer_ask(w: &mut World, s: &mut Scene, code: u32) {
    let Some((team, i)) = asked(w, s) else {
        s.outcome.push("There is nothing left to settle.".into());
        s.end();
        return;
    };
    let him = player_link(w, i);
    match code {
        BACK => {
            let said = give(w, team, i, false);
            s.outcome.push(said);
        }
        NOT_THIS_SEASON => {
            let id = s.a as u32;
            for t in w.folk.taken.iter_mut().filter(|t| t.id == id) {
                t.never = true;
            }
            talks::mood_event(w, id, Reason::Discipline, HURT * 0.5 * means(w, i));
            s.outcome.push(format!("{him} isn't a captain again this season."));
        }
        _ => s.outcome.push(format!("{him} waits. The captains can ask you again in three weeks.")),
    }
    s.end();
}

/// You didn't hold it: he waits.
pub(super) fn hand(w: &mut World, s: &mut Scene) {
    s.handed = Some("nobody".into());
    if let Some((_, i)) = asked(w, s) {
        s.outcome.push(format!("{} waits. The captains can ask you again in three weeks.", player_link(w, i)));
    }
}

/// Whether you can give him his captaincy back today; true when it is
/// sooner than he has earned it.
pub fn can_give(w: &World, id: u32) -> Result<bool, String> {
    let team = Team::to_run(w, "Who is a captain")?;
    let i = person(w, id).filter(|i| team.roster(w).contains(i)).ok_or("He's not on your team.")?;
    let Some(t) = find(w, id).filter(|t| t.team == team) else {
        return Err(if is_captain(w, team, i) { "He is a captain." } else { "He hasn't lost a captaincy." }.into());
    };
    if t.game {
        return Err("He has it back after the next game.".into());
    }
    if rules::sitting(w, id, w.today) {
        return Err("He is suspended: he can have it back once he plays.".into());
    }
    Ok(!earned(w, t))
}

/// You give him his captaincy back.
pub fn give_back(w: &mut World, id: u32) -> Result<String, String> {
    let soon = can_give(w, id)?;
    let team = Team::to_run(w, "Who is a captain")?;
    let i = person(w, id).ok_or("He's not on your team.")?;
    // The captains needn't ask any more.
    let open = |s: &&Scene| s.kind == Kind::Captains && s.b == ASKS && s.a == id as u64 && !s.done;
    let ids: Vec<u32> = w.folk.scenes.iter().filter(open).map(|s| s.id).collect();
    for sid in ids {
        folk::scene::leave(w, sid, |_, s| s.outcome.push("You gave it back to him yourself.".into()));
    }
    let said = give(w, team, i, soon);
    folk::note(w, "rules", "You".into(), said.clone(), None);
    Ok(said)
}

fn give(w: &mut World, team: Team, i: usize, soon: bool) -> String {
    let him = player_link(w, i);
    w.folk.captains.gone.retain(|(n, _)| *n != him);
    put_back(w, team, i);
    // A place you left open for him is filled.
    let places = super::short(w, team, season_end(w, team));
    w.folk.captains.open = w.folk.captains.open.min(places);
    if soon {
        w.folk.mine.word(Name::Room, -ROOM_SOON);
        format!("{him} is a captain again. The room noticed how soon it was.")
    } else {
        let q = &mut w.people[i];
        q.trust = (q.trust + BACK_TRUST).clamp(0.0, 1.0);
        format!("{him} is a captain again, and he earned it.")
    }
}

// --- Other head coaches ---------------------------------------------------------------------

/// How often a head coach takes a captain's place from him over trouble: by
/// what it cost him, by how strict the coach is, and less for a star under a
/// coach who isn't. `police`: an arrest, by whether the charge is one a
/// team answers for.
pub(crate) fn chance(sev: i32, police: bool, discipline: f64, star: bool) -> f64 {
    let base = match (police, sev) {
        (true, 0) => 0.3,
        (true, _) => 0.5,
        (false, ..=1) => 0.0,
        (false, 2) => 0.06,
        (false, 3) => 0.3,
        (false, _) => 0.45,
    };
    let strict = (1.0 + 0.06 * (discipline - 10.0)).clamp(0.5, 1.5);
    let soft = if star && discipline < 12.0 { 0.7 } else { 1.0 };
    (base * strict * soft).clamp(0.0, 0.9)
}

/// Whether `team`'s head coach takes it, and for how long: 0 when he leaves
/// it, or the season hasn't a game left.
fn decides(w: &World, team: Team, i: usize, sev: i32, police: bool) -> u8 {
    if !is_captain(w, team, i) || !super::named_this_year(w, team) || games_left(w, team).is_empty() {
        return 0;
    }
    let id = w.people[i].player.id;
    let disc = team.head_coach(w).filter(|&c| c < w.coaches.len()).map_or(10.0, |c| w.coaches[c].measured().discipline);
    let key = 0xCA97_0001 ^ (w.today.0 as u64) << 8;
    if folk::roll(w, key, id as u64) >= chance(sev, police, disc, rules::is_star(w, i)) {
        return 0;
    }
    // A small thing costs a game of it.
    let short = if police {
        0.15
    } else if sev <= 2 {
        0.9
    } else {
        0.4
    };
    if offfield::near(w, team) && folk::roll(w, key ^ 0x51, id as u64) < short { FOR_A_GAME } else { FOR_THE_SEASON }
}

/// Another team's captain in trouble, with what it cost him (`sev`): his
/// head coach may take his captaincy too. Never at the team you run.
pub(crate) fn ai(w: &mut World, team: Team, i: usize, sev: i32, police: bool) {
    if Team::run(w) == Some(team) || !matches!(team, Team::College(_) | Team::Nfl(_)) {
        return;
    }
    let captain = decides(w, team, i, sev, police);
    if captain == 0 {
        return;
    }
    let why = if police { "following his arrest" } else { "for a violation of team rules" };
    take(w, team, i, &Take { captain, his: 0, room: 0, why });
}

/// A pro's arrest at another club. A failed test is the league's to punish.
pub(crate) fn ai_arrest(w: &mut World, t: usize, i: usize, kind: Trouble) {
    let team = Team::Nfl(t);
    if Team::seat(w) != Some(team) && !matches!(kind, Trouble::Ped | Trouble::Gambling) {
        let sev = i32::from(matches!(kind, Trouble::Domestic | Trouble::Assault | Trouble::Weapons));
        ai(w, team, i, sev, true);
    }
}

/// An assistant's head coach rules on an arrest of theirs (`arrests::file`):
/// whether his captaincy goes with it.
pub(crate) fn his_coach(w: &World, s: &mut Scene) {
    if let (Some(team), Some(i)) = (s.team, person(w, s.a as u32))
        && s.b == arrests::ARREST
    {
        s.f[2] = decides(w, team, i, due(w, s), true) as f32;
    }
}
