//! Where people stand with you, for your screens: what a coach of yours or
//! a player of yours holds, and where your own job stands.
//!
//! The read is the one your talks run on (`persona::talk::leverage`): his
//! case, his way out and yours, what a break would cost, the clock, who
//! else has a say and his own needs. It was worked out in his own words
//! for his side of a talk and nowhere else, so you met a man's leverage
//! only once you sat down with him. Here it is turned round to your side
//! (`pronoun::turn`): the read your athletic director, your position
//! coaches and your network would give you before the meeting.
//!
//! It shows words only: no hand, no size, no hidden rating, and nothing a
//! man has kept to himself (his homesickness before he has told you). His
//! own stance and what he'd settle for stay in the talk.

use super::Team;
use super::persona::memory::Treated;
use super::persona::talk::leverage::{self, Factor, Hand, Leverage, Part};
use super::persona::{Them, coming, his_word};
use super::talks::PromiseTo;
use super::{boss, life};
use crate::calendar::Date;
use crate::same::Same;
use crate::text::upper_first;
use crate::world::World;
use crate::world::pronoun::{self, turn};

/// Where someone stands, in words from your side of the desk.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stand {
    /// Who holds the better hand, in a sentence.
    pub hand: String,
    /// What it would take to keep him, in a sentence (a coach).
    pub keep: Option<String>,
    /// What counts for him, the biggest first (for your job: what holds it).
    pub good: Vec<String>,
    /// What counts against him (for your job: what puts it at risk).
    pub bad: Vec<String>,
    /// What else is true and leans neither way.
    pub facts: Vec<String>,
}

/// Something between you and one of your men that is still on his mind.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub date: Option<Date>,
    pub words: String,
    /// It counts for you (true), against you (false), or it's open.
    pub good: Option<bool>,
}

/// The factors sorted into what counts for him, against him and neither,
/// the biggest first, each a sentence of its own. `sign` is -1 when plus is
/// against the man the stand is about (your boss's read of you).
fn sorted(l: &Leverage, sign: f32, say: impl Fn(&str) -> String, keep: impl Fn(&Factor) -> bool) -> Stand {
    let mut by: Vec<&Factor> = l.factors.iter().filter(|f| keep(f)).collect();
    by.sort_by(|a, b| b.by.abs().same_cmp(&a.by.abs()));
    let pick = |want: fn(f32) -> bool| -> Vec<String> {
        by.iter().filter(|f| want(f.by * sign)).map(|f| upper_first(&say(&turn(&f.words)))).collect()
    };
    Stand { good: pick(|x| x > 0.0), bad: pick(|x| x < 0.0), facts: pick(|x| x == 0.0), ..Default::default() }
}

/// A coach on your staff, when you're the head coach: what he holds.
pub fn coach(w: &World, c: usize) -> Option<Stand> {
    let l = leverage::read(w, None, Them::Coach(c)).filter(|l| l.frame == leverage::Frame::Job)?;
    let hand = match l.hand {
        Hand::Strong => "He holds the better hand: he'd have somewhere to go, and losing him would cost you.",
        Hand::Even => "Neither of you holds the better hand.",
        Hand::Weak => "You hold the better hand: he needs this job more than you need him in it.",
    };
    Some(Stand { hand: hand.into(), keep: keep(w, c, &l), ..sorted(&l, 1.0, str::to_string, |_| true) })
}

/// What it would take to keep him: his market against his pay, as an
/// athletic director reads it from what the jobs around pay.
fn keep(w: &World, c: usize, l: &Leverage) -> Option<String> {
    let pay = crate::world::staff::deals::of(w, c).map(|k| k.salary)?;
    if l.floor(w, pay).is_some() {
        return Some("He'd take less than he makes to keep this job.".into());
    }
    let market = crate::world::staff::pay::read(w, c)?;
    let wanted = leverage::market(w, c) != Some("cold");
    Some(
        if market > pay * MORE && wanted {
            "It would take a raise: a man with his record makes more than you pay him."
        } else if market < pay * LESS {
            "Money keeps him: he makes more here than he would anywhere else."
        } else {
            "He's paid about what he'd get elsewhere, so money alone won't keep him."
        }
        .into(),
    )
}

/// How far his market has to sit from his pay before it's worth saying.
/// Proposed, not confirmed.
const MORE: f64 = 1.1;
const LESS: f64 = 0.9;

/// A player of yours, as his position coach would tell you.
pub fn player(w: &World, id: u32) -> Option<Stand> {
    let i = super::person(w, id)?;
    if !Team::seat(w)?.roster(w).contains(&i) {
        return None;
    }
    let l = leverage::read(w, None, Them::Player(id))?;
    let hand = match l.hand {
        Hand::Strong => "He holds the better hand: he has options, and losing him would hurt you.",
        Hand::Even => "Neither of you holds the better hand.",
        Hand::Weak => "You hold the better hand: he needs this place more than it needs him.",
    };
    // What he hasn't told you about home stays his.
    let told = life::known_event(w, id).is_some();
    let known = |f: &Factor| told || !(f.part == Part::Needs && f.words.starts_with("you miss home"));
    Some(Stand { hand: hand.into(), ..sorted(&l, 1.0, str::to_string, known) })
}

/// Where your own job stands, as your staff would tell you: your boss's
/// read of you, from your side. None with no job, or as an assistant, whose
/// job is his head coach's to weigh.
pub fn you(w: &World) -> Option<Stand> {
    let team = Team::run(w)?;
    let l = leverage::boss::yours(w, team)?;
    let b = boss::boss(w, team);
    let p = pronoun::Pro::of_she(b.she);
    let hand = match (l.hand, l.on_the_line) {
        (Hand::Strong, true) => "Your job is on the line, and it's his to decide.",
        (Hand::Even, true) => "Your job is in question, but letting you go wouldn't be easy for him.",
        (Hand::Weak, true) => "Your seat is hot, but letting you go would cost him more than it fixes.",
        (Hand::Strong, false) => "Your job is safe for now, but he holds the cards.",
        (Hand::Even, false) => "Your job is safe, and neither of you holds the better hand.",
        (Hand::Weak, false) => "Your job is safe: he needs you more than you need him.",
    };
    Some(Stand { hand: p.say(hand), ..sorted(&l, -1.0, |t| p.say(t), |_| true) })
}

/// How long how you treated him stays on this list. Proposed, not
/// confirmed.
const REMEMBERED: i32 = 365;

/// What is between you and a man of yours: what he has asked for and still
/// waits on, his own word to you, and how you left things in your talks.
/// Your promises to him have their own rows (the promise ledger).
pub fn between(w: &World, who: Them) -> Vec<Mark> {
    let mut out: Vec<Mark> = Vec::new();
    for (a, _) in coming::waiting(w) {
        // His agent or his family asking about his pay is his ask too.
        let his = matches!(who, Them::Player(id) if a.about == id)
            && matches!(a.why, coming::Come::Pay | coming::Come::TradeRequest);
        if a.who == who || his {
            out.push(Mark { date: None, words: a.words, good: None });
        }
    }
    let his_words = match who {
        Them::Coach(c) => his_word::to_you(w, c),
        Them::Player(id) => crate::training::word::to_you(w, id),
        _ => Vec::new(),
    };
    out.extend(his_words.into_iter().map(|(d, words, kept)| Mark { date: Some(d), words, good: kept }));
    // The last of each kind is what he brings up.
    let mut seen: Vec<Treated> = Vec::new();
    for t in w.folk.live.persona.treated.iter().rev() {
        if t.who != who || t.day.days_to(w.today) > REMEMBERED || seen.contains(&t.how) {
            continue;
        }
        seen.push(t.how);
        let (words, good) = match t.how {
            Treated::Hot => ("Your talk got heated", false),
            Treated::Lowballed => ("You came in low on his money", false),
            Treated::Ignored => ("He came to see you and you left him waiting", false),
            Treated::Dodged => ("You dodged his question", false),
            Treated::Apologised => ("You apologized to him", true),
            Treated::Staked => ("You put your own name on him", true),
            // Asking a man for something is no grudge.
            Treated::Asked => continue,
        };
        out.push(Mark { date: Some(t.day), words: words.into(), good: Some(good) });
    }
    out
}

/// Your promises to a man of yours, by their place in the ledger.
pub fn promised(w: &World, to: PromiseTo) -> Vec<usize> {
    let hit = |x: PromiseTo| match (x, to) {
        (PromiseTo::Player(a), PromiseTo::Player(b)) => a == b,
        (PromiseTo::Coach(a), PromiseTo::Coach(b)) => a == b,
        _ => false,
    };
    w.folk.promises.iter().enumerate().filter(|(_, p)| hit(p.to)).map(|(k, _)| k).collect()
}
