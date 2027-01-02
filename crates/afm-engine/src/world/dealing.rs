//! Who bargains for a player's money, and how much of the gap he wins back
//! (delegation step 4, `docs/design/delegation.md`, "Negotiation, yours
//! times his"). A man has an asking price and a lowest number he'd say yes
//! to today. The head coach's Negotiation is the plan, the sent coach's is
//! the room, and they multiply ([`share`]); a good agent wins part of it
//! back. Never under the lowest number ([`number`]).
//!
//! Every other program's NIL runs on it: its head coach's ordinary
//! Negotiation times the assistant's who works him (`Coach::negotiation`),
//! around the price the market puts on him (`nil_bid::price`). What he makes
//! of the money is the market's price ([`said`]); what he is paid is what the
//! two talked him to ([`factor`]). So a good pair's budget goes further, and
//! a poor one's runs out sooner.
//!
//! Your own offers, made by you, keep your built Negotiation
//! (`ten::said`, 2% a point). When you send a coach
//! (`front_office::errands`), the product replaces it, and the two never
//! add up.
//!
//! Whoever speaks for a man can name an offer nobody made ([`claims`],
//! delegation step 6). A good bargainer sees through it ([`fooled`]); a
//! program whose coach believes it bids against a school that isn't there
//! ([`rival`]), and so can you, when the coach you sent to ask around does
//! (`front_office::asking`). Every size here is proposed, not confirmed.

use super::World;
use super::background::{self, Decider};
use super::coach::{GROUP_COUNT, Group};
use super::program::Program;
use super::{Person, Stage};
use crate::player::Trait;
use crate::rng::clamp;

/// The head coach's part of the plan: this much at nothing, and this much
/// more a point of his Negotiation (1 at 20).
pub const PLAN: f64 = 0.5;
pub const PLAN_POINT: f64 = 0.025;
/// An ordinary rating, and an average agent's.
pub const ORDINARY: f64 = 10.0;
/// What each point of his agent over an average one wins back of the share:
/// a 20 keeps 40% of it, a 1 gives a third more away.
pub const AGENT_POINT: f64 = 0.04;

/// How far over his market price he asks, and how far under it his lowest
/// number sits: together the spec's example, $230K asked and $185K the
/// lowest, for a man the market prices at about $208K.
pub const ASK: f64 = 0.105;
pub const ROOM: f64 = 0.105;
/// His home state's school gets this much more room under his price.
pub const ROOM_HOME: f64 = 0.03;
/// A very loyal man's own school gets this much more.
pub const ROOM_LOYAL: f64 = 0.04;
/// His bond with the coach across the table, as at the NFL
/// (`pro::market::FLOOR_BOND`).
pub const ROOM_BOND: f64 = super::pro::market::FLOOR_BOND;

/// How often whoever speaks for him names a made-up offer: this, a point
/// more the better he bargains, more for a greedy man.
pub const BLUFF: f64 = 0.02;
pub const BLUFF_POINT: f64 = 0.012;
pub const BLUFF_GREED: f64 = 0.05;
/// The made-up number over the best real one: from, and up to this much more.
pub const BLUFF_SIZE: (f64, f64) = (1.25, 0.5);
/// How often a coach sees through it: this, and a point more of his
/// Negotiation (half the time for an ordinary one, nine in ten at 19).
pub const DOUBT: f64 = 0.05;
pub const DOUBT_POINT: f64 = 0.045;

/// Trials only: `AFM_BLUFF=off` has nobody believe a made-up offer.
static NO_BLUFF: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var("AFM_BLUFF").is_ok_and(|x| x == "off"));

/// Trials only: `AFM_NEGOTIATION=off` has every other program pay the
/// market's price whoever bargains, as before step 4.
static OFF: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var("AFM_NEGOTIATION").is_ok_and(|x| x == "off"));

/// The share of the gap between what he asks and his lowest number that
/// the program wins back: the head coach's plan times the sent coach's
/// room, less what his agent wins back. 0 to 1.
pub fn share(head: f64, sent: f64, agent: f64) -> f64 {
    let pair = (PLAN + PLAN_POINT * head) * sent / 20.0;
    clamp(pair * (1.0 - AGENT_POINT * (agent - ORDINARY)), 0.0, 1.0)
}

/// What he signs for: from what he asks toward his lowest number by the
/// share won back, never under it.
pub fn number(ask: f64, lowest: f64, share: f64) -> f64 {
    ask - share.clamp(0.0, 1.0) * (ask - lowest).max(0.0)
}

/// A player at the table: what he asks and his lowest number against his
/// market price, and how well whoever speaks for him bargains.
#[derive(Clone, Copy, Debug)]
pub struct Man {
    ask: f64,
    room: f64,
    agent: f64,
    home: usize,
    /// Who works him: his position's coach once he is in college, a
    /// recruit's the assistant with his home state.
    room_of: Option<Group>,
    id: u64,
    /// The made-up offer his side names, over the best real one ([`claims`]).
    claims: Option<f64>,
}

impl Man {
    pub fn of(p: &Person) -> Man {
        let t = &p.player.personality.traits;
        let (greed, ego) = (t.z(Trait::Greed), t.z(Trait::Ego));
        Man {
            ask: ASK
                + 0.5 * super::folk::persona::deals::ASK_GREED * greed
                + 0.5 * super::folk::persona::deals::ASK_EGO * ego,
            room: ROOM,
            agent: speaks(p),
            home: p.home_state,
            room_of: (p.stage != Stage::HighSchool).then(|| Group::of(p.player.position)),
            id: p.player.id as u64,
            claims: claims(p),
        }
    }

    /// His price at `prog` over his market price when a pair of `head` and
    /// `sent` bargains; `close`: his bond with the sent coach, and `loyal`:
    /// how loyal he is to this school (0 for a school that isn't his).
    pub fn at(&self, prog: &Program, (head, sent): (f64, f64), close: f64, loyal: f64) -> f64 {
        if *OFF {
            return 1.0;
        }
        self.at_share(prog, share(head, sent, self.agent), close, loyal)
    }

    /// The same with the share they win back known already (an errand's
    /// second sitting, `front_office::errands`).
    pub fn at_share(&self, prog: &Program, won: f64, close: f64, loyal: f64) -> f64 {
        let home = if prog.state == self.home { ROOM_HOME } else { 0.0 };
        let room = (self.room + home + ROOM_BOND * close + ROOM_LOYAL * loyal).max(0.0);
        number(1.0 + self.ask.max(0.0), 1.0 - room, won)
    }

    /// The same man once true points about his season have been made: what
    /// he asks over his market price shrinks by `pull` of it.
    pub fn argued(mut self, pull: f64) -> Man {
        self.ask = self.ask.max(0.0) * (1.0 - pull.clamp(0.0, 1.0));
        self
    }

    /// What he asks over his market price before anybody bargains.
    pub fn asks(&self) -> f64 {
        1.0 + self.ask.max(0.0)
    }

    /// How well whoever speaks for him bargains, 1-20.
    pub fn agent(&self) -> f64 {
        self.agent
    }
}

/// The made-up offer whoever speaks for him names this time, over the best
/// real one; None for a man whose side tells it as it is. The same word to
/// every school that asks, until his next season.
pub fn claims(p: &Person) -> Option<f64> {
    let greed = p.player.personality.traits.z(Trait::Greed);
    let often = clamp(BLUFF + BLUFF_POINT * speaks(p) + BLUFF_GREED * greed, 0.02, 0.4);
    let id = p.player.id as u64 | (p.college_seasons as u64) << 40;
    let u = |salt: u64| super::season::key_uniform(salt, id);
    (u(0xB1F0_0FFE) < often).then(|| BLUFF_SIZE.0 + BLUFF_SIZE.1 * u(0xB1F0_0FFF))
}

/// Whether a coach of program `j` who bargains like this believes the offer
/// made up for player `id`.
pub fn fooled(j: usize, id: u64, sent: f64) -> bool {
    super::season::key_uniform(0xB1F0_1000 ^ (j as u64) << 32, id) >= doubts(sent)
}

/// How often a coach who bargains like this sees through a made-up offer.
pub fn doubts(sent: f64) -> f64 {
    clamp(DOUBT + DOUBT_POINT * sent, 0.05, 0.95)
}

/// What the best other school's money looks like to program `j`: the real
/// number, or the made-up one its coach believed.
fn believed(j: usize, man: &Man, sent: f64) -> f64 {
    match man.claims {
        Some(x) if !*NO_BLUFF && fooled(j, man.id, sent) => x,
        _ => 1.0,
    }
}

/// The best other school's money for player `i` as program `j` hears it,
/// over what it is ([`believed`]).
pub fn rival(w: &World, j: usize, i: usize) -> f64 {
    let p = &w.people[i];
    if claims(p).is_none() { 1.0 } else { believed(j, &Man::of(p), of_coach(w, sent(w, j, p))) }
}

/// How well the side across the table bargains, 1-20: a handler does it for
/// a living, parents by what they have seen of the world, a man on his own
/// the worst of them out of high school; by his college years most have an
/// agent. Keyed by the player, so no draw moves.
fn speaks(p: &Person) -> f64 {
    let base = match p.family.decider {
        Decider::Handler => 13.0,
        Decider::Parent => 12.0 - 4.0 * background::hardship(&p.bg),
        Decider::Grandparent => 9.0,
        Decider::Himself if p.stage == Stage::HighSchool => 8.0,
        Decider::Himself => 10.0,
    };
    clamp(base + 2.5 * super::season::key_normal(0xA6E7_7AB1, p.player.id as u64), 1.0, 20.0)
}

/// A coach's Negotiation (an ordinary man's with nobody in the job).
pub fn of_coach(w: &World, c: Option<usize>) -> f64 {
    c.and_then(|c| w.coaches.get(c)).map_or(ORDINARY, |c| c.negotiation())
}

/// Who bargains for program `j` under its head coach: the assistant with a
/// recruit's home state, or a college man's position coach.
pub fn sent(w: &World, j: usize, p: &Person) -> Option<usize> {
    if p.stage == Stage::HighSchool {
        return super::scouting::dept::default_area_coach(w, j, p.home_state as u8);
    }
    w.programs[j].position_coaches[Group::of(p.player.position) as usize]
}

/// What player `i` signs for at program `j` over his market price when its
/// head coach and the assistant who works him bargain: 1 on average, lower
/// for a good pair.
pub fn factor(w: &World, j: usize, i: usize) -> f64 {
    let p = &w.people[i];
    let prog = &w.programs[j];
    let c = sent(w, j, p);
    let pair = (of_coach(w, prog.head_coach), of_coach(w, c));
    let own = p.college == Some(j);
    let close = if own { super::folk::bonds::close(w, p.player.id, c) as f64 } else { 0.0 };
    let loyal = if own { p.player.personality.traits.z(Trait::Loyalty) } else { 0.0 };
    Man::of(p).at(prog, pair, close, loyal)
}

/// What a dollar from program `j` is to player `i`. From yours it is your
/// own Negotiation (`ten::said`), or, while he holds a number a coach you
/// sent struck with him, what the two of you made of it
/// (`front_office::errands`); from any other it is what its pair makes
/// of it ([`factor`]): money they talked him to does what his market price
/// would.
pub fn said(w: &World, j: usize, i: usize) -> f64 {
    if super::front_office::program(w) == Some(j) {
        super::front_office::errands::struck(w, j, i).unwrap_or_else(|| super::ten::said(w, j))
    } else {
        1.0 / factor(w, j, i)
    }
}

/// Every program's pair, read once for a day that prices thousands of
/// offers (the signing stage): [`factor`] for the men a school signs,
/// without walking the staffs each time.
pub struct Pairs {
    head: Vec<f64>,
    /// Each program's assistants: by home state, then by position group.
    sent: Vec<Vec<f64>>,
    states: usize,
}

impl Pairs {
    pub fn read(w: &World) -> Pairs {
        let states = w.states.len();
        let sent = |j: usize| -> Vec<f64> {
            if w.programs[j].collective.budget <= 0.0 {
                return Vec::new();
            }
            (0..states)
                .map(|s| super::scouting::dept::default_area_coach(w, j, s as u8))
                .chain((0..GROUP_COUNT).map(|g| w.programs[j].position_coaches[g]))
                .map(|c| of_coach(w, c))
                .collect()
        };
        Pairs {
            head: w.programs.iter().map(|p| of_coach(w, p.head_coach)).collect(),
            sent: (0..w.programs.len()).map(sent).collect(),
            states,
        }
    }

    /// [`factor`] for a man signing with program `j` from somewhere else.
    pub fn of(&self, w: &World, j: usize, man: &Man) -> f64 {
        man.at(&w.programs[j], (self.head[j], self.sent_to(j, man)), 0.0, 0.0)
    }

    /// [`rival`] for the same man.
    pub fn rival(&self, j: usize, man: &Man) -> f64 {
        believed(j, man, self.sent_to(j, man))
    }

    /// The Negotiation of the assistant program `j` has on him.
    fn sent_to(&self, j: usize, man: &Man) -> f64 {
        let at = man.room_of.map_or(man.home, |g| self.states + g as usize);
        self.sent[j].get(at).copied().unwrap_or(ORDINARY)
    }
}
