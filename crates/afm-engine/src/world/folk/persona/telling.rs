//! How he answers a question: straight, always, with everything he knows on
//! it (Cain 2027-01-02: "if I ask a player something, they just tell me. If
//! I ask a coach something, they just tell me. If I ask someone something,
//! they just tell me").
//!
//! This replaces the four ways of lane N1 (straight, half, a dodge or a
//! lie, drawn from his trust, his loyalty and how touchy the topic was, and
//! a cost in trust for asking again). His trust, his mood and his makeup
//! still colour how he says it; they no longer decide whether you hear it.
//!
//! What the ear's topic finds nothing on is not "he doesn't know": he
//! answers from everything he knows (`brief`), or gives his best read.
//! What stays his: the number he'd settle for while a deal is open, and the
//! plans of a man who works against you (another club's GM, a rival
//! coach). Neither is in what he knows here, and he says so plainly.

use super::Them;
use super::knows::{Known, Told};
use super::makeup;
use crate::world::World;

/// Minutes a question takes, and half a minute more for each thing he tells
/// up to six (section 4: your time).
pub const ASK_MINUTES: f32 = 1.5;

/// A coach on your staff, or one you're interviewing for a job on it: he
/// answers to you on his football.
pub fn works_for_you(w: &World, him: Them) -> bool {
    let Them::Coach(c) = him else { return super::assistant::of(w, him).is_some() };
    makeup::kind(w, him) == super::wants::Kind::Staff || super::coaching::interviewing(w, c)
}

/// His answer to one question: all of what he knows on it.
pub fn tell(known: &[Known]) -> Told {
    Told {
        released: known.iter().map(|k| k.words.clone()).collect(),
        minutes: ASK_MINUTES + 0.5 * known.len().min(6) as f32,
    }
}
