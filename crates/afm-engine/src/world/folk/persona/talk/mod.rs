//! Live talks v3, lane N4: the conversation (`docs/design/live-talks-persona.md`,
//! sections 5, 13 and 14). The game's side of a line: the ear has read
//! your words into acts and hits (`ear::Reading`); this module resolves
//! them into the game's `Turn` (what he says back, his asks, the heat, the
//! end), sizes every hit from his traits and state inside today's caps,
//! and makes it real (`apply`). The voice then says only what the turn
//! released (afm-game, `live_talk::persona`).
//!
//! The one rule (section 2): his words never change the world. Yours do,
//! only through this module, and only by the game's own rules.
//!
//! What a person knows, tells and wants comes through the contract's
//! traits (`Knows`, `Tells`, `Wanting`: lane N1), deals and requests
//! through `Valuing` and `Acting` (lane N3). `Parts` holds whichever
//! implementation the game hands in; `today` is a small stand-in built on
//! today's stores, used until those lanes land.
//!
//! - `hits`: how much each hit counts (question 1), capped per line by
//!   the best and worst chip he could be given now (lane 9's rule:
//!   wording alone never beats the best chip).
//! - `feel`: heat and patience during a talk (3.5).
//! - `channels`: what each channel allows and who answers (5.5, 5.6).
//! - `store`: the open talk's state and the saved readings (3.6, 14).
//! - `today`: the stand-in parts.

pub mod between;
pub mod booster;
pub mod call_about;
pub mod channels;
pub mod direction;
pub mod everyone;
pub mod feel;
pub mod hits;
pub mod honest;
pub mod items;
pub mod job;
pub mod lead;
pub mod leverage;
pub mod own_coaching;
pub mod own_game;
pub mod reach;
pub mod stakes;
pub mod standing;
pub mod store;
pub mod today;
pub mod who;
pub mod wrap;
pub mod year;
pub mod your_call;

// Facet lanes (N5a-N5e): each plays its own talks on this conversation.
pub mod dates;
pub mod hs_call;
pub mod recruit;
pub mod weigh;

use super::Them;
use super::ear::{Act, ActKind, Confirm, Ends, HisAsk, Item, Landing, Reading, Reply, Resolving, Say, Sized, Turn};
use super::knowing;
use super::knows::{Answer, Known, Knows, TellParts, Tells, Topic};
use super::memory::{HisLie, Line, Secret, Treated};
use super::negotiate::points;
use super::room::{Room, Seat};
use super::terms::{DealKind, Give, Offer, Request, Valuing, Weighed};
use super::wants::{Acting, Boil, Want, WantKind, Wanting, Willing};
use crate::player::Trait;
use crate::same::Same;
use crate::world::World;
use crate::world::folk::claims::{self, Stated, Truth};
use crate::world::folk::scene::{Heard, Kind as SceneKind, PromiseRead, Scene};
use crate::world::folk::{self as folk, talk_points as tp, talks};

/// The parts a talk is played with. Each is a contract trait, so lanes N1
/// and N3 swap their real parts in where the game builds this.
#[derive(Clone, Copy)]
pub struct Parts<'a> {
    pub knows: &'a dyn Knows,
    pub tells: &'a dyn Tells,
    pub wanting: &'a dyn Wanting,
    pub valuing: &'a dyn Valuing,
    pub acting: &'a dyn Acting,
    pub feel: &'a dyn feel::Feeling,
}

impl Parts<'static> {
    /// The parts as built: lane N1's people (`People`: what he knows, how
    /// he tells it, what he wants, heat and patience on his makeup) and
    /// lane N3's deals and requests (`Deals` on N1's wants, `Asks`).
    pub fn today() -> Parts<'static> {
        static P: super::people::People = super::people::People;
        static A: super::asks::Asks = super::asks::Asks;
        static F: feel::Sized = feel::Sized;
        Parts { knows: &P, tells: &P, wanting: &P, valuing: &DEALS, acting: &A, feel: &F }
    }

    /// The old stand-in for every part (today's stores only), for tests.
    pub fn stand_in() -> Parts<'static> {
        static T: today::Today = today::Today;
        static F: feel::Plain = feel::Plain;
        Parts { knows: &T, tells: &T, wanting: &T, valuing: &T, acting: &T, feel: &F }
    }
}

/// Lane N3's deals, weighed on lane N1's wants.
pub const DEALS: super::deals::Deals<'static> = super::deals::Deals { wants: &super::people::People };

/// One line of a talk, as the game plays it: the talk it is in, your
/// words, the ear's reading, and what the ear heard of each promise (lane
/// 9's `PromiseRead`, P1's terms) until the promises lane's `usage::Usage`
/// joins the contract's `Act::Promise`.
#[derive(Clone, Debug, Default)]
pub struct Said {
    pub scene: u32,
    pub words: String,
    pub reading: Reading,
    /// One per `Act::Promise`, in the same order.
    pub promises: Vec<PromiseRead>,
    /// Each plan of the line that is about something the game can judge
    /// (`folk::plans`): said as what you mean to do, never as your word.
    pub plans: Vec<folk::plans::PlanRead>,
}

/// The conversation: one line resolved with the given parts.
pub struct Conversation<'a> {
    pub parts: Parts<'a>,
    pub said: Said,
}

/// The longest talk kept open, in lines, before he has somewhere to be.
/// Proposed, not confirmed.
pub const MAX_LINES: u8 = 24;

/// Minutes he takes to answer a line, beyond reading your words. Proposed,
/// not confirmed.
pub const ANSWER_MINUTES: f32 = 0.6;

/// The man across from you in a talk: the scene's first person.
pub fn across(room: &Room) -> Option<Them> {
    room.present.first().map(|p| p.who)
}

/// Whose temper runs the talk (talk arguments lane WA2): whoever is on
/// the line for him on a call through someone else (his family's call, by
/// the one who called), else the man across.
pub fn leads(room: &Room) -> Option<Them> {
    match room.channel {
        super::room::Channel::Through(x) => Some(x),
        _ => across(room),
    }
}

/// His trust in you, 0-1, from the store that keeps it (lane N1's
/// `makeup::trust`): your own player's trust in you, someone else's player
/// (a recruit, a transfer) through what he's heard of you, a family, a
/// coach, an agent.
pub fn trust_of(w: &World, who: Them) -> f32 {
    match who {
        // A man you don't coach keeps his trust in you apart from his
        // trust in his own head coach (`makeup::trust`).
        Them::Player(_) => super::makeup::trust(w, who) as f32,
        // A parent: where lane N1 keeps it (`folk.mine`, the older
        // meetings' `nudge`).
        Them::Kin(..) => super::makeup::trust(w, who) as f32,
        // Someone in your building: the trust his meeting's chips move
        // (lane N5c).
        _ if super::office::key(w, who).is_some() => super::office::trust(w, who),
        _ => w.folk.live.word_of(store::word_key(who)),
    }
}

/// Which facet lane plays a scene's talk, if one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facet {
    /// Every other talk: your players' one-on-ones (lane N4) and the
    /// lanes that run on the shared path (N5b-e).
    Other,
    /// A recruit's or a transfer's talk (lane N5a).
    Recruit,
    /// A college staff's call to you, the high school coach (lane N5a).
    HsCall,
}

impl Facet {
    pub fn of(s: &Scene) -> Facet {
        if recruit::is_recruit(s.kind) {
            Facet::Recruit
        } else if hs_call::is_call(s.kind) {
            Facet::HsCall
        } else {
            Facet::Other
        }
    }
}

/// A trait z score for a player (0 for anyone else).
pub(crate) fn z(w: &World, who: Them, t: Trait) -> f32 {
    match who {
        Them::Player(id) => folk::person(w, id).map_or(0.0, |i| w.people[i].player.personality.traits.z(t) as f32),
        _ => 0.0,
    }
}

/// Your college player whose money a line talks about (negotiation items
/// 3a-c): a one-on-one's NIL facet.
fn money_subject(w: &World, s: &Scene) -> Option<usize> {
    match super::negotiate::facet(w, s) {
        super::negotiate::Facet::Nil { i } => Some(i),
        // Your pro's contract, with his agent or in a one-on-one (lane
        // NG5): only while his deal is one you can talk.
        super::negotiate::Facet::Agent { client, .. } | super::negotiate::Facet::Pro { i: client } => {
            crate::world::front_office::nfl::negotiable(w, client).map(|_| client)
        }
        _ => None,
    }
}

/// Keeps a money talk's stat points (negotiation items 3a and 3c): each
/// true one lands (a pull kept for the season, or a cherry-pick caught),
/// and one that moved his number costs what his makeup makes of it: his
/// trust in you, and his portal lean.
/// A high school recruit you're talking to, and your program (item 7).
fn recruit_subject(w: &World, him: Them) -> Option<(usize, usize)> {
    let Them::Player(id) = him else { return None };
    let i = folk::person(w, id)?;
    let Some(folk::Team::College(j)) = folk::Team::seat(w) else { return None };
    (w.people[i].stage == crate::world::Stage::HighSchool && super::deals::is_recruit(w, him)).then_some((i, j))
}

fn keep_points(w: &mut World, s: &Scene, across: Them, t: &Turn) {
    if !t.recruit_points.is_empty()
        && let Some((i, _)) = recruit_subject(w, across)
    {
        let him = across;
        for &rp in &t.recruit_points {
            let dt = points::recruit_land(w, i, rp);
            super::stores::nudge_trust(w, him, dt);
        }
    }
    let Some(i) = money_subject(w, s) else { return };
    let him = Them::Player(w.people[i].player.id);
    let side = points::side(w, i);
    let skill = points::skill(w, i, side);
    for rd in &t.points {
        if points::land(w, i, side, rd, skill) <= 0.0 {
            continue;
        }
        let (trust, lean) = points::makeup_cost(w, i, rd);
        super::stores::nudge_trust(w, him, trust);
        // A pro's lean is his bar to re-sign (`front_office::nfl`,
        // `proud_test`); a college player's is his portal lean.
        let p = &mut w.people[i];
        if p.stage == crate::world::Stage::College {
            p.cal.lean = (p.cal.lean + lean).min(1.0);
        }
    }
}

/// The scene a line is said in.
pub fn scene(w: &World, id: u32) -> Option<&Scene> {
    w.folk.scenes.iter().find(|s| s.id == id)
}

impl Conversation<'_> {
    /// A claim heard on a typed line (lanes 3, 9 and 10's fact checks), as
    /// lane 9 hears it: a claim about where your player stands is a promise
    /// about what he'll see (`claims::truth::standing_promise`).
    fn standing(&self, w: &World, s: &Scene, facts: &[Stated]) -> Option<PromiseRead> {
        if !self.said.promises.is_empty() {
            return None;
        }
        let heard = Heard { words: self.said.words.clone(), facts: facts.to_vec(), ..Heard::default() };
        claims::truth::standing_promise(w, s, &heard)
    }
}

impl Resolving for Conversation<'_> {
    fn turn(&self, w: &World, room: &Room, reading: &Reading) -> Turn {
        let mut t = Turn { purpose: reading.purpose, ..Turn::default() };
        let Some(him) = across(room) else { return t };
        let mut open =
            store::open(w, self.said.scene).cloned().unwrap_or_else(|| store::Open::new(self.said.scene, room));
        // A room (group talks, items 5 and 7): the man who answers this
        // line, or none when a full room you asked stays quiet. The ear's
        // reading here already reaches each man (`crowd::expand`).
        let crowd = super::crowd::plays(room);
        // The open floor (group meetings GM2): a room of your players asks
        // you from what's at stake, and the question on the table is the
        // room's.
        let floor = if crowd {
            super::floor::open(w, scene(w, self.said.scene), room, reading, &self.said.words, &open)
        } else {
            None
        };
        let voices = crowd.then(|| match &floor {
            Some(f) => f.voices(w, scene(w, self.said.scene), room, reading),
            None => super::crowd::voices(w, scene(w, self.said.scene), room, reading, &open),
        });
        let him = voices.as_ref().and_then(|v| v.first).unwrap_or(him);
        // Who answers this line (talk arguments item 6, lane WA2): his
        // parent, a guardian or his agent beside him answers from what they
        // know, their own trust in you and their own makeup, never his. In
        // a room, the man who stands up.
        let voice = if crowd { him } else { channels::speaker(room, reading).map_or(him, |x| x.0) };
        // Whose temper runs the talk: the one who called on his family's
        // call, else the man across (a room's is its men's).
        let lead = if crowd { him } else { leads(room).unwrap_or(him) };
        // His family hears the weighing for him: "his playing time", "your
        // son" (lane WA2).
        let for_son = voice != him && matches!(voice, Them::Kin(..));
        // A fresh talk starts from his own patience (lower after a hot
        // talk lately); a room's from its men's.
        if open.lines == 0 {
            open.patience =
                if crowd { super::crowd::start(w, room, self.parts.feel) } else { self.parts.feel.start(w, lead) };
        }
        let allows = channels::allows(room.channel);
        // A check-in (mentoring day lane CD2): four lines at most, at no
        // talk hour.
        let check = scene(w, self.said.scene).is_some_and(talks::is_check_in);
        let most = if check { super::super::check_in::CHECK_LINES } else { MAX_LINES };
        let time_up = |w: &World| !check && talks::hours_left(w) <= 0.0;
        t.heat = open.heat;
        t.patience = open.patience;
        t.minutes = channels::minutes(room.channel, &self.said.words) + ANSWER_MINUTES;
        // Where you take the talk (talk direction lane TD3, items 1 and 2):
        // kept from your earlier lines, changed by this one. A room keeps
        // none: its floor is its own (group meetings GM2).
        t.direction = if crowd { open.direction.clone() } else { direction::keep(&open.direction, reading) };
        if !crowd {
            t.steered = reading.steer.clone();
        }
        // A line that isn't a person talking does nothing but wear on him
        // (section 14).
        if reading.not_talk {
            t.patience = self.parts.feel.patience(w, lead, &open, &t, feel::Progress::Nowhere);
            t.say.released.push("He doesn't follow what you mean.".into());
            // How he felt about your last line is still with him (talk
            // direction lane TD4).
            t.felt = if crowd { None } else { feel::carry(&open, voice) };
            return t;
        }
        let wants = self.parts.wanting.wants(w, him);
        let s = scene(w, self.said.scene);
        let facet = s.map_or(Facet::Other, Facet::of);
        // What he holds (leverage lane LV1): a challenge on his work that
        // his own numbers back is fair, not a jab (`leverage::judge`). The
        // ear's reading is kept as the ear heard it.
        let lev = leverage::read(w, s, him);
        // A room of your players (talk arguments lane WA4): what the room
        // wants, as its card names it, and a hit the ear put on one man on
        // one of them read on his own want of that kind.
        let yours_room = crowd && s.is_some_and(claims::check::roster::room_of_yours);
        let rw = if yours_room { weigh::room_wants(w, room, self.parts.wanting) } else { Vec::new() };
        let heard: Vec<super::ear::Hit> = if yours_room {
            reading.hits.iter().filter_map(|h| weigh::room_item(w, &rw, self.parts.wanting, h)).collect()
        } else {
            reading.hits.clone()
        };
        // A hit on his family in the room is judged on the family's own
        // read (lane LV4): their son's case, in their words.
        let mut kin: Vec<(Them, Option<leverage::Leverage>)> = Vec::new();
        let judged: Vec<super::ear::Hit> = heard
            .iter()
            .map(|h| {
                if h.on == him || !matches!(h.on, Them::Kin(..)) {
                    return leverage::judge(lev.as_ref(), &wants, h);
                }
                if !kin.iter().any(|k| k.0 == h.on) {
                    kin.push((h.on, leverage::read(w, s, h.on)));
                }
                let l = kin.iter().find(|k| k.0 == h.on).and_then(|k| k.1.as_ref());
                leverage::judge(l, &wants, h)
            })
            .collect();
        // Your answer to the room's question on the table reaches every man
        // who shares it, as one group (group meetings GM2, item 2).
        let judged = match floor.as_ref().and_then(|f| f.answers.as_ref().map(|q| (q, &f.reach))) {
            Some((q, reach)) => super::floor::answer(q, reach, judged),
            None => judged,
        };
        let mut promise_k = 0usize;
        let mut facts: Vec<Stated> = Vec::new();
        // Questions in this line: a fresh one he answers gets somewhere; one
        // he dodges or you'd already asked doesn't (Cain 2026-11-15), and
        // what pushing him cost isn't progress either.
        let mut asked_now: Vec<(Topic, Option<Them>)> = Vec::new();
        let (mut answered, mut grind) = (false, false);
        let mut pushed_hits: Vec<usize> = Vec::new();
        // You gave him the floor ("any questions?", "anything else?").
        let mut open_floor = false;
        // A talk to the whole team or a room.
        let in_group = matches!(room.channel, super::room::Channel::Group(_));
        // Your line gives him a role itself, as a promise or a claim on his
        // own place (Cain 2026-11-16: "You're already my first pick at DT,
        // but I need more pressures from you" had him do it for "a real
        // role", then ask whether he had one).
        let gives_role = {
            let claimed: Vec<Stated> = reading
                .acts
                .iter()
                .filter_map(|a| match a {
                    Act::Claim(st) => Some(st.clone()),
                    _ => None,
                })
                .collect();
            let role = |k: &str| matches!(k, "start" | "role" | "ahead_of" | "touches" | "snaps");
            self.said.promises.iter().any(|p| role(&p.kind))
                || s.and_then(|s| self.standing(w, s, &claimed)).is_some_and(|p| role(&p.kind))
        };
        // What you put up in this line, for an ask in it (talk direction
        // item 16): each offer by how he weighs it as a deal, the best one;
        // and what it gives, so a price already on the table isn't asked
        // for again.
        // An ask a deal in this line asks back is weighed with its deal
        // (talk direction item 18), not on its own.
        let (put_up, put_gives, backs) = {
            let mut best = 0.0f64;
            let mut gives: Vec<super::terms::Give> = Vec::new();
            let mut backs: Vec<super::terms::Request> = Vec::new();
            for a in &reading.acts {
                if let Act::Offer(o) = a
                    && !super::office::deals::not_a_deal(w, him, o)
                {
                    best = best.max(super::asks::put_up(&self.parts.valuing.weigh(w, him, o)));
                    gives.extend(o.gives.iter().cloned());
                    backs.extend(o.back.iter().cloned());
                }
            }
            // A promise to your player in this line is what you put up too,
            // by his belief in it (the bug of 2026-12-12: "you start next
            // year if you stay" is a deal).
            for p in &self.said.promises {
                if let Some(Home::Player(pid)) = promise_home(w, him, p)
                    && let Some((_, b)) = talks::typed_belief(w, pid, p)
                {
                    best = best.max(super::asks::PUT_UP * b);
                }
            }
            (best, gives, backs)
        };
        // The true points on the money in this line (negotiation items 3a
        // and 7), weighed with every other argument (talk arguments lane
        // WA5): each read against his season, his side's verdict for the
        // voice, and their pull counted for an offer in this line.
        let money =
            s.filter(|s| weigh::on_the_table(s, &reading.acts, &wants, &open)).and_then(|s| money_subject(w, s));
        let (mut argued, counted) = money.map_or((0.0, Vec::new()), |i| weigh::money(w, i, &reading.acts, &mut t));
        let recruit = recruit_subject(w, him);
        if let Some((i, j)) = recruit {
            argued = argued.max(weigh::recruit_money(w, i, j, &reading.acts, &mut t));
        }
        // Your answer to his counter (talk replies item 3): taking it up
        // makes it your offer on his terms (weighed, then the confirm card
        // as for any deal), a counter of yours is weighed as an offer, a no
        // takes it off the table. With no counter of his on the table, a yes
        // takes up the ask his last line raised.
        let (acts, accepted) = answers(w, him, &open, reading, &mut t);
        // Less pay, asked of a man you pay, is an offer on the deal he has:
        // his desk weighs it and writes it (`negotiate::pay_cut`).
        let acts = match s.filter(|_| !in_group) {
            Some(s) => super::negotiate::pay_cut::read_acts(w, s, him, acts),
            None => acts,
        };
        // A man of ours this line names: a staff man who sees his deal has
        // it on hand to speak to (NIL item 3, Cain 2026-12-12), whatever
        // the line asks about him. Asked about his money outright, the
        // answer below releases it.
        for id in named_players(&acts) {
            let Some(i) = crate::world::folk::person(w, id) else { continue };
            for x in knowing::deal_known(w, voice, i) {
                let line = format!("{}: {x}", w.people[i].name);
                if !t.say.on_hand.contains(&line) {
                    t.say.on_hand.push(line);
                }
            }
        }
        // Your line is on the club's draft picks: the man whose business
        // they are answers with the picks on his card.
        t.say.on_picks = !in_group
            && super::club::minds_picks(w, voice).is_some()
            && super::club::still_on_picks(s, &self.said.words);
        for act in &acts {
            match act {
                // An open floor has nothing to look up: never "he doesn't
                // know" (the talks audit, 2026-11-16: "Any questions?" to
                // the team got "He doesn't know, sir"). He answers with
                // what's on his mind, his own ask below, or that he has
                // none.
                Act::Question { topic: Topic::Nothing, .. } => {
                    open_floor = true;
                    answered = true;
                }
                // His life away from football (personal talk): the small
                // talk is open to anyone, in layers by how far he opens up
                // with you; his troubles asked too soon close him for the
                // talk. Asked of the whole room it's the room's to answer.
                // Put to his parent or his agent, it's theirs to answer
                // about their own life (lane WA2).
                Act::Question { topic: Topic::Home | Topic::Life, about, words }
                    if !in_group && about.is_none_or(|a| a == voice) && {
                        let topic = act_topic(act);
                        topic == Topic::Home
                            || (super::home::too_deep(w, voice) && !knows_trouble(w, voice))
                            || self.parts.knows.knows(w, voice, Topic::Life, None).is_empty()
                    } =>
                {
                    let topic = act_topic(act);
                    // A question he closed on told you nothing, so it
                    // doesn't make the next one "asking again".
                    let closed = open.closed || t.closed;
                    let asked = [Topic::Home, Topic::Life].iter().any(|x| {
                        (*x == Topic::Home || !closed)
                            && (open.asked_before(*x, None) || asked_now.contains(&(*x, None)))
                    });
                    asked_now.push((topic, None));
                    // Asking takes time like any question (`telling::tells`).
                    t.minutes += super::telling::ASK_MINUTES;
                    if topic == Topic::Life && super::home::too_deep(w, voice) && !knows_trouble(w, voice) {
                        // Too deep, too soon: he goes short.
                        t.say.released.push("He'd rather keep that to himself for now".into());
                        pushed_hits.push(t.hits.len());
                        t.hits.push(Sized {
                            hit: super::ear::Hit { on: voice, item: Item::Life, how: super::ear::How::Stung },
                            trust: -super::home::too_deep_cost(w, voice),
                            mood: 0.0,
                            faded: false,
                        });
                        t.closed = true;
                        grind = true;
                    } else if home_turn(
                        w,
                        voice,
                        &format!("{words} {}", self.said.words),
                        asked,
                        said_before(s, &self.said.words),
                        &open,
                        &wants,
                        &judged,
                        &mut t,
                    ) {
                        answered = true;
                    } else {
                        // He told you already: what that cost is his last hit.
                        pushed_hits.push(t.hits.len() - 1);
                        grind = true;
                    }
                }
                Act::Question { topic, about, words } => {
                    let mut again = open.asked_before(*topic, *about) || asked_now.contains(&(*topic, *about));
                    asked_now.push((*topic, *about));
                    // Answered from what whoever answers knows, by their
                    // trust in you and their own makeup (lane WA2): his
                    // mother knows his offers and the schools better than
                    // his football.
                    // Asked about the club's picks, whatever part of the
                    // game's topics the ear put it under, he answers on them.
                    let on_picks = about.is_none_or(|a| a == voice)
                        && super::club::inside(w, voice).is_some()
                        && super::club::on_picks(words);
                    let known = if on_picks {
                        super::club::knows_picks(w, voice)
                    } else {
                        self.parts.knows.knows(w, voice, *topic, *about)
                    };
                    let pushed = open.pushed(*about) + t.told.len() as u8;
                    let parts = TellParts {
                        trust: f64::from(trust_of(w, voice)),
                        professionalism: f64::from(10.0 + 3.0 * z(w, voice, Trait::Professionalism)),
                        loyalty: loyalty(w, voice, *about),
                        interest: 0.0,
                        room: channels::crowd(room),
                        pushed,
                        // How the line itself landed on him: a proud man
                        // shows he minds a question that stung him, not a
                        // fair one (Cain 2026-11-17), and a challenge his
                        // own numbers back is a fair one (leverage lane LV1).
                        stung: judged.iter().any(|h| {
                            h.on == voice
                                && matches!(
                                    h.how,
                                    super::ear::How::Stung
                                        | super::ear::How::Insulted
                                        | super::ear::How::Doubted
                                        | super::ear::How::Threatened
                                )
                        }),
                    };
                    let mut told = self.parts.tells.tell(w, voice, &known, &parts);
                    // A coach of yours on his own unit walks you through his
                    // season review: the heaviest points first, the rest when
                    // you push for more (Cain 2026-11-17: "I was hoping for
                    // more analysis" got one general line).
                    if knowing::is_unit_view(w, him, *topic, *about)
                        && matches!(told.answer, Answer::Straight | Answer::Partly)
                        && let Some((page, given)) =
                            review_page(&known, told.answer == Answer::Straight, (open.reviewed + t.reviewed) as usize)
                    {
                        told.released = page;
                        t.reviewed = t.reviewed.saturating_add(given as u8);
                        again = false;
                    }
                    // Asked about his own life and nothing's stored: there's
                    // no news, not a thing he doesn't know ("How's the
                    // family?" is never "I'd rather not guess").
                    if known.is_empty()
                        && about.is_none_or(|a| a == voice)
                        && let Some(x) = own_nothing(*topic, voice != him)
                    {
                        told.released = vec![crate::world::pronoun::of(w, voice).say(x)];
                    }
                    // A coach you're hiring, asked for his number (talk
                    // replies item 4): his ask, or a floor or a range when
                    // he's cagey by his makeup. "I'd rather hear your number
                    // first" was all a ballpark got.
                    if let Some(x) = his_number(w, him, *topic, act) {
                        told.answer = Answer::Straight;
                        told.released = vec![x];
                    }
                    // Hot past his point and gone quiet: the safe half at most.
                    if open.boiled == Some(Boil::Quiet) && told.answer == Answer::Straight {
                        told.answer = Answer::Partly;
                        told.released.truncate(1);
                    }
                    t.minutes += told.cost.minutes;
                    if again || told.answer == Answer::Deflects {
                        grind = true;
                    } else {
                        answered = true;
                    }
                    if told.cost.trust > 0.0 {
                        let item = match about {
                            Some(Them::Player(id)) => Item::Friend(*id),
                            _ => Item::HisWord,
                        };
                        pushed_hits.push(t.hits.len());
                        t.hits.push(Sized {
                            hit: super::ear::Hit { on: voice, item, how: super::ear::How::Doubted },
                            trust: -told.cost.trust,
                            mood: 0.0,
                            faded: false,
                        });
                    }
                    // His wants, said: a recruit's file takes them (Cain
                    // 2026-11-22: he said home came first, and "What pulls
                    // him" still put playing time first from one question
                    // he'd asked).
                    if known.first().is_some_and(|k| k.topic == Topic::Wants)
                        && matches!(told.answer, Answer::Straight | Answer::Partly)
                    {
                        t.wants_told.push(him);
                    }
                    t.say.released.extend(told.released.iter().cloned());
                    t.say.holding_back |= told.holding_back;
                    if !told.tell.is_empty() {
                        t.say.tell = told.tell.clone();
                    }
                    if let Some(l) = &told.lie {
                        t.say.lie = Some(l.words.clone());
                        t.lies.push(l.clone());
                    }
                    t.told.push(told);
                }
                Act::Claim(st) => {
                    // A stat point in a money talk is checked on his
                    // season, a recruit's film on his film; a fact said to
                    // anyone but a player or a recruit on what that man can
                    // check (lane WA5), and every other on its scene.
                    let mut unseen = false;
                    let truth = weigh::money_truth(w, money, recruit, st).unwrap_or_else(|| match s {
                        Some(s) if facet == Facet::Other && !crowd && !matches!(him, Them::Player(_)) => {
                            let x = claims::check::around::read(w, s, him, st);
                            unseen = !x.knows && matches!(x.truth, Truth::True | Truth::False);
                            x.truth
                        }
                        Some(s) => claims::check::fact(w, s, st),
                        None => Truth::Unknown,
                    });
                    if unseen {
                        t.unseen.push(t.claims.len());
                    }
                    // A recruit's lie he can only check on a later day (a
                    // money figure at signing) isn't caught as you say it:
                    // it rests on his trust now and is judged on its day
                    // (talk arguments item 2; lane 10's `landed` files it).
                    let unseen = unseen
                        || facet == Facet::Recruit
                            && truth == Truth::False
                            && s.is_some_and(|s| claims::check::recruit::read(w, s, st).sees.is_some());
                    if truth == Truth::False && !unseen && yours_room {
                        t.caught.push(t.claims.len());
                        // Said to a room of your players, every man in it
                        // knows it isn't so (talk arguments lane WA4): it
                        // costs each of them what a move against the facts
                        // costs, as one of the room.
                        for x in super::crowd::listeners(room).filter(|x| matches!(x, Them::Player(_))) {
                            let cost = claims::sheet::Basis::Against.trust_cost(f64::from(z(w, x, Trait::Ego)));
                            t.hits.push(Sized {
                                hit: super::ear::Hit { on: x, item: Item::Room, how: super::ear::How::Doubted },
                                trust: -cost,
                                mood: 0.0,
                                faded: false,
                            });
                        }
                        t.say.released.push(format!("The room knows that isn't true: {}.", folk::plain(&st.value)));
                    } else if truth == Truth::False && !unseen {
                        t.caught.push(t.claims.len());
                        // He knows it isn't so as you say it (lane 9's
                        // rule): it costs what a move against the facts
                        // costs, and it heats him up.
                        let ego = f64::from(z(w, him, Trait::Ego));
                        let cost = claims::sheet::Basis::Against.trust_cost(ego);
                        let item = st.about.filter(|&a| Them::Player(a) != him).map_or(Item::Pride, Item::Friend);
                        t.hits.push(Sized {
                            hit: super::ear::Hit { on: him, item, how: super::ear::How::Doubted },
                            trust: -cost,
                            mood: 0.0,
                            faded: false,
                        });
                        t.say.released.push(format!("He knows that isn't true: {}.", folk::plain(&st.value)));
                    }
                    facts.push(st.clone());
                    t.claims.push((st.clone(), truth));
                }
                // Your boss weighs your own deal as an offer; anything else
                // put to him as terms is an ask or a goal, never a deal he
                // values like a player's (Cain 2026-11-16: "get me the NIL and
                // I'll sign the #1" came back as a player's counter-offer).
                Act::Offer(o) if super::office::deals::not_a_deal(w, him, o) => {}
                Act::Offer(o) => {
                    // The points made in this line count for its offer.
                    let mut o = super::terms::Offer { argued: argued.min(1.0) as f32, ..o.clone() };
                    // A recruit's offer with a day on it is his until then
                    // (exploding offers).
                    dates::on_offer(w, s, reading, &mut o);
                    let o = &o;
                    let wd = self.parts.valuing.weigh(w, him, o);
                    // A deal that asks something back is weighed as one
                    // (talk direction item 18): what he'd do in return is
                    // weighed with the deal counted for it. A man who'd take
                    // the deal but not what it asks counters with the deal
                    // alone ("I'll take the job. I won't work that kid while
                    // I'm still on their payroll").
                    let (wd, back_yes) = back_weighed(self.parts.acting, w, him, o, wd);
                    // His own reasons, where the game weighed them, in
                    // place of the plain words.
                    let why = self.parts.valuing.why(w, him, o, &wd);
                    let plain = why.is_empty();
                    t.say.released.extend(why);
                    match &wd {
                        Weighed::Yes => {
                            t.confirm.push(Confirm::Offer(o.clone()));
                            if plain {
                                t.say.released.push(recruit::TAKES.into());
                            }
                            if let Some(words) = back_yes {
                                t.say.released.push(words);
                            }
                        }
                        Weighed::Counter(c) => {
                            t.say.released.extend(c.asks.iter().cloned());
                            t.counter = Some(c.clone());
                        }
                        Weighed::Later(d) => {
                            t.say
                                .released
                                .push(format!("He wants until {} to think it over.", crate::calendar::date_words(*d)));
                        }
                        Weighed::Lowball => {
                            t.say.released.push("He's insulted by the offer.".into());
                            // What a lowball costs (lane N3's `cost`),
                            // held inside the caps with the other hits.
                            let c = super::deals::cost(w, him, &wd, 0);
                            if c.trust != 0.0 {
                                t.hits.push(Sized {
                                    hit: super::ear::Hit { on: him, item: Item::Pride, how: super::ear::How::Stung },
                                    trust: c.trust,
                                    mood: 0.0,
                                    faded: false,
                                });
                            }
                        }
                        Weighed::No if plain => t.say.released.push("He doesn't take it up.".into()),
                        Weighed::No => {}
                    }
                    t.weighed.push((o.clone(), wd));
                }
                // A promise in your own words on one fact (custom promises
                // lane PW2): what it's checked on, or why the game can't hold
                // you to it ("Heard as" says so, and it stays a talking
                // point). To a recruit too: the recruiting desk's pledges
                // are the built kinds.
                Act::Promise { .. } if self.said.promises.get(promise_k).is_some_and(|p| p.fact.is_some()) => {
                    if let Some(p) = self.said.promises.get(promise_k) {
                        match fact_draft(w, him, self.said.scene, p, &self.said.words, crowd) {
                            // Said again to him alone: the promise he holds.
                            Ok((c, d))
                                if !crowd
                                    && let Ok(shape) = folk::parts::build(w, &c, &d)
                                    && let Some(k) = folk::parts::repeat(w, &c, &shape) =>
                            {
                                let what = shape.plain.trim_start_matches("that ").to_string();
                                let belief = f64::from(w.folk.promises[k].belief);
                                t.say.released.extend(promise_again(&what, belief));
                                t.repeated.push(what);
                            }
                            Ok((c, d)) => {
                                t.promised.push((w.folk.promises.len() + t.promised.len()) as u32);
                                if let Ok(shape) = folk::parts::build(w, &c, &d) {
                                    let what = shape.plain.trim_start_matches("that ").to_string();
                                    if crowd {
                                        // The room's take on it, man by man
                                        // (Cain 2026-12-13, item 6).
                                        let answered = floor.as_ref().and_then(|f| f.answered());
                                        let room_what = room_take(
                                            w,
                                            room,
                                            answered.as_ref(),
                                            him,
                                            self.said.scene,
                                            p,
                                            &self.said.words,
                                            &mut t,
                                        )
                                        .unwrap_or(what);
                                        t.settled.push(format!("the coach promised the room {room_what}"));
                                        t.promised_words.push(room_what);
                                    } else {
                                        let (b, why) = match c.to {
                                            talks::PromiseTo::Player(_) => {
                                                let team = folk::Team::seat(w);
                                                (
                                                    folk::parts::belief(w, c.to, team, &shape, d.written),
                                                    folk::parts::doubt(w, c.to, team, &shape, d.written),
                                                )
                                            }
                                            // A coach: good faith and his trust,
                                            // as any promise (Cain 2026-12-12,
                                            // item 5), not his bare trust.
                                            _ => {
                                                let trust = f64::from(trust_of(w, him));
                                                (folk::promise::belief_word(w, trust), folk::doubt::word(w, trust))
                                            }
                                        };
                                        t.say.released.extend(promise_take(w, him, &what, b, why));
                                        t.settled.push(format!("the coach promised you {what}"));
                                        t.promised_words.push(what);
                                    }
                                }
                            }
                            Err(why) => t.unheld.push(why),
                        }
                    }
                    promise_k += 1;
                }
                Act::Promise { .. } if facet == Facet::Recruit => {
                    // A recruit's promise is the recruiting desk's (`pledge`),
                    // made in `apply`. How he takes it, with its reason, is
                    // the weighing's (talk arguments item 5), and "Heard as"
                    // shows it (fixed along the way 2).
                    if let (Some(s), Some(p)) = (s, self.said.promises.get(promise_k)) {
                        let words = recruit::promise_weighed(w, s, p, for_son);
                        if recruit::promise_counts(w, s, p) {
                            t.pledged.push(words.clone());
                        }
                        recruit::not_made(w, s, p, &mut t);
                        t.say.weighed.push(words);
                    }
                    promise_k += 1;
                }
                Act::Promise { words, .. } => {
                    // Logged through P1 in `apply`, in order: its index then.
                    // Only one that has a home with him (`promise_home`): a
                    // promise to a player, to a parent about his son, or a
                    // stay or a raise to someone in your building.
                    // Made in a room, it's to every man it covers (group
                    // talks, item 3): one mark for the line.
                    // Said again to him alone, a promise he holds is the
                    // same promise: nothing new is made, and "Heard as" and
                    // his answer say so (2026-12-12).
                    let again = self.said.promises.get(promise_k).filter(|_| !crowd).and_then(|p| {
                        let Some(Home::Player(pid)) = promise_home(w, him, p) else { return None };
                        talks::typed_repeat(w, pid, p).map(|k| &w.folk.promises[k])
                    });
                    if let Some(x) = again {
                        let what = x.words();
                        t.say.released.extend(promise_again(&what, f64::from(x.belief)));
                        t.repeated.push(what);
                    } else if let Some(p) = self.said.promises.get(promise_k)
                        && (crowd || promise_home(w, him, p).is_some())
                    {
                        t.promised.push((w.folk.promises.len() + t.promised.len()) as u32);
                        // His take on it, from his belief in your word (talk
                        // replies item 2): before this the voice heard
                        // nothing and fell back on "I've heard promises
                        // before". A room's promise is the room's to take.
                        match promise_home(w, him, p) {
                            Some(home) if !crowd => {
                                let (what, belief, why) = match home {
                                    // With its season and condition (the bug of
                                    // 2026-12-12), and the real reason he
                                    // doubts it.
                                    Home::Player(pid) => talks::typed_belief(w, pid, p)
                                        .map(|(k, b)| {
                                            (
                                                talks::typed_words(w, pid, p).unwrap_or_else(|| k.words()),
                                                b,
                                                talks::typed_doubt(w, pid, p),
                                            )
                                        })
                                        .unwrap_or_else(|| {
                                            // A kind the game can't read: the
                                            // same parts with no odds from the
                                            // field (Cain 2026-12-12, item 5).
                                            let trust = f64::from(trust_of(w, him));
                                            let (b, why) = folk::person(w, pid).map_or_else(
                                                || (folk::promise::belief_word(w, trust), folk::doubt::word(w, trust)),
                                                |i| (folk::promise::belief_plain(w, i), folk::doubt::plain(w, i)),
                                            );
                                            (folk::plain(words), b, why)
                                        }),
                                    Home::To(_, k) => {
                                        let trust = f64::from(trust_of(w, him));
                                        (k.words(), folk::promise::belief_word(w, trust), folk::doubt::word(w, trust))
                                    }
                                };
                                t.say.released.extend(promise_take(w, him, &what, belief, why));
                                t.settled.push(format!("the coach promised you {what}"));
                                t.promised_words.push(what);
                            }
                            // The room takes it man by man, on the same
                            // belief as a promise to one of them alone (Cain
                            // 2026-12-13, item 6): before, the voice heard
                            // nothing and fell back on "we'll see".
                            _ => {
                                let answered = floor.as_ref().and_then(|f| f.answered());
                                let what = room_take(
                                    w,
                                    room,
                                    answered.as_ref(),
                                    him,
                                    self.said.scene,
                                    p,
                                    &self.said.words,
                                    &mut t,
                                )
                                .unwrap_or_else(|| folk::plain(words));
                                t.settled.push(format!("the coach promised the room {what}"));
                                t.promised_words.push(what);
                            }
                        }
                    }
                    promise_k += 1;
                }
                Act::Commit(c) => {
                    // A commitment to someone you answer to: your boss
                    // writes down a goal he can judge, a booster hears it on
                    // what he wants (`folk::commit`).
                    if let Some(took) = folk::commit::took(w, him, c) {
                        t.say.released.extend(folk::commit::said(w, c, took));
                        t.committed.push((c.clone(), took));
                    }
                }
                // Asked back by a deal in this line: weighed with it.
                Act::Request(r) if backs.contains(r) => {}
                Act::Request(r) => {
                    // The recruiting desk answers what it owns (commit).
                    let own = s.and_then(|s| recruit::willing(w, s, r));
                    if let Some((_, words)) = &own {
                        t.say.released.push(words.clone());
                    }
                    let desk = own.is_some();
                    let wl = own.map_or_else(|| self.parts.acting.willing_given(w, him, r, put_up), |x| x.0);
                    // Asked of the whole room, an ask that names nobody is
                    // the team's to take: the man who answers for them names
                    // no price of his own (the talks audit, 2026-11-16: "Do
                    // I get a real role out of this, coach?" in front of the
                    // team). One about a man by name (a captain to mentor
                    // the freshman, your scout to look into a prospect) he
                    // takes on himself, as in a one-on-one.
                    let room_ask = in_group && !super::asks::names_a_man(r);
                    let wl = match wl {
                        Willing::If(_) if room_ask => Willing::Yes,
                        // What he'd want for it is already in the line, and
                        // it still isn't enough: a no.
                        Willing::If(c)
                            if !c.gives.is_empty() && c.gives.iter().all(|g| super::asks::covered(g, &put_gives)) =>
                        {
                            Willing::No
                        }
                        // The role he'd want for it is in the same line.
                        Willing::If(c)
                            if gives_role
                                && !c.gives.is_empty()
                                && c.gives.iter().all(|g| matches!(g, super::terms::Give::Role(_))) =>
                        {
                            Willing::Yes
                        }
                        x => x,
                    };
                    // His own reasons, where the game weighed them (your
                    // boss's and a booster's asks, a coordinator's plan
                    // ask), in place of the plain words.
                    let why = if desk { Vec::new() } else { self.parts.acting.why(w, him, r, &wl) };
                    let plain = why.is_empty();
                    t.say.released.extend(why);
                    match &wl {
                        Willing::Yes => {
                            // One that costs you waits on your confirm; a
                            // favour of goodwill runs as he agrees (`apply`).
                            // Told to the whole room, it's your word to the
                            // team, nothing to confirm ("we go back to basics
                            // this week" became "set the game plan", the talks
                            // audit of 2026-11-16).
                            if super::asks::costs_you(r) && !room_ask {
                                t.confirm.push(Confirm::Request(r.clone()));
                            }
                            // Asked of the room, the room answers ("Yes
                            // sir, we'll do it. He'll do it.", the talks
                            // audit of 2026-11-16).
                            // One man's yes says what kind of yes it is (talk
                            // direction item 17): he makes it happen, or goes
                            // through the motions.
                            if plain {
                                t.say.released.push(if room_ask {
                                    "They'll do it.".into()
                                } else {
                                    super::asks::yes_words(w, him, r)
                                });
                            }
                            // Asked for his read on a man, he gives it now.
                            if let super::terms::Request::Evaluate(pid) = r {
                                t.say.released.extend(super::evaluate::words(w, him, *pid));
                            }
                        }
                        Willing::If(c) => {
                            t.say.released.extend(c.asks.iter().cloned());
                            t.counter = Some(c.clone());
                        }
                        Willing::Later(d) => t.say.released.push(format!(
                            "{} let you know by {}.",
                            if room_ask { "They'll" } else { "He'll" },
                            crate::calendar::date_words(*d)
                        )),
                        Willing::No => {
                            if plain {
                                t.say
                                    .released
                                    .push(if room_ask { "They won't do that." } else { recruit::WONT }.into());
                            }
                            // Asking a recruit again to commit costs you
                            // nothing (recruit negotiation, item 6): he
                            // answers it again, as honestly.
                            if open.refused_before(r) && !desk {
                                t.patience.0 -= feel::ASKED_AGAIN;
                            }
                        }
                    }
                    t.asked.push((r.clone(), wl, None));
                }
                // To a room, a decision names no one man: "every job is
                // open" benches nobody (group talks, the replay). A decision
                // on one man is made with him, or on the depth chart.
                Act::Decision(_) if crowd => {}
                Act::Decision(d) => {
                    t.confirm.push(Confirm::Decision(*d));
                    // What he heard, to react to: his to take or to fight
                    // with his reasons, since nothing is done until you
                    // make it so.
                    t.say.heard.push(format!(
                        "He tells you his decision: {}. Nothing is done until he makes it so",
                        channels::decision_to(*d, him)
                    ));
                }
                Act::Threat { ultimatum, .. } => {
                    // To a room, no one man holds the call.
                    if *ultimatum && !crowd {
                        t.say.released.push(crate::world::pronoun::of(w, him).say("You've put it to him: his call."));
                    }
                }
                // To a high school recruit a day is the desk's own
                // (`dates::turn`).
                Act::Deadline(_) if dates::day(w, s, reading).is_some() => {}
                Act::Deadline(d) => {
                    if let Some((o, _)) = t.weighed.last_mut() {
                        o.until = Some(*d);
                    }
                    for c in t.confirm.iter_mut() {
                        if let Confirm::Offer(o) = c {
                            o.until = Some(*d);
                        }
                    }
                }
                Act::Apology { for_promise, .. } => {
                    if let Some(sz) = hits::apology(w, him, *for_promise, &open) {
                        t.hits.push(sz);
                    }
                }
                Act::Confide(_) | Act::KeepQuiet(_) => {}
                Act::Invite(_) => t.say.released.push("He'll hear more about that once it's set.".into()),
                Act::BringIn(who) => {
                    if !allows.bring_in {
                        t.say.released.push("There's no one else on this call.".into());
                    } else if !channels::can_bring(w, *who) {
                        t.say.released.push("That person isn't here to bring in.".into());
                    } else {
                        t.say.released.push(format!("{} joins you.", channels::name(w, *who)));
                    }
                }
                Act::AskToLeave(_) => {}
                Act::Show(sh) => {
                    if !channels::can_show(room.channel, *sh) {
                        t.say
                            .released
                            .push(crate::world::pronoun::of(w, him).say("You can't show him that from here."));
                    } else {
                        t.say.heard.push(format!("He shows you {}", channels::show_words(*sh)));
                    }
                }
                Act::Answer(_) => {}
                // You tell him about your own life (personal talk, item 6):
                // it lands on his life, more for what you really share.
                Act::Opens(words) if !in_group => {
                    let item = Item::Life;
                    let hit = super::ear::Hit { on: him, item: item.clone(), how: super::ear::How::Respected };
                    if let (Some(mut sz), Some(wt)) =
                        (hits::size(w, &hit, &wants, &open), hits::weight(w, him, &item, &wants))
                    {
                        let common = f32::from(super::home::common(w, him));
                        let k = hits::OPENS_WEIGHT * (1.0 + hits::OPENS_COMMON * common) / wt.max(0.1);
                        sz.trust *= k;
                        sz.mood *= k;
                        t.hits.push(sz);
                    }
                    t.say.heard.push(format!("He tells you about his own life: {}", folk::plain(words)));
                    t.personal = true;
                }
                Act::Opens(_) => {}
                // A hello and a little small talk (personal talk, first
                // meetings): early in a talk it lands a little on his life,
                // by how open he is, and he says it back his own way.
                Act::Greet if !in_group && open.lines <= 1 => {
                    let item = Item::Life;
                    let hit = super::ear::Hit { on: him, item: item.clone(), how: super::ear::How::Respected };
                    if let (Some(mut sz), Some(wt)) =
                        (hits::size(w, &hit, &wants, &open), hits::weight(w, him, &item, &wants))
                    {
                        let k = hits::GREET_WEIGHT * super::home::openness(w, him) as f32 / wt.max(0.1);
                        sz.trust *= k;
                        sz.mood *= k;
                        t.hits.push(sz);
                    }
                    t.say.released.push(if matches!(him, Them::Player(id) if super::home::first_meeting(w, id)) {
                        "The first time you two sit down: you say hello back your own way, a word or two about yourself if that's you, before anything else.".into()
                    } else {
                        "You say hello back your own way.".into()
                    });
                }
                Act::Greet => {}
                // A promise you won't make: a recruit's talk reads it with
                // the line's honesty (`honest::read`, lane WA3).
                Act::Decline(_) => {}
                // A plan (talk direction item 15): what you mean to do with
                // the team or his work. He keeps it as what you told him and
                // expects it; it is never judged as a promise.
                Act::Plan(words) => {
                    let what = folk::plain(words);
                    if !what.trim().is_empty() {
                        t.settled.push(if in_group {
                            format!("the coach told the room his plan: {what} (a plan, not a promise)")
                        } else {
                            format!(
                                "the coach told you his plan: {what} (you'll expect it, but it's a plan, not a promise)"
                            )
                        });
                        t.planned.push(what);
                    }
                }
                Act::End => t.ends = Some(Ends::You),
                // Your word on his future (playtest bug 15): the picks'
                // outcome and odds, decided now, made real in `apply`.
                Act::Future { word, strength } => {
                    if let Some(i) = yours_across(w, him, s) {
                        let plan = folk::future::plan(w, i, *word, strength);
                        if !plan.words().is_empty() {
                            t.say.released.push(plan.words().into());
                        }
                        if plan.ends() {
                            t.ends = Some(Ends::Him(None));
                        }
                        t.future.push(plan);
                    }
                }
                // A change to a promise you made him: the promises
                // design's answers, made real in `apply`.
                Act::Amend(a) => {
                    if let Some(i) = yours_across(w, him, s) {
                        match amended(w, i, a) {
                            Some((k, pa, bar)) => {
                                t.say.released.push(amend_words(pa).into());
                                t.reworked.push((k as u32, pa, bar));
                            }
                            None => t.say.released.push(
                                crate::world::pronoun::of(w, him).say("You have no promise to him for that to change."),
                            ),
                        }
                    }
                }
            }
        }
        // His terms on your ask, taken up: he does it, on what he named.
        if let Some(r) = accepted {
            t.say.released.push("He'll do it, on the terms he named.".into());
            if super::asks::costs_you(&r) {
                t.confirm.push(Confirm::Request(r.clone()));
            }
            if let Some(c) = open.counter.as_ref().filter(|c| !c.gives.is_empty() || !c.terms.is_empty()) {
                t.confirm.push(Confirm::Offer(taken(w, him, c)));
            }
            t.settled.push(format!("agreed: you'll {}, on your terms", super::asks::request_words(&r)));
            t.asked.push((r, Willing::Yes, None));
        }
        // Going back on your word (talk replies item 6): a claim or a
        // decision in this line that says the opposite of an open promise
        // of yours breaks it now; he's told, and he raises it.
        if let Some(i) = yours_across(w, him, s) {
            let mut against = Against::read(w, i, &acts, &facts);
            // A move he says yes to in this very line is his too.
            against.moved.retain(|p| !t.asked.iter().any(|x| x.0 == Request::Position(*p) && x.1 == Willing::Yes));
            // Asking him to move isn't going back on your word: his no
            // leaves him where you promised, and his yes is his.
            if let Some(Request::Position(to)) =
                t.asked.iter().find(|x| matches!(x.0, Request::Position(_)) && x.1 != Willing::Yes).map(|x| &x.0)
                && let Some(what) = talks::spot_word_against(w, w.people[i].player.id, *to)
            {
                t.say.released.push(format!(
                    "He reminds you that you promised him {what}: you're asking him to let go of that, and he says so."
                ));
            }
            for k in contradicted(w, i, &against) {
                let what = w.folk.promises[k as usize].words();
                t.say.released.push(format!(
                    "He reminds you that you promised him {what}: what you just said goes back on it, and he says so."
                ));
                t.settled
                    .push(format!("the coach went back on {} promise: {what}", crate::world::pronoun::you(w).his()));
                t.broken.push(k);
            }
            // A plan he was counting on: no word broken, but it was what
            // you told him, and it's gone.
            for k in plans_changed(w, i, &against) {
                let Some(p) = w.folk.plans[k as usize].what.as_deref() else { continue };
                t.say.released.push(format!(
                    "He was counting on the plan you told him before ({}): what you just said changes it, and he can say how that sits with him.",
                    folk::plans::about(p)
                ));
                t.changed.push(k);
            }
        }
        // Asks put to someone else in the room by name (ear audit item 4):
        // weighed and answered by that man, never by the man across ("Gil,
        // find out what his old coach thinks of his work ethic", to your
        // scout in a prospect's interview). The man across only hears you
        // ask; the answer is the other man's, on the scene (`apply`). One
        // who isn't in the room is asked nothing.
        for (doer, r) in &reading.asks_of {
            if !room.present.iter().any(|p| p.who == *doer) {
                continue;
            }
            let wl = self.parts.acting.willing(w, *doer, r);
            if wl == Willing::Yes && super::asks::costs_you(r) {
                t.confirm.push(Confirm::RequestOf(*doer, r.clone()));
            }
            t.say.heard.push(format!(
                "He hears you ask {} to {}",
                folk::plain(&channels::name(w, *doer)),
                super::asks::request_words(r)
            ));
            t.asked_of.push((*doer, r.clone(), wl));
        }
        // Every hit on every listener, sized (question 1), then held inside
        // today's caps per person.
        let line = open.lines;
        let first = t.hits.len();
        let own_sizes = matches!((facet, s), (Facet::Recruit, Some(_)) | (Facet::HsCall, Some(_)));
        for h in &judged {
            if !room.present.iter().any(|p| p.who == h.on) {
                continue;
            }
            let sized = match (facet, s) {
                (Facet::Recruit, Some(s)) => recruit::size(w, s, h, &wants, &open),
                (Facet::HsCall, Some(s)) => hs_call::size(w, s, h),
                // A man in a room on one of his own wants: his wants.
                _ if yours_room && h.on != him && matches!(h.item, Item::Want(_)) => {
                    hits::size(w, h, &self.parts.wanting.wants(w, h.on), &open)
                }
                _ => hits::size(w, h, &wants, &open),
            };
            if let Some(sz) = sized {
                t.hits.push(sz);
            }
        }
        // Each argument in a line to your player or a room of your players
        // (talk arguments, lane WA4), or to anyone else but a recruit (lane
        // WA5), weighed on the want it speaks to, in place of the ear's warm
        // words on it: part of the line's own hits (his day, the caps).
        let mut reached: Vec<Vec<usize>> = Vec::new();
        if facet == Facet::Other && yours_room {
            reached = weigh::room(w, room, &rw, self.parts.wanting, &reading.acts, &open, first, &mut t);
        } else if facet == Facet::Other && !crowd {
            weigh::one_on_one(w, him, &reading.acts, &wants, &open, first, &counted, &mut t);
        }
        let sized = first..t.hits.len();
        // Each argument in a recruit's line, weighed on the want it speaks
        // to (talk arguments, lane WA1), by the trust of whoever hears it
        // for him.
        let hearer = voice;
        if let (Facet::Recruit, Some(s)) = (facet, s) {
            weigh::arguments(w, s, &reading.acts, &wants, &open, trust_of(w, hearer), &mut t);
            // Honesty that costs you (lane WA3): a hard truth the world
            // backs is the chip's "be straight", and with a refusal of a
            // promise you can't back it lifts his trust once a kind a year.
            // The kinds the line promises: none of them is refused.
            let later: Vec<Stated> =
                t.claims.iter().filter(|(_, tr)| *tr == Truth::Later).map(|(f, _)| f.clone()).collect();
            let mut promised: Vec<String> = self.said.promises.iter().map(|p| p.kind.clone()).collect();
            promised.extend(recruit::with(w, s).and_then(|x| recruit::standing_promise(&x, &later)).map(|p| p.kind));
            honest::read(w, s, room, &reading.acts, &wants, &promised, &mut t);
        }
        // You remembered something he told you about his life (personal
        // talk, item 7): a talk where it lands counts for the bond.
        if !in_group
            && !store::told_keys(w, him).is_empty()
            && t.hits.iter().any(|h| {
                h.hit.on == him
                    && h.hit.item == Item::Life
                    && matches!(h.hit.how, super::ear::How::Respected | super::ear::How::Reassured)
                    && h.trust + h.mood > 0.0
            })
        {
            t.personal = true;
        }
        // How you said it (coach voice, section 4): each man takes your
        // manner his own way, by what he wants from a coach, what he has
        // with you and where it was said. It lands as one more hit, inside
        // the same caps as the words: wording never beats the best chip.
        if let Some(m) = reading.manner {
            let set = super::manner::setting(w, room);
            for p in &room.present {
                // The man across, every man in a group, and on a home
                // visit his decider (the grandmother on the couch).
                if p.who != him && !in_group && p.seat != super::room::Seat::Decider {
                    continue;
                }
                let mut tk = super::manner::took(w, p.who, &m, &set);
                // The words already stung him: the delivery adds half its
                // own harm, not all of it again.
                let stung = reading
                    .hits
                    .iter()
                    .any(|h| h.on == p.who && matches!(h.how, super::ear::How::Insulted | super::ear::How::Stung));
                if stung && tk.trust < 0.0 {
                    tk.trust *= 0.5;
                    tk.mood *= 0.5;
                }
                if let Some(how) = tk.as_.how()
                    && tk.trust.abs() + tk.mood.abs() > 0.002
                {
                    // Its own item, never his pride or the room: how you said
                    // it is not one of his things (Cain 2026-11-18).
                    t.hits.push(Sized {
                        hit: super::ear::Hit { on: p.who, item: Item::Manner, how },
                        trust: tk.trust,
                        mood: tk.mood,
                        faded: false,
                    });
                }
                t.manner.push((p.who, tk));
            }
        }
        // A dodge needs a question to dodge: his own ask on the table (the
        // one his last line raised), or his opening's question. The ear may
        // hear a dodge of something he asked lines ago, or of a demand he
        // never put to you (Cain 2026-11-16: "any other questions?" heard
        // as doubting him); and a question he pressed again on his own made
        // the next line a dodge too, so he pressed it on every line (the
        // talks audit, 2026-11-16). And his last line has to have put it
        // as a question: an ask he said he'd take up later ("once the staff
        // is set I'd like to talk about where I fit in") asked nothing yet,
        // so the coach's next line answered nothing it owed (the last
        // replay, 2026-11-17).
        // A greeting is no dodge (Cain 2026-11-18: "First time meeting,
        // nice to meet you", said to an opening that asked what he'd be
        // paid, was heard as "you didn't answer his question"): a first
        // line that makes no act and touches nothing of anyone's, or only
        // greets him (the ear's `greet`, personal talk), only says hello
        // first. His opening's question waits for the next line, which owes
        // the answer if he asks it again; one hello, not a string of them. A
        // goodbye the game held back to ask about first still made its act
        // (`Reading::wrapped`): it can dodge his question.
        let greet_only = !reading.acts.is_empty() && reading.acts.iter().all(|a| matches!(a, Act::Greet));
        // You closed the talk with a goodbye, and the page asks whether you
        // meant it: he takes it as one and opens nothing new.
        t.closing = reading.wrapped;
        t.greeting = open.lines == 0
            && !reading.wrapped
            && reading.asks_of.is_empty()
            && ((reading.acts.is_empty() && sized.is_empty()) || greet_only);
        let opening = open.lines == 0 || (open.greeted && open.lines == 1);
        let on_table = !t.greeting
            && ((open.asking().is_some() && s.is_none_or(asked_last)) || (opening && s.is_some_and(asked_last)));
        // Your staff in the room (group meetings GM5): a line about the man
        // you replaced lands on the pride of the men of your staff who came
        // up under him; your position coach backs your line to his players,
        // or cuts across it when what's between you is nasty, by his bond
        // with each man. Both before the room's own moves and the caps.
        let staff_voice = if crowd {
            for h in super::crowd::old_staff_hits(w, room, reading) {
                if let Some(sz) = hits::size(w, &h, &[], &open) {
                    t.hits.push(sz);
                }
            }
            super::crowd::speaks(w, s, room, reading, &t.hits, voices.as_ref().and_then(|v| v.first))
        } else {
            None
        };
        if let Some((c, b)) = staff_voice {
            super::crowd::back(w, room, c, b, &mut t.hits);
        }
        // A room: a man called out in front of it, and the leaders' pull
        // (group talks, items 2 and 4), before the caps.
        if crowd {
            super::crowd::adjust(w, s, room, &mut t.hits);
        }
        // His own question back (talk direction lane TD5, item 10): your
        // line is heard as its answer, and ignoring it costs a little.
        let back = (!t.greeting && !crowd).then(|| open.back()).flatten();
        if reading.dodged && on_table {
            t.dodged = true;
            // The room's question: a little with each man who shares it
            // (group meetings GM2, item 2).
            match super::floor::on_table(&open).filter(|_| crowd) {
                Some(q) => t.hits.extend(super::floor::dodged(w, room, q)),
                None => t.hits.push(hits::dodged(w, him)),
            }
        } else if reading.dodged
            && let Some(b) = back
        {
            t.dodged = true;
            let mut d = hits::dodged(w, b.who);
            d.trust *= store::BACK_DODGED;
            d.mood *= store::BACK_DODGED;
            t.hits.push(d);
        }
        if facet == Facet::Other {
            hits::settle(&mut t.hits);
        }
        // His day, once a line on the words' hits (after `settle`, past the
        // hits it emptied).
        if !own_sizes {
            hits::day(w, &open, line, &mut t.hits[sized]);
        }
        match (facet, s) {
            (Facet::Recruit, Some(s)) => {
                recruit::cap(w, s, &mut t.hits);
                weigh::settle(w, s, &wants, &mut t);
                // A claim about where he'll stand is a promise (lane 10's
                // rule): "Heard as" and the voice hear it as one.
                let later: Vec<Stated> =
                    t.claims.iter().filter(|(_, tr)| *tr == Truth::Later).map(|(f, _)| f.clone()).collect();
                if self.said.promises.is_empty()
                    && let Some(x) = recruit::with(w, s)
                    && let Some(p) = recruit::standing_promise(&x, &later)
                {
                    if recruit::promise_counts(w, s, &p) {
                        let words = recruit::promise_weighed(w, s, &p, for_son);
                        t.pledged.push(words.clone());
                        t.say.weighed.push(words);
                    } else if recruit::repeats(w, s, &p) {
                        // "You'll be our starter" after you promised him
                        // the job: the promise said again.
                        recruit::not_made(w, s, &p, &mut t);
                        t.say.weighed.push(recruit::promise_weighed(w, s, &p, for_son));
                    }
                }
                // A question, an invite or an ask makes no point about
                // your school, so it draws no reaction to one: "That's
                // exactly what I'm looking for" came back to "How was your
                // game Friday?" (the talks audit, 2026-11-16).
                let pitched = reading.acts.is_empty()
                    || !reading.acts.iter().all(|a| {
                        matches!(a.kind(), ActKind::Question | ActKind::Request | ActKind::Invite | ActKind::End)
                    });
                t.say.released.extend(recruit::released(w, s, &t.hits));
                let words = weigh::words(w, s, &wants, trust_of(w, hearer), pitched, for_son, &t);
                t.say.weighed.extend(words);
                t.say.weighed.extend(honest::words(&t, hearer, for_son));
            }
            (Facet::HsCall, Some(_)) => {}
            (_, Some(s)) => {
                hits::cap(w, s, room, &mut t.hits);
            }
            _ => {}
        }
        // Someone in your building: inside what his meeting's chips can do
        // (lane N5c).
        super::office::cap(w, room, &mut t.hits);
        // A parent, an agent, a trainer, another school's committee in one
        // of the older meetings.
        if let Some(s) = s {
            super::meetings::cap(w, s, room, &mut t.hits);
        }
        // Inside the caps: how far each argument moved him, or the room, and
        // the verdict for the voice (lanes WA4 and WA5).
        if facet == Facet::Other && !t.argued.is_empty() {
            weigh::settle_yours(him, &mut t, &reached);
            let words = if yours_room {
                let men = super::crowd::listeners(room).filter(|x| matches!(x, Them::Player(_))).count();
                weigh::room_words(&rw, men, &reached, &t)
            } else {
                weigh::one_on_one_words(w, him, &wants, first, &t)
            };
            t.say.weighed.extend(words);
        }
        // His own ask (5.4, question 3): what he wants most that you
        // haven't given, once a talk per want.
        // A line that puts something to him (an offer, a promise, a
        // request, a decision) gets his answer, not a change of subject:
        // his own concern waits for a later line.
        let put_to_him = reading.acts.iter().any(|a| {
            matches!(
                a,
                Act::Offer(_)
                    | Act::Promise { .. }
                    | Act::Commit(_)
                    | Act::Request(_)
                    | Act::Decision(_)
                    | Act::Future { .. }
                    | Act::Answer(_)
            )
        });
        // Never in front of the whole team or a room: a man doesn't raise
        // his role or his job before his teammates (the talks audit,
        // 2026-11-16). Given the floor, he asks what's on his mind even
        // when it weighs less.
        let bar = if open_floor { OPEN_FLOOR_ASK } else { ASK_WEIGHT };
        // Asked about his life, or told about yours, he stays on it: only a
        // want that presses on him comes up in the same breath (personal
        // talk, item 5).
        let personal_line = reading.acts.iter().any(|a| {
            matches!(
                a,
                Act::Question { topic: Topic::Home | Topic::Life, about: None, .. } | Act::Opens(_) | Act::Greet
            )
        });
        let bar = if personal_line { bar.max(super::home::PRESSING) } else { bar };
        // One of your coaches answering in front of his players never
        // raises his own job or wants there (GM5).
        let staff_answers = in_group && room.present.iter().any(|p| p.who == him && p.seat == Seat::YourStaff);
        // His concerns wait for their moment (talk direction lane TD3, item
        // 6): the floor, the subject you set, the wrap-up, his own talk, or
        // a want that can't wait. Before it his heaviest want came up from
        // your second line on, whatever you'd asked (live talks v3 5.4).
        let leads = s.and_then(|sc| lead::read(w, sc, room, him)).map(|l| l.leads);
        let wrap = line + 1 + direction::WRAP_LINES >= allows.lines.min(most);
        let questioned = reading.acts.iter().any(|a| matches!(a, Act::Question { .. }));
        let on_the_line = lev.as_ref().is_some_and(|l| l.on_the_line);
        let his_moment = |x: &Want| {
            in_group
                || direction::moment(
                    &t.direction,
                    leads,
                    Some(direction::of_want(x.kind)),
                    open_floor,
                    wrap,
                    questioned,
                    direction::urgent(w, him, x, on_the_line),
                )
        };
        // On a call, one ask of his own unless you give him the floor (the
        // spec's size): a sit-down has room for more, one at a time.
        // On his family's call about one change, a want it doesn't touch
        // waits until the coach takes the talk there or gives them the
        // floor, and money comes up only when it's really at stake
        // (`call_about`). Before it the call was theirs, so their heaviest
        // want came up from the first line whatever the call was about.
        let about = s.and_then(|sc| call_about::of(w, sc));
        let on_call = |x: &Want| {
            about.is_none_or(|a| {
                a.touches(x.kind)
                    || (x.kind != WantKind::Money
                        && (open_floor || t.direction.now == Some(direction::of_want(x.kind))))
            })
        };
        let call = matches!(
            room.channel,
            super::room::Channel::Phone
                | super::room::Channel::Video
                | super::room::Channel::Through(_)
                | super::room::Channel::Text
                | super::room::Channel::Letter
        );
        // His pay is his agent's or his family's to raise, never his own
        // with his coach (`own_pay`).
        let quiet = super::own_pay::keeps_quiet(w, s, him);
        if t.ends.is_none()
            && !t.closing
            && !(call && !open.raised.is_empty() && !open_floor)
            && !put_to_him
            && !staff_answers
            // A man who speaks for himself in a small room, or one you gave
            // the floor, may raise what's on his mind (group talks, items 5
            // and 7).
            && (!in_group
                || voices.as_ref().is_some_and(|v| v.own && (open_floor || !super::crowd::big(room))))
            && let Some(want) = wants
                .iter()
                .find(|x| {
                    !x.met
                        && x.weight >= bar
                        && !(quiet && super::own_pay::is_pay(x.kind))
                        && !open.raised(x.kind)
                        && !asked_about(reading, &open, x.kind)
                        && his_moment(x)
                        && on_call(x)
                        // A walk-on keeps his scholarship to himself unless
                        // he has the nerve today (walk-on gap W3).
                        && (x.kind != WantKind::Scholarship
                            || super::makeup::index(w, him).is_some_and(|i| {
                                super::wanting::raises_scholarship(w, i, open_floor)
                            }))
                })
            && (line >= 1 || open_floor)
            // One ask at a time: with his last ask still on the table he
            // waits for your answer before he raises another (the talks
            // audit, 2026-11-16: your trainer asked about his next step,
            // then whether the team can win, on back-to-back lines).
            && (open_floor || open.asking().is_none())
            // A college coach calling about a player asks about the
            // player, never about his own career ("what you think about
            // my next step", to your high school coach, the talks audit of
            // 2026-11-16): the call's questions are its own (`hs_call`).
            && facet != Facet::HsCall
        {
            t.his_asks.push(HisAsk {
                why: *want,
                question: ask_topic(want.kind),
                asks: vec![ask_words_of(w, him, want.kind)],
                gives: Vec::new(),
                terms: Vec::new(),
            });
        }
        // Someone in your building asks for something the game can do
        // (lane N5c): a raise, a title, the play-calling.
        for a in t.his_asks.iter_mut() {
            a.gives = super::office::asks::his_gives(w, him, a.why.kind);
        }
        // The room's question a man stands up to ask (group meetings GM2,
        // item 1): his one ask on the line, for the men who share it.
        if let Some(a) = floor.as_ref().and_then(|f| f.ask.as_ref()).filter(|_| t.ends.is_none() && !t.closing) {
            t.his_asks.clear();
            t.his_asks.push(HisAsk {
                why: Want { kind: a.on.want(), weight: a.stake, met: false },
                question: None,
                asks: vec![a.words.clone()],
                gives: Vec::new(),
                terms: Vec::new(),
            });
        }
        match (facet, s) {
            (Facet::Recruit, Some(s)) => recruit::turn(w, s, reading, &self.said.promises, &mut t),
            (Facet::HsCall, Some(s)) => hs_call::turn(w, s, reading, &mut t),
            _ => {}
        }
        // The stand-in for a lie he catches as you say it.
        let caught = t.caught.len();
        t.heat = if crowd {
            super::crowd::heat(w, room, self.parts.feel, &open, &t, caught)
        } else {
            self.parts.feel.heat(w, lead, &open, &t, caught)
        };
        let moved =
            t.hits.iter().enumerate().any(|(k, h)| !pushed_hits.contains(&k) && (h.trust + h.mood).abs() > 0.01);
        let progress = if moved || answered {
            feel::Progress::Landed
        } else if grind {
            feel::Progress::Grind
        } else {
            feel::Progress::Nowhere
        };
        t.patience = if crowd {
            super::crowd::patience(w, room, self.parts.feel, &open, &t, progress)
        } else {
            self.parts.feel.patience(w, lead, &open, &t, progress)
        };
        // A room is lost when most of it is, never on one man's temper: a
        // hothead past his point walks out alone and the meeting goes on
        // (group talks, item 6).
        let mut turned = super::crowd::Turned::default();
        if crowd && t.ends.is_none() {
            turned.walked = super::crowd::walks(w, room, self.parts.feel, &open, &t);
            turned.walked.retain(|x| Some(*x) != voices.as_ref().and_then(|v| v.first));
            if t.patience.0 <= 0.0 {
                t.ends = Some(Ends::Him(None));
                t.say.released.push("You've lost the room.".into());
            } else if line + 1 >= allows.lines.min(most) || time_up(w) {
                t.ends = Some(Ends::Time);
                t.his_asks.clear();
            } else {
                turned.drift = open.patience.0 > super::crowd::DRIFT && t.patience.0 <= super::crowd::DRIFT;
            }
        }
        if !crowd && t.ends.is_none() {
            if let Some(b) = self.parts.feel.boil(w, lead, &open, t.heat) {
                if b == Boil::WalksOut {
                    t.ends = Some(Ends::Him(Some(b)));
                }
                t.say.released.push(channels::boil_words(b).into());
            } else if t.patience.0 <= 0.0 {
                t.ends = Some(Ends::Him(None));
                // The one who called is done, not the man she called for.
                t.say.released.push(
                    if lead == him { "He's done talking for today." } else { "You're done talking for today." }.into(),
                );
            } else if line + 1 >= allows.lines.min(most) || time_up(w) {
                t.ends = Some(Ends::Time);
                // The last exchange closes the talk: he answers and says
                // goodbye, with no new question of his (the voice's card
                // says so). Before this a call ran out on his new question
                // and the next line found it over (the talks audit,
                // 2026-11-16).
                t.his_asks.clear();
            }
        }
        // The open floor (group meetings GM2): the room's question asked on
        // this line while the talk goes on, and the one it answered with the
        // men who share it.
        if let Some(f) = &floor {
            turned.asked = f.ask.clone().filter(|_| t.ends.is_none());
            turned.answered = f.answered();
        }
        settle_words(w, him, &mut t);
        // Your own business pushed past the lead of a man who leads the
        // talk and holds more of the power (talk direction lane TD1, item
        // 4: the boss in his goals meeting, a booster at his table): a
        // little trust, once a talk, never once he gave you the floor.
        if !crowd
            && !open.past_lead
            && lead::pushes(reading)
            && let Some(sc) = s
            && !lead::gave_room(sc)
            && lead::read(w, sc, room, him).is_some_and(|l| l.over_you())
        {
            t.past_lead = true;
            t.hits.push(Sized {
                hit: super::ear::Hit { on: him, item: Item::Manner, how: super::ear::How::Stung },
                trust: lead::PAST_LEAD,
                mood: 0.0,
                faded: false,
            });
            t.say.heard.push("He pushed his own business before you were done with yours".into());
        }
        // His first words, held while you led the talk in (talk direction
        // lane TD1, item 3): he says them now, after he answers you, with
        // the tell your read caught as he sat down.
        // A one-on-one you called (lane TD3, item 6): what he came in with
        // waits for its moment like any business of his.
        if !crowd
            && let Some(sc) = s
            && !sc.held.is_empty()
            // Sent on his way, he goes: what he came in with is said only
            // by a man who asked for the talk to say it.
            && (!t.closing || sc.his_ask)
            && (!(sc.kind == SceneKind::OneOnOne || sc.held_own)
                || held_moment(w, sc, &t.direction, leads, open_floor, wrap, questioned))
        {
            t.say.released.extend(if sc.held_own { lead::own_words(&sc.held) } else { lead::held_words(&sc.held) });
            if t.say.tell.is_empty()
                && let Some(x) = sc.held.iter().find_map(|l| l.tell.clone())
            {
                t.say.tell = x;
            }
            t.held = true;
        }
        t.speaker = channels::speaker(room, reading);
        // A room: who answered, who answers after, who held back; no one
        // man's tell stands for the room (group talks, items 5, 7 and 8).
        if let Some(v) = &voices {
            turned.own = v.own;
            turned.held = v.held.clone();
            turned.silent = v.first.is_none();
            if turned.silent {
                t.say.released.clear();
                t.his_asks.clear();
            } else {
                // One of your coaches answers in his own seat (GM5).
                let seat = room.present.iter().find(|p| p.who == him).map_or(Seat::Listener, |p| p.seat);
                t.speaker = Some((him, seat));
                // Asked in front of the whole team, the rest keep it for
                // later: no second man stands up after the leader. The
                // second man answers the first man's lean (group meetings
                // GM1). Your coach speaking on the line is the second voice
                // (GM5: two at most a line), and a line one of your coaches
                // answers is his.
                let floor = super::crowd::asks_room(reading) && super::crowd::big(room);
                let coach_speaks = staff_voice.is_some_and(|x| x.1 != super::crowd::Backing::Cool);
                turned.lean = super::crowd::lean(room, &t.hits, him, v.own);
                turned.second = super::crowd::second(w, room, &t.hits, him, turned.lean)
                    .filter(|x| !floor && !turned.walked.contains(x) && !coach_speaks && !staff_answers);
            }
            // The room's sounds (GM1): its answer together, a laugh, a short
            // call; never from the men who answer the line.
            let past = s.map(super::crowd::narration).unwrap_or_default();
            let skip: Vec<Them> = v.first.into_iter().chain(turned.second).collect();
            let sounds = super::crowd::sounds(w, room, &open, &t, reading, &self.said.words, &past, &skip);
            turned.sounds = sounds.lines;
            turned.together = sounds.together;
            // Your staff (GM5): the coach who speaks on the line, and the
            // faces along the wall or at the board.
            turned.staff = staff_voice;
            turned.faces = super::crowd::faces(w, room, reading, &past, staff_voice, him);
            t.say.tell.clear();
            // Each man's body language after the line, and the men who
            // stand out (GM3): never the men who answer it or walk out.
            // The first line's "before" is the room as it sat at the
            // opening.
            let leads = super::crowd::leaders(w, s, room);
            let mut stands = open.stands.clone();
            super::crowd::add_stands(&mut stands, room, &t.hits);
            let before = if open.lines == 0 && open.signs.is_empty() {
                super::crowd::signs(w, room, self.said.scene, 0, &[], &[], &[], &leads)
            } else {
                open.signs.clone()
            };
            let at = open.lines.saturating_add(1);
            turned.signs = super::crowd::signs(w, room, self.said.scene, at, &stands, &t.hits, &before, &leads);
            let quiet: Vec<Them> = skip.iter().chain(&turned.walked).copied().collect();
            turned.standouts = super::crowd::standouts(w, room, &before, &turned.signs, &leads, &quiet, &past);
            t.crowd = Some(turned);
        }
        // A man who stands up to ask the room's question has the floor
        // (GM2): no second man answers after him on that line.
        if let Some(c) = t.crowd.as_mut().filter(|c| c.asked.is_some()) {
            c.second = None;
        }
        if let Some(s) = s
            && s.kind == SceneKind::OneOnOne
        {
            t.say.stance = tp::Stance::from_bits(s.c);
        }
        // How the line went over ("Heard as"), from everything above: a
        // recruit's on your case, a high school call's at its end, anyone
        // else's on his own bars.
        t.landing = match (facet, s) {
            (Facet::Recruit, Some(s)) => {
                // Honesty that lifted his trust helped a little (lane WA3).
                match recruit::landing(w, s, room, reading, &t.hits, &wants) {
                    Landing::Untouched | Landing::Nothing if t.honest.iter().any(|x| !x.lifts.is_empty()) => {
                        Landing::Little
                    }
                    l => l,
                }
            }
            (Facet::HsCall, Some(_)) => hs_call::landing(him, &t.hits),
            _ => {
                let committed: Vec<f32> = t.committed.iter().map(|(_, k)| k.trust()).collect();
                hits::landing(him, &t.hits, &committed)
            }
        };
        // A room carries no one man's tell (group talks, item 8).
        if t.say.tell.is_empty() && !crowd {
            t.say.tell = hits::tell(w, him, t.landing);
        }
        // How he feels about what you just said (talk direction item 8,
        // lane TD4): the strongest thing the line did to the one who
        // answers, by what it means to him and how much it surprised him,
        // or how an earlier line still sits with him. Rooms read their men
        // their own way (group meetings).
        if !crowd {
            t.felt = feel::felt(w, him, voice, &open, &t, &wants, &reading.acts);
        }
        let _ = facts;
        t
    }

    fn apply(&self, w: &mut World, t: &Turn) {
        let id = self.said.scene;
        let Some(s) = scene(w, id).cloned() else { return };
        let room = store::room(w, id).unwrap_or_else(|| channels::room_for(w, &s));
        let Some(him) = across(&room) else { return };
        // A room: the man who answered this line (group talks, item 5).
        let crowd = super::crowd::plays(&room);
        let him = if crowd { t.speaker.map_or(him, |x| x.0) } else { him };
        // Who answered this line and whose temper runs the talk (lane WA2).
        let voice = t.speaker.map_or(him, |x| x.0);
        let lead = if crowd { him } else { leads(&room).unwrap_or(him) };
        let facet = Facet::of(&s);
        let wants = self.parts.wanting.wants(w, him);
        // What a recruit's talk held before the line (lane 10: a claim he
        // catches costs the line's lift).
        let before = claims::check::before(w, &s);
        // Your words on the scene: what the screen shows (`Said.typed`).
        let you = folk::scene::your_name(w);
        let facts: Vec<Stated> = t.claims.iter().map(|(f, _)| f.clone()).collect();
        let standing = self.standing(w, &s, &facts);
        let point = self.parts.feel.point(w, lead);
        let hot = t.heat.0 >= point;
        if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
            sc.you(&you, self.said.words.clone());
            if let Some(l) = sc.lines.last_mut() {
                l.typed = Some(self.said.words.clone());
            }
            // His held first words go into his answer to this line.
            if t.held {
                sc.held.clear();
                sc.held_own = false;
            }
        }
        // Every sized hit: trust now, mood on the scene's running total for
        // the man across (it lands when the talk ends, as a chip's does)
        // and at once for the others in the room.
        // Promises in your own words (custom promises lane PW2): one on a
        // fact the world doesn't keep goes on the missing facts list; to a
        // recruit, one on a fact is made here (the desk's pledges are the
        // built kinds, and it reads none of these).
        for p in &self.said.promises {
            if let Some(f) = p.fact.as_ref().filter(|f| f.key == folk::parts::heard::NO_FACT) {
                folk::parts::heard::note_missing(w, &f.missing);
            }
        }
        if facet == Facet::Recruit {
            for p in self.said.promises.iter().filter(|p| p.fact.is_some()) {
                make_fact(w, id, him, p, &self.said.words, false);
            }
        }
        match facet {
            Facet::Recruit => recruit::apply(w, id, t, &self.said.promises, &wants),
            Facet::HsCall => hs_call::apply(w, id, &self.said.reading, t),
            Facet::Other => {}
        }
        for h in t.hits.iter().filter(|_| facet == Facet::Other) {
            let won = crate::world::ten::trust_won(w, h.trust);
            let Them::Player(pid) = h.hit.on else {
                // In a room of them (the parents, the feeder coaches) each
                // one's own trust lands. So does a line about one of your
                // coaches in a room, or about the man he came up under
                // (GM5); how you said it to the room is the room's.
                let in_room = room.present.iter().any(|p| {
                    p.who == h.hit.on
                        && (super::meetings::is_group(&s) || (p.seat == Seat::YourStaff && h.hit.item != Item::Manner))
                });
                // Whoever answered for him keeps their own trust (lane WA2).
                if (h.hit.on != him && h.hit.on != voice && !in_room) || won == 0.0 {
                    continue;
                }
                // A parent: his own trust and his son's (the older meetings).
                if super::meetings::nudge(w, h.hit.on, won) {
                    continue;
                }
                // Someone in your building: the trust the world keeps for
                // him (lane N5c); your word with anyone else.
                if super::office::nudge(w, h.hit.on, won) {
                    continue;
                }
                let k = store::word_key(h.hit.on);
                let v = w.folk.live.word_of(k) + won;
                w.folk.live.set_word(k, v);
                continue;
            };
            let Some(i) = folk::person(w, pid) else { continue };
            // Alone with your own man, what you say weighs by how rare a
            // talk with you is (`talk_worth`).
            let alone = s.kind == folk::scene::Kind::OneOnOne && h.hit.on == him;
            let landed = won + h.mood;
            let (won, mood) = if alone && super::makeup::coached_by_you(w, i) {
                (folk::talk_worth::said(w, pid, won), folk::talk_worth::said(w, pid, h.mood))
            } else {
                (won, h.mood)
            };
            if super::makeup::coached_by_you(w, i) {
                let p = &mut w.people[i];
                p.trust = (p.trust + won).clamp(0.0, 1.0);
            } else if won != 0.0 {
                // Someone else's player: his trust in you, kept by his key.
                let now = super::makeup::trust(w, h.hit.on) as f32;
                w.folk.mine.set_trust(super::makeup::key(h.hit.on), (now + won).clamp(0.0, 1.0));
            }
            // In a group talk every man's mood lands at once (lane N5d), in
            // one dated reason for the meeting (`room_reason`).
            if h.hit.on == him && !matches!(room.channel, super::room::Channel::Group(_)) {
                if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                    sc.f[0] += won;
                    sc.f[1] += mood;
                    if let Item::Point(key) = &h.hit.item {
                        sc.made.push((key.clone(), format!("typed {:?}", h.hit.how).to_lowercase(), landed));
                    }
                }
            } else {
                talks::room_mood(w, pid, room_reason(&s, &room), mood);
            }
        }
        // Open promises this line went back on (talk replies item 6): broken
        // now, before the line's own promises are logged.
        for k in &t.broken {
            if let Some(line) = talks::break_now(w, *k as usize)
                && let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id)
            {
                sc.outcome.push(line);
            }
        }
        // Plans it changed, before the line's own plans are kept.
        for k in &t.changed {
            if let Some(line) = folk::plans::changed(w, *k as usize)
                && let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id)
            {
                sc.outcome.push(line);
            }
        }
        // A false thing he had to take your word for: he finds out on a later
        // day (talk arguments lane WA5).
        for &k in &t.unseen {
            if let Some((fact, Truth::False)) = t.claims.get(k) {
                claims::check::around::keep_lie(w, him, fact);
            }
        }
        let made_from = w.folk.promises.len();
        // Promises count the moment you say them (question 4), through P1
        // (a recruit's through the recruiting desk, above): to a player, to
        // a parent about his son, a stay or a raise to someone in your
        // building (`promise_home`).
        if facet == Facet::Other && crowd {
            // Made in a room, a promise is to every man it covers: the man
            // or the group you named, else everyone (group talks, item 3).
            for p in &self.said.promises {
                let mut p = p.clone();
                if p.kind != "ahead_of" {
                    p.against = None;
                }
                let answered = t.crowd.as_ref().and_then(|c| c.answered.as_ref());
                for x in super::floor::covers(w, &room, answered, p.to, &p.kind, him) {
                    if p.fact.is_some() {
                        make_fact(w, id, x, &p, &self.said.words, true);
                        continue;
                    }
                    match promise_home(w, x, &p) {
                        Some(Home::Player(pid)) => talks::typed_promise(w, id, pid, &p),
                        Some(Home::To(to, kind)) => talks::promise(w, to, kind, 0),
                        None => {}
                    }
                }
            }
        } else if facet == Facet::Other {
            for p in self.said.promises.iter().chain(standing.iter()) {
                if p.fact.is_some() {
                    make_fact(w, id, him, p, &self.said.words, false);
                    continue;
                }
                match promise_home(w, him, p) {
                    // Said again, it's the promise he holds (`typed_repeat`).
                    Some(Home::Player(pid)) if talks::typed_repeat(w, pid, p).is_some() => {}
                    Some(Home::Player(pid)) => talks::typed_promise(w, id, pid, p),
                    Some(Home::To(to, kind)) => talks::promise(w, to, kind, 0),
                    None => {}
                }
            }
        }
        // Your plans for him (Cain 2026-12-22): kept with what they are
        // about, so one you don't do costs you; one the game can't judge he
        // only remembers.
        // In a room each man it is about has it (2026-12-25); a recruit's
        // waits until he is on your team; a coach on your staff holds you to
        // his.
        let planned = Some(t.planned.join("; ")).filter(|x| !x.is_empty());
        match him {
            _ if crowd => {
                for p in &self.said.plans {
                    let answered = t.crowd.as_ref().and_then(|c| c.answered.as_ref());
                    let men = super::floor::covers(w, &room, answered, p.read.to, &p.read.kind, him);
                    folk::plans::tell_room(w, &men, p);
                }
            }
            Them::Player(pid) | Them::Kin(pid, _) if facet == Facet::Recruit => {
                for p in &self.said.plans {
                    folk::plans::tell_ahead(w, pid, p);
                }
            }
            Them::Player(pid) | Them::Kin(pid, _) if facet == Facet::Other => {
                let held = self.said.plans.iter().filter(|p| folk::plans::tell(w, pid, Some(p), &p.words).is_some());
                if held.count() == 0
                    && let Some(words) = planned
                {
                    folk::plans::tell(w, pid, None, &words);
                }
            }
            Them::Coach(c) if facet == Facet::Other => {
                let held =
                    self.said.plans.iter().filter(|p| folk::plans::tell_coach(w, c, Some(p), &p.words).is_some());
                if held.count() == 0
                    && let Some(words) = planned
                {
                    folk::plans::tell_coach(w, c, None, &words);
                }
            }
            _ => {}
        }
        // A commitment he took: the goal on your boss's list, a booster's
        // promise on his want (`folk::commit`).
        for (_, took) in &t.committed {
            if let Some(line) = folk::commit::land(w, him, *took) {
                if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                    sc.outcome.push(line);
                }
                folk::commit::show(w, id);
            }
        }
        // Promises your line changes, then your word on his future (after
        // this line's own promises, so a strength named backs the promise
        // it made).
        if facet == Facet::Other
            && let Some(i) = yours_across(w, him, Some(&s))
        {
            let out = rework_and_future(w, i, t);
            if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                sc.outcome.extend(out);
            }
        }
        // A money talk's points (negotiation items 3a and 3c), before what
        // its offers leave behind.
        keep_points(w, &s, him, t);
        // What an offer leaves behind (lane N3): your first number, an
        // answer he owes you.
        // An offer already left with his family stays with them until you
        // confirm a new one (recruit negotiation, item 3).
        let left_with: Vec<super::memory::Owed> = if facet == Facet::Recruit {
            w.folk.live.persona.owed.iter().filter(|o| o.with == him).cloned().collect()
        } else {
            Vec::new()
        };
        for (o, wd) in &t.weighed {
            super::deals::offered(w, him, o, wd);
        }
        // A recruit's family that takes time waits on your confirm to leave
        // the offer with them (question 4): nothing new is owed until you do.
        if facet == Facet::Recruit && t.weighed.iter().any(|(_, x)| matches!(x, Weighed::Later(_))) {
            w.folk.live.persona.owed.retain(|o| o.with != him);
            w.folk.live.persona.owed.extend(left_with);
        }
        // Lane 10's costs for a claim he catches now, and a lie he can see
        // only on a day.
        if facet == Facet::Recruit {
            claims::check::landed(w, id, &facts, before);
        }
        // A favour of goodwill he agreed to runs now (`Acting::run`); one
        // that costs you waits on your confirm. Put to the whole room, an
        // ask that names nobody is the team's, and the man who answers for
        // them runs nothing of his own ("He agreed to go back to basics",
        // in front of the team), save keeping quiet what you told the room
        // (kept on his word, as the secret is); one about a man by name (a
        // captain to mentor the freshman) he takes on himself.
        let in_group = matches!(room.channel, super::room::Channel::Group(_));
        let runs = |r: &super::terms::Request| {
            !in_group || super::asks::names_a_man(r) || matches!(r, super::terms::Request::KeepQuiet)
        };
        for (r, wl, _) in t.asked.iter().filter(|(r, _, _)| runs(r)) {
            if *wl == Willing::Yes && !super::asks::costs_you(r) {
                let own = scene(w, id).cloned().and_then(|sc| recruit::run(w, &sc, r));
                let done = own.unwrap_or_else(|| self.parts.acting.run(w, him, r).done);
                if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                    for l in done {
                        sc.narrate(l);
                    }
                }
            }
        }
        // A move to a new spot he said yes to is his as much as yours, until
        // he says no to it.
        for (r, wl, _) in t.asked.iter().filter(|_| !in_group) {
            if let (super::terms::Request::Position(to), Them::Player(pid)) = (r, him) {
                match wl {
                    Willing::Yes => talks::agreed_to_move(w, pid, *to),
                    Willing::No => _ = talks::refused_move(w, pid, *to),
                    _ => {}
                }
            }
        }
        // An ask put to someone else in the room: his answer, and what he
        // agreed to that costs you nothing runs now (ear audit item 4).
        for (doer, r, wl) in &t.asked_of {
            let mut lines = vec![asked_of_words(&folk::plain(&channels::name(w, *doer)), wl)];
            if *wl == Willing::Yes && !super::asks::costs_you(r) {
                lines.extend(self.parts.acting.run(w, *doer, r).done);
            }
            if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                for l in lines {
                    sc.narrate(l);
                }
            }
        }
        let today = w.today;
        let m = &mut w.folk.live.persona;
        m.his_lies.extend(t.lies.iter().cloned());
        // What you told him about yours (personal talk, item 7). What he
        // tells you of his is kept once he has said it (talk direction lane
        // TD5, `store::tell`).
        for act in &self.said.reading.acts {
            if let Act::Opens(words) = act
                && !words.trim().is_empty()
            {
                store::share(m, him, today, true, 0, words.chars().take(160).collect());
            }
        }
        for act in &self.said.reading.acts {
            match act {
                Act::Confide(words) => m.secrets.push(Secret {
                    by: him,
                    yours: true,
                    to: him,
                    day: today,
                    words: words.clone(),
                    asked_quiet: false,
                    out: false,
                }),
                Act::KeepQuiet(_) => {
                    if let Some(x) = m.secrets.iter_mut().rev().find(|x| x.to == him && x.day == today) {
                        x.asked_quiet = true;
                    }
                }
                Act::Apology { .. } => store::treat(m, him, Treated::Apologised, today),
                Act::Request(_) => store::treat(m, him, Treated::Asked, today),
                _ => {}
            }
        }
        for (doer, _, _) in &t.asked_of {
            store::treat(m, *doer, Treated::Asked, today);
        }
        // Only a dodge the game counted (his own last line asked).
        if t.dodged {
            store::treat(m, him, Treated::Dodged, today);
        }
        // A stake you made, so one made again soon counts less.
        for h in t.hits.iter().filter(|h| h.hit.how == super::ear::How::Staked) {
            store::treat(m, h.hit.on, Treated::Staked, today);
        }
        if t.weighed.iter().any(|(_, x)| *x == Weighed::Lowball) {
            store::treat(m, him, Treated::Lowballed, today);
        }
        if hot {
            store::treat(m, him, Treated::Hot, today);
        }
        store::save_line(
            m,
            him,
            s.date,
            Line { you: self.said.words.clone(), reading: self.said.reading.clone(), his: String::new() },
        );
        store::advance(w, id, &room, t, &self.said, point);
        // The room's question this line answered is no longer open for the
        // men it reached, and a one-on-one that took up a question his room
        // left open closes it for him (group meetings GM2, item 3).
        if let Some(a) = t.crowd.as_ref().and_then(|c| c.answered.as_ref()) {
            super::floor::settle(w, a);
        }
        super::floor::heard(w, &t.hits);
        if (t.personal || t.closed)
            && let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == id)
        {
            o.personal |= t.personal;
            o.closed |= t.closed;
        }
        // A room: the men who walked out leave it, and what the line did
        // that gets out is kept (group meetings GM4, item 8). The men who
        // held back come to you when the meeting ends (item 7, `end`).
        if let Some(c) = &t.crowd {
            if !c.walked.is_empty()
                && let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == id)
            {
                o.room.present.retain(|p| !c.walked.contains(&p.who));
            }
            super::after_meeting::line(w, id, &self.said);
        }
        // The promises this line made stay "earlier in this talk" on his
        // card, out of his history with you, until the talk ends (item 5).
        let made_to = w.folk.promises.len();
        store::promised(w, id, (made_from..made_to).map(|k| k as u32));
        // The draft side's rooms (lane N5e): the interview clock, a press,
        // a GM's word, a family's answer for the file.
        super::draft::after_line(w, id, &self.said, t);
        // A check-in costs no talk hour (mentoring day lane CD2).
        if !w.folk.scenes.iter().any(|s| s.id == id && talks::is_check_in(s)) {
            talks::charge(w, t.minutes / 60.0);
        }
        // How you said it, kept (coach voice): every man in the room, your
        // building's grapevine and your own read; a complaint when it
        // comes to that. And pressure on a hurt man reaches the training
        // room.
        if let Some(mn) = self.said.reading.manner {
            super::manner::said(w, &room, mn, &t.manner);
        }
        super::manner::pressure(w, him, &self.said.reading);
        if t.ends.is_some() {
            end(w, id);
        }
    }
}

/// The dated reason a room's lines leave on each man in it
/// (`talks::room_mood`), named for the meeting: your first team meeting,
/// your team talk, a position room, the leaders. A man in someone else's
/// one-on-one keeps "a talk with you".
fn room_reason(s: &Scene, room: &Room) -> talks::Reason {
    use super::room::{Channel, Group};
    match room.channel {
        Channel::Group(Group::Team) if s.kind == SceneKind::TeamMeeting => talks::Reason::FirstMeeting,
        Channel::Group(Group::Team) => talks::Reason::TeamTalk,
        Channel::Group(Group::Position(_)) => talks::Reason::PositionRoom,
        Channel::Group(Group::Council) => talks::Reason::Leaders,
        _ => talks::Reason::Talk,
    }
}

/// Your answers to his counter, read into the acts the game already
/// weighs (talk replies item 3): a counter of yours is an offer, a yes to
/// his counter is your offer on his terms, a yes to his ask (no counter on
/// the table) is an offer of what he asked for when the game can give it,
/// and a no takes it off the table. Returns the acts to play, and an ask
/// of yours whose terms you took up (he does it, on those terms).
fn answers(w: &World, him: Them, open: &store::Open, reading: &Reading, t: &mut Turn) -> (Vec<Act>, Option<Request>) {
    let mut acts = Vec::new();
    let mut accepted = None;
    for a in &reading.acts {
        match a {
            Act::Answer(Reply::Counter(o)) => {
                t.answered = true;
                let mut o = o.clone();
                // A number named against his is on the deal he countered
                // ("How about 320?"); said beside an offer, the offer has it.
                if o.kind == DealKind::Promise && o.gives.iter().any(|g| matches!(g, Give::Money(_))) {
                    let on = open.counter.as_ref().and_then(|c| c.offer.as_ref()).map(|c| c.kind);
                    match on.filter(|_| !reading.acts.iter().any(|a| matches!(a, Act::Offer(_)))) {
                        Some(k) => o.kind = k,
                        None => o.gives.retain(|g| !matches!(g, Give::Money(_))),
                    }
                }
                acts.push(Act::Offer(o));
            }
            Act::Answer(Reply::Accept) => {
                t.answered = true;
                match (&open.counter, super::floor::on_table(open)) {
                    (Some(c), _) if c.request.is_some() && c.offer.is_none() => accepted = c.request.clone(),
                    (Some(c), _) => acts.push(Act::Offer(taken(w, him, c))),
                    // A yes to the room's question on the table (group
                    // meetings GM2): the room hears it, not one man's ask.
                    (None, Some(q)) => {
                        let q = super::floor::question(&q.words);
                        t.say.heard.push(format!("The room hears a yes to the question it asked: {q}"));
                        t.settled.push(format!("the coach said yes to the room's question: {q}"));
                    }
                    (None, None) => match his_ask_taken(w, him, open) {
                        Some(o) => acts.push(Act::Offer(o)),
                        None => {
                            t.replied = Some(true);
                            if let Some(k) = open.asking() {
                                t.say.heard.push(format!(
                                    "He hears a yes to what he asked: {}",
                                    super::wanting::want_words(k)
                                ));
                                t.settled.push(format!("the coach said yes to {}", super::wanting::want_words(k)));
                            } else {
                                // An ask only in his own words, none the game
                                // put on the table (talk direction item 25:
                                // "everyone" to "who's pulled from practice"):
                                // the coach's line is his answer to it.
                                t.settled.push(
                                    "the coach said yes to what you asked for on your last line: his line is his answer"
                                        .into(),
                                );
                            }
                        }
                    },
                }
            }
            Act::Answer(Reply::Refuse) => {
                t.answered = true;
                // A no to the room's question on the table (group meetings
                // GM2) is the room's to hear.
                if let (None, Some(q)) = (&open.counter, super::floor::on_table(open)) {
                    let q = super::floor::question(&q.words);
                    t.say.heard.push(format!("The room hears a no to the question it asked: {q}"));
                    t.settled.push(format!("the coach said no to the room's question: {q}"));
                    continue;
                }
                let what = match &open.counter {
                    Some(c) => c.asks.join(", "),
                    None => open.asking().map(|k| super::wanting::want_words(k).to_string()).unwrap_or_default(),
                };
                if open.counter.is_none() {
                    t.replied = Some(false);
                }
                if !what.is_empty() {
                    t.say.heard.push(format!("He turns down what you asked for: {what}"));
                    t.settled.push(format!("the coach turned down {what}"));
                } else if open.counter.is_none() {
                    // His ask only in his own words (talk direction item 25).
                    t.settled.push("the coach said no to what you asked for on your last line".into());
                }
            }
            x => acts.push(x.clone()),
        }
    }
    (acts, accepted)
}

/// His counter taken up: the offer he countered with what he asked for in
/// it (his number in place of yours, the rest added), or what he asked for
/// alone.
fn taken(w: &World, him: Them, c: &store::OnTable) -> Offer {
    let mut o = c.offer.clone().unwrap_or_default();
    for g in &c.gives {
        match g {
            Give::Money(_) => {
                o.gives.retain(|x| !matches!(x, Give::Money(_)));
                o.gives.push(g.clone());
            }
            Give::Years(_) => {
                o.gives.retain(|x| !matches!(x, Give::Years(_)));
                o.gives.push(g.clone());
            }
            _ if !o.gives.contains(g) => o.gives.push(g.clone()),
            _ => {}
        }
    }
    o.terms.extend(c.terms.iter().cloned());
    let asks = c.asks.join(", ");
    // His number or years in place of yours: your words name what you
    // offered, so the deal is said from its terms ("$980,000 a year, 2
    // years"), never "How does 800,000 sound, with $980,000 a year".
    let replaced = c.gives.iter().any(|g| matches!(g, Give::Money(_) | Give::Years(_)));
    if replaced {
        let mut parts: Vec<String> = o.gives.iter().map(Give::words).collect();
        parts.extend(o.terms.iter().map(|u| if u.season { crate::world::folk::terms::words(u) } else { u.words() }));
        parts.retain(|x| !x.is_empty());
        o.words = parts.join(", ");
        o.kind = super::deals::kind_of(w, him, &o);
        return o;
    }
    o.words = match (o.words.trim().is_empty(), asks.is_empty()) {
        (true, _) => asks,
        (false, true) => o.words.clone(),
        (false, false) => format!("{}, with {asks}", o.words.trim().trim_end_matches(['.', '?', '!'])),
    };
    o.kind = super::deals::kind_of(w, him, &o);
    o
}

/// A yes to the ask his last line raised, as an offer of what he asked for
/// when the game can give it (`office::asks::his_gives`: a raise, a title,
/// the play-calling for your own staff); None when it isn't a thing the
/// game can give.
/// Whether what he came into a one-on-one you called with, or his own
/// business in another talk you lead (`scene::hold_own`), comes up on this
/// line (talk direction lane TD3, item 6): at his moment, as his asks do,
/// or at once when it can't wait (an open case, trouble or his life when it
/// presses on him).
fn held_moment(
    w: &World,
    sc: &Scene,
    kept: &direction::Kept,
    leads: Option<lead::Leads>,
    floor: bool,
    wrap: bool,
    questioned: bool,
) -> bool {
    // A one-on-one's held point has a subject and can press; any other
    // talk's held business (a recruit's news and his first ask) is his to
    // raise at its moment, with no subject of its own.
    let topic = (sc.kind == SceneKind::OneOnOne).then(|| tp::Topic::of(sc.b));
    let on = topic.and_then(|t| direction::of_talk(t.subject()));
    let urgent = topic
        .and_then(|t| t.point())
        .and_then(|k| {
            let i = folk::person(w, sc.a as u32)?;
            claims::player(w, i).get(k).map(direction::point_urgent)
        })
        .unwrap_or(false);
    direction::moment(kept, leads, on, floor, wrap, questioned, urgent)
}

fn his_ask_taken(w: &World, him: Them, open: &store::Open) -> Option<Offer> {
    let k = open.asking()?;
    let gives = super::office::asks::his_gives(w, him, k);
    if gives.is_empty() {
        return None;
    }
    let mut o =
        Offer { words: gives.iter().map(Give::words).collect::<Vec<_>>().join(", "), gives, ..Offer::default() };
    o.kind = super::deals::kind_of(w, him, &o);
    Some(o)
}

/// His belief in a promise above which he takes your word, and below which
/// he doubts it out loud. Proposed, not confirmed.
pub const TAKES_WORD: f64 = 0.65;
pub const DOUBTS_WORD: f64 = 0.4;
/// His trust in you below which a man of that kind asks for it in writing.
/// Proposed, not confirmed.
pub const WRITING_TRUST: f32 = 0.35;

/// His take on a promise, from his belief in your word (talk replies item
/// 2): he takes it, takes it warily, or doubts it out loud, with the real
/// reason he doubts it (`why`, the part of his belief that holds it down
/// most, `folk::doubt`: before, the voice heard only "he'll believe it when
/// he sees it" and made a reason up); in writing only when his trust is
/// low and he's that kind of man (a professional who wants things on
/// paper, or a proud man you've let down before).
pub fn promise_take(w: &World, him: Them, what: &str, belief: f64, why: Option<String>) -> Vec<String> {
    let mut out = vec![match (belief >= TAKES_WORD, belief >= DOUBTS_WORD, why) {
        (true, ..) => format!("He takes your word on it: {what}."),
        (_, true, Some(why)) => format!("He takes it warily ({what}): {why}."),
        (_, true, None) => format!("He takes it warily ({what}): he hasn't seen you keep it yet."),
        (_, false, Some(why)) => format!("He doubts it ({what}), and says why: {why}."),
        (_, false, None) => format!("He doubts it ({what}), and says so."),
    }];
    let let_down =
        him.promise_to().is_some_and(|to| w.folk.promises.iter().any(|p| p.to == to && p.kept == Some(false)));
    let kind = z(w, him, Trait::Professionalism) > 0.5 || (let_down && z(w, him, Trait::Ego) > 0.3);
    if trust_of(w, him) < WRITING_TRUST && kind {
        out.push("He wants it in writing.".into());
    }
    out
}

/// A man's take on a promise: in his words, his belief, why he doubts it.
type Take = (String, f64, Option<String>);

/// One man's take on a promise said to a room he's in: the promise in his
/// words, his belief in it and why he doubts it, by the same parts as the
/// promise each man gets when it is logged (`apply`), so the room's take is
/// what the ledger holds. None when it has no home with him.
fn man_take(w: &World, x: Them, scene: u32, p: &PromiseRead, words: &str) -> Option<Take> {
    if p.fact.is_some() {
        let (c, d) = fact_draft(w, x, scene, p, words, true).ok()?;
        let shape = folk::parts::build(w, &c, &d).ok()?;
        let what = shape.plain.trim_start_matches("that ").to_string();
        return Some(match c.to {
            talks::PromiseTo::Player(_) => {
                let team = folk::Team::seat(w);
                (
                    what,
                    folk::parts::belief(w, c.to, team, &shape, d.written),
                    folk::parts::doubt(w, c.to, team, &shape, d.written),
                )
            }
            _ => {
                let trust = f64::from(trust_of(w, x));
                (what, folk::promise::belief_word(w, trust), folk::doubt::word(w, trust))
            }
        });
    }
    match promise_home(w, x, p)? {
        Home::Player(pid) => match talks::typed_belief(w, pid, p) {
            Some((k, b)) => {
                Some((talks::typed_words(w, pid, p).unwrap_or_else(|| k.words()), b, talks::typed_doubt(w, pid, p)))
            }
            None => {
                let i = folk::person(w, pid)?;
                Some((folk::plain(words), folk::promise::belief_plain(w, i), folk::doubt::plain(w, i)))
            }
        },
        Home::To(_, k) => {
            let trust = f64::from(trust_of(w, x));
            Some((k.words(), folk::promise::belief_word(w, trust), folk::doubt::word(w, trust)))
        }
    }
}

/// A promise said to a room (Cain 2026-12-13, item 6 of the promise
/// proposal): every man it covers (`floor::covers`, as `apply` logs it)
/// takes it on his own belief, and the room's take goes on the card for the
/// man who answers for them (`room_words`). One man named in the room takes
/// it as he would alone (`promise_take`). Returns the promise in words, the
/// answering man's if it covers him.
#[allow(clippy::too_many_arguments)]
fn room_take(
    w: &World,
    room: &Room,
    answered: Option<&super::floor::Answered>,
    him: Them,
    scene: u32,
    p: &PromiseRead,
    words: &str,
    t: &mut Turn,
) -> Option<String> {
    let mut p = p.clone();
    if p.kind != "ahead_of" {
        p.against = None;
    }
    let men: Vec<(Them, Take)> = super::floor::covers(w, room, answered, p.to, &p.kind, him)
        .into_iter()
        .filter_map(|x| man_take(w, x, scene, &p, words).map(|m| (x, m)))
        .collect();
    let what = men.iter().find(|m| m.0 == him).or(men.first()).map(|m| m.1.0.clone())?;
    if let [(x, (_, b, why))] = men.as_slice() {
        let mut lines = promise_take(w, *x, &what, *b, why.clone());
        if *x != him {
            let name = channels::name(w, *x);
            for l in lines.iter_mut() {
                if let Some(rest) = l.strip_prefix("He ") {
                    *l = format!("{name} {rest}");
                }
            }
        }
        t.say.released.extend(lines);
    } else {
        let takes: Vec<(f64, Option<String>)> = men.into_iter().map(|m| (m.1.1, m.1.2)).collect();
        t.say.released.push(room_words(&what, &takes));
    }
    Some(what)
}

/// The room's take on a promise from each man's belief and reason (Cain
/// 2026-12-13, item 6), on the bars a man takes your word at
/// (`TAKES_WORD`) and doubts it out loud (`DOUBTS_WORD`): all take it;
/// two in three or more take it, the rest holding back; half or more doubt
/// it; else the room takes it warily. The reason is the one heard most
/// among the men who hold back, the most doubtful man's on a tie, said as
/// one man's. Starts "They", so the man who answers says "We". The bands
/// are proposed, not confirmed.
pub fn room_words(what: &str, takes: &[(f64, Option<String>)]) -> String {
    let n = takes.len();
    let took = takes.iter().filter(|x| x.0 >= TAKES_WORD).count();
    let doubt = takes.iter().filter(|x| x.0 < DOUBTS_WORD).count();
    if took == n {
        return format!("They take your word on it: {what}.");
    }
    // The reason heard most among the men who hold back.
    let mut reasons: Vec<(&str, usize, f64)> = Vec::new();
    for (b, why) in takes.iter().filter(|x| x.0 < TAKES_WORD) {
        let Some(why) = why else { continue };
        match reasons.iter_mut().find(|r| r.0 == why.as_str()) {
            Some(r) => {
                r.1 += 1;
                r.2 = r.2.min(*b);
            }
            None => reasons.push((why.as_str(), 1, *b)),
        }
    }
    let top = reasons.iter().max_by(|a, b| a.1.cmp(&b.1).then(b.2.same_cmp(&a.2)));
    let why = match top {
        Some((why, 1, _)) => format!("; one of them says {why}"),
        Some((why, 2, _)) => format!("; one of them says {why}, and one more feels the same"),
        Some((why, k, _)) => format!("; one of them says {why}, and {} more feel the same", k - 1),
        None => String::new(),
    };
    let held = n - took;
    if took * 3 >= n * 2 {
        let hold = if held == 1 { "holds" } else { "hold" };
        format!("They mostly take your word on it ({what}), but {held} of the {n} {hold} back{why}.")
    } else if doubt * 2 >= n {
        format!("They doubt it ({what}): {doubt} of the {n} don't buy it{why}.")
    } else if took == 0 {
        format!("They take it warily ({what}): none of the {n} take your word yet, they want to see it first{why}.")
    } else {
        format!(
            "They take it warily ({what}): only {took} of the {n} take your word, the rest want to see it first{why}."
        )
    }
}

/// His answer to a promise he holds from you, said again (2026-12-12): he
/// has heard it, and his belief is where it was.
pub fn promise_again(what: &str, belief: f64) -> Vec<String> {
    vec![if belief >= TAKES_WORD {
        format!("You've told him that before ({what}): he took your word then and still does.")
    } else if belief >= DOUBTS_WORD {
        format!(
            "You've told him that before ({what}): saying it again doesn't change it, he'll believe it when he sees it."
        )
    } else {
        format!("You've told him that before ({what}), and he still doubts it: saying it again won't change his mind.")
    }]
}

/// What a line's claims and decisions say against where he stands with you
/// (talk replies item 6): a start or his place against a word that drops
/// him or a bench, a role against a bench or a cut, a position against a
/// move, any of them against telling him he has no future here.
struct Against {
    dropped: bool,
    gone: bool,
    benched: bool,
    moved: Vec<u8>,
}

impl Against {
    fn read(w: &World, i: usize, acts: &[Act], facts: &[Stated]) -> Against {
        use super::terms::Decision;
        use crate::world::folk::future::Word;
        let id = w.people[i].player.id;
        let decided = |d: Decision| acts.iter().any(|a| matches!(a, Act::Decision(x) if *x == d));
        Against {
            dropped: facts.iter().any(|f| {
                f.kind == "depth_rank" && f.about.is_none_or(|a| a == id) && claims::truth::demotion(&f.value)
            }),
            gone: decided(Decision::Cut)
                || decided(Decision::Traded)
                || acts.iter().any(|a| matches!(a, Act::Future { word, .. } if *word != Word::Backed)),
            benched: decided(Decision::Benched) || decided(Decision::Redshirt),
            moved: acts
                .iter()
                .filter_map(|a| match a {
                    Act::Decision(Decision::PositionMoved(p)) => Some(*p),
                    _ => None,
                })
                // Making a move he wants goes back on nothing.
                .filter(|p| !talks::his_move(w, id, *p))
                .collect(),
        }
    }

    /// Whether the line goes back on what you told him he'd get.
    fn undoes(&self, kind: talks::PromiseKind) -> bool {
        use crate::world::folk::talks::PromiseKind;
        let Against { dropped, gone, benched, ref moved } = *self;
        match kind {
            PromiseKind::Start | PromiseKind::Join(0) | PromiseKind::Place(0) => gone || benched || dropped,
            PromiseKind::Place(_) => gone || dropped,
            PromiseKind::Snaps | PromiseKind::Touches | PromiseKind::Join(_) | PromiseKind::Usage => gone || benched,
            PromiseKind::Position(pos) | PromiseKind::Move(pos) => gone || moved.iter().any(|m| *m != pos),
            PromiseKind::Captain => gone,
            _ => false,
        }
    }
}

/// The open plans you told your player that a line changes.
fn plans_changed(w: &World, i: usize, x: &Against) -> Vec<u32> {
    let id = w.people[i].player.id;
    w.folk
        .plans
        .iter()
        .enumerate()
        .filter(|(_, p)| p.to == id && p.end.is_none())
        .filter(|(_, p)| p.what.as_deref().is_some_and(|q| x.undoes(q.kind)))
        .map(|(k, _)| k as u32)
        .collect()
}

/// The open plans a line to your player changes, from its reading alone
/// (the mind's route: `live_talk::mind::player` reads your quoted plan).
pub fn plans_undone(w: &World, id: u32, r: &Reading) -> Vec<u32> {
    let Some(i) = folk::person(w, id) else { return Vec::new() };
    let facts: Vec<Stated> =
        r.acts.iter().filter_map(|a| if let Act::Claim(f) = a { Some(f.clone()) } else { None }).collect();
    plans_changed(w, i, &Against::read(w, i, &r.acts, &facts))
}

/// The open promises to your player that a line goes back on.
fn contradicted(w: &World, i: usize, x: &Against) -> Vec<u32> {
    use crate::world::folk::talks::PromiseTo;
    let id = w.people[i].player.id;
    w.folk
        .promises
        .iter()
        .enumerate()
        .filter(|(_, p)| p.to == PromiseTo::Player(id) && p.kept.is_none())
        .filter(|(_, p)| x.undoes(p.kind))
        .map(|(k, _)| k as u32)
        .collect()
}

/// What this line settled, for the talk's settled list (talk replies item
/// 11), in his terms.
fn settle_words(w: &World, him: Them, t: &mut Turn) {
    let mut out: Vec<String> = Vec::new();
    for (o, wd) in &t.weighed {
        let what = folk::plain(&o.words);
        match wd {
            Weighed::Yes => out.push(format!("the coach offered \"{what}\" and you'd take it (done once he confirms)")),
            Weighed::Counter(c) => {
                out.push(format!("still open: the coach offered \"{what}\"; you countered: {}", c.asks.join(", ")))
            }
            Weighed::Later(d) => out.push(format!(
                "still open: the coach offered \"{what}\"; you answer by {}",
                crate::calendar::date_words(*d)
            )),
            Weighed::Lowball => out.push(format!("you turned down \"{what}\" as a lowball")),
            Weighed::No => out.push(format!("you turned down \"{what}\"")),
        }
    }
    for (r, wl, _) in &t.asked {
        let what = super::asks::request_words(r);
        match wl {
            Willing::Yes => out.push(format!("agreed: you'll {what}")),
            Willing::If(c) => out.push(format!("still open: you'd {what} if you get {}", c.asks.join(", "))),
            Willing::Later(d) => {
                out.push(format!("still open: you'll say by {} whether you'll {what}", crate::calendar::date_words(*d)))
            }
            Willing::No => out.push(format!("you said no: you won't {what}")),
        }
    }
    for c in &t.confirm {
        if let Confirm::Decision(d) = c {
            out.push(format!("the coach told you: {}", channels::decision_to(*d, him)));
        }
    }
    // His own asks are on the card's "already asked" list, not here: an
    // answered one stayed "still open" all talk.
    let _ = w;
    // The voice reads this list as his own: "promised" and the rest are
    // already in the second person where they name him.
    t.settled.extend(out);
}

/// Words in a question that ask for his number. Proposed, not confirmed.
const NUMBER_WORDS: [&str; 8] = ["ballpark", "number", "money", "salary", "pay", "million", "figure", "contract"];

/// A man most cagey about naming his number: greedy and cool with people,
/// or one who barely trusts you. Proposed, not confirmed.
pub const CAGEY: f64 = 0.35;

/// His number for the job you're hiring him for, when your question asks
/// for it (talk replies item 4): his ask said plainly, or by a cagey man a
/// floor ("not under") or a range. None for anyone else or any other
/// question.
fn his_number(w: &World, him: Them, topic: Topic, act: &Act) -> Option<String> {
    let Them::Coach(c) = him else { return None };
    if super::office::asks::on_your_staff(w, c) {
        return None;
    }
    let role = super::office::deals::role_for(w, c)?;
    let Act::Question { words, .. } = act else { return None };
    // "ball-park" and "ball park" are a ballpark too (Cain's own spelling).
    let low = words.to_lowercase().replace(['-', ' '], "");
    let asks_money = matches!(topic, Topic::Money | Topic::Market)
        || (matches!(topic, Topic::Wants | Topic::Job | Topic::Nothing)
            && NUMBER_WORDS.iter().any(|x| low.contains(x)));
    if !asks_money {
        return None;
    }
    if let Some(folk::Team::High(_)) = folk::Team::seat(w) {
        return Some(format!(
            "The district sets the pay, and he knows it: about {} a year for this job.",
            super::terms::money_words(folk::hiring::ask(w, c, role))
        ));
    }
    // One number for the whole talk (`hiring::number`): the one he last
    // named, which he stands by, else where his haggling opens.
    let (ask, named) = folk::hiring::number(w, c, role);
    let words = super::terms::money_words;
    if named {
        return Some(format!("He gives you the number he already named: {} a year.", words(ask)));
    }
    let m = super::makeup::makeup(w, him);
    let cagey = 0.5 * super::makeup::Makeup::z(m.greed) - 0.5 * super::makeup::Makeup::z(m.warmth)
        + if trust_of(w, him) < 0.3 { 0.3 } else { 0.0 };
    Some(if cagey >= CAGEY {
        // A floor is never over the number he'd open at.
        let floor = (folk::hiring::pay_now(w, c) * 1.05).max(ask * 0.9).min(ask);
        if super::makeup::Makeup::z(m.ego) > 0.2 {
            format!("He won't give you an exact number, but he gives you his floor: not under {} a year.", words(floor))
        } else {
            format!(
                "He gives you a range, not a number: somewhere between {} and {} a year.",
                words(ask * 0.95),
                words(ask * 1.1)
            )
        }
    } else {
        format!("He names his own price, what he would want: {} a year.", words(ask))
    })
}

/// The man across in your one-on-one, when he's your player: his index.
fn yours_across(w: &World, him: Them, s: Option<&Scene>) -> Option<usize> {
    let Them::Player(pid) = him else { return None };
    s.filter(|s| s.kind == SceneKind::OneOnOne)?;
    folk::person(w, pid)
}

/// The promise a change names (the card's tag, else the one that slipped,
/// else the latest open one) and the answer it is.
fn amended(w: &World, i: usize, a: &super::ear::Amend) -> Option<(usize, talks::PAct, Option<f32>)> {
    let pid = w.people[i].player.id;
    let to = talks::PromiseTo::Player(pid);
    let k = a
        .promise
        .map(|k| k as usize)
        .filter(|&k| w.folk.promises.get(k).is_some_and(|p| p.to == to && p.kept.is_none()))
        .or_else(|| talks::slipped(w, pid))
        .or_else(|| folk::promise::fresh(w, pid))?;
    let (pa, bar) = talks::amend_act(w, i, k, a)?;
    Some((k, pa, bar))
}

/// What a change to a promise is, for the voice.
fn amend_words(a: talks::PAct) -> &'static str {
    use talks::PAct as P;
    match a {
        P::TakeBack => "You take back your promise to him.",
        P::Real => "You tell him the real reason: your promise ends there.",
        P::Writing => "You put your promise in writing.",
        P::NewDate | P::Week4 | P::Midseason | P::NextSeason => "Your promise to him has a new date.",
        _ => "Your promise to him has a condition on it now.",
    }
}

/// Makes the line's promise changes and your word on his future real: the
/// outcome lines. Changes run from the last promise back, so one taken
/// back doesn't move the others.
fn rework_and_future(w: &mut World, i: usize, t: &Turn) -> Vec<String> {
    let to = talks::PromiseTo::Player(w.people[i].player.id);
    let name = w.people[i].name.clone();
    let mut out = Vec::new();
    let mut rw = t.reworked.clone();
    rw.sort_by_key(|a| std::cmp::Reverse(a.0));
    rw.dedup_by_key(|x| x.0);
    for (k, a, bar) in rw {
        let k = k as usize;
        if !w.folk.promises.get(k).is_some_and(|p| p.to == to && p.kept.is_none()) {
            continue;
        }
        let words = w.folk.promises[k].words();
        let r = talks::rework(w, i, k, a, bar);
        out.extend(r.outcome);
        if r.gone && a == talks::PAct::TakeBack {
            out.push(format!("You took back your promise to {name}: {words}."));
        } else if r.gone {
            out.push(format!("Your promise to {name} ends: {words}."));
        } else {
            out.push(format!("Your promise to {name} changed: {words}."));
        }
    }
    for plan in &t.future {
        out.extend(folk::future::run(w, i, plan));
    }
    out
}

/// His loyalty to the man a question is about, 0-1: their tie.
fn loyalty(w: &World, him: Them, about: Option<Them>) -> f64 {
    let (Them::Player(a), Some(Them::Player(b))) = (him, about) else { return 0.0 };
    if a == b {
        return 0.0;
    }
    w.folk.ties.of_id(a).filter(|t| t.a == b || t.b == b).map(|t| f64::from(t.strength) / 100.0).fold(0.0, f64::max)
}

/// Whether you said this line before in the talk, in the same words
/// (letters only, case aside). Your line enters the scene after the turn.
fn said_before(s: Option<&Scene>, words: &str) -> bool {
    let norm = |x: &str| x.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect::<String>();
    let now = norm(words);
    !now.is_empty() && s.is_some_and(|s| s.lines.iter().any(|l| l.by == 1 && norm(&l.text) == now))
}

/// A question's topic.
fn act_topic(a: &Act) -> Topic {
    match a {
        Act::Question { topic, .. } => *topic,
        _ => Topic::Nothing,
    }
}

/// You already know of a trouble at home of his: he told you, or it's on
/// his sheet as known to you. Asking after it is caring, not prying.
fn knows_trouble(w: &World, him: Them) -> bool {
    let Them::Player(id) = him else { return false };
    let today = w.today;
    if w.folk.life.events.iter().any(|e| e.id == id && e.told && e.date.days_to(today) < 365) {
        return true;
    }
    folk::person(w, id).is_some_and(|i| claims::player(w, i).points.iter().any(|p| p.known && p.kind.is_life()))
}

/// His answer to a question about his life (personal talk): what he tells
/// you at his layer, a kind question landing on his life when he told you
/// something new, a small cost when you ask again what he already told
/// you. True when he answered something.
#[allow(clippy::too_many_arguments)]
fn home_turn(
    w: &World,
    him: Them,
    words: &str,
    asked: bool,
    same: bool,
    open: &store::Open,
    wants: &[Want],
    heard: &[super::ear::Hit],
    t: &mut Turn,
) -> bool {
    let mut told = store::told_keys(w, him);
    let mut recent = store::told_since(w, him, super::home::AGAIN_DAYS);
    let mine = t.say.could.iter().filter(|x| x.who == him).map(|x| x.key);
    told.extend(mine.clone());
    recent.extend(mine);
    // A feeling an earlier line left opens or closes him (talk direction
    // lane TD4): glad or touched he tells a little more, hurt or angry less.
    let lift = open.felt.as_ref().filter(|f| f.who == him).map_or(0.0, |f| f.lift(open.lines));
    let q = super::home::Asked { told: &told, recent: &recent, asked, same, closed: open.closed || t.closed, lift };
    let a = super::home::answer(w, him, words, q);
    t.say.released.extend(a.released);
    if a.again {
        // He told you that already: you weren't listening.
        t.hits.push(Sized {
            hit: super::ear::Hit { on: him, item: Item::Life, how: super::ear::How::Doubted },
            trust: -super::home::ASKED_AGAIN,
            mood: 0.0,
            faded: false,
        });
        return false;
    }
    if !a.new.is_empty() {
        t.personal = true;
        // A kind question at his layer lands on his life, once a line (the
        // ear may have heard it too).
        let ear_has = heard.iter().any(|h| h.on == him && matches!(h.item, Item::Life | Item::Family));
        let hit = super::ear::Hit { on: him, item: Item::Life, how: super::ear::How::Reassured };
        if !ear_has && let Some(sz) = hits::size(w, &hit, wants, open) {
            t.hits.push(sz);
        }
        // His to pick from: kept as told once he says them (talk
        // direction lane TD5, `store::tell`).
        t.say.most = t.say.most.saturating_add(a.most.min(255) as u8);
        t.say.could.extend(a.new.into_iter().map(|(key, words)| super::ear::Could { who: him, key, words }));
    }
    true
}

/// The players a line names: whom it asks about, claims about, asks to
/// keep quiet, brings in or sends out.
fn named_players(acts: &[Act]) -> Vec<u32> {
    let mut v = Vec::new();
    for a in acts {
        let id = match a {
            Act::Question { about: Some(Them::Player(x)), .. }
            | Act::KeepQuiet(Some(Them::Player(x)))
            | Act::BringIn(Them::Player(x))
            | Act::AskToLeave(Them::Player(x)) => Some(*x),
            Act::Claim(st) => st.about,
            _ => None,
        };
        if let Some(x) = id.filter(|x| !v.contains(x)) {
            v.push(x);
        }
    }
    v
}

/// His answer about his own life when nothing's stored on it: no news.
/// `yours`: said to one who answers for someone else, whose card reads
/// "he" as the one they speak for (a parent on their son's call, lane
/// WA2), so it is told to them.
pub fn own_nothing(topic: Topic, yours: bool) -> Option<&'static str> {
    Some(match (topic, yours) {
        (Topic::Life, false) => "Nothing new at home to tell: his family is doing fine",
        (Topic::Life, true) => "Nothing new at home to tell: your family is doing fine",
        (Topic::Mood, false) => "He's doing all right; nothing in particular on his mind",
        (Topic::Mood, true) => "You're doing all right; nothing in particular on your mind",
        (Topic::Injury, false) => "He feels fine; nothing's bothering him",
        (Topic::Injury, true) => "You feel fine; nothing's bothering you",
        (Topic::Wants | Topic::Portal | Topic::Grades | Topic::Effort, _) => "Nothing new there to tell",
        _ => return None,
    })
}

/// A want heavy enough that he raises it himself. Proposed, not confirmed.
pub const ASK_WEIGHT: f32 = 0.22;

/// A want he raises when you give him the floor ("any questions?").
/// Proposed, not confirmed.
pub const OPEN_FLOOR_ASK: f32 = 0.1;

/// The questions about a want of his.
fn want_topics(k: WantKind) -> &'static [Topic] {
    match k {
        WantKind::Security => &[Topic::Job],
        WantKind::Goals => &[Topic::Goals],
        WantKind::Money | WantKind::Fee => &[Topic::Money, Topic::Market],
        WantKind::Career => &[Topic::Jobs, Topic::Job],
        WantKind::Role => &[Topic::Wants, Topic::Job],
        WantKind::Draft => &[Topic::Market, Topic::ScoutFile],
        WantKind::Players => &[Topic::Recruiting],
        WantKind::Scholarship => &[Topic::Money, Topic::Market],
        _ => &[],
    }
}

/// The answer of a man you asked by name in front of the man across, as
/// the scene shows it (ear audit item 4). His terms are his to raise with
/// you himself, never the man across's counter.
pub fn asked_of_words(name: &str, wl: &Willing) -> String {
    match wl {
        Willing::Yes => format!("{name} will do it."),
        Willing::If(_) => format!("{name} wants something back for that first."),
        Willing::Later(d) => format!("{name} will let you know by {}.", crate::calendar::date_words(*d)),
        Willing::No => format!("{name} won't do that."),
    }
}

/// You already asked him about this want, in this line or earlier in the
/// talk ("convince me to keep you" to a coach whose job is on the line):
/// he answers it and doesn't ask it back ("How safe is my place here,
/// anyway?", the talks audit of 2026-11-16).
fn asked_about(reading: &Reading, open: &store::Open, k: WantKind) -> bool {
    let topics = want_topics(k);
    let now =
        reading.acts.iter().any(|a| matches!(a, Act::Question { topic, about: None, .. } if topics.contains(topic)));
    now || topics.iter().any(|t| open.asked_before(*t, None))
}

/// What he asks about a want of his.
fn ask_topic(k: WantKind) -> Option<Topic> {
    Some(match k {
        WantKind::Role | WantKind::Development | WantKind::Scheme => Topic::Football,
        WantKind::Money | WantKind::Security | WantKind::Fee | WantKind::Club => Topic::Market,
        WantKind::Career => Topic::Jobs,
        WantKind::Goals => Topic::Goals,
        WantKind::Draft => Topic::Market,
        WantKind::Scholarship => Topic::Money,
        _ => return None,
    })
}

/// His ask in words by who he is: your boss sets the goals you're judged
/// on, so he goes through them and asks how you'll meet them; anyone else
/// asks as `ask_words` says (Cain 2026-11-16: the athletic director asked
/// the coach what he'd be judged on).
pub fn ask_words_of(w: &World, him: Them, k: WantKind) -> String {
    // Your boss sets the goals and judges you on them: the question a real
    // athletic director asks across that desk is what you need from him to
    // get there, once, never what you're judged on or "show me how" after
    // every line (Cain 2026-11-16, the goals meeting).
    if k == WantKind::Goals && super::makeup::kind(w, him) == super::wants::Kind::Boss {
        return "he asks what you need from him to get there".into();
    }
    // A candidate asks about the job he's up for (talk direction item 12):
    // what it pays, who calls the plays, what a move means for his family.
    if let Some(x) = job::of_them(w, him).and_then(|j| j.ask(k)) {
        return x;
    }
    // Someone you're seeing asks as herself (coach life lane CL3).
    if let Some(x) = crate::world::folk::dating::her_of(w, him) {
        let she = crate::world::folk::your_people::she_he(x.her.she);
        let her = crate::world::folk::your_people::her_his(x.her.she);
        return match k {
            WantKind::Time => format!("{she} asks when {she}'ll see you next"),
            WantKind::Place => format!("{she} asks whether you see yourself staying here"),
            WantKind::Career => format!("{she} asks how {her} own work fits with your hours"),
            _ => format!("{she} asks where this is going"),
        };
    }
    ask_words(k)
}

/// His ask in words, for the voice (`HisAsk.asks`).
pub fn ask_words(k: WantKind) -> String {
    match k {
        WantKind::Role => "he asks where he stands and what it takes to play more",
        WantKind::Money => "he asks about his money",
        WantKind::Security => "he asks how safe his place here is",
        WantKind::Winning => "he asks if this team can win now",
        WantKind::Place => "he asks about getting home more",
        WantKind::Development => "he asks what you'll do to get him to the next level",
        WantKind::Academics => "he asks about his classes and his degree",
        WantKind::Name => "he asks how the team is seen",
        WantKind::Loyalty => "he asks if you're staying",
        WantKind::Family => "he asks about his family's place in this",
        WantKind::Friends => "he asks about a friend on the team",
        WantKind::Fee => "he asks about the fee",
        WantKind::Career => "he asks about his own next step",
        WantKind::Scheme => "he asks about his say in the scheme",
        WantKind::Club => "he asks about the club's plans",
        WantKind::Goals => "he asks what you're being judged on",
        WantKind::Booster(_) => "he asks what his money is buying",
        WantKind::Kids => "he asks what this means for his kids",
        WantKind::Draft => "he asks what you're hearing about him from the NFL scouts",
        WantKind::Players => "he asks whether his best players would be recruited as part of the hire",
        WantKind::Time => "he asks when he'll see you next",
        WantKind::Scholarship => "he works up to asking, carefully, what it would take to be put on scholarship",
    }
    .into()
}

/// Ends the talk: a one-on-one ends the way its chip does
/// (`talks::finish_talk`: his mood lands, the points made are kept).
pub fn end(w: &mut World, id: u32) {
    let Some(k) = w.folk.scenes.iter().position(|s| s.id == id) else { return };
    let mut s = w.folk.scenes[k].clone();
    if s.done {
        return;
    }
    // A meeting of your players that carries out of the room (group
    // meetings GM4): everyone who held back comes to you or goes to his
    // position coach (item 7), before the summary names who's coming.
    let carries = super::after_meeting::carries(&s)
        && store::open(w, id).is_some_and(|o| o.lines > 0 && super::crowd::plays(&o.room));
    if carries {
        super::after_meeting::held(w, id);
    }
    // A room's summary, however the meeting ends (group meetings GM1): read
    // from its talk before the talk closes.
    let mut summary: Vec<String> = store::open(w, id)
        .filter(|o| o.lines > 0 && super::crowd::plays(&o.room) && super::gameday::group::is_group(&s))
        .map(|o| super::crowd::summary(w, o))
        .unwrap_or_default();
    // The room's questions you left open stay with the men who share them
    // (group meetings GM2, item 3).
    if let Some(o) = store::open(w, id).filter(|o| super::crowd::plays(&o.room)).cloned() {
        super::floor::leave(w, &o);
    }
    // The lean, the word and the men who weren't there (GM4, items 6, 8
    // and 9).
    if carries {
        summary.extend(super::after_meeting::typed(w, id, &s));
    }
    // A talk a donor's own mind played (lane MT1): his trust and his
    // warmth toward you move once, to where he says he stands, and the
    // meeting closes as it would.
    if s.kind != SceneKind::OneOnOne
        && super::mind_donor::ran(w, id)
        && let Some(him) = super::office::across(w, &s)
    {
        super::mind_donor::finish(w, id, him);
    }
    match Facet::of(&s) {
        // A talk his own mind played (lane MT2): trust and mood move once,
        // to where he says he stands, never by the old per-line sums.
        _ if s.kind == SceneKind::OneOnOne && super::mind_player::ran(w, id) => {
            let pid = s.a as u32;
            super::mind_player::finish(w, &mut s, pid);
        }
        _ if s.kind == SceneKind::OneOnOne => {
            let pid = s.a as u32;
            // Something personal landed: one more week of contact with you
            // (personal talk, item 8).
            if store::open(w, id).is_some_and(|o| o.personal) {
                folk::bonds::personal(w, pid);
            }
            talks::finish_talk(w, &mut s, pid);
        }
        Facet::Recruit => recruit::end(w, &mut s),
        Facet::HsCall => hs_call::end(w, &mut s),
        // A built staff or boss meeting (lane N5c) or one of the older
        // meetings: a goodbye ends it with no cost, what you didn't argue
        // stands, and a decision the talk didn't settle stays as the
        // meeting's own picks with the talk over (`wrap`).
        Facet::Other if wrap::kept_open(s.kind) => {
            wrap::close(w, id);
            if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                sc.outcome.extend(summary);
            }
            return;
        }
        Facet::Other => {
            if !super::draft::end(w, &mut s) {
                s.end();
            }
        }
    }
    s.outcome.extend(summary);
    w.folk.scenes[k] = s;
    store::close(w, id);
}

/// His reply as the voice said it (or the fallback), on the scene and the
/// saved talk; a detail the voice added goes in his notebook (question 5).
/// `by` is who answered the line (`Turn.speaker`) when it isn't him: his
/// parents doing the talking, his agent on the money.
pub fn reply(w: &mut World, id: u32, words: &str, by: Option<Them>, tell: Option<String>, colour: Option<String>) {
    let Some(s) = scene(w, id).cloned() else { return };
    let room = store::room(w, id).unwrap_or_else(|| channels::room_for(w, &s));
    let Some(him) = across(&room) else { return };
    // The one who answered speaks the line, under his own name (the talks
    // audit, 2026-11-16: his parent's answers showed under the kid's name,
    // and the voice wrote "Andrew's parent:" into the line to say who).
    let by = by.filter(|x| *x != him && room.present.iter().any(|p| p.who == *x));
    let words = unlabel(w, &room, words);
    let name = channels::name(w, by.unwrap_or(him));
    if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
        // Your read shows when it catches something new: "He gives you
        // nothing either way." stood under every reply of a talk with a DT
        // (Cain 2026-11-16).
        let shown = sc.lines.iter().rev().filter(|l| l.by == 2).find_map(|l| l.tell.clone());
        let tell = tell.filter(|x| shown.as_ref() != Some(x));
        // A talk that ended on this line still shows his last words.
        match by {
            Some(_) => sc.other(&name, words.clone()),
            None => sc.them(&name, words.clone(), tell),
        }
    }
    let today = w.today;
    let m = &mut w.folk.live.persona;
    store::his_words(m, by.unwrap_or(him), s.date, &words);
    if let Some(c) = colour {
        store::note(m, him, today, c);
    }
}

/// A line without the names the voice put in front of anyone's words
/// ("Andrew's parent: What we'd like to know..."): the screen shows who
/// speaks.
pub fn unlabel(w: &World, room: &Room, words: &str) -> String {
    let mut out = words.to_string();
    let mut cut = false;
    for p in &room.present {
        let label = format!("{}:", channels::name(w, p.who));
        while let Some(k) = out.find(&label) {
            out.replace_range(k..k + label.len(), "");
            cut = true;
        }
    }
    if cut { out.split_whitespace().collect::<Vec<_>>().join(" ") } else { out }
}

/// The voice's turn as words: everything it may say (`Say`), and his asks.
pub fn say_of(t: &Turn) -> (Say, Vec<String>) {
    let mut asks: Vec<String> = t.his_asks.iter().flat_map(|a| a.asks.iter().cloned()).collect();
    if let Some(c) = &t.counter {
        asks.extend(c.asks.iter().cloned());
    }
    (t.say.clone(), asks)
}

/// A want a hit was on, by its place in his list.
pub fn want_at(wants: &[Want], k: u8) -> Option<&Want> {
    wants.get(k as usize)
}

/// What the hidden-lie store gets when he lies (N1 fills `Told.lie`); kept
/// here so the type is used the same way everywhere.
pub fn lie(by: Them, topic: Topic, words: &str, said: crate::calendar::Date) -> HisLie {
    HisLie { by, topic, about: None, said, shows: None, words: words.to_string(), caught: false }
}

/// Who sits where, for the cards: the man across first.
pub fn seat_of(room: &Room, who: Them) -> Option<Seat> {
    room.present.iter().find(|p| p.who == who).map(|p| p.seat)
}

/// Where a typed promise is kept: a player's own (P1), or P1's promise to
/// someone else of a kind the world judges for him.
pub enum Home {
    /// A player, or a parent's son: P1's typed promise to him.
    Player(u32),
    /// Someone in your building: a stay (you won't leave for another job)
    /// to a coach on your staff or your boss, a raise to a coach on your
    /// staff.
    To(talks::PromiseTo, talks::PromiseKind),
}

/// Where a promise has a home, or None: before this a typed promise to
/// anyone but a player was dropped (Cain 2026-11-16).
pub fn promise_home(w: &World, him: Them, p: &PromiseRead) -> Option<Home> {
    use super::wants::Kind;
    match him {
        Them::Player(pid) => Some(Home::Player(pid)),
        // A promise to his family is about the son (the parent call's chip
        // carries one): P1 keeps it with him.
        Them::Kin(pid, _) => Some(Home::Player(pid)),
        // A coach on your staff: a stay, or a raise or a title.
        Them::Coach(c) if super::makeup::kind(w, him) == Kind::Staff => {
            talks::coach_kind(&p.kind).map(|k| Home::To(talks::PromiseTo::Coach(c), k))
        }
        Them::Cast(r, n) if p.kind == "stay" && super::makeup::kind(w, him) == Kind::Boss => {
            Some(Home::To(talks::PromiseTo::Cast(r, n), talks::PromiseKind::Stay))
        }
        _ => None,
    }
}

/// Who hears a promise in your own words said to `x` in a talk (custom
/// promises lane PW2): a player (his family too when they're in the room or
/// on the call), a parent about the son, or a coach.
fn fact_ctx(w: &World, x: Them, scene: u32) -> Option<folk::parts::Ctx> {
    use folk::parts::Ctx;
    use talks::PromiseTo;
    match x {
        Them::Player(pid) => Some(
            Ctx::of_scene(w, scene)
                .filter(|c| c.to == PromiseTo::Player(pid))
                .unwrap_or(Ctx { to: PromiseTo::Player(pid), family: false }),
        ),
        Them::Kin(pid, _) => Some(Ctx { to: PromiseTo::Player(pid), family: true }),
        Them::Coach(c) => Some(Ctx { to: PromiseTo::Coach(c), family: false }),
        _ => None,
    }
}

/// A promise in your own words heard in a talk, as the builder's draft, or
/// why the game can't hold you to it, in words for "Heard as"
/// (`parts::heard::draft`). Said in a room, it's said in public.
pub fn fact_draft(
    w: &World,
    x: Them,
    scene: u32,
    p: &PromiseRead,
    words: &str,
    public: bool,
) -> Result<(folk::parts::Ctx, folk::parts::Draft), String> {
    let f = p.fact.as_ref().ok_or("no fact")?;
    if f.key == folk::parts::heard::NO_FACT {
        return Err(folk::parts::heard::missing_words(&folk::parts::heard::label(&f.missing)));
    }
    let c = fact_ctx(w, x, scene)
        .ok_or_else(|| "a promise in your own words is made to a player, his family or your staff".to_string())?;
    folk::parts::heard::draft(w, &c, f, words, public).map(|d| (c, d))
}

/// Makes a promise in your own words heard in a talk (`parts::make`), with
/// its line on the scene's outcome in a one-on-one.
fn make_fact(w: &mut World, scene: u32, x: Them, p: &PromiseRead, words: &str, public: bool) {
    let Ok((c, d)) = fact_draft(w, x, scene, p, words, public) else { return };
    // Said again to him alone, it is the promise he holds (`parts::repeat`).
    if !public && folk::parts::build(w, &c, &d).is_ok_and(|s| folk::parts::repeat(w, &c, &s).is_some()) {
        return;
    }
    let Ok(k) = folk::parts::make(w, &c, &d) else { return };
    if p.condition == "work" {
        folk::parts::hang_on_work(w, k);
    }
    // Said in a room it's one to each man it covers, and the meeting's
    // summary says it once, to them (`crowd::summary`).
    if public {
        return;
    }
    let plain = w.folk.promises[k].shape.as_deref().map(|s| s.plain.clone()).unwrap_or_default();
    if let Some(sc) = w.folk.scenes.iter_mut().find(|s| s.id == scene) {
        sc.outcome.push(format!("You gave your word {plain}. It's on your promises ledger."));
    }
}

/// Words that put an ask to you now, with no question mark: "tell me
/// where I stand", "I need an answer".
const ASK_NOW: [&str; 12] = [
    "tell me",
    "let me know",
    "i'd like to know",
    "i want to know",
    "i need to know",
    "i'd like to hear",
    "i want to hear",
    "i need to hear",
    "answer me",
    "an answer",
    "waiting on you",
    "be straight with me",
];

/// Whether the man's last line in the scene asked you something now: a
/// question, or words that put it to you ("tell me where I stand"). An
/// ask he said he'd take up later ("once the staff is set I'd like to
/// talk about where I fit in") asks nothing yet.
fn asked_last(s: &Scene) -> bool {
    s.lines.iter().rev().find(|l| l.by != 0).is_some_and(|l| {
        let t = l.text.replace('\u{2019}', "'").to_lowercase();
        l.by != 1 && (t.contains('?') || ASK_NOW.iter().any(|w| t.contains(w)))
    })
}

/// A coach's season review as he gives it (`review`), with how many of
/// its points this gives: the first time, the header, his heaviest points
/// (`review::FIRST_POINTS`, one when he holds back) and what he'd fix
/// first; once he has given `given` points, the next ones (a push gets
/// three more, one when he holds back). None when the answer isn't a
/// review, or he has nothing left to give.
pub(crate) fn review_page(known: &[Known], straight: bool, given: usize) -> Option<(Vec<String>, usize)> {
    use super::review::{FIRST_POINTS, FIX, HEADER};
    let (header, rest) = known.split_first()?;
    if !header.words.starts_with(HEADER) {
        return None;
    }
    let (fix, points) = match rest.split_last() {
        Some((f, p)) if f.words.starts_with(FIX) => (Some(f.words.clone()), p),
        _ => (None, rest),
    };
    let n = if straight { FIRST_POINTS } else { 1 };
    let next: Vec<String> = points.iter().skip(given).take(n).map(|k| k.words.clone()).collect();
    let count = next.len();
    if given == 0 {
        let mut v = vec![header.words.clone()];
        v.extend(next);
        if straight {
            v.extend(fix);
        }
        return Some((v, count));
    }
    (count > 0).then_some((next, count))
}

/// A deal that asks something back, weighed as one (talk direction item
/// 18): each thing he'd do in return is weighed with the deal counted for
/// it (`asks::put_up`). Only a deal he'd take is weighed this way: when he
/// wants more for the deal itself, that is his answer. One he'd do it all
/// for stays a yes, with his word on what he gives back; one he'd take but
/// not what it asks is his counter with the deal alone.
pub(crate) fn back_weighed(
    acting: &dyn super::wants::Acting,
    w: &World,
    him: Them,
    o: &super::terms::Offer,
    wd: Weighed,
) -> (Weighed, Option<String>) {
    if o.back.is_empty() || wd != Weighed::Yes {
        return (wd, None);
    }
    let put = super::asks::put_up(&wd);
    let refused: Vec<&super::terms::Request> =
        o.back.iter().filter(|r| acting.willing_given(w, him, r, put) != Willing::Yes).collect();
    let words = |rs: &[&super::terms::Request]| {
        rs.iter().map(|r| super::asks::request_words(r)).collect::<Vec<_>>().join(" and ")
    };
    if refused.is_empty() {
        let all: Vec<&super::terms::Request> = o.back.iter().collect();
        return (
            Weighed::Yes,
            Some(format!("He'll take it on that condition: he gives you his word to {}.", words(&all))),
        );
    }
    let counter = super::terms::Counter {
        asks: vec![format!("He'll take the deal, but not the condition: he won't {}", words(&refused))],
        gives: o.gives.clone(),
        terms: o.terms.clone(),
        why: None,
    };
    (Weighed::Counter(counter), None)
}
