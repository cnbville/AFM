//! What a family's call is about, and the wants it touches (Cain
//! 2026-12-20, from Myshawn Brown's father's call about Coach Hall
//! leaving your staff: two lines in he asked "what it means for his money,
//! since a scholarship is only as good as what comes with it").
//!
//! His family calls about one change at your school (`reach::family_reason`:
//! a coach gone, a player at his spot, your job in the news, another offer).
//! Before this the call's subject was one line on the voice's card, and the
//! family's heaviest wants sat under it as what they want from the talk,
//! money among them; and since the call is theirs, the game let them raise
//! any want from the first line (talk direction TD3, "his own talk"). So a
//! call about a coach leaving turned to money whatever was said.
//!
//! A real family keeps such a call on what the change means for their son:
//! who coaches him now, whether the offer and his place still stand, the
//! people he'd play for. Money comes up when it's really at stake: your
//! offer carries money (does the deal still stand?), or the call is about
//! another school's offer, which puts the whole decision back on the table.
//! The rest waits until the coach brings it up or asks what else is on
//! their mind.
//!
//! Which wants each change touches is Claude's (proposed, not confirmed).

use super::super::wants::WantKind;
use crate::world::World;
use crate::world::folk::claims::Kind as Point;
use crate::world::folk::reach;
use crate::world::folk::scene::Scene;

/// A family's call about one change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct About {
    /// The change they called about.
    pub change: Point,
    /// Money is really at stake on this call: your offer carries money, or
    /// the call is about another school's offer.
    pub money: bool,
}

/// What a family's call is about, or None for any other talk.
pub fn of(w: &World, s: &Scene) -> Option<About> {
    let (change, _) = reach::family_about(s)?;
    Some(About { change, money: change == Point::NewOffer || offer_money(w, s) })
}

/// Whether your offer to him carries money today.
fn offer_money(w: &World, s: &Scene) -> bool {
    super::recruit::with(w, s).is_some_and(|x| !super::recruit::standing_offer(w, &x).gives.is_empty())
}

impl About {
    /// Whether the change touches a want, so it belongs on this call.
    pub fn touches(&self, k: WantKind) -> bool {
        use WantKind as K;
        // What comes with the scholarship only when money is at stake.
        if k == K::Money {
            return self.money;
        }
        match self.change {
            // A coach gone: who coaches him now, whether his offer and his
            // place still stand, the people he'd play for, what it does to
            // his road to the next level.
            Point::CoachLeft => matches!(
                k,
                K::Development
                    | K::Role
                    | K::Security
                    | K::Scholarship
                    | K::Loyalty
                    | K::Friends
                    | K::Family
                    | K::Draft
            ),
            // A player at his spot: his place, his offer, his road.
            Point::CommitAtSpot | Point::SigneeAtSpot | Point::TransferIn => {
                matches!(k, K::Role | K::Security | K::Scholarship | K::Development | K::Draft | K::Family)
            }
            // Your job in the news: whether you'll be there to coach him,
            // and whether the program around him holds.
            Point::YourJob => matches!(
                k,
                K::Security
                    | K::Development
                    | K::Role
                    | K::Scholarship
                    | K::Loyalty
                    | K::Friends
                    | K::Family
                    | K::Winning
                    | K::Draft
            ),
            // Another offer reopens the whole decision.
            _ => true,
        }
    }
}
