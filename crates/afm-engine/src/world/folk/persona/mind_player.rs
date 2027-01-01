//! Your players on the mind (lane MT2 of
//! `docs/design/talk-understanding.md`, sections 7 and 8): the world's side
//! of a typed one-on-one with one of your college players that his own
//! mind plays (the call is `afm-game`'s `live_talk::mind`).
//!
//! What this file owns:
//!
//! - **The window his decision is for** (`portal_window`): the portal
//!   window open now at your program, or the next one from `LEAD_DAYS`
//!   before it opens. Outside it there is nothing to stay or go through,
//!   so he can only ask something of you (`moves`).
//! - **His decision read by the world** (`call`): the portal's day
//!   (`recruiting::intents_day`) reads a booked stay, go or wait in place
//!   of his lean. A stay stands through the window; a go enters him by the
//!   real process (`carry_out`, `recruiting::mind_go`); a wait holds his
//!   day until it wakes, and a wait he said passes on the window is a stay
//!   for this one (section 8). Fault one of section 2.6 ("I'm staying",
//!   then the portal the next morning) is gone for a man who decided.
//! - **Thinking again on the calendar** (`day`): a wait wakes once, on its
//!   event or its last day; a word of yours to him that broke, or a man
//!   who is no longer yours, reopens what he decided. With a key the game
//!   runs his one call (`Minds::pending`); with none the formulas answer,
//!   starting from what he had decided (the decision lapses).
//! - **Your word on the ledger** (`word_promise`, `take_back`): the words
//!   he quoted, read onto P1's ledger and the catalogue as any promise is,
//!   in the unit you said; a word the world can't judge goes on the
//!   missing-facts list. Taken back before he acted on it, it's gone;
//!   after, it breaks as going back on your word.
//! - **His yes to a new position** (`spot_answer`): kept as every other
//!   talk keeps it, so a move he agreed to is never forced on him.
//! - **The talk's end** (`finish`): trust moved once, to where he says he
//!   stands (`mind::trust_after`), and his mood the same way, in place of
//!   the old line-by-line hits and the manner table.
//!
//! Sizes are proposed, not confirmed.

use super::mind::{
    BOWL_MOVES, By, Dir, Event, Minds, Move, PLAYER_MOVES, Source, SpotAnswer, Window, WordState, trust_after,
};
use super::terms::Request;
use super::{Them, asks};
use crate::calendar::Date;
use crate::calendar::rules::TransferRule;
use crate::world::folk::parts::{self, Ctx, heard};
use crate::world::folk::scene::{PromiseRead, Scene};
use crate::world::folk::talks::{self, PromiseTo};
use crate::world::{Stage, World, folk};

/// How long before a window opens his decision is for it: the run-up in
/// which real players settle whether they're entering. Proposed, not
/// confirmed.
pub const LEAD_DAYS: i32 = 30;

/// How far his mood moves at a talk's end, by how far he says it moved
/// (up a little, clearly, a lot; down the same): the trust sizes of MT0.
/// Proposed, not confirmed.
pub const MOOD_UP: [f32; 4] = [0.0, 0.02, 0.05, 0.08];
pub const MOOD_DOWN: [f32; 4] = [0.0, 0.03, 0.08, 0.15];

/// A window's key: its first day.
pub fn window_key(opens: Date) -> String {
    let (y, m, d) = opens.parts();
    format!("portal {y}-{m:02}-{d:02}")
}

/// The portal window your players' decisions are for today: open now, or
/// opening within `LEAD_DAYS`, at your college program. None at any other
/// seat, and in the eras with no window.
pub fn portal_window(w: &World) -> Option<Window> {
    let prog = crate::world::front_office::program(w)?;
    let today = w.today;
    let mut wins: Vec<(Date, Date)> = Vec::new();
    for season in [w.year - 1, w.year] {
        if matches!(w.changes.rules(season).transfer, TransferRule::Windows | TransferRule::January) {
            wins.extend(crate::world::clock::portal_windows_for(w, season));
        }
    }
    // A head coach who left after the window opened: your program's own
    // window five days after the new hire (minor bug 88).
    wins.extend(w.late_windows.iter().filter(|x| x.0 == prog).filter_map(|x| x.1));
    wins.into_iter()
        .filter(|(o, c)| today <= *c && o.add(-LEAD_DAYS) <= today)
        .min_by_key(|x| x.0)
        .map(|(o, c)| Window { key: window_key(o), what: "The transfer portal window".into(), opens: o, closes: c })
}

/// The decision that rides on a talk with him: the bowl he thinks of
/// sitting out, else the portal's window.
pub fn window_for(w: &World, id: u32) -> Option<Window> {
    crate::world::bowl_talk::window(w, id).or_else(|| portal_window(w))
}

/// He is your college player with college ahead of him and not in the
/// portal: stay or go are his to decide.
pub fn can_move(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let mine = crate::world::front_office::program(w).is_some_and(|c| p.college == Some(c));
    mine && p.stage == Stage::College && p.cal.portal.is_none() && !super::talk::standing::road(w, i).college_ends()
}

/// What he can decide in a talk with you (6.3): stay, go, wait or ask in
/// the run-up to a window and through it. Outside one nothing waits on a
/// decision, so his picture says nothing here needs deciding: "ask
/// something of the coach before you decide" with nothing to decide made
/// every talk a talk he had to get something out of (2026-12-19).
pub fn moves(w: &World, i: usize, window: Option<&Window>) -> Vec<Move> {
    if window.is_some_and(|x| x.key.starts_with(crate::world::bowl_talk::WINDOW)) {
        return BOWL_MOVES.to_vec();
    }
    if window.is_some() && can_move(w, i) { PLAYER_MOVES.to_vec() } else { Vec::new() }
}

/// A date's key for the mind: its words, short ("spring_practice_opens").
pub(crate) fn key_of(what: &str) -> String {
    let words: Vec<String> = what
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|x| !x.is_empty() && !matches!(*x, "the" | "a" | "for" | "to" | "with"))
        .take(4)
        .map(|x| x.to_lowercase())
        .collect();
    words.join("_")
}

/// The dates on his team's calendar he knows (section 5), each with its
/// key; the portal's own days are the window's.
pub fn events(w: &World, id: u32) -> Vec<Event> {
    let mut out: Vec<Event> = Vec::new();
    for a in super::talk::year::ahead(w, Them::Player(id)) {
        if a.what.contains("transfer portal") {
            continue;
        }
        let mut key = key_of(&a.what);
        if out.iter().any(|e| e.key == key) {
            let (y, _, _) = a.date.parts();
            key = format!("{key}_{y}");
        }
        if out.iter().any(|e| e.key == key) {
            continue;
        }
        out.push(Event { key, what: a.what.clone(), day: a.date });
    }
    out
}

/// What the portal's day reads for a man who decided (`recruiting::intents_day`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// He stays through this window.
    Stay,
    /// He goes in.
    Go,
    /// He waits: his day moves to this one.
    Hold(Date),
}

/// His booked decision for today's window, as the portal's day reads it;
/// None when he decided nothing (or it lapsed) and his lean answers.
pub fn call(w: &World, id: u32) -> Option<Call> {
    let win = portal_window(w)?;
    let minds = &w.folk.live.persona.minds;
    let with = Them::Player(id);
    let k = minds
        .decisions
        .iter()
        .enumerate()
        .filter(|(_, d)| d.with == with && !d.replaced && d.window.as_deref() == Some(win.key.as_str()))
        .max_by_key(|(_, d)| d.ticket)
        .map(|x| x.0)?;
    let d = &minds.decisions[k];
    let today = w.today;
    match d.mv {
        Move::Stay => Some(Call::Stay),
        Move::Go => Some(Call::Go),
        Move::Wait => {
            let wt = d.wait.as_ref()?;
            if wt.passes {
                return Some(Call::Stay);
            }
            if !wt.woke {
                let until = wt.wake.add(1).min(win.closes);
                return (until > today).then_some(Call::Hold(until));
            }
            // Woken, and his one call still to come: a day more, while the
            // window is open.
            let thinking = w.typed_talks && minds.pending.iter().any(|p| p.0 == k as u32);
            (thinking && today < win.closes).then(|| Call::Hold(today.add(1)))
        }
        _ => None,
    }
}

/// Carries out a decision just booked (section 8, point 2): a go enters
/// him by the real process on the portal's day, no earlier than the window
/// opens. A stay and a wait are read on that day.
pub fn carry_out(w: &mut World, decision: u32) {
    let Some(d) = w.folk.live.persona.minds.decisions.get(decision as usize).cloned() else { return };
    let Them::Player(id) = d.with else { return };
    if d.mv != Move::Go || d.replaced {
        return;
    }
    let Some(win) = portal_window(w) else { return };
    let Some(i) = folk::person(w, id) else { return };
    if !can_move(w, i) {
        return;
    }
    let enters = w.today.add(1).max(win.opens);
    crate::world::recruiting::mind_go(w, i, enters);
}

/// Whether how much he works on his own is his to change in a talk with
/// you: your player in an open career.
pub fn owns_his_hours(w: &World, id: u32) -> bool {
    w.person_at(id).is_some_and(|i| crate::training::seat::hours_of(w, i).is_some())
}

/// He made up his mind to work more on his own, or less: his hours move by
/// how well he does what he says (`asks::effort`). What happened, in words.
pub fn own_work(w: &mut World, id: u32, more: bool) -> Option<String> {
    let how = asks::effort(w, Them::Player(id), &Request::OwnWork(String::new()));
    crate::training::hours::moved_by_talk(w, id, asks::own_work(more, how))
}

/// He gave you his word on work of his own ("your upper body"): it is kept
/// and he does the sessions or skips them (`training::word`). What
/// happened, in words.
pub fn work_word(w: &mut World, id: u32, on: &str) -> Option<String> {
    his_word(w, id, &Request::OwnWork(on.to_string()))
}

/// He said yes to making a weight: his word too.
pub fn weight_word(w: &mut World, id: u32, lbs: f32) -> Option<String> {
    his_word(w, id, &Request::Weight(lbs))
}

fn his_word(w: &mut World, id: u32, ask: &Request) -> Option<String> {
    let i = w.person_at(id)?;
    let on = crate::training::word::all(w, i, ask);
    let how = asks::effort(w, Them::Player(id), ask);
    let said: Vec<String> = on.into_iter().filter_map(|on| crate::training::word::give(w, id, on, how)).collect();
    if said.is_empty() { crate::training::word::moot(w, i, ask) } else { Some(said.join(" ")) }
}

/// His answer to playing another position, kept where every talk keeps it
/// (`Folk.moves_agreed`): a yes stands until the move is made, he takes it
/// back, or you tell him he stays. Returns what "Heard as" says of it.
pub fn spot_answer(w: &mut World, id: u32, a: SpotAnswer) -> Option<String> {
    let i = folk::person(w, id)?;
    if w.people[i].player.position == a.to {
        return None;
    }
    let spot = folk::claims::words::spot(a.to);
    Some(if a.yes {
        talks::agreed_to_move(w, id, a.to as u8);
        format!("He said yes to moving to {spot}.")
    } else if talks::refused_move(w, id, a.to as u8) {
        format!("He took back his yes to moving to {spot}.")
    } else {
        format!("He said no to moving to {spot}.")
    })
}

/// The promise on the ledger a word was read onto: at its place if it's
/// still there, else found again by whom and the day.
pub fn promise_of(w: &World, word: usize) -> Option<usize> {
    let wd = w.folk.live.persona.minds.words.get(word)?;
    let (made, k) = wd.promise?;
    let to = match wd.with {
        Them::Player(id) => PromiseTo::Player(id),
        Them::Coach(c) => PromiseTo::Coach(c),
        _ => return None,
    };
    let fits = |p: &talks::Promise| p.to == to && p.made == made;
    if w.folk.promises.get(k as usize).is_some_and(fits) {
        return Some(k as usize);
    }
    w.folk.promises.iter().position(fits)
}

/// Reads your word, quoted by him, onto P1's ledger and the catalogue
/// (section 7, points 4 to 7): a built kind through `talks::typed_promise`
/// (its unit, its condition, by when), any other fact through the
/// builder's draft (`parts::heard::draft`, `parts::make`), a promise of
/// care only on your clear word. The same promise said again is the one he
/// holds. A fact the world doesn't keep goes on the missing-facts list and
/// comes back as its words for "Heard as".
pub fn word_promise(w: &mut World, word: usize, read: &PromiseRead, scene: u32) -> Result<usize, String> {
    let wd = w.folk.live.persona.minds.words.get(word).cloned().ok_or("No such word.")?;
    let Them::Player(id) = wd.with else { return Err("only your players' words are read here".into()) };
    if let Some(k) = promise_of(w, word) {
        return Ok(k);
    }
    let c = Ctx { to: PromiseTo::Player(id), family: false };
    let k = if read.kind == "fact" {
        let fr = read.fact.as_ref().ok_or_else(|| heard::missing_words(""))?;
        if fr.key == heard::NO_FACT {
            heard::note_missing(w, &fr.missing);
            return Err(heard::missing_words(&heard::label(&fr.missing)));
        }
        let d = heard::draft(w, &c, fr, &wd.quote, false)?;
        let shape = parts::build(w, &c, &d)?;
        match parts::repeat(w, &c, &shape) {
            Some(k) => k,
            None => {
                let k = parts::make(w, &c, &d)?;
                if read.condition == "work" {
                    parts::hang_on_work(w, k);
                }
                k
            }
        }
    } else {
        // A role in words is no promise the game can judge (section 15:
        // `read_kind`'s role-to-snaps is gone for this route); with a
        // number of snaps or a share it is that usage, in your unit.
        let as_usage;
        let read = match (read.kind.as_str(), read.usage.is_some()) {
            ("role", false) => {
                return Err(
                    "a role in words isn't something the game can judge: say it as a start, snaps or a share".into()
                );
            }
            ("role", true) => {
                as_usage = PromiseRead { kind: "usage".into(), ..read.clone() };
                &as_usage
            }
            _ => read,
        };
        match talks::typed_repeat(w, id, read) {
            Some(k) => k,
            None => {
                let n = w.folk.promises.len();
                talks::typed_promise(w, scene, id, read);
                if w.folk.promises.len() == n {
                    return Err("the game can't hold you to that with him at your seat today".into());
                }
                w.folk.promises.len() - 1
            }
        }
    };
    let made = w.folk.promises[k].made;
    if let Some(x) = w.folk.live.persona.minds.words.get_mut(word) {
        x.promise = Some((made, k as u32));
    }
    Ok(k)
}

/// You take your word back (section 7, point 3): before he acted on it,
/// it's gone from the ledger too; after, it breaks as going back on your
/// word (`talks::break_now`). Returns where it stands and the line for the
/// scene, if any.
pub fn take_back(w: &mut World, word: usize) -> Option<(WordState, Option<String>)> {
    let k = promise_of(w, word);
    let st = w.folk.live.persona.minds.take_back(word)?;
    let line = match (st, k) {
        (WordState::TakenBack, Some(k)) if w.folk.promises[k].kept.is_none() => {
            w.folk.promises.remove(k);
            None
        }
        (WordState::WentBack, Some(k)) => talks::break_now(w, k),
        _ => None,
    };
    // Going back on your word to a donor is a broken word on his memory of
    // you, which his circle hears (lane MT1).
    if st == WordState::WentBack {
        super::mind_donor::went_back(w, word);
    }
    Some((st, line))
}

/// The calendar's step for the minds (section 8, points 3 and 4), before
/// the portal's day: a man who is no longer yours has nothing decided with
/// you; a wait due today wakes; a word of yours that broke reopens what he
/// decided. With a key (`World::typed_talks`) each waits on his one call;
/// with none the formulas answer, from what he had decided.
pub fn day(w: &mut World) {
    let m = &w.folk.live.persona.minds;
    if m.decisions.is_empty() && m.pending.is_empty() {
        return;
    }
    let today = w.today;
    let typed = w.typed_talks;
    let prog = crate::world::front_office::program(w);
    let gone: Vec<usize> = m
        .decisions
        .iter()
        .enumerate()
        .filter(|(_, d)| !d.replaced)
        .filter(|(_, d)| match d.with {
            Them::Player(id) => folk::person(w, id).is_none_or(|i| prog.is_none() || w.people[i].college != prog),
            // A donor no longer in his seat at your college (lane MT1).
            Them::Cast(..) => !super::mind_donor::still(w, d.with),
            _ => false,
        })
        .map(|x| x.0)
        .collect();
    let broke: Vec<usize> = (0..m.words.len())
        .filter(|&k| m.words[k].state == WordState::Open && !m.words[k].broke_seen)
        .filter(|&k| promise_of(w, k).is_some_and(|p| w.folk.promises[p].kept == Some(false)))
        .collect();
    let due = m.due(today);
    let m = &mut w.folk.live.persona.minds;
    for k in gone {
        m.decisions[k].replaced = true;
        m.pending.retain(|p| p.0 != k as u32);
    }
    for d in due {
        m.woke(d.decision);
        if typed {
            let came = match d.why {
                super::mind::Why::Event(e) => format!("The day you were waiting for has come ({e})."),
                super::mind::Why::LastDay => "This is the last day you said you could wait.".to_string(),
            };
            m.pending.push((d.decision, came));
        }
    }
    for k in broke {
        m.words[k].broke_seen = true;
        let with = m.words[k].with;
        let quote = m.words[k].quote.clone();
        let Some(dk) = m
            .decisions
            .iter()
            .enumerate()
            .filter(|(_, d)| d.with == with && !d.replaced)
            .max_by_key(|(_, d)| d.ticket)
            .map(|x| x.0)
        else {
            continue;
        };
        if typed {
            m.pending.push((dk as u32, format!("The coach went back on his word to you: \"{quote}\".")));
        } else {
            m.decisions[dk].replaced = true;
        }
    }
    if !typed {
        m.pending.clear();
    }
}

/// A talk that ran on his mind: a turn of it is in the book.
pub fn ran(w: &World, scene: u32) -> bool {
    w.folk.live.persona.minds.turns.iter().any(|t| matches!(t.source, Source::Talk { scene: s, .. } if s == scene))
}

/// Where he says he stands at the talk's end: the last turn of it.
pub fn standing_at_end(minds: &Minds, scene: u32) -> Option<super::mind::Standing> {
    minds
        .turns
        .iter()
        .filter(|t| matches!(t.source, Source::Talk { scene: s, .. } if s == scene))
        .max_by_key(|t| t.ticket)
        .map(|t| t.standing)
}

fn step(by: By, up: &[f32; 4], down: &[f32; 4], dir: Dir) -> f32 {
    let i = match by {
        By::None => 0,
        By::Little => 1,
        By::Clearly => 2,
        By::Lot => 3,
    };
    match dir {
        Dir::Higher => up[i],
        Dir::Lower => -down[i],
        Dir::Same => 0.0,
    }
}

/// A one-on-one his mind played ends (section 10): his trust moves once,
/// to where he says he stands (`trust_after`), his mood the same way, and
/// the rest of a talk's end is the old one's (a week of contact, your
/// staff's read after a stay-or-go talk, the line on how he left).
pub fn finish(w: &mut World, s: &mut Scene, id: u32) {
    let st = standing_at_end(&w.folk.live.persona.minds, s.id).unwrap_or_default();
    let mut dt = 0.0;
    if let Some(i) = folk::person(w, id) {
        let before = w.people[i].trust;
        // By how rare a talk with you is (`talk_worth`).
        let won = crate::world::ten::trust_won(w, trust_after(before, &st) - before);
        let after = (before + folk::talk_worth::said(w, id, won)).clamp(0.0, 1.0);
        w.people[i].trust = after;
        dt = after - before;
    }
    s.f[0] = dt;
    s.f[1] = folk::talk_worth::said(w, id, step(st.mood_by, &MOOD_UP, &MOOD_DOWN, st.mood));
    talks::finish_talk(w, s, id);
}
