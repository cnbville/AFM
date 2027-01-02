//! Portal recruiting for your program (Cain 2026-11-07: "there is no
//! reason why I shouldn't have the same options with a portal player that
//! I have with an HS player"): calls, a campus visit and a home visit with
//! their talks, a promise of a role, and the satisfaction bar ("when it's
//! met it's decided immediately"), on the portal's own clock. Every AI
//! staff calls the entrants it wants and hosts him when it is one of his
//! finalists, by the same code (`recruiting::suitors`, `finalist_visits`);
//! these are yours. Sizes are Claude's picks (proposed, not confirmed).

use super::college::{Plan, PortalTalk, VisitKind, VisitState};
use super::{index_of, note, program, tell};
use crate::calendar::Date;
use crate::calendar::date_text;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::background::Decider;
use crate::world::folk::dialogue::{self, AT_HOME, ON_CAMPUS, ON_PHONE};
use crate::world::recruiting as rec;
use crate::world::season::key_normal;
use crate::world::{Stage, World};

/// An official visit's pull, as a recruit's (0.004 for the contact, 0.02
/// for the visit; proposed, not confirmed).
pub(crate) const VISIT_PULL: f64 = 0.024;

/// How far a campus can surprise a transfer, in appeal points: half a
/// recruit's (`FEEL_SD` 0.07), since he has lived a college program
/// already (proposed, not confirmed).
const FEEL_SD: f64 = 0.035;

/// A middle transfer's satisfaction bar, in appeal points: how far his
/// best option must lead the next before he stops shopping (proposed, not
/// confirmed: about a sold official visit and a good talk together, or a
/// third more money than the next school's for a player who weighs money
/// in the middle).
const BAR: f64 = 0.06;

/// With nobody else after him, he weighs your offer against waiting for
/// one: his lead at the money a school of your level usually offers him
/// (`offer_read`; proposed, not confirmed).
pub(crate) const ALONE: f64 = 0.08;

/// How a campus felt to him on his visit, in appeal points (his own draw
/// for each school, keyed by the day he entered).
pub(crate) fn feel(w: &World, i: usize, j: usize, entered: Date) -> f64 {
    let p = &w.people[i];
    let seed = w.options.seed as u64 ^ (entered.0 as u64) << 20 ^ 0x9F;
    FEEL_SD * key_normal(seed ^ j as u64, p.player.id as u64)
}

fn feel_words(f: f64) -> &'static str {
    match f / FEEL_SD {
        z if z > 1.0 => "He came away sold on the place.",
        z if z > 0.3 => "He liked what he saw.",
        z if z > -0.3 => "He was polite, hard to read.",
        z if z > -1.0 => "He left lukewarm.",
        _ => "It didn't click for him.",
    }
}

/// His own satisfaction bar (Cain: "I'm not saying that every player
/// should have the same or a set list"): higher with ego (he enjoys being
/// courted), ambition (he wants to see every door) and a handler shopping
/// him, lower with loyalty (once he likes a place, he's in) and love of
/// the game (he wants to play, not shop), and a draw of his own (spread
/// about a third either way). It falls to half by his decision day: the
/// longer he waits, the less he needs. Real entrants commit anywhere from
/// the day they enter to the window's last week; the fast ones have a
/// clear first choice. Proposed, not confirmed.
pub fn bar(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    let own = own_bar(w, i, BAR);
    match p.cal.portal {
        Some(e) => {
            let span = e.entered.days_to(e.decide_by).max(1) as f64;
            let left = w.today.days_to(e.decide_by).max(0) as f64;
            own * (0.5 + 0.5 * (left / span).min(1.0))
        }
        None => own,
    }
}

/// A player's own bar on `base`: his traits and his draw (`bar`).
pub(crate) fn own_bar(w: &World, i: usize, base: f64) -> f64 {
    let p = &w.people[i];
    let t = &p.player.personality.traits;
    let f = |x: u8| x as f64 - 10.0;
    let z = 0.04 * f(t.ego) + 0.03 * f(t.ambition)
        - 0.04 * f(t.loyalty)
        - 0.03 * (p.player.personality.love_of_game - 10.0)
        + if p.family.decider == Decider::Handler { 0.3 } else { 0.0 }
        + 0.25 * key_normal(w.options.seed as u64 ^ 0xBA2, p.player.id as u64);
    base * z.clamp(-1.2, 1.2).same_exp()
}

/// Your lead over his next option, in appeal points (None: you aren't
/// first), from the race.
pub fn lead(race: &[(usize, f64)], j: usize, alone: f64) -> Option<f64> {
    let first = race.first()?;
    if first.0 != j {
        return None;
    }
    Some(race.get(1).map_or(alone, |s| first.1 - s.1))
}

/// Your staff's read of where you stand with him against his bar: 0 far
/// off, 1 there (the screens' meter; the numbers stay in the engine).
pub fn meter(w: &World, i: usize) -> Option<f64> {
    read_shown(w, i).map(|x| x.meter)
}

/// Your staff's read of where your offer stands with him today, in words
/// and as the meter (recruit negotiation, items 1 and 9).
pub fn read_shown(w: &World, i: usize) -> Option<super::offer_read::Shown> {
    let j = program(w)?;
    let r = super::offer_read::read(w, i, j, None, 0.0)?;
    Some(super::offer_read::shown(w, i, &r))
}

/// The race as your staff reads it: every program after him, best first.
pub fn race(w: &World, i: usize) -> Vec<(usize, f64)> {
    rec::portal_race(w, i)
}

/// Where you stand with him today, reason by reason: his top three besides
/// you and yours, as his decision weighs each (None when he isn't
/// shopping or you aren't in his race).
pub fn stand(w: &World, i: usize) -> Option<super::college::Stand> {
    let j = program(w)?;
    stand_of(&rec::portal_reasons(w, i), j, w.today)
}

/// Tests only: the winter window opens today and closes in `days` days, as
/// it does on its day on the calendar (`recruiting::portal_open`), so a
/// screen test can chase a transfer without playing to January. The game
/// never calls it.
#[doc(hidden)]
pub fn open_window_now(w: &mut World, days: i32) {
    let close = w.today.add(days);
    rec::portal_open(w, crate::world::clock::PortalWindow::Winter, close);
}

/// Your roster for the portal's season as a transfer counts it, and its
/// limit (None outside a window): at the limit your offer is out of every
/// race, unless the sandbox lifts the limits.
pub fn your_room(w: &World) -> Option<(usize, usize)> {
    let j = program(w)?;
    if w.sandbox(crate::world::sandbox::Switch::RosterLimits) {
        return None;
    }
    rec::portal_roster(w, j)
}

/// How much each of six reasons counts with a transfer (close to home,
/// playing time, money, development, winning and the name, academics).
/// True values: a screen shows them only through your staff's read.
pub fn transfer_weights(w: &World, i: usize) -> [f64; 6] {
    rec::transfer_weights(w, i)
}

/// Every program in his race with its reasons, best first (trial tooling
/// and the screens' read; the numbers are his own).
pub fn reasons(w: &World, i: usize) -> Vec<rec::PortalReasons> {
    rec::portal_reasons(w, i)
}

fn stand_of(reasons: &[rec::PortalReasons], j: usize, today: crate::calendar::Date) -> Option<super::college::Stand> {
    reasons.iter().position(|r| r.program == j)?;
    let rows = reasons
        .iter()
        .enumerate()
        .filter(|(n, r)| r.program == j || *n < 4)
        .map(|(n, r)| super::college::StandRow {
            program: r.program,
            place: n as u16 + 1,
            nil: r.nil as f32,
            role: r.role,
            parts: r.parts.map(|x| x.0 as f32),
            hosted: r.hosted,
        })
        .collect::<Vec<_>>();
    // Three others at most, then yours.
    let mut others: Vec<super::college::StandRow> = rows.iter().filter(|r| r.program != j).take(3).cloned().collect();
    others.extend(rows.into_iter().filter(|r| r.program == j));
    Some(super::college::Stand { date: today, schools: reasons.len() as u16, rows: others })
}

fn target_mut(w: &mut World, id: u32) -> Option<&mut super::college::PortalTarget> {
    w.front_office.college.portal.iter_mut().find(|t| t.id == id && !t.settled)
}

fn target(w: &World, id: u32) -> Option<&super::college::PortalTarget> {
    w.front_office.college.portal.iter().find(|t| t.id == id && !t.settled)
}

/// He is shopping now: in the portal, his window open. A playoff team's
/// entrant is shopping once his team is out and his day has come; `held`
/// alone doesn't say he is still on hold, since he keeps it for the record
/// (minor bug 373).
fn shopping(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    p.stage == Stage::College && p.cal.portal.is_some_and(|e| !e.on_hold() && e.entered <= w.today)
}

fn first(w: &World, i: usize) -> String {
    w.people[i].name.split_whitespace().next().unwrap_or("He").to_string()
}

/// The place he'd have with you: his role and the money.
pub(crate) fn place(w: &World, i: usize, j: usize) -> (PlayingTime, f64) {
    rec::portal_place(w, i, j).map_or((PlayingTime::Backup, 0.0), |p| (p.0, p.1))
}

/// A talk's pull, kept: the latest at each place (a call, his home, your
/// campus), as a living room's is.
pub(crate) fn talked(w: &mut World, id: u32, at: f32, lean: f32, pitch: &str) {
    let Some(i) = index_of(w, id) else { return };
    if !shopping(w, i) {
        return;
    }
    let today = w.today;
    let Some(t) = target_mut(w, id) else { return };
    let at = at as u8;
    t.talks.retain(|x| x.at != at);
    t.talks.push(PortalTalk { date: today, at, lean, pitch: pitch.to_string() });
}

/// Your case with an entrant you chase (talk facts lane L5), to change.
/// A save from before the case starts it from the talks it kept.
pub(crate) fn case_mut(w: &mut World, id: u32) -> Option<&mut crate::world::folk::case::Case> {
    let j = program(w)?;
    let t = target_mut(w, id)?;
    if t.case.is_empty() && !t.talks.is_empty() {
        t.case.again = t.talks.iter().map(|x| x.lean).sum();
    }
    t.case.prog = j as u16;
    Some(&mut t.case)
}

/// Your case with an entrant you chase.
pub(crate) fn case_of(w: &World, id: u32) -> Option<&crate::world::folk::case::Case> {
    target(w, id).map(|t| &t.case)
}

/// Your case with an entrant you chase as it stands, read-only (as
/// `case_mut` would find it).
pub(crate) fn case_with(w: &World, id: u32) -> Option<crate::world::folk::case::Case> {
    program(w)?;
    target(w, id).map(case_now)
}

/// Your promise of a role is on his file (0 a starting job, 1 a real role,
/// 2 how you'd use him).
pub(crate) fn promised(w: &World, id: u32) -> Option<(u8, Date)> {
    target(w, id).and_then(|t| t.promise)
}

/// You promise him a role: (its pull, how far he believes it, the role he'd
/// have with you anyway). Kept on his file; logged as your promise the day
/// he lands with you.
pub(crate) fn promise(w: &mut World, id: u32, kind: u8) -> Option<(f64, f64, PlayingTime)> {
    let i = index_of(w, id)?;
    let j = program(w)?;
    let (role, _, perf, bar) = rec::portal_place(w, i, j)?;
    let (pull, belief) = dialogue::promise_pull(w, i, kind, role, perf, bar);
    let today = w.today;
    let t = target_mut(w, id)?;
    t.promise = Some((kind, today));
    let name = w.people[i].name.clone();
    let what = if kind == 0 { "a starting job" } else { "a real role" };
    note(w, format!("Promised portal entrant {name} {what}."), Some(id));
    Some((pull, belief, role))
}

/// You tell a transfer how you'd use him (the promises on usage): it pulls
/// as a real role does, its term kept beside his file until he comes
/// (`Folk::usage_pledges`), its belief read from the term.
pub(crate) fn promise_usage(
    w: &mut World,
    id: u32,
    u: crate::world::folk::usage::Usage,
) -> Option<(f64, f64, PlayingTime)> {
    let i = index_of(w, id)?;
    let j = program(w)?;
    let (role, _, perf, bar) = rec::portal_place(w, i, j)?;
    let today = w.today;
    let t = target_mut(w, id)?;
    t.promise = Some((dialogue::USAGE, today));
    w.folk.usage_pledges.retain(|x| !(x.0 == id && x.1 == j));
    w.folk.usage_pledges.push((id, j, u));
    // Read once the term is on his file: his race reads the same pull.
    let (pull, belief) = dialogue::promise_pull(w, i, dialogue::USAGE, role, perf, bar);
    let name = w.people[i].name.clone();
    note(w, format!("Promised portal entrant {name} {}.", u.words()), Some(id));
    Some((pull, belief, role))
}

/// After a talk: he may have heard enough.
pub(crate) fn after_talk(w: &mut World, id: u32) -> Option<String> {
    check(w, id)
}

/// Your offer clears his bar: he tells you yes today, and is yours
/// tonight, when the portal's decisions are made. Some words for you.
pub(crate) fn check(w: &mut World, id: u32) -> Option<String> {
    let j = program(w)?;
    let i = index_of(w, id)?;
    let t = target(w, id)?;
    if t.offered.is_none() || t.committed.is_some() || !shopping(w, i) {
        return None;
    }
    let reasons = rec::portal_reasons(w, i);
    // Where you stand, kept for the why if he picks someone else.
    let kept = stand_of(&reasons, j, w.today);
    if let Some(t) = target_mut(w, id) {
        t.stand = kept;
    }
    // The one read of where your offer stands (`offer_read`): alone, your
    // money against his wait for another offer.
    if !super::offer_read::read(w, i, j, None, 0.0)?.commits() {
        return None;
    }
    let today = w.today;
    if let Some(t) = target_mut(w, id) {
        t.committed = Some(today);
    }
    if let Some(e) = w.people[i].cal.portal.as_mut() {
        e.decide_by = today;
    }
    close_visits(w, id, "He told you yes before the day came.");
    let name = w.people[i].name.clone();
    let pos = w.people[i].player.position;
    let text = format!(
        "{name} ({pos}) commits to you: your offer gave him what he needed, and he's done shopping. \
         He signs tonight."
    );
    note(w, format!("{name} committed from the portal."), Some(id));
    tell(w, today, text.clone(), false);
    Some(text)
}

/// Why you can't take a transfer's yes yourself today (`take_yes`), or None
/// when he waits only for your word.
pub fn force_block(w: &World, id: u32) -> Option<String> {
    let Some(j) = program(w) else { return Some("You have no college job.".into()) };
    let Some(i) = index_of(w, id) else { return Some("No such player.".into()) };
    if let Err(why) = super::college::may_transfer(w, i, j) {
        return Some(why);
    }
    let Some(t) = target(w, id).filter(|t| t.offered.is_some()) else {
        return Some("He doesn't hold your offer.".into());
    };
    if t.committed.is_some() {
        return Some("He's told you yes already. He signs tonight.".into());
    }
    if !shopping(w, i) {
        return Some("He isn't in the portal today.".into());
    }
    let yes = super::offer_read::with_a_place(w, i, j).is_some_and(|r| r.commits());
    (!yes).then(|| "He isn't ready to say yes today.".into())
}

/// Force Sign for a transfer, as `college::take_yes` is for a recruit: a man
/// who would say yes if you had a place says it today, whoever works your
/// portal. Past a full roster he opens a place of his own, so no commitment
/// of yours loses his, and the roster is yours to bring under its limit
/// before the season. A man who isn't ready to say yes is never forced.
pub fn take_yes(w: &mut World, id: u32) -> Result<String, String> {
    if let Some(why) = force_block(w, id) {
        return Err(why);
    }
    let full = your_room(w).is_some_and(|(n, limit)| n >= limit);
    if let Some(t) = target_mut(w, id) {
        t.forced = full;
    }
    let j = program(w).ok_or("You have no college job.")?;
    // The class he joins is the one your board is filling until it signs.
    let same_fall = rec::portal_season(w) == Some(rec::next_class(w));
    let opens = full && same_fall && crate::world::counts::places_left(w, j).open == 0;
    let Some(text) = check(w, id) else {
        if let Some(t) = target_mut(w, id) {
            t.forced = false;
        }
        return Err("He isn't ready to say yes today.".into());
    };
    if opens {
        super::class_places::force(w, id, true);
    }
    Ok(text)
}

/// Why a transfer can't say yes to you on the spot today, or Ok.
pub(crate) fn spot_open(w: &World, id: u32) -> Result<(), String> {
    let j = program(w).ok_or("Only a head coach can ask a transfer for that.")?;
    let i = index_of(w, id).ok_or("No such player.")?;
    super::college::may_transfer(w, i, j)?;
    let t = target(w, id).filter(|t| t.offered.is_some()).ok_or("Offer him first.")?;
    if t.committed.is_some() {
        return Err("He's told you yes already. He signs tonight.".into());
    }
    if !shopping(w, i) {
        return Err("He isn't in the portal today.".into());
    }
    Ok(())
}

/// A transfer says yes on the spot and signs tonight.
pub(crate) fn spot_yes(w: &mut World, id: u32) -> Result<String, String> {
    let i = index_of(w, id).ok_or("No such player.")?;
    let full = your_room(w).is_some_and(|(n, limit)| n >= limit);
    let today = w.today;
    if let Some(t) = target_mut(w, id) {
        t.committed = Some(today);
        t.forced = full;
    }
    if let Some(e) = w.people[i].cal.portal.as_mut() {
        e.decide_by = today;
    }
    close_visits(w, id, "He told you yes on the spot.");
    let text = format!("{} said yes on the spot. He signs tonight.", w.people[i].name);
    note(w, text.clone(), Some(id));
    Ok(text)
}

/// Whether your offer is out to a transfer (lane N5a).
pub(crate) fn offered_to(w: &World, id: u32) -> bool {
    target(w, id).is_some_and(|t| t.offered.is_some())
}

/// Your money a year in your offer to a transfer (both pots), None with
/// no number named (recruit negotiation, the talk's standing offer).
pub(crate) fn offered_money(w: &World, id: u32) -> Option<f64> {
    let t = target(w, id).filter(|t| t.offered.is_some())?;
    (t.nil.is_some() || t.nil_coll.is_some()).then(|| t.nil.unwrap_or(0.0) + t.nil_coll.unwrap_or(0.0))
}

/// Your numbers in your offer to a transfer: (the school's, the
/// collective's), 0 for one not named.
pub(crate) fn numbers(w: &World, id: u32) -> (f64, f64) {
    target(w, id)
        .filter(|t| t.offered.is_some())
        .map_or((0.0, 0.0), |t| (t.nil.unwrap_or(0.0), t.nil_coll.unwrap_or(0.0)))
}

/// Whether a transfer told you yes (lane N5a).
pub(crate) fn committed_to(w: &World, id: u32) -> bool {
    target(w, id).is_some_and(|t| t.committed.is_some())
}

/// Whether a transfer would tell you yes today (`check`'s rule without
/// doing it): your offer out, not settled, still shopping, and your lead
/// over his bar. Live talks v3 (lane N5a): asking him to commit runs
/// `check`.
pub(crate) fn ready(w: &World, id: u32) -> bool {
    let (Some(j), Some(i), Some(t)) = (program(w), index_of(w, id), target(w, id)) else { return false };
    if t.offered.is_none() || t.committed.is_some() || !shopping(w, i) {
        return false;
    }
    super::offer_read::read(w, i, j, None, 0.0).is_some_and(|r| r.commits())
}

/// Each morning at the desk: the day's visits, then anyone your offer now
/// satisfies (others' moves and his clock change the race too).
pub(crate) fn day(w: &mut World, j: usize, d: Date) {
    run_visits(w, j, d);
    let ids: Vec<u32> = w
        .front_office
        .college
        .portal
        .iter()
        .filter(|t| !t.settled && t.offered.is_some() && t.committed.is_none())
        .map(|t| t.id)
        .collect();
    for id in ids {
        check(w, id);
    }
    if crate::world::folk::calm::on(w) {
        first_calls(w, j, d);
        ready_to_close(w, d);
    }
}

/// The first call to a transfer on your list is your staff's (delegation
/// step 3): the morning after you put him there, if you haven't called him
/// yourself, your personnel director rings and the coach over his room
/// makes your case. Your own call is still yours to make, that day too.
fn first_calls(w: &mut World, j: usize, d: Date) {
    let ids: Vec<u32> = w
        .front_office
        .college
        .portal
        .iter()
        .filter(|t| !t.settled && t.added < d && t.committed.is_none())
        .filter(|t| t.called.is_none() && t.talks.is_empty() && t.visits.is_empty())
        .map(|t| t.id)
        .collect();
    for id in ids {
        let Some(i) = index_of(w, id) else { continue };
        let you = w.career.as_ref().map(|c| c.coach);
        if !shopping(w, i) || dialogue::caller(w, i, j).is_none_or(|c| Some(c) == you) {
            continue;
        }
        if dialogue::staff_transfer_call(w, id, j, d).is_some()
            && let Some(t) = target_mut(w, id)
        {
            t.called = Some(d.add(-1));
        }
    }
}

/// A transfer your staff has brought as far as it can comes to you once:
/// your offer is out, it is close or you are ahead, and he hasn't said yes.
fn ready_to_close(w: &mut World, d: Date) {
    use super::offer_read::Band;
    let ids: Vec<u32> = w
        .front_office
        .college
        .portal
        .iter()
        .filter(|t| !t.settled && t.offered.is_some() && t.committed.is_none() && t.closing.is_none())
        .map(|t| t.id)
        .collect();
    let mut ready: Vec<(u32, String)> = Vec::new();
    for id in ids {
        let Some(i) = index_of(w, id).filter(|&i| shopping(w, i)) else { continue };
        let Some(x) = read_shown(w, i).filter(|x| x.band >= Band::Close && !x.commits) else { continue };
        if let Some(t) = target_mut(w, id) {
            t.closing = Some(d);
        }
        ready.push((id, format!("{}: {}.", crate::world::folk::player_link(w, i), crate::text::lower_first(&x.words))));
    }
    if ready.is_empty() {
        return;
    }
    let n = ready.len();
    let subject = if n == 1 {
        "A transfer is ready to be closed".to_string()
    } else {
        format!("{n} transfers are ready to be closed")
    };
    let mut body = vec![
        "Coach, your staff has taken this as far as it can. A call or a visit from you is what is left.".to_string(),
    ];
    let ids = ready.iter().map(|x| x.0).collect();
    body.extend(ready.into_iter().map(|x| x.1));
    crate::world::folk::letters::memo(w, 0xC105E, &subject, body, Vec::new(), ids, 3);
}

// --- Calls -----------------------------------------------------------------------------------

/// You call an entrant (or your position coach for his spot does): open to
/// any staff from the hour he enters, in any period (calls aren't
/// in-person contact), one a day. Returns the call's scene.
pub fn call(w: &mut World, id: u32) -> Result<u32, String> {
    let j = call_rule(w, id)?;
    let today = w.today;
    super::college::portal_target(w, id)?;
    target_mut(w, id).ok_or("No such player.")?.called = Some(today);
    Ok(dialogue::transfer_talk(w, id, j, today, ON_PHONE))
}

/// Whether you may call him today (your program), or why not.
pub fn call_rule(w: &World, id: u32) -> Result<usize, String> {
    let j = program(w).ok_or("You have no college job.")?;
    let i = index_of(w, id).ok_or("No such player.")?;
    if w.people[i].college == Some(j) {
        return Err("He plays for you: sit down with him instead.".into());
    }
    if !shopping(w, i) {
        return Err(if let Some(e) = w.people[i].cal.portal {
            if e.on_hold() {
                "He isn't in the portal yet: his team is still playing.".into()
            } else {
                format!("He isn't in the portal yet: he enters on {}.", date_text(e.entered))
            }
        } else {
            "He isn't in the portal: a call now is tampering. Reach out quietly instead.".into()
        });
    }
    super::college::may_transfer(w, i, j)?;
    if let Some(t) = w.front_office.college.portal.iter().find(|t| t.id == id && !t.settled) {
        if t.called == Some(w.today) {
            return Err("You've called him today. Give him a day.".into());
        }
        if t.committed.is_some() {
            return Err("He's told you yes. He signs tonight.".into());
        }
    }
    Ok(j)
}

// --- Visits ----------------------------------------------------------------------------------

/// Why a visit can't be set on a day, or None: a campus visit (24 to 48
/// hours, the school pays) on any day of his window outside a dead period
/// on your calendar (`World::transfer_period`);
/// a home visit in a contact period. One of each while he shops, from
/// tomorrow to his decision day.
pub fn visit_rule(w: &World, i: usize, kind: VisitKind, d: Date) -> Option<String> {
    let p = &w.people[i];
    let Some(e) = p.cal.portal.filter(|e| !e.on_hold() && e.entered <= w.today) else {
        return Some("He isn't shopping in the portal.".into());
    };
    if !matches!(kind, VisitKind::Official | VisitKind::Home) {
        return Some("A transfer takes an official visit or a home visit.".into());
    }
    if d <= w.today {
        return Some("A visit is set from tomorrow.".into());
    }
    if d > e.decide_by {
        return Some(format!("He decides by {}.", date_text(e.decide_by)));
    }
    let j = program(w)?;
    let period = w.transfer_period(j, d);
    if !period.unofficial_visits() {
        return Some("A dead period: no visits.".into());
    }
    if kind == VisitKind::Home && period != crate::calendar::Period::Contact {
        return Some("A home visit is for a contact period.".into());
    }
    None
}

/// The days you may set a visit on, with the period's name.
pub fn visit_dates(w: &World, id: u32, kind: VisitKind) -> Vec<(Date, String)> {
    let Some(i) = index_of(w, id) else { return Vec::new() };
    let Some(e) = w.people[i].cal.portal else { return Vec::new() };
    let Some(j) = program(w) else { return Vec::new() };
    let mut v = Vec::new();
    let mut d = w.today.add(1);
    while d <= e.decide_by && v.len() < 30 {
        if visit_rule(w, i, kind, d).is_none() {
            v.push((d, super::college::day_words(w, j, w.transfer_period(j, d))));
        }
        d = d.add(1);
    }
    v
}

/// Whether he says yes: you need an offer out, and a campus visit goes to
/// his finalists (he takes about four); a home visit he grants anyone near
/// the front.
fn answer(w: &World, i: usize, j: usize, kind: VisitKind, d: Date) -> Result<String, String> {
    let name = first(w, i);
    let race = rec::portal_race(w, i);
    let Some(k) = race.iter().position(|r| r.0 == j) else {
        return Err(format!("{name} doesn't see a place for him with you."));
    };
    let draw = super::key(w, 0x7015 ^ kind as u64, w.people[i].player.id as u64 ^ (d.0 as u64) << 32);
    let ahead: Vec<String> = race.iter().take(k.min(2)).map(|r| w.program_name(r.0).to_string()).collect();
    match kind {
        VisitKind::Official if k < 4 || (k < 6 && draw < 0.3) => Ok(yes_words(&name, kind, d)),
        VisitKind::Official => Err(format!("{name} said no: he's saving his trips for {}.", ahead.join(" and "))),
        _ if k < 6 || draw < 0.2 => Ok(yes_words(&name, kind, d)),
        _ => Err(format!("{name} thanked you, but he's down to {}.", ahead.join(" and "))),
    }
}

/// His yes to a visit, in the desk's words.
fn yes_words(name: &str, kind: VisitKind, d: Date) -> String {
    match kind {
        VisitKind::Official => format!("{name} accepted: he'll be on campus on {}.", date_text(d)),
        _ => format!("{name} will see you at home on {}.", date_text(d)),
    }
}

/// What he'd answer if you asked him to a visit on `d` now, without
/// setting it (`set_visit`'s rules and answer). A talk asks this when you
/// invite him, so his words and the desk agree.
pub fn visit_reply(w: &World, id: u32, kind: VisitKind, d: Date) -> Result<String, String> {
    let (i, j) = visit_check(w, id, kind, d)?;
    answer(w, i, j, kind, d)
}

/// Sets a visit he already said yes to in a talk: the rules checked again,
/// his word kept rather than asked again.
pub fn take_visit(w: &mut World, id: u32, kind: VisitKind, d: Date) -> Result<String, String> {
    let (i, j) = visit_check(w, id, kind, d)?;
    let name = first(w, i);
    record_visit(w, id, i, j, kind, d, Ok(yes_words(&name, kind, d)))
}

/// The rules of a visit you'd set with a transfer: (his index, your
/// program).
fn visit_check(w: &World, id: u32, kind: VisitKind, d: Date) -> Result<(usize, usize), String> {
    let j = program(w).ok_or("You have no college job.")?;
    let i = index_of(w, id).ok_or("No such player.")?;
    if let Some(why) = visit_rule(w, i, kind, d) {
        return Err(why);
    }
    let t = target(w, id).ok_or("Offer him first: a transfer visits the schools that want him.")?;
    if t.offered.is_none() {
        return Err("Offer him first: a transfer visits the schools that want him.".into());
    }
    if t.committed.is_some() {
        return Err("He's told you yes already.".into());
    }
    if t.visits.iter().any(|v| v.kind == kind && matches!(v.state, VisitState::Set | VisitState::Done)) {
        return Err(format!("You have his {} already.", crate::text::lower(kind.name())));
    }
    if t.visits.iter().any(|v| v.date == d && v.state == VisitState::Set) {
        return Err(format!("You see him on {} already.", date_text(d)));
    }
    Ok((i, j))
}

/// Sets a visit, if the rules allow it and he says yes.
pub fn set_visit(w: &mut World, id: u32, kind: VisitKind, d: Date) -> Result<String, String> {
    let (i, j) = visit_check(w, id, kind, d)?;
    let reply = answer(w, i, j, kind, d);
    record_visit(w, id, i, j, kind, d, reply)
}

/// A visit's answer on his file: set or declined, with its note.
fn record_visit(
    w: &mut World,
    id: u32,
    i: usize,
    j: usize,
    kind: VisitKind,
    d: Date,
    reply: Result<String, String>,
) -> Result<String, String> {
    let (state, text) = match &reply {
        Ok(t) => (VisitState::Set, t.clone()),
        Err(t) => (VisitState::Declined, t.clone()),
    };
    if let Some(t) = target_mut(w, id) {
        t.visits.retain(|v| !(v.kind == kind && v.state == VisitState::Declined));
        t.visits.push(Plan { id, kind, date: d, state, note: text.clone() });
    }
    if state == VisitState::Set {
        dialogue::transfer_talk(w, id, j, d, at_of(kind));
    }
    let name = w.people[i].name.clone();
    note(w, format!("{} for portal entrant {name} on {}: {text}", kind.name(), date_text(d)), Some(id));
    reply
}

pub fn cancel_visit(w: &mut World, id: u32, kind: VisitKind) -> Result<String, String> {
    let t = target_mut(w, id).ok_or("No such visit is set.")?;
    let v =
        t.visits.iter_mut().find(|v| v.kind == kind && v.state == VisitState::Set).ok_or("No such visit is set.")?;
    v.state = VisitState::Off;
    v.note = "You called it off.".into();
    let d = v.date;
    dialogue::transfer_visit_off(w, id, d, at_of(kind), "You called it off.");
    Ok(format!("{} called off.", kind.name()))
}

/// Where a visit's talk happens.
fn at_of(kind: VisitKind) -> f32 {
    if kind == VisitKind::Official { ON_CAMPUS } else { AT_HOME }
}

/// His visits still set are off (he decided, or told you yes), each with
/// its talk.
pub(crate) fn close_visits(w: &mut World, id: u32, why: &str) {
    let mut off = Vec::new();
    for t in w.front_office.college.portal.iter_mut().filter(|t| t.id == id) {
        for v in t.visits.iter_mut().filter(|v| v.state == VisitState::Set) {
            v.state = VisitState::Off;
            v.note = why.to_string();
            off.push((v.date, at_of(v.kind)));
        }
    }
    for (d, at) in off {
        dialogue::transfer_visit_off(w, id, d, at, why);
    }
}

/// The day's visits happen (the talk at their end is its own scene).
fn run_visits(w: &mut World, j: usize, d: Date) {
    let due: Vec<(u32, VisitKind)> = w
        .front_office
        .college
        .portal
        .iter()
        .filter(|t| !t.settled)
        .flat_map(|t| t.visits.iter().filter(|v| v.state == VisitState::Set && v.date == d).map(|v| (v.id, v.kind)))
        .collect();
    for (id, kind) in due {
        let Some(i) = index_of(w, id) else { continue };
        let off = if !shopping(w, i) {
            Some("He made his choice before the day came.")
        } else if !w.transfer_period(j, d).unofficial_visits() {
            Some("A dead period closed it.")
        } else {
            None
        };
        let entered = w.people[i].cal.portal.map_or(d, |e| e.entered);
        let f = feel(w, i, j, entered);
        let p = &mut w.people[i];
        let (name, pos, age) = (p.name.clone(), p.player.position, p.row_age());
        let text = match off {
            Some(why) => why.to_string(),
            None if kind == VisitKind::Official => {
                p.note(format!(
                    "At {age} he took an official visit to {} from the portal.",
                    w.programs[j].name(w.options.names)
                ));
                format!("{name} ({pos}) spent his visit with you. {}", feel_words(f))
            }
            None => format!("You sat with {name} at home."),
        };
        if off.is_some() {
            dialogue::transfer_visit_off(w, id, d, at_of(kind), &text);
        } else {
            tell(w, d, text.clone(), false);
            if kind == VisitKind::Official {
                w.log.official_visits += 1;
            }
        }
        if let Some(t) = target_mut(w, id) {
            if off.is_none() && kind == VisitKind::Official {
                t.feel = Some(f as f32);
            }
            if let Some(v) = t.visits.iter_mut().find(|v| v.kind == kind && v.state == VisitState::Set) {
                v.state = if off.is_some() { VisitState::Off } else { VisitState::Done };
                v.note = text;
            }
        }
    }
}

/// Your case with him as it counts today (a save from before the case:
/// the leans its talks kept, in no group).
pub(crate) fn case_now(t: &super::college::PortalTarget) -> crate::world::folk::case::Case {
    let mut c = t.case;
    if c.is_empty() {
        c.again = t.talks.iter().map(|x| x.lean).sum();
    }
    c
}

/// What your work with him adds at his decision: your case from every
/// call and visit (`folk::case`; for a save from before it, the talks it
/// kept, the latest at each place) and how your campus felt to him with
/// the visit's own pull, hosted better by `raised` (1 plus your athletic
/// director's raises for travel and visits, people topic 12).
pub(crate) fn effort(t: &super::college::PortalTarget, raised: f64) -> f64 {
    let talks: f64 =
        if t.case.is_empty() { t.talks.iter().map(|x| x.lean as f64).sum() } else { t.case.total() as f64 };
    talks + visit_of(t, raised)
}

/// Your official visit's pull with him as `effort` counts it: the visit's
/// own pull, hosted better by `raised`, and how your campus felt to him.
fn visit_of(t: &super::college::PortalTarget, raised: f64) -> f64 {
    t.feel.map_or(0.0, |f| VISIT_PULL * raised + f as f64)
}

/// [`visit_of`] for an entrant you're after (0 with no visit taken): what
/// your visit adds to your offer, for the read of his wait (`offer_read`).
pub(crate) fn visit_pull(w: &World, id: u32) -> f64 {
    let Some(j) = program(w) else { return 0.0 };
    let raised = 1.0 + crate::world::folk::staffing::recruit_bonus(w, j);
    w.front_office.college.portal.iter().find(|t| t.id == id && !t.settled).map_or(0.0, |t| visit_of(t, raised))
}

/// Whether your official visit with him happened.
pub(crate) fn visited(t: &super::college::PortalTarget) -> bool {
    t.visits.iter().any(|v| v.kind == VisitKind::Official && v.state == VisitState::Done)
}
