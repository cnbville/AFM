//! Why he believes a promise or doubts it, in words for the voice (Cain's
//! yes of 2026-12-12 to "give the voice the real reason"): before this a
//! transfer's doubt and your own player's reached the voice as a bare
//! "he'll believe it when he sees it", so the voice made a reason up (a
//! transfer asked to see "a depth chart", which no player sees). The
//! reason is the part of his belief (`promise::Parts`) that holds it down
//! most, read through `Parts::belief` itself, so it follows that formula
//! however it is tuned, and said from what he can see: your word's record
//! with him and his friends, his trust, the odds as he reads them, what he
//! has been through, who is in his ear and the promise's shape.

use super::promise::{self, Cond, Hearer, Parts, Terms};
use super::talks::{PromiseKind, PromiseTo};
use crate::same::Same;
use crate::world::background::{Decider, ParentStyle};
use crate::world::{Stage, World};

/// A part of his belief.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Trust,
    Record,
    Likely,
    Past,
    Ear,
    Shape,
}

/// Where each part stops holding him back: trust a little past neutral,
/// your record at neutral, odds that look good, nothing in his past or his
/// ear, a promise of plain shape. Proposed, not confirmed (the words only:
/// his belief is the promise layer's).
const FINE: Parts = Parts { trust: 0.6, record: 0.5, likely: 0.8, past: 1.0, ear: 1.0, shape: 1.0 };

/// The part that holds his belief down most: the one that, brought up to
/// where it stops holding him back (`FINE`), lifts his belief the most.
/// None when no part falls short.
pub fn holds_back(p: &Parts) -> Option<Part> {
    let b = p.belief();
    let up = |q: Parts| q.belief() - b;
    [
        (Part::Trust, up(Parts { trust: p.trust.max(FINE.trust), ..*p })),
        (Part::Record, up(Parts { record: p.record.max(FINE.record), ..*p })),
        (Part::Likely, up(Parts { likely: p.likely.max(FINE.likely), ..*p })),
        (Part::Past, up(Parts { past: p.past.max(FINE.past), ..*p })),
        (Part::Ear, up(Parts { ear: p.ear.max(FINE.ear), ..*p })),
        (Part::Shape, up(Parts { shape: p.shape.max(FINE.shape), ..*p })),
    ]
    .into_iter()
    .filter(|x| x.1 > 1e-6)
    .max_by(|a, b| a.1.same_cmp(&b.1))
    .map(|x| x.0)
}

/// Who the words speak of: `Him`, the man is "he" and you "you" (the
/// lines on your own player's card); `You`, the man is "you" and the coach
/// "he" (a recruit's or a transfer's weighing, said to him); `Family`, his
/// family hears it for him, so "you" are they and he is "your son".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Him,
    You,
    Family,
}

/// Words on you and the coach: a family's are a recruit's.
fn say(s: Said, you: &str, him: &str) -> String {
    match s {
        Said::You | Said::Family => you.to_string(),
        Said::Him => him.to_string(),
    }
}

/// Words on the man himself, in each voice.
fn about(s: Said, you: &str, family: &str, him: &str) -> String {
    match s {
        Said::You => you.to_string(),
        Said::Family => family.to_string(),
        Said::Him => him.to_string(),
    }
}

/// Why he doubts it, in words: the part that holds him back, said from
/// what he can see (`likely` says the odds part, which only the caller
/// knows). None when no part falls short.
pub fn why(w: &World, i: usize, h: Hearer, p: &Parts, likely: &str, s: Said) -> Option<String> {
    Some(part_words(w, i, h, holds_back(p)?, likely, s))
}

/// One part's words.
pub fn part_words(w: &World, i: usize, h: Hearer, part: Part, likely: &str, s: Said) -> String {
    match part {
        Part::Trust => trust_words(h, s),
        Part::Record => record_words(w, i, h, s),
        Part::Likely => likely.to_string(),
        Part::Past => past_words(w, i, s),
        Part::Ear => ear_words(w, i, s),
        // Only your own player's promises have a shape past plain (a
        // recruit's and a transfer's are 1.0); his words are the caller's.
        Part::Shape => say(s, "the way he said it sounds like a pitch", "the way you said it sounds like a pitch"),
    }
}

/// His trust: your own player's in you, or the trail's word on you.
pub fn trust_words(h: Hearer, s: Said) -> String {
    match h {
        Hearer::Own => say(
            s,
            "you don't trust him enough yet to take his word",
            "he doesn't trust you enough yet to take your word",
        ),
        Hearer::Out(..) => say(
            s,
            "you don't know him well enough yet to take his word",
            "he doesn't know you well enough yet to take your word",
        ),
    }
}

/// Your record as it reaches him (`promise::record`): a promise you broke
/// to a friend of his or in public, or your name with his audience.
fn record_words(w: &World, i: usize, h: Hearer, s: Said) -> String {
    let id = w.people[i].player.id;
    let friends = super::ties::friends(w, id);
    let broke = w.folk.promises.iter().filter(|p| p.due.days_to(w.today) <= 730).any(|p| {
        matches!(p.to, PromiseTo::Player(to) if to != id && (friends.contains(&to) || p.public))
            && p.kept == Some(false)
    });
    match (broke, h) {
        (true, Hearer::Own) => {
            say(s, "you've seen him break his word to a teammate", "he's seen you break your word to a teammate")
        }
        (true, Hearer::Out(..)) => say(
            s,
            "you've heard of his staff breaking its word to a player",
            "he's heard of your staff breaking its word to a player",
        ),
        (false, Hearer::Own) => {
            say(s, "the locker room says he doesn't keep his word", "the locker room says you don't keep your word")
        }
        (false, Hearer::Out(..)) => say(
            s,
            "his staff has a name on the trail for not keeping its word",
            "your staff has a name on the trail for not keeping its word",
        ),
    }
}

/// What he's been through (`promise::past`), the hardest first.
fn past_words(w: &World, i: usize, s: Said) -> String {
    let p = &w.people[i];
    if super::ai_promise::burned(w, p.player.id) {
        return about(
            s,
            "a staff broke its word to you before",
            "a staff broke its word to your son before",
            "a staff broke its word to him before",
        );
    }
    let why = p.cal.portal.as_ref().map(|e| e.why.to_string()).unwrap_or_default();
    match why.as_str() {
        "playing time" | "spring depth chart" => about(
            s,
            "you left your last school over playing time",
            "your son left his last school over playing time",
            "he left his last school over playing time",
        ),
        "coaching change" => about(
            s,
            "you've seen a staff walk out on you",
            "your son has seen a staff walk out on him",
            "he's seen a staff walk out on him",
        ),
        _ if p.transfers > 0 => about(
            s,
            "you've changed schools before and heard this pitch",
            "your son has changed schools before and heard this pitch",
            "he's changed schools before and heard this pitch",
        ),
        _ => about(
            s,
            "you've had a head coach leave you before",
            "your son has had a head coach leave him before",
            "he's had a head coach leave him before",
        ),
    }
}

/// Who is in his ear (`promise::ear`), the loudest first.
fn ear_words(w: &World, i: usize, s: Said) -> String {
    let p = &w.people[i];
    if p.family.decider == Decider::Handler {
        about(
            s,
            "the man who handles your recruitment tells you not to buy it",
            "the man who handles your son's recruitment tells you not to buy it",
            "the man who handles him tells him not to buy it",
        )
    } else if matches!(p.family.parent_style, ParentStyle::LoudAtGames | ParentStyle::SocialMedia) {
        about(
            s,
            "your family tells you not to buy it yet",
            "you've heard coaches sell before, and you aren't buying it yet",
            "his family tells him not to buy it yet",
        )
    } else if p.pro.as_ref().is_some_and(|c| c.agent.is_some()) {
        about(
            s,
            "your agent tells you not to count on it",
            "your son's agent tells you not to count on it",
            "his agent tells him not to count on it",
        )
    } else {
        about(
            s,
            "you've been around long enough to have heard it all before",
            "your son has been around long enough to have heard it all before",
            "he's been around long enough to have heard it all before",
        )
    }
}

/// The odds as your own player reads them (`promise::likely_own`), in his
/// words: the men ahead of him in practice and games, the scouts' round,
/// the team's vote, his numbers against the bar, what your football has
/// given his spot.
pub fn likely_own_words(w: &World, i: usize, kind: PromiseKind, t: &Terms) -> String {
    if t.usage.is_some() && promise::usage_kind(kind) {
        return "your football hasn't given his spot that kind of use".into();
    }
    if t.cond == Cond::Stat && promise::bar_likely(w, i, kind, t) < FINE.likely {
        return "the bar you set is past what his numbers say he'll reach".into();
    }
    match kind {
        PromiseKind::Draft(_) => "it's above where the scouts project him to go".into(),
        PromiseKind::Captain => "the team's vote doesn't look like it's going his way".into(),
        k if promise::needs_passing(k) => match promise::best_ahead(w, i, t) {
            Some(j) => {
                format!("from what he's seen in practice and games, he hasn't clearly passed {}", w.people[j].name)
            }
            None => "from what he's seen in practice and games, he hasn't clearly passed the man ahead of him".into(),
        },
        PromiseKind::Snaps | PromiseKind::Touches | PromiseKind::Join(_) => {
            "from what he's seen in practice and games, the men at his spot are as good as him".into()
        }
        _ => "from what he can see, it doesn't look likely".into(),
    }
}

/// The promise's shape as your own player hears it (`promise::shape`), in
/// his words, the biggest cut first.
pub fn shape_words(w: &World, i: usize, kind: PromiseKind, t: &Terms, backed: i8) -> String {
    let long = t.by == promise::By::NextSeason || kind == PromiseKind::Stay;
    let hot = w.career.as_ref().is_some_and(|c| crate::world::staff::hot_seat::unsure(w, c.coach));
    let known = w.folk.mine.since.map_or(0, |d| d.days_to(w.today));
    let vague = t.ahead.is_none() && !t.dated && t.cond == Cond::None;
    if promise::promised_twice_known(w, i, kind) {
        "you promised the same spot to a friend of his".into()
    } else if backed == -1 {
        "you backed it with a strength he knows he doesn't have".into()
    } else if t.fair == -1 {
        "the condition you put on it sounds like a setup".into()
    } else if long && hot && w.career.as_ref().is_some_and(|c| crate::world::staff::interim::is_interim(w, c.coach)) {
        "you're the interim, and he isn't sure you'll be here to keep it".into()
    } else if long && hot && w.career.as_ref().is_some_and(|c| crate::world::staff::hot_seat::deal_ending(w, c.coach)) {
        "your deal ends with this season, and he isn't sure you'll be here to keep it".into()
    } else if long && hot {
        "your seat is hot, and he isn't sure you'll be here to keep it".into()
    } else if vague && known < 90 && w.people[i].stage != Stage::HighSchool {
        "it's a big promise with nothing specific behind it, from a coach he barely knows".into()
    } else {
        "the way you said it sounds like a pitch".into()
    }
}

/// Your own player's doubt in a promise of `kind` on terms `t`, in words
/// for his card (`Said::Him`).
pub fn why_own(w: &World, i: usize, p: &Parts, kind: PromiseKind, t: &Terms, backed: i8) -> Option<String> {
    Some(match holds_back(p)? {
        Part::Likely => likely_own_words(w, i, kind, t),
        Part::Shape => shape_words(w, i, kind, t, backed),
        part => part_words(w, i, Hearer::Own, part, "", Said::Him),
    })
}

/// Why a coach or your boss doubts your word on a promise with no odds he
/// can read from the field (`promise::belief_word`): his trust, or your
/// name in your building. None when nothing holds him back.
pub fn word(w: &World, trust: f64) -> Option<String> {
    Some(match holds_back(&promise::parts_word(w, trust))? {
        Part::Record => "your name in the building says you don't keep your word".into(),
        _ => trust_words(Hearer::Own, Said::Him),
    })
}

/// Why your player doubts a promise whose kind the game can't read
/// (`promise::belief_plain`). None when nothing holds him back.
pub fn plain(w: &World, i: usize) -> Option<String> {
    why(w, i, Hearer::Own, &promise::parts_plain(w, i), "", Said::Him)
}
