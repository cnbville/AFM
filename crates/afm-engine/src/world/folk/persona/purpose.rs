//! What a line is for (the ear reads a line's purpose, items 1 and 4 to
//! 15, Cain 2026-12-20: "I'm a fire breather coach ... I'm motivating them
//! that last season made me sick"). The ear used to hear what a line
//! touched and how loud it was, never what it was for, so the surface
//! decided: a hard fact always stung, big praise always flattered and a
//! question was always a real question. Now the ear names the line's
//! purpose beside what it touches, and the game decides from it how the
//! content lands, man by man: a sting said to rally is a lift, a doubt
//! said as a dare is a dare (a competitor rises, a shaky or proud man
//! sinks), a hard truth said as honest gloom is candor. The purpose
//! changes the landing only; what is true, what he wants and every act
//! the game runs stay the game's.
//!
//! Every size here is proposed, not confirmed.

use super::Them;
use super::ear::{Act, Hit, How, Item, Reading};
use super::room::Room;
use crate::world::World;

/// What a line is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// To fire them up: a bad past called out to demand better, the
    /// outside's doubt turned into fuel, a rhetorical question that wants
    /// no answer.
    Rally,
    /// To dare them: "prove it", "we'll find out who's tough enough".
    Dare,
    /// A challenge said with belief: "I know you're better than that, I
    /// expect more".
    Challenge,
    /// To set the bar: what is and isn't good enough here.
    Standard,
    /// Honest gloom: a hard truth about where things stand, said to level
    /// with them.
    Gloom,
    /// To own it: the blame taken, by the coach or put on the coaches.
    OwnIt,
    /// To console: comfort for a loss or a hurt.
    Console,
    /// To say sorry.
    Apologize,
    /// To tease him: banter at his expense.
    Tease,
    /// A joke, for a laugh.
    Joke,
    /// To brush off the outside: the press, the critics or the doubters
    /// waved away on the room's side.
    BrushOff,
    /// To warn: what happens if.
    Warn,
    /// Sincere praise, in any words: "you've been cooking".
    Praise,
    /// To inform: news, a plan, a date, the facts.
    Inform,
    /// To sell: winning him over to something (a school, a deal, a move).
    Sell,
    /// To ask: a real question or a request.
    Ask,
}

impl Purpose {
    pub const ALL: [Purpose; 16] = [
        Purpose::Rally,
        Purpose::Dare,
        Purpose::Challenge,
        Purpose::Standard,
        Purpose::Gloom,
        Purpose::OwnIt,
        Purpose::Console,
        Purpose::Apologize,
        Purpose::Tease,
        Purpose::Joke,
        Purpose::BrushOff,
        Purpose::Warn,
        Purpose::Praise,
        Purpose::Inform,
        Purpose::Sell,
        Purpose::Ask,
    ];

    /// The ear's name for it.
    pub fn key(self) -> &'static str {
        match self {
            Purpose::Rally => "rally",
            Purpose::Dare => "dare",
            Purpose::Challenge => "challenge",
            Purpose::Standard => "standard",
            Purpose::Gloom => "gloom",
            Purpose::OwnIt => "own_it",
            Purpose::Console => "console",
            Purpose::Apologize => "apologize",
            Purpose::Tease => "tease",
            Purpose::Joke => "joke",
            Purpose::BrushOff => "brush_off",
            Purpose::Warn => "warn",
            Purpose::Praise => "praise",
            Purpose::Inform => "inform",
            Purpose::Sell => "sell",
            Purpose::Ask => "ask",
        }
    }

    pub fn of_key(k: &str) -> Option<Purpose> {
        Purpose::ALL.iter().copied().find(|p| p.key() == k.trim())
    }

    /// What it means, for the ear's form: meanings only, never sample
    /// lines (ear audit item 1).
    pub fn meaning(self) -> &'static str {
        match self {
            Purpose::Rally => {
                "to fire the listener up and call him to something better: the coach's own anger or disgust at a bad past (a losing season, a loss) used to demand that it ends, the outside's doubt turned into fuel, or a question that wants no answer and is asked to stir him"
            }
            Purpose::Dare => {
                "to dare him to prove something: it questions whether he has it in him and leaves him to answer by what he does"
            }
            Purpose::Challenge => {
                "a challenge said with belief: the coach says or shows he believes the listener is better than he has shown and demands more"
            }
            Purpose::Standard => "to set the bar: what is and isn't good enough here, said as the program's standard",
            Purpose::Gloom => {
                "honest gloom: a hard truth about where things stand (the roster, the season, his chances) said to level with him, not to hurt him"
            }
            Purpose::OwnIt => {
                "to own it: the coach takes the blame on himself, or puts it on the coaches rather than the players"
            }
            Purpose::Console => "to comfort him for a loss, a hurt or a hard time",
            Purpose::Apologize => "to say sorry",
            Purpose::Tease => "banter at the listener's expense, a friendly dig said for a laugh",
            Purpose::Joke => "a joke for a laugh that is at nobody's expense here, or at the coach's own",
            Purpose::BrushOff => {
                "to wave away what outsiders (the press, critics, other teams) say about the listener, standing on his side against them"
            }
            Purpose::Warn => "to warn him what happens if he does or doesn't do something",
            Purpose::Praise => "sincere praise of what he has really done, in any words, slang and swearing included",
            Purpose::Inform => "to tell him news, a fact, a plan or a date",
            Purpose::Sell => {
                "to win him over to something: a school, a deal, a move, a decision the coach wants from him"
            }
            Purpose::Ask => "to ask him something or ask him to do something, and nothing more",
        }
    }

    /// The landing a hard word on him takes when the line is said for
    /// this (a sting or a doubt the ear heard).
    pub fn landing(self) -> Option<How> {
        Some(match self {
            Purpose::Rally | Purpose::BrushOff => How::Rallied,
            Purpose::Dare => How::Dared,
            Purpose::Challenge => How::Believed,
            Purpose::Standard => How::Standard,
            Purpose::Gloom => How::Candid,
            Purpose::Tease => How::Teased,
            _ => return None,
        })
    }

    /// "Heard as"'s words for it, ahead of how it landed (item 20): none
    /// for a line said only to inform, sell or ask, which the acts say.
    pub fn heard(self) -> Option<&'static str> {
        Some(match self {
            Purpose::Rally => "a rally",
            Purpose::Dare => "a dare",
            Purpose::Challenge => "a challenge with belief behind it",
            Purpose::Standard => "the bar set",
            Purpose::Gloom => "honest about where things stand",
            Purpose::OwnIt => "you owning it",
            Purpose::Console => "comfort",
            Purpose::Apologize => "an apology",
            Purpose::Tease => "a tease",
            Purpose::Joke => "a joke",
            Purpose::BrushOff => "you on their side against the outside",
            Purpose::Warn => "a warning",
            Purpose::Praise => "praise",
            Purpose::Inform | Purpose::Sell | Purpose::Ask => return None,
        })
    }

    /// For the voice: what the coach was doing with the line, in the
    /// listener's terms (a fact of the talk, never an order).
    pub fn for_voice(self) -> &'static str {
        match self {
            Purpose::Rally => "the coach was firing you up, calling you to something better",
            Purpose::Dare => "the coach dared you to prove it",
            Purpose::Challenge => "the coach challenged you, believing you're better than you've shown",
            Purpose::Standard => "the coach set the bar for what is good enough here",
            Purpose::Gloom => "the coach leveled with you about where things stand",
            Purpose::OwnIt => "the coach owned it: the blame is on the coaches, not on you",
            Purpose::Console => "the coach was comforting you",
            Purpose::Apologize => "the coach apologized",
            Purpose::Tease => "the coach was teasing you, a friendly dig",
            Purpose::Joke => "the coach was joking",
            Purpose::BrushOff => "the coach waved off what outsiders say about you and stood on your side",
            Purpose::Warn => "the coach warned you what happens if",
            Purpose::Praise => "the coach praised what you've done, and meant it",
            Purpose::Inform => "the coach told you something",
            Purpose::Sell => "the coach was trying to win you over",
            Purpose::Ask => "the coach asked you something",
        }
    }

    /// A hard word said to drive them: a rally, a dare, a challenge, the
    /// bar or honest gloom. Its questions want no answer when it is a
    /// rally or a dare.
    pub fn drives(self) -> bool {
        matches!(self, Purpose::Rally | Purpose::Dare | Purpose::Challenge | Purpose::Standard | Purpose::Gloom)
    }

    /// Said to encourage: a future he earns by what he's doing is no
    /// promise unless the coach gives it as his word (item 14).
    pub fn encourages(self) -> bool {
        matches!(self, Purpose::Rally | Purpose::Challenge | Purpose::Standard | Purpose::Praise)
    }
}

/// Words that give a promise as the coach's word (item 14): with none, a
/// future he earns by what he's doing, said to encourage, is no promise.
/// Each is matched as whole words, so a "locker room" is no lock.
pub const WORD_GIVEN: [&str; 9] =
    ["promise", "promised", "guarantee", "guaranteed", "my word", "i swear", "a lock", "for sure", "100 percent"];

/// Whether the line gives what it says as the coach's word.
pub fn word_given(words: &str) -> bool {
    let l: String = words
        .to_lowercase()
        .replace('%', " percent")
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '\'' { c } else { ' ' })
        .collect();
    let l = format!(" {} ", l.split_whitespace().collect::<Vec<_>>().join(" "));
    WORD_GIVEN.iter().any(|x| l.contains(&format!(" {x} ")))
}

/// Whether a hit is on someone the line is said to: the man across, the
/// room, one of its groups, or a man listening in it.
fn to_listener(room: &Room, h: &Hit) -> bool {
    let all = super::gameday::group::ROOM;
    h.on == all
        || super::crowd::Bloc::of(h.on).is_some()
        || super::talk::across(room) == Some(h.on)
        || super::crowd::listeners(room).any(|x| x == h.on)
}

/// The listener's own item for a line with nothing of his in it: the room
/// in a room, his pride one on one.
fn own_item(room: &Room) -> Option<(Them, Item)> {
    if super::crowd::plays(room) {
        return Some((super::gameday::group::ROOM, Item::Room));
    }
    super::talk::across(room).map(|x| (x, Item::Pride))
}

/// The line's purpose applied to its reading (items 4 to 15): how its
/// content lands, before the room hands each man his share
/// (`crowd::expand`) and the game sizes every hit by his makeup
/// (`talk::hits`). `words` is the line as typed.
pub fn recast(w: &World, room: &Room, words: &str, mut r: Reading) -> Reading {
    let Some(p) = r.purpose else { return r };
    let threat = r.acts.iter().any(|a| matches!(a, Act::Threat { .. }));
    // A hard word on the listener, by what the line is for: a sting or a
    // doubt (a threat too, when the line makes none) takes the purpose's
    // own landing; an insult stays an insult (contempt is contempt).
    if let Some(land) = p.landing() {
        let hard = |how: How| match how {
            How::Stung | How::Doubted => true,
            How::Threatened => !threat && p.drives(),
            // Banter: whatever the ear heard on him, it's a dig said for a
            // laugh (his family's haircut is no reassurance of his family).
            How::Reassured | How::Respected | How::Flattered | How::Insulted => p == Purpose::Tease,
            _ => false,
        };
        let mut seen: Vec<(Them, Item)> = Vec::new();
        let mut out: Vec<Hit> = Vec::with_capacity(r.hits.len());
        for h in r.hits.drain(..) {
            if to_listener(room, &h) && h.item != Item::Manner && hard(h.how) {
                // A tease lands on him as a man, once.
                let item = if p == Purpose::Tease { own_item(room).map_or(h.item.clone(), |x| x.1) } else { h.item };
                let on = if p == Purpose::Tease { own_item(room).map_or(h.on, |x| x.0) } else { h.on };
                if seen.contains(&(on, item.clone())) {
                    continue;
                }
                seen.push((on, item.clone()));
                out.push(Hit { on, item, how: land });
            } else {
                out.push(h);
            }
        }
        r.hits = out;
        // A rally, a dare, the bar or a tease with nothing of his named
        // still lands on him: "nobody thinks we can win six. Good." fires
        // the room up beside what it says of winning.
        if !r.hits.iter().any(|h| h.how == land && to_listener(room, h))
            && let Some((on, item)) = own_item(room)
        {
            r.hits.push(Hit { on, item, how: land });
        }
    }
    // Sincere praise isn't flattery when the line is said to praise or
    // drive him (items 8 and 9): flattery is a line said to win him over.
    if matches!(p, Purpose::Praise | Purpose::Challenge | Purpose::Standard | Purpose::Rally) {
        for h in r.hits.iter_mut().filter(|h| h.how == How::Flattered && to_listener(room, h)) {
            h.how = How::Respected;
        }
    }
    // A joke at nobody's expense or the coach's own, owning it and an
    // apology are about the coach: whatever aim the ear heard, none of it
    // goes at the listener, so the delivery runs no harm path (the ear's
    // purpose, item 16: "I know I'm not much to look at" read as aimed at
    // the man stung the linebackers).
    if matches!(p, Purpose::Joke | Purpose::OwnIt | Purpose::Apologize)
        && let Some(m) = r.manner.as_mut()
    {
        m.aim = m.aim.min(super::manner::AIM[1].1);
    }
    match p {
        // A question in a rally or a dare wants no answer (item 5: "do you
        // want to feel like last November again?").
        Purpose::Rally | Purpose::Dare => r.acts.retain(|a| !matches!(a, Act::Question { .. })),
        // Owning it blames the coaches who were here and no player (item
        // 15): the staff you brought are not touched, nor is the room.
        Purpose::OwnIt => {
            let blames = |how: How| matches!(how, How::Stung | How::Doubted | How::Insulted | How::Threatened);
            r.hits.retain(|h| {
                if !blames(h.how) {
                    return true;
                }
                match h.on {
                    x if super::crowd::staff(room).any(|y| y == x) => super::crowd::tied_to_old(w, x),
                    Them::Coach(_) => true,
                    _ => !to_listener(room, h),
                }
            });
        }
        // Comfort hurts nobody it's said to.
        Purpose::Console => {
            r.hits.retain(|h| !(to_listener(room, h) && matches!(h.how, How::Stung | How::Doubted)));
        }
        Purpose::Tease | Purpose::Joke => r.joke = true,
        _ => {}
    }
    // A future he earns by keeping up what he's doing, said to encourage,
    // is encouragement, not a promise, unless the coach gives his word
    // (item 14).
    if p.encourages() && !word_given(words) {
        let before = r.acts.len();
        r.acts.retain(|a| !matches!(a, Act::Promise { .. }));
        if r.acts.len() < before
            && let Some((on, item)) = own_item(room)
            && !r.hits.iter().any(|h| h.on == on && h.item == item)
        {
            r.hits.push(Hit { on, item, how: How::Believed });
        }
    }
    r
}
