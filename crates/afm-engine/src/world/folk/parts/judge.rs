//! Judging a promise of parts (custom promises, section 8): each part on
//! its own day by its fact's reader, read every morning (`day`, from
//! `talks::day`); a part read every day through a window breaks the day it
//! turns false. A kept part pays its share of a kept promise; a broken one
//! costs P1's broken cost x its weight x the public factor x who controls
//! the fact (yours all of it, shared 0.6, outside 0.3; half when you told
//! him straight before it broke) x how much he cares, and each person who
//! hears of it weighs the reasons they can see (`reasons::weigh`). A part
//! of his side he fails releases you. A promise of care is broken when you
//! go plainly against it: cut, released, traded or dismissed
//! (`he_left`), his pay cut on July's money, his scholarship taken. Sizes
//! proposed, not confirmed.

use super::catalogue::{self, Control, Fact};
use super::reasons::{self, Weigh};
use super::speak::{self, Moment};
use super::{Done, Part, When};
use crate::calendar::{Date, Loudness, date_text};
use crate::training::seat::GROUP_ONES;
use crate::world::folk::leaving::Exit;
use crate::world::folk::promise::{self, KEPT_SHARE, Standing, State, Terms};
use crate::world::folk::talks::{self, Promise, PromiseKind, PromiseTo, Reason};
use crate::world::folk::{Team, person, seen};
use crate::world::{Stage, World};

/// A care promise's pay mark: a cut below this share of what he had is
/// going against it.
pub const PAY_CUT: f32 = 0.8;

/// Each morning: every open promise of parts at your seat reads its parts.
pub(crate) fn day(w: &mut World, d: Date) {
    if w.seat.is_none() {
        return;
    }
    let open: Vec<usize> = (0..w.folk.promises.len())
        .filter(|&k| w.folk.promises[k].kept.is_none() && w.folk.promises[k].kind == PromiseKind::Parts)
        .collect();
    for k in open {
        read(w, k, d);
    }
}

/// One promise's parts read today.
fn read(w: &mut World, k: usize, d: Date) {
    let p = w.folk.promises[k].clone();
    let Some(shape) = p.shape.as_deref() else {
        talks::close_quietly(&mut w.folk.promises[k], d, false);
        return;
    };
    if never_came(w, &p, shape, d) {
        talks::close_quietly(&mut w.folk.promises[k], d, false);
        return;
    }
    // His side first: a part of it he fails releases you from what breaks
    // after.
    for x in 0..shape.side.len() {
        if shape.side[x].done.is_some() {
            continue;
        }
        if let Some(v) = verdict(w, &p, &shape.side[x], d)
            && let Some(s) = w.folk.promises[k].shape.as_deref_mut()
        {
            s.side[x].done = Some(v);
            s.side[x].on = Some(d);
        }
    }
    if shape.care {
        care(w, k, d);
        return;
    }
    let p = w.folk.promises[k].clone();
    let Some(shape) = p.shape.as_deref() else { return };
    for x in 0..shape.parts.len() {
        if shape.parts[x].done.is_some() {
            continue;
        }
        if let Some(v) = verdict(w, &p, &shape.parts[x], d) {
            land(w, k, x, v, d);
        }
    }
    close_if_done(w, k, d);
}

/// A man you were recruiting who went elsewhere, or never came once the
/// promise's first window opened: it was his to take up (P1's
/// `talks::lapsed` for a recruit). A man who came and left later is
/// `he_left`'s.
fn never_came(w: &World, p: &Promise, shape: &super::Shape, d: Date) -> bool {
    if !shape.recruit {
        return false;
    }
    let (PromiseTo::Player(id), Some(team)) = (p.to, p.team) else { return false };
    let Some(i) = person(w, id) else { return true };
    if team.roster(w).contains(&i) {
        return false;
    }
    let q = &w.people[i];
    let other = |x: usize| !matches!(team, Team::College(c) if c == x);
    let elsewhere = matches!(q.stage, Stage::Pro | Stage::Declared | Stage::Done | Stage::Away)
        || q.college.is_some_and(other)
        || q.cal.signed.is_some_and(|s| other(s.program));
    // A promise of care has no window: it waits for where he goes.
    let opened =
        !shape.care && shape.parts.iter().chain(shape.side.iter()).map(|x| x.from).min().is_some_and(|f| d > f);
    elsewhere || opened
}

/// What a part comes to today, or None while it can't be told.
pub fn verdict(w: &World, p: &Promise, part: &Part, d: Date) -> Option<Done> {
    if d < part.from && part.when != When::On {
        return None;
    }
    let holds = || catalogue::holds(w, p.to, p.team, part);
    match part.when {
        When::Through => match holds() {
            Some(false) => Some(Done::Broken(1.0)),
            _ if d >= part.day => Some(Done::Kept),
            _ => None,
        },
        When::By => match holds() {
            Some(true) => Some(Done::Kept),
            // A move to a new spot he is learning on that day isn't broken:
            // it's done when he finishes it, and broken if you drop it.
            _ if learning(w, p, part) => None,
            None if d >= part.day => Some(Done::Lapsed),
            Some(false) if d >= part.day => Some(Done::Broken(1.0)),
            _ => None,
        },
        When::On => (d >= part.day).then(|| match holds() {
            Some(true) => Done::Kept,
            Some(false) => Done::Broken(1.0),
            None => Done::Lapsed,
        }),
        When::Games => (d >= part.day).then(|| games(w, p, part)),
        When::Season => (d >= part.day).then(|| season(w, p, part)),
    }
}

/// Whether a part is a move to a spot he is learning on his practice plan.
fn learning(w: &World, p: &Promise, part: &Part) -> bool {
    matches!(p.to, PromiseTo::Player(id) if part.fact == Fact::Position && talks::learning(w, id, part.arg as u8))
}

/// Closes a promise's open parts that match, with nothing kept or broken by
/// them (something newer took their place), and the promise once no part is
/// left.
pub(crate) fn lapse(w: &mut World, k: usize, d: Date, over: impl Fn(&Part) -> bool) {
    let Some(s) = w.folk.promises[k].shape.as_deref_mut() else { return };
    let mut any = false;
    for x in s.parts.iter_mut().filter(|x| x.done.is_none() && over(x)) {
        x.done = Some(Done::Lapsed);
        x.on = Some(d);
        any = true;
    }
    if any {
        close_if_done(w, k, d);
    }
}

/// Kept in 3 of every 4: the share he got, else broken by the share missed.
fn by_share(r: f64) -> Done {
    if r >= KEPT_SHARE { Done::Kept } else { Done::Broken((1.0 - r).clamp(0.0, 1.0) as f32) }
}

/// What one of his games gave a part read over games: 1 or 0, or None
/// when the game says nothing.
fn game_got(w: &World, part: &Part, g: &seen::Game, id: u32) -> Option<f64> {
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    match part.fact {
        Fact::Starts => Some(b(g.started())),
        Fact::Snaps => Some(b(g.share() + 1e-9 >= part.n as f64)),
        Fact::Usage => promise::got_usage(w, &Terms { usage: part.usage, ..Terms::default() }, g, id),
        _ => None,
    }
}

/// The weeks of a practice part he was healthy for: (week, with the ones).
fn practice_weeks(w: &World, id: u32, part: &Part, to: Date) -> Vec<bool> {
    seen::weeks(w, id)
        .into_iter()
        .filter(|x| x.0 >= part.from && x.0 <= to && !seen::hurt_on(w, id, x.0))
        .map(|x| x.1 == GROUP_ONES)
        .collect()
}

/// A part read over his games (or his practice weeks), on its day.
fn games(w: &World, p: &Promise, part: &Part) -> Done {
    let PromiseTo::Player(id) = p.to else { return Done::Lapsed };
    let to = part.day.min(w.today);
    let got: Vec<f64> = if part.fact == Fact::Practice {
        practice_weeks(w, id, part, to).into_iter().map(|x| if x { 1.0 } else { 0.0 }).collect()
    } else {
        seen::games(w, id, part.from, to, None)
            .iter()
            .filter(|g| !g.hurt || part.usage.is_some_and(|u| u.team()))
            .filter_map(|g| game_got(w, part, g, id))
            .collect()
    };
    if got.is_empty() {
        return Done::Lapsed;
    }
    by_share(got.iter().sum::<f64>() / got.len() as f64)
}

/// A season term on the season's record.
fn season(w: &World, p: &Promise, part: &Part) -> Done {
    let Some(u) = part.usage else { return Done::Lapsed };
    let who = if u.team() {
        match p.team {
            Some(t) => crate::world::folk::terms::Who::Team(t),
            None => return Done::Lapsed,
        }
    } else {
        match p.to {
            PromiseTo::Player(id) => crate::world::folk::terms::Who::Player(id),
            _ => return Done::Lapsed,
        }
    };
    match crate::world::folk::terms::met(w, who, &u, part.year) {
        Some(true) => Done::Kept,
        Some(false) => Done::Broken(1.0),
        None => Done::Lapsed,
    }
}

/// Who carries a broken part: who controls it (`catalogue::control`),
/// halved when you told him straight before it broke (P1's "the real
/// reason", made general).
pub fn blame(w: &World, p: &Promise, c: Control, d: Date) -> f32 {
    let b = c.blame();
    let told = match p.to {
        PromiseTo::Player(id) => w.folk.mine.told_straight.iter().any(|x| x.0 == id && x.1 >= p.made && x.1 <= d),
        _ => false,
    };
    if told { 0.5 * b } else { b }
}

/// Each person's share of a broken promise to him: the reasons they see
/// (none for a fact outside your hands: nothing you did needs a reason).
fn weighed(w: &World, p: &Promise, f: Option<Fact>, d: Date) -> Weigh {
    let PromiseTo::Player(id) = p.to else { return Weigh::FULL };
    let Some(i) = person(w, id) else { return Weigh::FULL };
    let w8 = reasons::weigh(w, p, i, d);
    if f.is_some_and(|f| catalogue::entry(f).control == Control::Outside) {
        return Weigh { family_key: w8.family_key, ..Weigh::FULL };
    }
    w8
}

/// Whether he failed what it hung on: a part of his side, or his word on
/// work of his own (`parts::hang_on_work`).
fn failed_side(w: &World, p: &Promise, s: &super::Shape) -> bool {
    s.side.iter().any(|x| matches!(x.done, Some(Done::Broken(_))))
        || p.terms.cond != promise::Cond::None
            && person_of(w, p).is_some_and(|i| promise::cond_now(w, i, p) == Some(false))
}

/// A part's verdict paid out: its share of the promise, on its own day.
pub(crate) fn land(w: &mut World, k: usize, x: usize, v: Done, d: Date) {
    let p = w.folk.promises[k].clone();
    let Some(shape) = p.shape.as_deref() else { return };
    let Some(part) = shape.parts.get(x).cloned() else { return };
    let failed_side = failed_side(w, &p, shape);
    let v = match v {
        Done::Broken(_) if failed_side => Done::Released,
        v => v,
    };
    if let Some(s) = w.folk.promises[k].shape.as_deref_mut() {
        s.parts[x].done = Some(v);
        s.parts[x].on = Some(d);
    }
    let words = catalogue::part_words(w, p.to, &part);
    let total: f32 = shape.parts.iter().map(|q| q.weight).sum::<f32>().max(1e-3);
    let weight = part.weight / total;
    let text = match v {
        Done::Kept => {
            let weigh = Weigh { kept: weight, ..Weigh::FULL };
            talks::settle_weighed(w, &p, true, 1.0, &weigh, None);
            format!("You kept your word to {}: {words}.", p.who)
        }
        Done::Broken(share) => {
            let public = if p.public { 2.0 } else { 1.0 };
            let care = catalogue::care(w, p.to, &part) as f32;
            let cost = promise::broken_scale(p.belief, share as f64)
                * weight
                * public
                * blame(w, &p, catalogue::control(&part), d)
                * care;
            let weigh = weighed(w, &p, Some(part.fact), d);
            let why = if shape.lie && part.when == When::Through { Some(Reason::LieSeen) } else { None };
            talks::settle_weighed(w, &p, false, cost, &weigh, why);
            w.folk.promises[k].missed += cost;
            let mut t = format!("You broke your word to {}: {words}.", p.who);
            if weigh.him < 1.0 || weigh.family < 1.0 {
                t.push_str(&format!(" {}", reason_words(&weigh)));
            }
            t
        }
        Done::Released => format!("{} didn't hold up his side: you're released from your word that {words}.", p.who),
        Done::Lapsed => return,
    };
    // What he says about it, in his words on what it was about (lane PW5).
    let said = match v {
        Done::Kept => speak::note_line(w, k, Moment::Kept, false),
        Done::Broken(_) => match person_of(w, &p) {
            Some(i) => {
                let m = speak::after(w, &p, i, d, false);
                speak::note_line(w, k, m, false)
            }
            None => None,
        },
        _ => None,
    };
    let text = match said {
        Some(x) => format!("{text} {x}"),
        None => text,
    };
    crate::world::folk::note(w, "talk", "Your promises".into(), text.clone(), None);
    if !matches!(v, Done::Released) {
        crate::world::folk::post_mine(w, d, Loudness::Small, false, "people: promise", &text);
    }
}

/// How the reasons landed, in words.
fn reason_words(x: &Weigh) -> String {
    let fair = |s: f32| s < 0.6;
    match (fair(x.him), fair(x.family), fair(x.room)) {
        (true, _, _) => "He knows why; it stings less.".into(),
        (false, true, _) => "He blames you anyway, but his family understands why.".into(),
        (false, false, true) => "The room saw why; he and his family don't accept it.".into(),
        _ => "Some of them see why.".into(),
    }
}

/// Every part judged: the promise closes. Broken if any part broke; else
/// kept if any part was kept; else closed quietly (released or lapsed).
fn close_if_done(w: &mut World, k: usize, d: Date) {
    let p = &mut w.folk.promises[k];
    let Some(s) = p.shape.as_deref() else { return };
    if s.parts.iter().any(|x| x.done.is_none()) {
        return;
    }
    let broke = s.parts.iter().any(|x| matches!(x.done, Some(Done::Broken(_))));
    let kept = s.parts.iter().any(|x| x.done == Some(Done::Kept));
    p.due = d;
    if broke {
        p.kept = Some(false);
    } else {
        p.kept = Some(true);
        p.released = !kept;
    }
}

/// A promise of care, read each morning: his pay cut on July's money or
/// his scholarship taken while he's on your team breaks it; its years run
/// out quietly.
fn care(w: &mut World, k: usize, d: Date) {
    let p = w.folk.promises[k].clone();
    let Some(shape) = p.shape.as_deref() else { return };
    let PromiseTo::Player(id) = p.to else { return };
    let Some(i) = person(w, id) else {
        talks::close_quietly(&mut w.folk.promises[k], d, false);
        return;
    };
    let here = p.team.or(Team::seat(w)).is_some_and(|t| t.roster(w).contains(&i));
    let money = d == w.dates.money_year.add(1) && p.made < w.dates.money_year;
    let pay = w.people[i].nil_paid() as f32;
    // A cut he agreed to himself is no cut you made on him.
    let his_own = crate::world::folk::persona::deals::agreed_money(w, id, p.made.max(d.add(-365)));
    if here && money && !his_own && shape.pay > 0.0 && pay < PAY_CUT * shape.pay {
        care_broken(w, k, d, "you cut what the school pays him");
        return;
    }
    if here && !shape.walk_on && w.people[i].walk_on {
        care_broken(w, k, d, "you took his scholarship");
        return;
    }
    if money && let Some(s) = w.folk.promises[k].shape.as_deref_mut() {
        s.pay = pay;
    }
    if d >= p.due {
        talks::close_quietly(&mut w.folk.promises[k], d, false);
    }
}

/// You went plainly against a promise of care: broken in full, weighed by
/// the reasons each person sees.
pub(crate) fn care_broken(w: &mut World, k: usize, d: Date, act: &str) {
    let p = w.folk.promises[k].clone();
    let public = if p.public { 2.0 } else { 1.0 };
    let cost = promise::broken_scale(p.belief, 1.0) * public * blame(w, &p, catalogue::entry(Fact::Roster).control, d);
    let weigh = weighed(w, &p, None, d);
    talks::settle_weighed(w, &p, false, cost, &weigh, None);
    let x = &mut w.folk.promises[k];
    x.kept = Some(false);
    x.missed = cost;
    x.due = d;
    let mut text = format!("You told {} you'd take care of him, then {act}.", p.who);
    if weigh.him < 1.0 || weigh.family < 1.0 {
        text.push_str(&format!(" {}", reason_words(&weigh)));
    }
    // What he says about it (lane PW5).
    if let Some(i) = person_of(w, &p)
        && let Some(x) = speak::note_line(w, k, speak::after(w, &p, i, d, false), false)
    {
        text.push_str(&format!(" {x}"));
    }
    crate::world::folk::note(w, "talk", "Your promises".into(), text.clone(), None);
    crate::world::folk::post_mine(w, d, Loudness::Small, false, "people: promise", &text);
}

/// A part about his place on your team: broken when your team lets him go.
pub fn of_place(f: Fact) -> bool {
    matches!(
        f,
        Fact::Starts
            | Fact::Snaps
            | Fact::Usage
            | Fact::Season
            | Fact::Practice
            | Fact::Position
            | Fact::Roster
            | Fact::Scholarship
            | Fact::SchoolPay
            | Fact::Captain
            | Fact::Club
    )
}

/// Whether a promise of parts holds his place (or care for him), so your
/// club's own release marks it (`talks::let_go`) and his leaving reads it.
pub fn holds_place(p: &Promise) -> bool {
    p.shape.as_deref().is_some_and(|s| s.care || s.parts.iter().any(|x| of_place(x.fact)))
}

/// He left the team the promise was made at (`talks::he_left`): let go
/// (cut, released, traded or dismissed) while he plays on, care and every
/// part about his place there break today, weighed by the reasons; the
/// rest lapse, as does all of it when he left on his own.
pub(crate) fn he_left(w: &mut World, k: usize, team: Team, exit: Exit) {
    let today = w.today;
    let p = w.folk.promises[k].clone();
    let PromiseTo::Player(id) = p.to else { return };
    let playing = person(w, id).is_some_and(|i| w.people[i].stage != Stage::Done);
    let sent = match team {
        Team::Nfl(_) | Team::Other(_) => p.sent,
        Team::College(_) | Team::High(_) => exit.sent() || p.sent,
    };
    let Some(shape) = p.shape.as_deref() else {
        talks::close_quietly(&mut w.folk.promises[k], today, false);
        return;
    };
    if !(sent && playing) {
        talks::close_quietly(&mut w.folk.promises[k], today, false);
        return;
    }
    if shape.care {
        let act = match exit {
            Exit::Traded => "you traded him",
            Exit::Dismissed => "you dismissed him",
            _ => "you let him go",
        };
        care_broken(w, k, today, act);
        return;
    }
    for x in 0..shape.parts.len() {
        if shape.parts[x].done.is_some() {
            continue;
        }
        let v = if of_place(shape.parts[x].fact) { Done::Broken(1.0) } else { Done::Lapsed };
        land(w, k, x, v, today);
    }
    close_if_done(w, k, today);
}

/// You start at a new job (`talks::job_taken`): a part that you'd stay is
/// broken today if he was still there; the rest close quietly.
pub(crate) fn job_taken(w: &mut World, k: usize, still: bool) {
    let today = w.today;
    let p = w.folk.promises[k].clone();
    if still && let Some(s) = p.shape.as_deref() {
        for x in 0..s.parts.len() {
            if s.parts[x].fact == Fact::YouStay && s.parts[x].done.is_none() {
                land(w, k, x, Done::Broken(1.0), today);
            }
        }
    }
    let q = &mut w.folk.promises[k];
    if let Some(s) = q.shape.as_deref_mut() {
        for x in s.parts.iter_mut().filter(|x| x.done.is_none()) {
            x.done = Some(Done::Lapsed);
            x.on = Some(today);
        }
    }
    if q.kept.is_none() {
        let broke = q.shape.as_deref().is_some_and(|s| s.parts.iter().any(|x| matches!(x.done, Some(Done::Broken(_)))));
        if broke {
            q.kept = Some(false);
            q.due = today;
        } else {
            talks::close_quietly(q, today, still);
        }
    }
}

/// The weekly state of one open part.
fn part_state(w: &World, p: &Promise, part: &Part) -> State {
    if part.from > w.today {
        return State::Waiting;
    }
    match part.when {
        When::Games => {
            let PromiseTo::Player(id) = p.to else { return State::Waiting };
            if seen::hurt_on(w, id, w.today) {
                return State::Paused;
            }
            if part.fact == Fact::Practice {
                return match practice_weeks(w, id, part, w.today).first() {
                    Some(true) => State::OnTrack,
                    Some(false) => State::Behind,
                    None => State::Waiting,
                };
            }
            let gs = seen::games(w, id, part.from, w.today, None);
            match gs.iter().rev().filter(|g| !g.hurt).find_map(|g| game_got(w, part, g, id)) {
                Some(x) if x > 0.0 => State::OnTrack,
                Some(_) => State::Behind,
                None => State::Waiting,
            }
        }
        When::Through => State::OnTrack,
        When::By => match catalogue::holds(w, p.to, p.team, part) {
            Some(true) => State::OnTrack,
            _ if learning(w, p, part) => State::OnTrack,
            _ if w.today.days_to(part.day) <= 30 => State::Behind,
            _ => State::Waiting,
        },
        When::On | When::Season => State::Waiting,
    }
}

fn rank(s: State) -> u8 {
    match s {
        State::Missed => 5,
        State::Behind => 4,
        State::Owed => 3,
        State::Paused => 2,
        State::OnTrack => 1,
        State::Waiting => 0,
    }
}

/// What he sees of an open promise of parts today: its worst open part;
/// missed once he failed his side.
pub fn state(w: &World, p: &Promise) -> State {
    let Some(s) = p.shape.as_deref() else { return State::Waiting };
    if failed_side(w, p, s) {
        return State::Missed;
    }
    s.parts
        .iter()
        .filter(|x| x.done.is_none())
        .map(|x| part_state(w, p, x))
        .max_by_key(|&x| rank(x))
        .unwrap_or(State::Waiting)
}

/// A part's test, in words.
pub fn test_words(_w: &World, p: &Part) -> String {
    match p.when {
        When::Through if p.from > _w.today => {
            format!(
                "Judged every day from {} through {}: it breaks the day it isn't so.",
                date_text(p.from),
                date_text(p.day)
            )
        }
        When::Through => format!("Judged every day through {}: it breaks the day it isn't so.", date_text(p.day)),
        When::Games if p.fact == Fact::Practice => format!(
            "Judged over his practice weeks from {} to {}: kept in 3 of every 4 he's healthy for.",
            date_text(p.from),
            date_text(p.day)
        ),
        When::Games => format!(
            "Judged over his games from {} to {}: kept in 3 of every 4 he's healthy for.",
            date_text(p.from),
            date_text(p.day)
        ),
        When::By => format!("Kept once it's so, by {}.", date_text(p.day)),
        When::On => format!("Judged on {}.", date_text(p.day)),
        When::Season => format!("Judged on the {} season's record, the day after the Super Bowl.", p.year),
    }
}

/// Where a part stands today, in words.
fn now_words(w: &World, p: &Promise, part: &Part) -> String {
    match part.done {
        Some(Done::Kept) => return "Kept.".into(),
        Some(Done::Broken(_)) => return "Broken.".into(),
        Some(Done::Released) => return "Released.".into(),
        Some(Done::Lapsed) => return "Closed.".into(),
        None => {}
    }
    if part.from > w.today {
        return format!("Its window opens {}.", date_text(part.from));
    }
    match part.when {
        When::Games => {
            let PromiseTo::Player(id) = p.to else { return String::new() };
            if part.fact == Fact::Practice {
                let wk = practice_weeks(w, id, part, w.today);
                let ones = wk.iter().filter(|&&x| x).count();
                return format!("With the first team {ones} of his {} healthy weeks so far.", wk.len());
            }
            let gs = seen::games(w, id, part.from, w.today, None);
            let got: Vec<f64> = gs.iter().filter(|g| !g.hurt).filter_map(|g| game_got(w, part, g, id)).collect();
            if got.is_empty() {
                "No healthy games yet.".into()
            } else {
                format!(
                    "Kept in {} of his {} healthy games so far.",
                    got.iter().filter(|&&x| x > 0.0).count(),
                    got.len()
                )
            }
        }
        When::Through => "So far it holds.".into(),
        When::By => match catalogue::holds(w, p.to, p.team, part) {
            Some(true) => "It's so already.".into(),
            _ if learning(w, p, part) => "He's learning it: the move is on his practice plan.".into(),
            _ => "Not yet.".into(),
        },
        When::On | When::Season => format!("Judged on {}.", date_text(part.day)),
    }
}

/// Where an open promise of parts stands, for the ledger (J5's standing):
/// the state, each open part's standing and its test.
pub fn standing(w: &World, p: &Promise) -> Standing {
    let state = state(w, p);
    let Some(s) = p.shape.as_deref() else {
        return Standing { state, why: String::new(), test: String::new(), read: None, next: None };
    };
    if s.care {
        return Standing {
            state,
            why: "Nothing to check day by day.".into(),
            test: "Broken if you go plainly against it: a cut, a release, a trade, his pay or his scholarship cut."
                .into(),
            read: None,
            next: None,
        };
    }
    let many = s.parts.len() > 1;
    let mut why: Vec<String> = Vec::new();
    let mut test: Vec<String> = Vec::new();
    for part in s.parts.iter() {
        let lead = if many {
            format!("{}: ", crate::text::upper_first(&catalogue::part_words(w, p.to, part)))
        } else {
            String::new()
        };
        why.push(format!("{lead}{}", now_words(w, p, part)));
        if part.done.is_none() {
            test.push(test_words(w, part));
        }
    }
    if failed_side(w, p, s) {
        why.push("He didn't hold up his side.".into());
    }
    Standing { state, why: why.join(" "), test: test.join(" "), read: None, next: None }
}

/// The player a promise is to, while he is in the world.
fn person_of(w: &World, p: &Promise) -> Option<usize> {
    match p.to {
        PromiseTo::Player(id) => person(w, id),
        _ => None,
    }
}
