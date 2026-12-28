//! How much a hit counts (section 5.2, question 1). The ear names a real
//! item on his card and how your words touched it; the game sizes it from
//! how much that item weighs for him today and from his traits, then holds
//! the line inside today's caps: no typed line moves a man further than
//! the best chip he could be given now, or sinks him further than the
//! worst (lane 9's rule, kept).
//!
//! Every size here is proposed, not confirmed.

use super::super::Them;
use super::super::ear::{Hit, How, Item, Landing, Sized};
use super::super::room::Room;
use super::super::wants::Want;
use super::store::Open;
use super::{trust_of, z};
use crate::player::Trait;
use crate::same::Same;
use crate::world::World;
use crate::world::folk::claims;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::takeover::Tone;
use crate::world::folk::talks::{self, Move, Subject, Topic};
use crate::world::folk::{self as folk, talk_points as tp};

/// A repeat of the same item and the same way in one talk counts this
/// much again, each time. Proposed, not confirmed.
pub const AGAIN_IN_TALK: f32 = 0.35;

// ---------------------------------------------------------------------------
// One strong line against generic praise (agreed 2026-11-15, Cain: "if I
// have a player i know i 100% need to keep ... 'You're my guy, you're going
// to break records for us.' Should be weighed way if said once. Then 3 or 4
// 'You're a good addition to our room.'"). Every size below is proposed,
// not confirmed, and on the "Review this later" list.

/// A stake he fully believes moves his trust and his mood this much: about
/// three times the best a chip does, and outside the line's chip cap.
pub const STAKE_TRUST: f32 = 0.16;
pub const STAKE_MOOD: f32 = 0.2;
/// A stake he doubts costs this share of the trust side ("heard that
/// before").
pub const STAKE_DOUBT: f32 = 0.4;
/// A stake made again in a later talk counts this much at once, back to
/// full over this many days. Made again in the same talk, it counts for
/// nothing: he heard you.
pub const STAKE_AGAIN: f32 = 0.15;
pub const STAKE_FRESH_DAYS: f32 = 42.0;
/// His own promises from you in his record for a stake: each one kept, and
/// each one broken, in the last two years.
pub const STAKE_KEPT: f64 = 0.08;
pub const STAKE_BROKEN: f64 = 0.15;
/// Generic praise (warm words that touch only his pride) counts at this
/// share of a hit, and the first, second, third and fourth praising line of
/// a talk at these shares; from the fifth on, nothing.
pub const PRAISE: f32 = 0.5;
pub const PRAISE_TAPER: [f32; 4] = [1.0, 1.0, 1.0, 0.5];

/// The base (trust, mood) of a hit for an average man on an item that
/// weighs 1. Proposed, not confirmed: the same order as a chip's move
/// (`talks::landing`: an Ask about 0.04 and 0.03, a Promise 0.05 and 0.14,
/// a Criticize about -0.03 and -0.08).
fn base(w: &World, on: Them, how: How) -> (f32, f32) {
    let ego = z(w, on, Trait::Ego).max(0.0);
    let prof = z(w, on, Trait::Professionalism);
    let temper = z(w, on, Trait::Temper).max(0.0);
    let comp = competitive(w, on);
    match how {
        How::Reassured => (0.04, 0.07),
        How::Respected => (0.05 + 0.02 * prof, 0.03),
        // Stung: a competitor takes some of it as a dare.
        How::Stung => (-0.02, -0.06 + 0.04 * comp.max(0.0)),
        How::Insulted => (-0.07 - 0.04 * ego, -0.06 - 0.03 * ego),
        How::Doubted => (-0.04, -0.02 + 0.02 * comp.max(0.0)),
        // Flattery lifts a big ego and a pro sees through it.
        How::Flattered => (-0.01 - 0.02 * prof.max(0.0), 0.03 + 0.03 * ego),
        How::Threatened => (-0.05 - 0.03 * temper, -0.04 + 0.04 * comp),
        // A stake to someone who isn't a player is heard as reassurance;
        // a player's is sized by `stake`.
        How::Staked => (0.04, 0.07),
        // A fair challenge (leverage lane LV1): no trust lost, since his
        // own numbers back you, and a little weight on his mood.
        How::Pressed => (0.0, PRESSED_MOOD),
        // Straight with him (talk arguments lane WA3): set after the sizing
        // on a recruit's hard truth, so never sized here; no pull, no cost.
        How::Straight => (0.0, 0.0),
        // What the line is for (`purpose::recast`). A rally lifts nearly
        // everyone, a competitor most.
        How::Rallied => (RALLY.0, RALLY.1 + 0.03 * comp),
        // A dare: a competitor rises to it; a shaky man (low today) and a
        // proud one take it as a knock.
        How::Dared => {
            let shaky = (-mood_now(w, on)).max(0.0);
            (-0.01 + 0.02 * comp, -0.02 + 0.07 * comp - 0.02 * ego - 0.04 * shaky)
        }
        // Belief with a demand: most players take it well from their head
        // coach; a big ego feels the demand a little.
        How::Believed => (0.03 + 0.01 * prof, 0.02 + 0.03 * comp.max(0.0) - 0.02 * ego),
        // The bar set: expected from a head coach and accepted by most, a
        // pro and a competitor most.
        How::Standard => (0.02 + 0.02 * prof, -0.01 + 0.03 * comp),
        // Honest gloom: candor earns a little trust, belief dips a little,
        // and a competitor takes it as a dare.
        How::Candid => (CANDID.0 + 0.01 * prof, CANDID.1 + 0.04 * comp.max(0.0)),
        // Banter: by your bond (the ear's closeness, `ear_you`, is already
        // in `size`; banter needs it twice) and his makeup.
        How::Teased => {
            let close = match on {
                Them::Player(id) => crate::world::folk::bonds::ear_you(w, id) / 0.3,
                _ => 0.3,
            };
            (-0.01 + 0.03 * close - 0.02 * ego, 0.02 + 0.03 * close - 0.03 * ego - 0.02 * temper)
        }
    }
}

/// A rally's (trust, mood) for an average man on an item that weighs 1.
/// Proposed, not confirmed.
pub const RALLY: (f32, f32) = (0.02, 0.05);
/// Honest gloom's (trust, mood) for an average man. Proposed, not
/// confirmed.
pub const CANDID: (f32, f32) = (0.02, -0.03);

/// His mood today, -1 to 1 (none for anyone but a player).
fn mood_now(w: &World, on: Them) -> f32 {
    match on {
        Them::Player(id) => folk::person(w, id).map_or(0.0, |i| w.people[i].mood),
        _ => 0.0,
    }
}

/// A fair challenge's weight on his mood, for an average man on an item
/// that weighs 1 (leverage lane LV1). Proposed, not confirmed.
pub const PRESSED_MOOD: f32 = -0.02;

/// Generic praise: warm words that touch nothing of his but his pride.
pub fn praise(h: &Hit) -> bool {
    h.item == Item::Pride && matches!(h.how, How::Reassured | How::Respected | How::Flattered)
}

/// His belief in a stake you put on him, 0.05-0.97: the promise belief's
/// parts (`promise::Parts`) with his own record with you in it, and how
/// true it rings from where he sees himself (a starter buys "you're my
/// guy", a man buried on the depth chart less, unless his ego carries it).
pub fn stake_belief(w: &World, id: u32) -> Option<f64> {
    use crate::world::folk::promise::{self as pr, Hearer};
    use crate::world::folk::talks::PromiseTo;
    let i = folk::person(w, id)?;
    let mine = super::super::makeup::coached_by_you(w, i);
    let mut record = if mine { pr::record(w, i, Hearer::Own) } else { 0.5 };
    for p in w.folk.promises.iter().filter(|p| p.to == PromiseTo::Player(id) && p.made.days_to(w.today) <= 730) {
        // One closed with nothing to judge counts neither way (`quiet`).
        match p.kept {
            Some(true) if !p.quiet() => record += STAKE_KEPT,
            Some(false) => record -= STAKE_BROKEN,
            _ => {}
        }
    }
    // His place as he sees it, as P1 reads it (`promise::knows`): before
    // he has seen anything this season, last season's role.
    let first = crate::world::folk::seen::first_now(w, i)
        .unwrap_or(w.people[i].last_role == Some(crate::player::PlayingTime::Starter));
    let place = if first {
        1.0
    } else if pr::share_now(w, i) >= pr::ROLE_SHARE {
        0.8
    } else {
        0.6
    };
    let ego = f64::from(z(w, Them::Player(id), Trait::Ego).max(0.0));
    Some(
        pr::Parts {
            trust: f64::from(trust_of(w, Them::Player(id))),
            record: record.clamp(0.0, 1.0),
            likely: (place + 0.15 * ego).min(1.0),
            past: pr::past(w, i),
            ear: pr::ear(w, i),
            shape: 1.0,
        }
        .belief(),
    )
}

/// A stake on a player, sized by his belief in it: a big lift when he buys
/// it, a little trust lost when he doesn't. Nothing when you already staked
/// yourself on him in this talk; less when you did in a talk lately.
fn stake(w: &World, h: &Hit, open: &Open, id: u32) -> Option<Sized> {
    let b = stake_belief(w, id)? as f32;
    let again = open.hits.iter().any(|x| x.0 == h.on && x.2 == How::Staked);
    let fade = if again {
        0.0
    } else {
        w.folk
            .live
            .persona
            .treated
            .iter()
            .rev()
            .find(|t| t.who == h.on && t.how == super::super::memory::Treated::Staked)
            .map_or(1.0, |t| {
                let d = t.day.days_to(w.today).max(0) as f32;
                (STAKE_AGAIN + (1.0 - STAKE_AGAIN) * d / STAKE_FRESH_DAYS).min(1.0)
            })
    };
    let lift = (b - pr_unsure()) / (1.0 - pr_unsure());
    let ego = z(w, h.on, Trait::Ego).max(0.0);
    let trust = if lift >= 0.0 { STAKE_TRUST * lift } else { STAKE_TRUST * STAKE_DOUBT * lift };
    let mood = STAKE_MOOD * lift.max(0.0) * (1.0 + 0.2 * ego);
    Some(Sized { hit: h.clone(), trust: trust * fade, mood: mood * fade, faded: fade < 1.0 })
}

fn pr_unsure() -> f32 {
    crate::world::folk::promise::UNSURE as f32
}

/// Competitiveness as a z-like score, -1 to 1.
fn competitive(w: &World, on: Them) -> f32 {
    match on {
        Them::Player(id) => {
            folk::person(w, id).map_or(0.0, |i| ((w.people[i].player.personality.competitiveness - 10.0) / 10.0) as f32)
        }
        _ => 0.0,
    }
}

/// How much an item weighs for him today, about 0.4 to 1.7.
pub fn weight(w: &World, on: Them, item: &Item, wants: &[Want]) -> Option<f32> {
    Some(match item {
        Item::Want(k) => {
            let top = wants.iter().map(|x| x.weight).fold(0.0f32, f32::max).max(1e-3);
            let x = wants.get(*k as usize)?;
            0.4 + 1.2 * (x.weight / top)
        }
        Item::Point(key) => {
            let Them::Player(id) = on else { return None };
            // A question his room asked and you left open (group meetings
            // GM2, item 3).
            if super::super::floor::is_key(key) {
                return super::super::floor::weight(w, id, key);
            }
            let i = folk::person(w, id)?;
            let k = claims::Kind::from_key(key)?;
            let p = claims::player(w, i).get(k)?.clone();
            0.4 + p.mind.min(1.3)
        }
        Item::Pride => 0.6 + 0.4 * z(w, on, Trait::Ego).max(0.0),
        Item::Promise(k) => {
            let p = w.folk.promises.get(*k as usize)?;
            if p.kept == Some(false) { 1.3 } else { 1.0 }
        }
        Item::Friend(f) => {
            let Them::Player(id) = on else { return Some(0.8) };
            let s = w.folk.ties.of_id(id).filter(|t| t.a == *f || t.b == *f).map(|t| t.strength).max()?;
            0.5 + f32::from(s) / 100.0
        }
        Item::Family => {
            0.6 + wants.iter().find(|x| x.kind == super::super::wants::WantKind::Family).map_or(0.2, |x| x.weight)
        }
        Item::HisWord => 0.7,
        // His life away from football (personal talk): a kind question
        // 0.7; once he has told you of it, you remembering counts 1.1.
        Item::Life => {
            if super::store::told_keys(w, on).is_empty() {
                LIFE_WEIGHT
            } else {
                LIFE_REMEMBERED
            }
        }
        // One of the room: a line to the whole team (lane N5d).
        Item::Room => super::super::gameday::group::ROOM_WEIGHT,
        Item::Group(code) => super::super::crowd::group_weight(w, on, *code),
        // Your manner is sized by how he took it (`manner::took`), never
        // by the ear: no card holds it.
        Item::Manner => return None,
    })
}

/// What a hit on his life weighs, and once he has told you of it (you
/// remembering). Proposed, not confirmed.
pub const LIFE_WEIGHT: f32 = 0.7;
pub const LIFE_REMEMBERED: f32 = 1.1;
/// You opening up: its weight, times 1 + this for each thing you really
/// share (`home::common`).
pub const OPENS_WEIGHT: f32 = 0.6;
pub const OPENS_COMMON: f32 = 0.5;
/// A hello and a little small talk early in a talk: its weight on his
/// life, times his openness. Proposed, not confirmed.
pub const GREET_WEIGHT: f32 = 0.3;

/// One hit, sized. None when the item isn't real for him (section 14: a
/// hit that names nothing real counts for nothing). His day is the line's,
/// added once by `day`.
pub fn size(w: &World, h: &Hit, wants: &[Want], open: &Open) -> Option<Sized> {
    let wt = weight(w, h.on, &h.item, wants)?;
    if let (How::Staked, Them::Player(id)) = (h.how, h.on) {
        return stake(w, h, open, id);
    }
    let (bt, bm) = base(w, h.on, h.how);
    // His trust in you colours everything (today's landing rule), and a
    // player close to you hears more (coach and player bonds: + 0.3 x
    // closeness).
    let close = match h.on {
        Them::Player(id) => folk::bonds::ear_you(w, id),
        _ => 0.0,
    };
    let ear = 0.6 + 0.8 * trust_of(w, h.on) + close;
    let fade = fade(w, h, open);
    let k = wt * ear * fade;
    Some(Sized { hit: h.clone(), trust: bt * k, mood: bm * k, faded: fade < 1.0 })
}

/// How much of a hit counts (1 in full): the same thing, the same way,
/// again fades in a talk, a point you made in an earlier talk counts as
/// `Talked::again` says, and generic praise counts a little each and stops
/// adding up after three or four lines of it.
fn fade(w: &World, h: &Hit, open: &Open) -> f32 {
    let times = open.times(h);
    let mut fade = AGAIN_IN_TALK.same_powi(times as i32);
    if let (Item::Point(key), Them::Player(id)) = (&h.item, h.on)
        && let Some(i) = folk::person(w, id)
        && let Some(k) = claims::Kind::from_key(key)
        && let Some(p) = claims::player(w, i).get(k)
        && times == 0
    {
        let again = w.folk.talked.again(w.today, id, p);
        // A point already made in a talk before still lands a little when
        // the words are new; nothing at all only in the same talk.
        fade = again.max(0.25);
    }
    // Generic praise: a little each, and it stops adding up after three or
    // four lines of it in a talk.
    if praise(h) {
        let before = open.hits.iter().filter(|x| x.0 == h.on && x.1 == Item::Pride && praise_how(x.2)).count();
        fade *= PRAISE * PRAISE_TAPER.get(before).copied().unwrap_or(0.0);
    }
    fade
}

/// How a player is taking things today, as a chip draws it: this much
/// times a draw a line, on his trust and on his mood. Proposed, not
/// confirmed (the size the typed line has had since lane N4).
pub const DAY: f32 = 0.02;

/// His day, drawn once a line for each player and added to the freshest
/// hit on him (not a stake, which his belief alone sizes), at that hit's
/// fade: a line of repeats moves him little either way. Before this the
/// draw went on every hit, so a line that touched three things carried his
/// day three times over (the landing read, agreed by Cain 2026-11-17).
/// A fair challenge (`How::Pressed`) costs no trust whatever his day: his
/// day shows in his mood only (leverage lane LV2, the first lane where a
/// player can be pressed). Runs after `settle`, past the hits it emptied.
pub fn day(w: &World, open: &Open, line: u8, hits: &mut [Sized]) {
    let mut players: Vec<Them> = Vec::new();
    for h in hits.iter() {
        if matches!(h.hit.on, Them::Player(_)) && !players.contains(&h.hit.on) {
            players.push(h.hit.on);
        }
    }
    for on in players {
        let Them::Player(id) = on else { continue };
        let mut fresh: Option<(usize, f32)> = None;
        for (j, h) in hits.iter().enumerate() {
            if h.hit.on != on || h.hit.how == How::Staked || (h.trust == 0.0 && h.mood == 0.0) {
                continue;
            }
            let f = fade(w, &h.hit, open);
            if fresh.is_none_or(|(_, b)| f > b) {
                fresh = Some((j, f));
            }
        }
        let Some((j, f)) = fresh else { continue };
        let draw = folk::roll_n(w, open.scene as u64 ^ (u64::from(line) << 20), u64::from(id)) as f32 * DAY * f;
        if hits[j].hit.how != How::Pressed {
            hits[j].trust += draw;
        }
        hits[j].mood += draw;
    }
}

fn praise_how(how: How) -> bool {
    matches!(how, How::Reassured | How::Respected | How::Flattered) || how.lifting()
}

/// One line's own repeats, before the caps: of a man's stakes in one line
/// only the first counts, and of his generic praise only the first (so a
/// line that praises him three ways is still one line of praise).
pub fn settle(hits: &mut [Sized]) {
    let mut seen: Vec<(Them, bool)> = Vec::new();
    for h in hits.iter_mut() {
        let kind = if h.hit.how == How::Staked {
            true
        } else if praise(&h.hit) {
            false
        } else {
            continue;
        };
        if seen.contains(&(h.hit.on, kind)) {
            h.trust = 0.0;
            h.mood = 0.0;
            h.faded = true;
        } else {
            seen.push((h.hit.on, kind));
        }
    }
}

/// A question of his you dodged (5.4): he notices.
pub fn dodged(w: &World, him: Them) -> Sized {
    let ear = 0.6 + 0.8 * trust_of(w, him);
    Sized {
        hit: Hit { on: him, item: Item::HisWord, how: How::Doubted },
        trust: -0.03 * ear,
        mood: -0.01,
        faded: false,
    }
}

/// An apology (5.1): it repairs trust for a broken promise by how real it
/// is, once. Saying sorry for nothing does nothing; saying it again for the
/// same thing counts for little.
pub fn apology(w: &World, him: Them, for_promise: Option<u32>, open: &Open) -> Option<Sized> {
    let k = for_promise?;
    let p = w.folk.promises.get(k as usize)?;
    if p.kept != Some(false) || p.to != him.promise_to()? {
        return None;
    }
    let hit = Hit { on: him, item: Item::Promise(k), how: How::Reassured };
    let times = open.times(&hit);
    let ego = z(w, him, Trait::Ego).max(0.0);
    let fade = AGAIN_IN_TALK.same_powi(times as i32);
    Some(Sized { hit, trust: (0.05 - 0.02 * ego) * fade, mood: 0.02 * fade, faded: times > 0 })
}

/// Holds each person's line inside today's caps: between the worst and the
/// best a chip could do to him on this talk's topic now. A man the talk
/// isn't about is held to the team's subject.
pub fn cap(w: &World, s: &Scene, room: &Room, hits: &mut [Sized]) {
    for p in &room.present {
        let Them::Player(id) = p.who else { continue };
        let Some(i) = folk::person(w, id) else { continue };
        let topic = if s.kind == SceneKind::OneOnOne && s.a as u32 == id {
            Topic::of(s.b)
        } else {
            Topic::Subject(Subject::Team)
        };
        let ((lo_t, hi_t), (lo_m, hi_m)) = chip_range(w, i, topic, s.id as u64);
        // A stake is sized by his belief and held by its own sizes, not
        // the chips' (agreed 2026-11-15): one strong line weighs more than
        // any chip.
        let mine: Vec<usize> =
            (0..hits.len()).filter(|&k| hits[k].hit.on == p.who && hits[k].hit.how != How::Staked).collect();
        let (st, sm) = mine.iter().fold((0.0, 0.0), |a, &k| (a.0 + hits[k].trust, a.1 + hits[k].mood));
        let kt = scale(st, lo_t, hi_t);
        let km = scale(sm, lo_m, hi_m);
        for k in mine {
            hits[k].trust *= kt;
            hits[k].mood *= km;
        }
    }
}

/// The share of a sum that fits inside [lo, hi].
fn scale(sum: f32, lo: f32, hi: f32) -> f32 {
    if sum > hi && sum > 0.0 {
        (hi.max(0.0) / sum).clamp(0.0, 1.0)
    } else if sum < lo && sum < 0.0 {
        (lo.min(0.0) / sum).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// The worst and best (trust, mood) any chip could do to him now on a
/// topic: every move in every tone, as `talks::landing` sizes it.
pub fn chip_range(w: &World, i: usize, topic: Topic, seed: u64) -> ((f32, f32), (f32, f32)) {
    let sheet = claims::player(w, i);
    let subject = topic.subject();
    let mut t = (0.0f32, 0.0f32);
    let mut m = (0.0f32, 0.0f32);
    for mv in Move::ALL {
        let rest = tp::rest(w, i, &sheet, topic, mv, true);
        for tone in [Tone::Calm, Tone::Warm, Tone::Firm, Tone::Fiery] {
            let (dt, dm) = talks::landing(w, i, mv, tone, subject, rest, seed);
            t = (t.0.min(dt), t.1.max(dt));
            m = (m.0.min(dm), m.1.max(dm));
        }
    }
    (t, m)
}

/// A player's two bars, the same size each way (the landing read, agreed by
/// Cain 2026-11-17): before, landing took +0.06 (the chips' bar,
/// `talk_points::LANDED`) against -0.03 for not landing, so a warm typed
/// line, smaller than a chip, almost never landed.
pub const PLAYER_BARS: (f32, f32) = (0.03, -0.03);

/// A move under this share of his upper bar, either way, moved nothing.
/// Proposed, not confirmed.
pub const SMALL: f32 = 0.2;

/// What a line must move him by to read as landed, and as not landing.
/// A player's are `PLAYER_BARS`. Anyone else moves less in a line (a person
/// in your building is held between -0.05 and +0.02 a line, a parent
/// between -0.06 and +0.04), so his bars are his own: half the most a line
/// can do for him, and two-fifths of the worst. Before this one bar read
/// everyone, so no line to your boss could ever land (Cain 2026-11-16).
/// Proposed, not confirmed.
pub fn landed_bars(him: Them) -> (f32, f32) {
    match him {
        Them::Player(_) => PLAYER_BARS,
        Them::Kin(..) => (0.5 * super::super::meetings::PARENT_UP, 0.4 * super::super::meetings::PARENT_DOWN),
        _ => (0.5 * super::super::office::CAP_UP, 0.4 * super::super::office::CAP_DOWN),
    }
}

/// How a line went over with him (anyone but a recruit, whose line is read
/// on your case, `recruit::landing`): what it moved him by, his trust and
/// mood from every hit on him and the trust of a commitment he took,
/// against his own bars. A line with nothing on him touched nothing of his.
pub fn landing(him: Them, hits: &[Sized], committed: &[f32]) -> Landing {
    let on: Vec<&Sized> = hits.iter().filter(|h| h.hit.on == him).collect();
    // How you said it touches nothing of his: a greeting or a task said
    // warmly gets no landing words (Cain 2026-11-18). It still counts in
    // how a line that touched him went over.
    if !on.iter().any(|h| h.hit.item != Item::Manner) && committed.is_empty() {
        return Landing::Untouched;
    }
    let net = on.iter().map(|h| h.trust + h.mood).sum::<f32>() + committed.iter().sum::<f32>();
    // A fair challenge his own numbers back hits home, unless something
    // else in the line went against him on its own (an insult beside it)
    // or the line lifted him past his bar (leverage lane LV1).
    let pressed = on.iter().any(|h| h.hit.how == How::Pressed);
    let other_wrong =
        on.iter().any(|h| h.hit.how != How::Pressed && h.hit.item != Item::Manner && h.trust + h.mood < 0.0);
    if pressed && !other_wrong && net <= landed_bars(him).0 {
        return Landing::Home;
    }
    read(net, landed_bars(him))
}

/// A move against a pair of bars: past either is landed or didn't land,
/// short of them a little either way, and under `SMALL` of the upper bar
/// nothing.
pub fn read(net: f32, (up, down): (f32, f32)) -> Landing {
    let small = SMALL * up;
    if net > up {
        Landing::Landed
    } else if net < down {
        Landing::Missed
    } else if net > small {
        Landing::Little
    } else if net < -small {
        Landing::Cost
    } else {
        Landing::Nothing
    }
}

/// What your read catches from how the line went over, when nothing else
/// set a tell: the way a chip's answer reads him (`talks::read_tell`), on
/// the landing read's own bars. Short of them there's nothing past his
/// words for your read to catch, so no tell: "He gives you nothing either
/// way" stood under "Nice to meet you too, Coach. Appreciate you making
/// time" (Cain 2026-11-18).
pub fn tell(w: &World, him: Them, landing: Landing) -> String {
    if landing.sign() == 0 {
        return String::new();
    }
    let Them::Player(id) = him else { return String::new() };
    let Some(i) = folk::person(w, id) else { return String::new() };
    talks::read_tell(w, i, landing.sign()).unwrap_or_default()
}
